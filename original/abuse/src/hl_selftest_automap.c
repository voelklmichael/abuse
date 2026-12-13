#ifdef HEADLESS
// automap (automap.c): the constructor, toggle_window, draw and handle_event of class automap through its
// public API, plus the private fields (reached with `#define class struct`). Fixtures: a real window_manager
// on a 640x480 screen with a synthetic JCFont and palette (new_window makes real jwindows, whose frames are
// painted by redraw, so the whole window is defined), a calloc'd game whose first_view is a calloc'd view,
// a calloc'd level with a random foreground map (tile values < 6, some with the 0x8000 "seen" bit), a
// foretiles[] table with some entries -1, and a synthetic SPEC_FORETILE file registered in cash.
// Observed: the automap fields, the window rectangle and the whole window screen (FNV hash) after each
// draw/toggle/event, and the window state after each event.
// Not reached: the focus branch of view::x_center (focus is NULL here), and the commented-out border loops
// of draw(). EV_CLOSE_WINDOW is only sent while the window is open (close_window(NULL) dereferences NULL).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#define class struct   // automap, jwindow, level, view, game: members are default-private
#include "automap.hpp"
#include "game.hpp"
#include "view.hpp"
#include "level.hpp"
#include "jwindow.hpp"
#include "event.hpp"
#include "items.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "fonts.hpp"
#include "specs.hpp"
#include "cache.hpp"
#include "loader2.hpp"

extern palette *pal;                // loader2.c
extern color_filter *color_table;   // loader2.c
extern int scale_mult, scale_div;   // dev.c: load_image scales by mult/div (0 before game init)

#define AM_NF 6                     // foreground tile types: foretiles[0..5]
#define AM_MAXB 16384
static unsigned char am_pl[AM_MAXB];  // payload of the foretile spec file
static int am_pn;
static int am_len[AM_NF];
static int am_ft[AM_NF];              // cash ids of the foretiles
static unsigned char am_buf[640*480];
static char am_dummy;                 // an address that is no window: handle_event compares pointers only

static void am_put(int v) { if (am_pn < AM_MAXB) am_pl[am_pn++] = (unsigned char)v; }
static void am_short(int v) { am_put(v & 255); am_put((v >> 8) & 255); }

// one foretile payload as foretile(bFILE*) reads it: image (short w, short h, rows), short next, byte damage,
// boundary (count byte, then count (x,y) pairs, closed: last point equals first)
static void am_tile(int fw, int fh)
{
  am_short(fw); am_short(fh);
  for (int y = 0; y < fh; y++)
    for (int x = 0; x < fw; x++)
      am_put(st_range(3) == 0 ? 0 : 1 + st_range(255));
  am_short(st_range(65536));
  am_put(st_range(256));
  int tot = 3 + st_range(6);
  am_put(tot);
  int x0 = st_range(9), y0 = st_range(9);
  for (int k = 0; k < tot; k++)
  {
    int x = st_range(9), y = st_range(9);
    if (k == 0 || k == tot - 1) { x = x0; y = y0; }
    am_put(x); am_put(y);
  }
}

static void am_write_tiles(const char *fn)
{
  char names[AM_NF][32];
  am_pn = 0;
  for (int k = 0; k < AM_NF; k++)
  {
    int start = am_pn;
    am_tile(12 + st_range(29), 6 + st_range(35));   // at least 2 pixels per micro cell
    am_len[k] = am_pn - start;
    sprintf(names[k], "am_t%d", k);
  }
  unsigned long off = 8 + 2;             // signature + entry count (as statbar's spec writer)
  for (int k = 0; k < AM_NF; k++) off += 1 + (1 + strlen(names[k]) + 1) + 1 + 4 + 4;
  spec_directory sd;
  for (int k = 0; k < AM_NF; k++)
  {
    sd.add_by_hand(new spec_entry(SPEC_FORETILE, names[k], NULL, am_len[k], off));
    off += am_len[k];
  }
  bFILE *f = open_file((char *)fn, (char *)"wb");
  sd.write(f);
  f->write(am_pl, am_pn);
  delete f;
  sd.total = 0;                          // hand-built directory: skip the dtor's frees (test-only leak)
  for (int k = 0; k < AM_NF; k++) am_ft[k] = cash.reg((char *)fn, names[k], SPEC_FORETILE, 0);
}

static JCFont *am_font(void)
{
  int tl = 6 + st_range(4), th = 8 + st_range(4);
  image *letters = new image((short)(tl * 32 - 1), (short)(th * 8 - 1));
  for (int y = 0; y < letters->height(); y++)
    for (int x = 0; x < letters->width(); x++)
      letters->putpixel((short)x, (short)y, st_range(3) == 0 ? 0 : 1 + st_range(255));
  JCFont *f = new JCFont(letters);
  delete letters;
  return f;
}

static void am_hash(const char *tag, image *im)
{
  int w = im->width(), h = im->height();
  for (int y = 0; y < h; y++) memcpy(am_buf + y * w, im->scan_line(y), w);
  st_bytes(tag, am_buf, w * h);
}

// the observable state of an automap: fields, the window rectangle and its whole screen
static void am_obs(const char *tag, automap *a)
{
  st_out("am.open", a->automap_window != NULL);
  st_out("am.tick", (unsigned long)a->tick);
  st_out("am.old_dx", (unsigned long)a->old_dx);
  st_out("am.old_dy", (unsigned long)a->old_dy);
  if (a->automap_window)
  {
    jwindow *j = a->automap_window;
    st_out("am.win.x", (unsigned long)j->x);
    st_out("am.win.y", (unsigned long)j->y);
    st_out("am.win.l", (unsigned long)j->l);
    st_out("am.win.h", (unsigned long)j->h);
    am_hash(tag, j->screen);
  }
}

ST_TEST(automap)
{
  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  color_filter *cf = new color_filter(p);
  palette *old_pal = pal;
  color_filter *old_ct = color_table;
  pal = p;
  color_table = cf;

  JCFont *font = am_font();
  image *scr = new image((short)640, (short)480);
  window_manager *wm = new window_manager(scr, p, 1 + st_range(255), 1 + st_range(255), 1 + st_range(255), font);
  window_manager *old_eh = eh;
  eh = wm;

  game *old_game = the_game;
  game *g = (game *)calloc(1, sizeof(game));
  view *v = (view *)calloc(1, sizeof(view));    // never constructed: plain storage, focus NULL
  g->first_view = v;
  the_game = g;

  int old_fw = f_wid, old_fh = f_hi;
  int old_sm = scale_mult, old_sd = scale_div;
  scale_mult = 1; scale_div = 1;
  int *old_ft = foretiles;
  foretiles = (int *)calloc(AM_NF, sizeof(int));

  for (int round = 0; round < 3; round++)
  {
    char fn[40];
    sprintf(fn, "am_tiles_%d.spe", round);
    am_write_tiles(fn);
    for (int k = 0; k < AM_NF; k++)
      foretiles[k] = (k == 0 || st_range(4)) ? am_ft[k] : -1;   // foretiles[0] must be a real tile

    f_wid = 6 + st_range(20);
    f_hi = 4 + st_range(12);

    int W = 16 + st_range(48), H = 16 + st_range(32);
    level *L = (level *)calloc(1, sizeof(level));
    L->fg_width = (unsigned short)W;
    L->fg_height = (unsigned short)H;
    L->map_fg = (unsigned short *)calloc((size_t)W * H, sizeof(unsigned short));
    for (int i = 0; i < W * H; i++)
      L->map_fg[i] = (unsigned short)((st_range(2) ? 0x8000 : 0) | st_range(AM_NF));

    int aw = 4 + st_range(30), ah = 4 + st_range(20);
    st_out("round", round);
    st_out("round.map", (unsigned long)W * 65536 + H);
    st_out("round.aw", aw);
    st_out("round.ah", ah);

    automap *a = new automap(L, aw, ah);
    am_obs("ctor", a);

    for (int it = 0; it < 120; it++)
    {
      int op = st_range(10);
      st_out("op", op);
      switch (op)
      {
        case 0: case 1: case 2:      // move the view (anywhere on the map) and draw
          v->cx1 = v->cx2 = (long)st_range(W * f_wid);
          v->cy1 = v->cy2 = (long)st_range(H * f_hi);
          a->draw();
          am_obs("draw", a);
          break;
        case 3:                      // draw again with the view unchanged (dot-only path)
          a->draw();
          am_obs("redraw", a);
          break;
        case 4:                      // open or close the window
          a->toggle_window();
          am_obs("toggle", a);
          break;
        case 5:                      // key: 'a'/'A' toggle, others ignored; window NULL, ours or foreign
          {
            event ev;
            static const int keys[5] = {'a', 'A', 'b', 's', 'x'};
            ev.type = EV_KEY;
            ev.key = keys[st_range(5)];
            int wsel = st_range(3);
            ev.window = wsel == 0 ? NULL : wsel == 1 ? a->automap_window : (jwindow *)&am_dummy;
            a->handle_event(ev);
            am_obs("key", a);
          }
          break;
        case 6:                      // close request: only while open (close_window(NULL) is not a test input)
          if (a->automap_window)
          {
            event ev;
            ev.type = EV_CLOSE_WINDOW;
            ev.window = st_range(2) ? NULL : a->automap_window;
            a->handle_event(ev);
          }
          am_obs("close", a);
          break;
        case 7:                      // foreign window: close requests and other event types change nothing
          {
            event ev;
            ev.type = st_range(2) ? EV_CLOSE_WINDOW : 1 + st_range(12);
            ev.window = (jwindow *)&am_dummy;
            ev.key = 'a';
            a->handle_event(ev);
            am_obs("foreign", a);
          }
          break;
        default:                     // observe only
          am_obs("state", a);
          break;
      }
    }

    st_out("dtor.open", a->automap_window != NULL);
    delete a;                        // inline ~automap(): closes an open window
    free(L->map_fg);
    free(L);
    unlink(fn);
  }

  eh = old_eh;
  the_game = old_game;
  pal = old_pal;
  color_table = old_ct;
  f_wid = old_fw;
  f_hi = old_fh;
  foretiles = old_ft;
  scale_mult = old_sm; scale_div = old_sd;
  free(g);
  free(v);
}
#endif
