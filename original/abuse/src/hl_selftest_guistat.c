#ifdef HEADLESS
// guistat (guistat.c): gui_status_manager through its public API: the ctor, push, update, force_display, pop
// (which runs the node dtor), and the public draw_bar. Fixtures: a real window_manager on a random 320x240
// image with a synthetic JCFont (random letters) and palette, so windows are real framed jwindows titled
// "status"; visual objects are a probe subclass of visual_object whose draw paints a filled rectangle and whose
// width/height are random (so the window size, the draw position and the paint are observed); the global xres
// is random (it sets the window x). Observed after every step: last_perc, the title up to its NUL, the node
// list (name, show presence, last_update, the window rectangle, the node's time_marker fields), the window
// list (rectangle and the whole window image, FNV hash: the headless backend does not composite windows into
// the screen image, so the window images are where the paint is visible). Node fields are read through a mirror of the C++ node
// class (defined only in guistat.c); pointers are never printed.
// Time: the headless clock advances 50 us per time_marker construction and by milli_wait, so the "more than one
// second since last_time" test of update() is driven by milli_wait; the clock is deterministic.
// Not reached: pop() on an empty manager (CONDITION is compiled out with NO_CHECK: a NULL dereference, not an
// input), and the windows' own redraw details (they are reached but not checked beyond the screen hash).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include <new>
#include "hl_selftest.hpp"
#define class struct   // gui_status_manager, jwindow, window_manager: members default-private
#include "guistat.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "visobj.hpp"
#include "timing.hpp"
#include "video.hpp"
#include "game.hpp"

#define GS_SW 320
#define GS_SH 240
static unsigned char gs_buf[512 * 512];   // window images are at most ~240 x 120

// class gui_status_node (guistat.c:5), mirrored: the fields the test reads
struct gs_node
{
  char *name;
  gs_node *next;
  visual_object *show;
  jwindow *stat_win;
  window_manager *wm;
  int last_update;
  time_marker last_time;
};

// a visual object with a random size whose draw paints a filled rectangle at (x,y)
struct gs_probe : public visual_object
{
  int w, h, color;
  void draw(image *screen, int x, int y, window_manager *wm, filter *f)
  {
    screen->bar((short)x, (short)y, (short)(x + w - 1), (short)(y + h - 1), (unsigned char)color);
  }
  int width(window_manager *wm) { return w; }
  int height(window_manager *wm) { return h; }
};

static JCFont *gs_font(void)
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

static void gs_hash(const char *tag, image *im)
{
  int w = im->width(), h = im->height();
  for (int y = 0; y < h; y++) memcpy(gs_buf + y * w, im->scan_line(y), w);
  st_bytes(tag, gs_buf, w * h);
}

static void gs_obs(const char *tag, gui_status_manager *m, window_manager *wm, image *scr)
{
  st_out("gs.last_perc", (unsigned long)m->last_perc);
  // title is defined up to its NUL ("STATUS" from the ctor, or set_window_title with names < 39 bytes)
  st_bytes("gs.title", m->title, (unsigned)strlen(m->title) + 1);
  gs_node *p = (gs_node *)m->first;
  int n = 0;
  for (gs_node *q = p; q; q = q->next) n++;
  st_out("gs.nodes", (unsigned long)n);
  for (; p; p = p->next)
  {
    st_out("gs.n.len", (unsigned long)strlen(p->name));
    st_bytes("gs.n.name", p->name, (unsigned)strlen(p->name) + 1);
    st_out("gs.n.show", p->show != NULL);
    st_out("gs.n.last_update", (unsigned long)p->last_update);
    st_out("gs.n.time.s", (unsigned long)p->last_time.seconds);
    st_out("gs.n.time.us", (unsigned long)p->last_time.micro_seconds);
    st_out("gs.n.win", p->stat_win != NULL);
    if (p->stat_win)
    {
      jwindow *j = p->stat_win;
      st_out("gs.n.win.x", (unsigned long)j->x);
      st_out("gs.n.win.y", (unsigned long)j->y);
      st_out("gs.n.win.l", (unsigned long)j->l);
      st_out("gs.n.win.h", (unsigned long)j->h);
    }
  }
  // the headless video backend does not composite windows into the screen image: each window's own image is
  // where the frame, the name, the probe and the bars are painted, so those are hashed
  int nw = 0;
  for (jwindow *j = wm->first; j; j = j->next)
  {
    nw++;
    st_out("gs.win.x", (unsigned long)j->x);
    st_out("gs.win.y", (unsigned long)j->y);
    gs_hash("gs.win.screen", j->screen);
  }
  st_out("gs.windows", (unsigned long)nw);
}

static void gs_name(char *b)
{
  int n = st_range(25);
  for (int i = 0; i < n; i++) b[i] = 'a' + st_range(26);
  b[n] = 0;
}

static const int gs_perc[] = { 0, 1, 2, 37, 50, 99, 100, 101, -1, -100, 1000, 1 << 20, INT_MAX, INT_MIN };
#define GS_NPERC ((int)(sizeof(gs_perc) / sizeof(gs_perc[0])))

static int gs_pick_perc(void)
{
  if (st_range(3)) return gs_perc[st_range(GS_NPERC)];
  return (int)st_range(200) - 50;
}

ST_TEST(guistat)
{
  setvbuf(stdout, NULL, _IONBF, 0);   // unbuffered: the output must survive a crash
    palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  JCFont *font = gs_font();
  image *scr = new image((short)GS_SW, (short)GS_SH, NULL, 2);   // keep_dirt: flush_screen calls update_dirty(screen)
  window_manager *wm = new window_manager(scr, p, 1 + st_range(255), 1 + st_range(255), 1 + st_range(255), font);
  window_manager *old_eh = eh;
  eh = wm;
  unsigned old_xres = xres;

  gui_status_manager *m = new gui_status_manager(wm);   // C++ new: operator new + the shim ctor
  gs_obs("gs.ctor", m, wm, scr);

  for (int round = 0; round < 3; round++)
  {
    xres = 240 + st_range(401);
    for (int step = 0; step < 150; step++)
    {
      int op = st_range(10);
      int nodes = 0;
      for (gs_node *q = (gs_node *)m->first; q; q = q->next) nodes++;
      st_out("gs.op", (unsigned long)op);

      if (op <= 2 && nodes < 6)
      {
        char name[40];
        gs_name(name);
        visual_object *sh = NULL;
        if (st_range(4))
        {
          gs_probe *pr = new gs_probe;
          pr->w = 1 + st_range(90);
          pr->h = 1 + st_range(40);
          pr->color = 1 + st_range(255);
          sh = pr;
        }
        m->push(name, sh);
      }
      else if (op <= 5)
      {
        if (st_range(2)) milli_wait(st_range(2600));   // advances the clock: creation needs > 1 s since push
        m->update(gs_pick_perc());
      }
      else if (op == 6)
      {
        m->force_display();
      }
      else if (op == 7)
      {
        if (nodes > 0) m->pop();
      }
      else if (op == 8)
      {
        // draw_bar on a node that has a window (its window_manager is the node's wm, the same here)
        gs_node *q = (gs_node *)m->first;
        int k = nodes ? (int)st_range(nodes) : 0;
        while (q && k-- > 0) q = q->next;
        if (q && q->stat_win) m->draw_bar((gui_status_node *)q, gs_pick_perc());
      }
      else
      {
        char t[40];
        gs_name(t);
        t[30] = 0;   // set_window_title is strncpy(title,name,39): keep the title NUL-terminated
        m->set_window_title(t);
        milli_wait(st_range(300));
      }
      gs_obs("gs.step", m, wm, scr);
    }
  }

  while (m->first) m->pop();
  gs_obs("gs.end", m, wm, scr);
  delete m;
  eh = old_eh;
  delete wm;
  delete scr;
  delete font;
  delete p;
  xres = old_xres;
}
#endif
