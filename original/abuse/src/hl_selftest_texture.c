#ifdef HEADLESS
// texture.c: vect::init (direct calls), texture_map and clear_texture_map on random screens, clips,
// source textures and quadrilaterals (convex, degenerate, flat, and fully random corners).
// Observed: the vect fields after init, the screen pixels (whole buffer, so writes outside the clip
// show up), and the source texture buffer (padded on both sides, must be untouched).
//
// Two C++ hazards are avoided by construction, not by luck:
//  - vect::init divides by steps<<7 where steps = (short)(|dy|+1); that is 0 only for |dy|==65535, so
//    such inputs are skipped (both builds would take SIGFPE).
//  - clear_texture_map's r/l indices can reach 3 on some geometries (it reads its 3-entry arrays past
//    the end). tex_oob() replays the index logic of texture.c (no pixel work) and such inputs are
//    skipped and counted in "texture.skip"; the count is part of the compared output.
// The source texture is a sub-image on a padded buffer, so a sampling coordinate that drifts one
// pixel past an edge reads defined bytes (the padding is random too and compared).
//
// current_background is saved and restored; the test allocates only images and its own buffers.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#define private public
#define class struct
#include "image.hpp"
#include "palette.hpp"
#undef class
#undef private

extern unsigned char current_background;
void texture_map(image *screen, image *tx, short *points);
void clear_texture_map(image *screen, image *tx, short *points);

// texture.c:9 class vect (file-local in C++; same layout: 8 longs and a short)
struct vect
{
  long screenx, screeny, screendx, screendy, imagex, imagey, imagedx, imagedy;
  short steps;
  void init(short imagex1, short imagey1, short imagex2, short imagey2,
            short screenx1, short screeny1, short screenx2, short screeny2);
};

// texture.c:11-18 inline short vect::step() (inlined into texture_map in the C++ build, so it has
// no symbol; replayed here only to follow the index logic for tex_oob)
static short tex_step(vect *v)
{
  long oy;
  do
  {
    oy = v->screeny >> 7;
    v->screenx += v->screendx;
    v->screeny += v->screendy;
    v->imagex += v->imagedx;
    v->imagey += v->imagedy;
    v->steps--;
  } while (v->steps && (v->screeny >> 7) == oy);
  return v->steps >= 0;
}

static int tx_rr(int lo, int hi) { return lo + (int)st_range((unsigned)(hi - lo + 1)); }

static short tx_short(int mode)
{
  switch (st_range(12))
  {
    case 0 : return -32768;
    case 1 : return 32767;
    case 2 : return 0;
    case 3 : return -1;
    case 4 : return 1;
    default : return (short)(mode ? tx_rr(-32768, 32767) : tx_rr(-40, 300));
  }
}

// texture.c:20-47 the four edge tables of texture_map (clear=0) and clear_texture_map (clear=1),
// with the same argument order; `w1`,`h1` are tx->width()-1 and tx->height()-1
static void tex_setup(vect *R, vect *L, const short *p, int tw, int th, int clear)
{
  int x1 = 0, x2 = 0, min = 0, max = 0;
  for (int i = 1; i < 4; i++)
    if (p[i * 2] < p[x1 * 2]) x1 = i;
    else if (p[i * 2] > p[x2 * 2]) x2 = i;
  for (int i = 1; i < 4; i++)
    if (p[i * 2 + 1] < p[min * 2 + 1]) min = i;
    else if (p[i * 2 + 1] > p[max * 2 + 1]) max = i;
  short w1 = (short)(tw - 1), h1 = (short)(th - 1);
  if (min == 0)
  {
    R[0].init(0, 0, w1, 0, p[0], p[1], p[2], p[3]);
    R[1].init(w1, 0, w1, h1, p[2], p[3], p[4], p[5]);
    if (clear) R[2].init(w1, h1, 0, h1, p[4], p[5], p[6], p[7]);
    L[0].init(0, 0, 0, h1, p[0], p[1], p[6], p[7]);
    L[1].init(0, h1, w1, h1, p[6], p[7], p[4], p[5]);
    if (clear) L[2].init(w1, h1, w1, 0, p[4], p[5], p[2], p[3]);
  }
  else if (min == 1)
  {
    R[0].init(w1, 0, w1, h1, p[2], p[3], p[4], p[5]);
    R[1].init(w1, h1, 0, h1, p[4], p[5], p[6], p[7]);
    if (clear) R[2].init(0, h1, 0, 0, p[6], p[7], p[0], p[1]);
    L[0].init(w1, 0, 0, 0, p[2], p[3], p[0], p[1]);
    L[1].init(0, 0, 0, h1, p[0], p[1], p[6], p[7]);
    if (clear) L[2].init(0, h1, w1, h1, p[6], p[7], p[4], p[5]);
  }
  else if (min == 2)
  {
    R[0].init(w1, h1, 0, h1, p[4], p[5], p[6], p[7]);
    R[1].init(0, h1, 0, 0, p[6], p[7], p[0], p[1]);
    if (clear) R[2].init(0, 0, w1, 0, p[0], p[1], p[2], p[3]);
    L[0].init(w1, h1, w1, 0, p[4], p[5], p[2], p[3]);
    L[1].init(w1, 0, 0, 0, p[2], p[3], p[0], p[1]);
    if (clear) L[2].init(0, 0, 0, h1, p[0], p[1], p[6], p[7]);
  }
  else
  {
    R[0].init(0, h1, 0, 0, p[6], p[7], p[0], p[1]);
    R[1].init(0, 0, w1, 0, p[0], p[1], p[2], p[3]);
    if (clear) R[2].init(w1, 0, w1, th, p[2], p[3], p[4], p[5]);
    L[0].init(0, h1, w1, h1, p[6], p[7], p[4], p[5]);
    L[1].init(w1, h1, w1, 0, p[4], p[5], p[2], p[3]);
    if (clear) L[2].init(w1, 0, 0, 0, p[2], p[3], p[0], p[1]);
  }
}

// Replays the index logic of texture_map (N=2) or clear_texture_map (N=3) on the same vect values,
// without pixel work. Returns 1 if the C++ would touch an entry at index >= N.
static int tex_oob(const short *p, int tw, int th, int clear)
{
  int N = clear ? 3 : 2;
  vect R[3], L[3];
  memset(R, 0, sizeof R);
  memset(L, 0, sizeof L);
  tex_setup(R, L, p, tw, th, clear);
  int r = 0, l = 0;
  for (;;)
  {
    if (r >= N || l >= N) return 1;
    int y;
    do
    {
      if (r >= N) return 1;
      y = (short)(R[r].screeny >> 7);
      if (!tex_step(&R[r])) r++;
    } while (r != 2 && (long)y == (R[r].screeny >> 7));
    do
    {
      if (l >= N) return 1;
      y = (short)(L[l].screeny >> 7);
      if (!tex_step(&L[l])) l++;
    } while (l != 2 && (long)y == (L[l].screeny >> 7));
    if (clear ? !((r != 2 || l == 0) && (l != 2 || r == 0)) : !(r != 2 && l != 2)) return 0;
  }
}

#define TX_INIT_ITERS 6000
#define TX_MAP_ITERS 3000

ST_TEST(texture)
{
  unsigned char saved_bg = current_background;
  int skipped = 0;

  // vect::init on its own: every field is written by init, so all fields are observed
  for (int it = 0; it < TX_INIT_ITERS; it++)
  {
    short a[8];
    for (int k = 0; k < 8; k++) a[k] = tx_short(it & 1);
    if (((abs((int)a[5] - (int)a[7]) + 1) & 0xffff) == 0) continue;   // steps would be 0 (see above)
    vect v;
    memset(&v, 0, sizeof v);
    v.init(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    st_out("texture.init.screenx", (unsigned long)(unsigned)v.screenx);
    st_out("texture.init.screeny", (unsigned long)(unsigned)v.screeny);
    st_out("texture.init.screendx", (unsigned long)(unsigned)v.screendx);
    st_out("texture.init.screendy", (unsigned long)(unsigned)v.screendy);
    st_out("texture.init.imagex", (unsigned long)(unsigned)v.imagex);
    st_out("texture.init.imagey", (unsigned long)(unsigned)v.imagey);
    st_out("texture.init.imagedx", (unsigned long)(unsigned)v.imagedx);
    st_out("texture.init.imagedy", (unsigned long)(unsigned)v.imagedy);
    st_out("texture.init.steps", (unsigned long)(unsigned short)v.steps);
  }

  for (int iter = 0; iter < TX_MAP_ITERS; iter++)
  {
    // destination: random screen, random descriptor kind, random clip
    int sw = tx_rr(1, 40), sh = tx_rr(1, 30);
    int create = (int)st_range(3);
    image *screen = new image((short)sw, (short)sh, NULL, (short)create);
    int w = screen->width(), h = screen->height();
    for (int y = 0; y < h; y++)
    {
      unsigned char *l = screen->scan_line((short)y);
      for (int x = 0; x < w; x++) l[x] = (unsigned char)st_rand();
    }
    if (screen->special && st_range(2))
    {
      short x1 = (short)tx_rr(-4, w + 4), y1 = (short)tx_rr(-4, h + 4);
      short x2 = (short)tx_rr(-4, w + 4), y2 = (short)tx_rr(-4, h + 4);
      screen->set_clip(x1, y1, x2, y2);
    }
    else if (st_range(3) == 0)
      screen->set_clip((short)tx_rr(-2, w), (short)tx_rr(-2, h), (short)tx_rr(0, w + 2), (short)tx_rr(0, h + 2));

    // source: padded buffer, the image sits in the middle (see the header comment)
    int tw = tx_rr(1, 24), th = tx_rr(1, 20);
    int pad = 2 * (tw + th) + 64;
    unsigned char *buf = (unsigned char *)malloc((size_t)(2 * pad + tw * th));
    for (int k = 0; k < 2 * pad + tw * th; k++)
      buf[k] = st_range(2) ? (unsigned char)st_range(4) : (unsigned char)st_rand();
    image *tx = new image((short)tw, (short)th, buf + pad, 0);

    // quadrilateral: near the screen, a small box with corners permuted, or fully random
    short p[8];
    int mode = (int)st_range(4);
    if (mode == 0)
      for (int k = 0; k < 8; k++) p[k] = (short)tx_rr(-6, (k & 1) ? sh + 6 : sw + 6);
    else if (mode == 1)
      for (int k = 0; k < 8; k++) p[k] = (short)tx_rr(-130, 130);
    else if (mode == 2)
    {
      int x1 = tx_rr(-8, sw + 4), x2 = x1 + (int)st_range(sw + 2);
      int y1 = tx_rr(-8, sh + 4), y2 = y1 + (int)st_range(sh + 2);
      int cx[4] = { x1, x2, x2, x1 }, cy[4] = { y1, y1, y2, y2 };
      for (int k = 3; k > 0; k--)                // a random permutation of the four corners
      {
        int j = (int)st_range((unsigned)k + 1);
        int t = cx[k]; cx[k] = cx[j]; cx[j] = t;
        t = cy[k]; cy[k] = cy[j]; cy[j] = t;
      }
      for (int k = 0; k < 4; k++) { p[2 * k] = (short)cx[k]; p[2 * k + 1] = (short)cy[k]; }
    }
    else
      for (int k = 0; k < 8; k++) p[k] = tx_short(0) % 64;   // small values: many equal coordinates
    int clear = (int)st_range(2);
    if (st_range(2)) current_background = (unsigned char)st_range(4);
    else current_background = (unsigned char)st_rand();

    if (tex_oob(p, tw, th, clear))
    {
      skipped++;
      delete tx;
      delete screen;
      free(buf);
      continue;
    }
    st_out("texture.clear", (unsigned long)clear);
    st_out("texture.bg", (unsigned long)current_background);
    for (int k = 0; k < 8; k++) st_out("texture.point", (unsigned long)(unsigned short)p[k]);
    if (clear) clear_texture_map(screen, tx, p);
    else texture_map(screen, tx, p);
    st_bytes("texture.screen", screen->scan_line(0), (unsigned)(w * h));
    st_bytes("texture.src", buf, (unsigned)(2 * pad + tw * th));
    delete tx;
    delete screen;
    free(buf);
  }
  st_out("texture.skip", (unsigned long)skipped);
  current_background = saved_bg;
  st_out("texture.done", 1);
}
#endif
