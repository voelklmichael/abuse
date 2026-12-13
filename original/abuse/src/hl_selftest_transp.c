#ifdef HEADLESS
// transp_put (transp.c): transparent blit of random source images into random screens with random
// clip rectangles and positions (inside and outside the screen). Observed: the screen pixels, the
// source pixels (must be untouched), the clip after the call, the screen's descriptor presence and
// its dirty rectangles. Images are fully initialised with random bytes before the call.
#include <stdio.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#define private public
#define class struct
#include "image.hpp"
#include "palette.hpp"
#undef class
#undef private
#include "transp.hpp"

#define TP_ITERS 4000
#define TP_MAXDIRTY 16

static int tp_rr(int lo, int hi) { return lo + (int)st_range((unsigned)(hi - lo + 1)); }

// a coordinate biased towards the edges of [0,n)
static int tp_coord(int n, int ext)
{
  switch (st_range(8))
  {
    case 0 : return 0;
    case 1 : return n - 1;
    case 2 : return n;
    case 3 : return -1;
    default : return tp_rr(-ext, n + ext);
  }
}

static void tp_fill(image *im, int w, int h)
{
  for (int y = 0; y < h; y++)
  {
    unsigned char *l = im->scan_line((short)y);
    for (int x = 0; x < w; x++)
      l[x] = (unsigned char)st_rand();
  }
}

ST_TEST(transp)
{
  unsigned char table[256];
  for (int iter = 0; iter < TP_ITERS; iter++)
  {
    int sw = tp_rr(1, 40), sh = tp_rr(1, 30);
    int create = (int)st_range(3);          // 0: no descriptor, 1: descriptor, 2: descriptor keeping dirties
    image *screen = new image((short)sw, (short)sh, NULL, (short)create);
    tp_fill(screen, sw, sh);
    if (st_range(2))                          // random clip (set_clip clamps and may allocate a descriptor)
      screen->set_clip((short)tp_coord(sw, 4), (short)tp_coord(sh, 4),
                       (short)tp_coord(sw, 4), (short)tp_coord(sh, 4));
    if (screen->special && st_range(4) == 0) screen->dirt_off();
    if (screen->special && st_range(4) == 0)
      for (int k = (int)st_range(3); k >= 0; k--)   // a few dirty rects of their own
        screen->add_dirty(tp_rr(-3, sw + 3), tp_rr(-3, sh + 3), tp_rr(-3, sw + 3), tp_rr(-3, sh + 3));

    int iw = tp_rr(1, 30), ih = tp_rr(1, 25);
    image *src = new image((short)iw, (short)ih, NULL, 0);
    tp_fill(src, iw, ih);
    for (int y = 0; y < ih; y++)              // about one pixel in three is transparent (0)
      for (int x = 0; x < iw; x++)
        if (st_range(3) == 0) src->scan_line((short)y)[x] = 0;
    for (int k = 0; k < 256; k++) table[k] = (unsigned char)st_rand();

    int x = tp_coord(sw, 12), y = tp_coord(sh, 12);
    if (st_range(2)) x = tp_rr(-iw - 2, sw + 2);
    if (st_range(2)) y = tp_rr(-ih - 2, sh + 2);

    st_out("transp.args.x", (unsigned long)(unsigned)x);
    st_out("transp.args.y", (unsigned long)(unsigned)y);
    transp_put(src, screen, table, x, y);

    st_bytes("transp.screen", screen->scan_line(0), (unsigned)(sw * sh));
    st_bytes("transp.src", src->scan_line(0), (unsigned)(iw * ih));
    short cx1, cy1, cx2, cy2;
    screen->get_clip(cx1, cy1, cx2, cy2);
    st_out("transp.clip.x1", (unsigned long)(unsigned short)cx1);
    st_out("transp.clip.y1", (unsigned long)(unsigned short)cy1);
    st_out("transp.clip.x2", (unsigned long)(unsigned short)cx2);
    st_out("transp.clip.y2", (unsigned long)(unsigned short)cy2);
    st_out("transp.has_descriptor", screen->special ? 1 : 0);
    if (screen->special)
    {
      int n = screen->special->dirties.number_nodes();
      st_out("transp.ndirty", (unsigned long)(unsigned)n);
      linked_node *p = screen->special->dirties.first();
      for (int i = 0; i < n && i < TP_MAXDIRTY && p; i++, p = p->next())
      {
        dirty_rect *d = (dirty_rect *)p;
        st_out("transp.dirty.x1", (unsigned long)(unsigned short)d->dx1);
        st_out("transp.dirty.y1", (unsigned long)(unsigned short)d->dy1);
        st_out("transp.dirty.x2", (unsigned long)(unsigned short)d->dx2);
        st_out("transp.dirty.y2", (unsigned long)(unsigned short)d->dy2);
      }
    }
    delete src;
    delete screen;
  }
  st_out("transp.done", 1);
}
#endif
