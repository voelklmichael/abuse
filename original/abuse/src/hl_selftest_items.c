#ifdef HEADLESS
// items.c: boundary, backtile, foretile, figure, char_tint. Their constructors read from a bFILE, so every
// input is written to a small file in the (guarded) test directory and read back through a jFILE.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "items.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "specs.hpp"
#include "image.hpp"
#include "points.hpp"
#include "timage.hpp"

extern palette *pal;                // loader2.c
extern color_filter *color_table;   // loader2.c
extern int scale_mult, scale_div;   // dev.c

#define IT_FILE "st_items.bin"
#define IT_MAX 8192

static unsigned char itbuf[IT_MAX];
static int itn;
static void it_put(int v) { if (itn < IT_MAX) itbuf[itn++] = (unsigned char)v; }
static void it_short(int v) { it_put(v & 255); it_put((v >> 8) & 255); }
static void it_flush(void)
{
  FILE *f = fopen(IT_FILE, "wb");
  fwrite(itbuf, 1, itn, f);
  fclose(f);
}

// a point list as bFILE::read sees it: one count byte, then tot (x,y) pairs. If closed, the last point
// equals the first, as boundary() requires.
static void it_list(int tot, int lim, int closed)
{
  it_put(tot);
  int x0 = st_range(lim + 1), y0 = st_range(lim + 1);
  for (int k = 0; k < tot; k++)
  {
    int x = st_range(lim + 1), y = st_range(lim + 1);
    if (k == 0) { x = x0; y = y0; }
    if (closed && k == tot - 1) { x = x0; y = y0; }
    it_put(x); it_put(y);
  }
}

// image(bFILE*): short w, short h, then h rows of w bytes
static void it_image(int w, int h, int mode)
{
  it_short(w); it_short(h);
  for (int y = 0; y < h; y++)
    for (int x = 0; x < w; x++)
    {
      int v = mode == 0 ? 0 : (mode == 1 ? 1 + st_range(255) : st_range(3) == 0 ? 0 : 1 + st_range(255));
      it_put(v);
    }
}

static void it_obs_image(const char *tag, image *im)
{
  st_out(tag, im->width() * 65536 + (unsigned short)im->height());
  for (int y = 0; y < im->height(); y++) st_bytes(tag, im->scan_line(y), im->width());
}

static void it_obs_list(const char *tag, point_list *p)
{
  st_out(tag, p->tot);
  if (p->tot) st_bytes(tag, p->data, p->tot * 2);
}

static void it_obs_boundary(const char *tag, boundary *b)
{
  it_obs_list(tag, b);
  if (b->tot > 1) st_bytes(tag, b->inside, b->tot - 1);   // inside[tot-1] is never written by the C++
}

static void it_obs_trans(const char *tag, trans_image *t)
{
  st_out(tag, t->width() * 65536 + (unsigned short)t->height());
  int sz = t->size();
  st_out(tag, sz);
  st_bytes(tag, t->t_data(), sz - 8);
}

// --- boundary(bFILE*, char*) and boundary(boundary*): segment classification ----------------------
ST_TEST(items_boundary)
{
  int om = scale_mult, od = scale_div;
  int sc[][2] = {{1, 1}, {1, 1}, {1, 1}, {2, 1}, {3, 2}, {1, 2}};   // point_list scales its bytes
  for (int round = 0; round < 3000; round++)
  {
    int *s = sc[round % 6];
    scale_mult = s[0]; scale_div = s[1];
    int tot = st_range(3) == 0 ? st_range(256) : st_range(12);
    int lim = st_range(2) ? 12 : 60;
    itn = 0;
    it_list(tot, lim, 1);   // scaling maps equal values to equal values, so the list stays closed
    it_flush();
    {
      jFILE fr(IT_FILE, "rb");
      boundary b(&fr, (char *)"st");
      st_out("tot", b.tot);
      if (b.tot) st_bytes("data", b.data, b.tot * 2);
      if (b.tot > 1) st_bytes("inside", b.inside, b.tot - 1);
      boundary f(&b);
      st_out("flip_tot", f.tot);
      if (f.tot > 1) st_bytes("flip", f.inside, f.tot - 1);
    }
  }
  scale_mult = om; scale_div = od;
  unlink(IT_FILE);
}

// --- backtile(bFILE*), backtile(spec_entry*, bFILE*) ------------------------------------------------
ST_TEST(items_tiles)
{
  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  color_filter *cf = new color_filter(p);
  palette *oldp = pal; color_filter *oldc = color_table;
  pal = p; color_table = cf;
  int om = scale_mult, od = scale_div;
  scale_mult = 1; scale_div = 1;

  for (int round = 0; round < 250; round++)
  {
    // backtile: image, then a 16-bit next
    int w = 1 + st_range(40), h = 1 + st_range(40);
    itn = 0;
    it_image(w, h, 2);
    it_short(st_range(65536));
    it_flush();
    {
      jFILE fr(IT_FILE, "rb");
      backtile bt(&fr);
      st_out("bt_next", bt.next);
      st_out("bt_size", bt.size());
      it_obs_image("bt_img", bt.im);
    }
    // backtile(spec_entry*, bFILE*): the image starts at e.offset
    int off = st_range(20);
    itn = 0;
    for (int k = 0; k < off; k++) it_put(st_range(256));
    it_image(w, h, 2);
    it_short(st_range(65536));
    it_flush();
    {
      jFILE fr(IT_FILE, "rb");
      spec_entry e(0, (char *)"bt", NULL, 0, off);
      backtile bt(&e, &fr);
      st_out("bts_next", bt.next);
      it_obs_image("bts_img", bt.im);
    }
    // foretile: image (at least 12x6 so every micro cell holds two or more pixels), next, damage, boundary
    int fw = 12 + st_range(29), fh = 6 + st_range(35);
    itn = 0;
    it_image(fw, fh, 2);
    it_short(st_range(65536));
    it_put(st_range(256));
    it_list(st_range(4) ? st_range(12) : st_range(256), 12, 1);
    it_flush();
    {
      jFILE fr(IT_FILE, "rb");
      foretile ft(&fr);
      st_out("ft_next", ft.next);
      st_out("ft_damage", ft.damage);
      it_obs_trans("ft_im", ft.im);
      it_obs_image("ft_micro", ft.micro_image);   // all 6x3 pixels are written by the constructor
      it_obs_boundary("ft_pts", ft.points);
    }
  }

  scale_mult = om; scale_div = od;
  pal = oldp; color_table = oldc;
  unlink(IT_FILE);
}

// --- figure(bFILE*, int) and figure::size() --------------------------------------------------------
ST_TEST(items_figure)
{
  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  color_filter *cf = new color_filter(p);
  palette *oldp = pal; color_filter *oldc = color_table;
  pal = p; color_table = cf;
  int om = scale_mult, od = scale_div;

  for (int round = 0; round < 250; round++)
  {
    // scale 1/1 for the image; the xcfg byte is scaled by mult/div
    // image loads are resized by mult/div too: only 1/1 and 2/1 keep every width and height >= 1
    scale_mult = st_range(2) ? 2 : 1; scale_div = 1;
    int w = 1 + st_range(30), h = 1 + st_range(30);
    int type = st_range(2) ? SPEC_CHARACTER : 3;
    itn = 0;
    it_image(w, h, st_range(2) ? 1 : 2);
    it_put(st_range(256));   // hit_damage
    it_put(st_range(256));   // xcfg
    if (type == SPEC_CHARACTER) it_list(st_range(256), 255, 0);   // point_list p(fp), freed by its destructor
    else it_put(st_range(256));                                   // advance
    it_list(st_range(256), 12, 1);                               // f_damage (closed)
    it_list(st_range(256), 255, 0);                              // hit
    it_flush();
    {
      jFILE fr(IT_FILE, "rb");
      figure fg(&fr, type);
      st_out("fg_hit_damage", fg.hit_damage);
      st_out("fg_xcfg", fg.xcfg);
      st_out("fg_advance", (unsigned char)fg.advance);
      st_out("fg_size", fg.size());
      it_obs_trans("fg_fwd", fg.forward);
      it_obs_trans("fg_bwd", fg.backward);
      it_obs_boundary("fg_fdamage", fg.f_damage);
      it_obs_boundary("fg_bdamage", fg.b_damage);
      it_obs_list("fg_hit", fg.hit);
    }
  }

  scale_mult = om; scale_div = od;
  pal = oldp; color_table = oldc;
  unlink(IT_FILE);
}

// --- char_tint(bFILE*): palette read from the file, each entry mapped through the global pal ----------
ST_TEST(items_tint)
{
  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(256), st_range(256), st_range(256));
  palette *oldp = pal;
  pal = p;
  int sizes[] = {256, 257, 300};
  for (int round = 0; round < 150; round++)
  {
    int n = sizes[st_range(3)];
    itn = 0;
    it_short(n);
    for (int i = 0; i < n * 3; i++) it_put(st_range(256));
    it_flush();
    {
      jFILE fr(IT_FILE, "rb");
      char_tint ct(&fr);
      st_bytes("tint", ct.data, 256);
    }
  }
  pal = oldp;
  unlink(IT_FILE);
}
#endif
