#ifdef HEADLESS
// profile (profile.c): profiling, profile_toggle, profile_handle_event, profile_init, profile_reset,
// profile_uninit, profile_add_time and profile_update, on a real window_manager (640x480 screen, synthetic
// JCFont and palette, as in hl_selftest_automap.c). Fixtures: a private property_manager (the "profile x" and
// "profile y" values come from it, set to integers, fractions, negatives, NaN and huge values), a private
// object_names table of random strings with total_objects set to its size, and profile_add_time with random
// finite floats (zero, denormal-free small and large values, +inf). Each profile_update draws into the profile
// window; the observation is the window rectangle, a hash of its whole screen, and the sorted list.
// Globals saved and restored: eh, console_font, prop, pal, color_table, total_objects, object_names, prof_win,
// prof_list, prof_height.
// Not reached: a failing jwindow allocation, and the case of profile_update with prof_height above total_objects
// (reads past the list in C++ too; not a test input). profile_add_time with a type out of range is not a test input.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "video.hpp"
#include "image.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "property.hpp"

// profile.c globals and their owners (game.c, loadgame.c, loader2.c, objects.c)
extern window_manager *eh;
extern JCFont *console_font;
extern property_manager *prop;
extern int total_objects;
extern char **object_names;
extern palette *pal;
extern color_filter *color_table;
extern jwindow *prof_win;
extern int prof_height;
struct prof_info                       // profile.c:12 (same layout: ushort, float)
{
  unsigned short otype;
  float total_time;
};
extern prof_info *prof_list;

// profile.c
int profiling();
void profile_toggle();
int profile_handle_event(event &ev);
void profile_init();
void profile_reset();
void profile_uninit();
void profile_add_time(int type, float amount);
void profile_update();

static char pf_dummy;                  // an address that is no window: handle_event compares pointers only

static JCFont *pf_font(void)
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

// a random float amount for profile_add_time: finite, or +inf; no NaN; totals stay in the normal range
static float pf_amount(void)
{
  union { unsigned u; float f; } inf;
  inf.u = 0x7f800000u;
  switch (st_range(9))
  {
    case 0: return 0.0f;
    case 1: return -(float)st_range(100);
    case 2: return (float)st_range(1000000) * 0.37f;
    case 3: return 1e-30f * (float)(1 + st_range(1000));
    case 4: return 1e15f * (float)(1 + st_range(9));
    case 5: return (float)(st_range(4096) - 2048) / 64.0f;
    case 6: return inf.f;
    case 7: return 1.0f;
    default: return (float)st_range(1000) / 1000.0f;
  }
}

// an observation of the profile globals, the window and its screen
static void pf_obs(const char *tag)
{
  st_out("pf.prof", profiling());
  st_out("pf.height", (unsigned long)prof_height);
  st_out("pf.open", prof_win != NULL);
  if (prof_win)
  {
    jwindow *j = prof_win;
    st_out("pf.win.x", (unsigned long)j->x);
    st_out("pf.win.y", (unsigned long)j->y);
    st_out("pf.win.l", (unsigned long)j->l);
    st_out("pf.win.h", (unsigned long)j->h);
    image *s = j->screen;
    int w = s->width(), h = s->height();
    unsigned char *buf = (unsigned char *)malloc((size_t)w * h + 1);
    for (int y = 0; y < h; y++) memcpy(buf + y * w, s->scan_line((short)y), w);
    st_bytes(tag, buf, w * h);
    free(buf);
  }
  if (profiling())
  {
    for (int i = 0; i < total_objects; i++)
    {
      unsigned bits;
      float t = prof_list[i].total_time;
      memcpy(&bits, &t, 4);
      st_out("pf.list.otype", (unsigned long)prof_list[i].otype);
      st_out("pf.list.time", (unsigned long)bits);
    }
  }
}

static char *pf_name(void)
{
  int len = 1 + st_range(12);
  char *s = (char *)malloc(len + 1);
  for (int i = 0; i < len; i++) s[i] = (char)(33 + st_range(90));
  s[len] = 0;
  return s;
}

ST_TEST(profile)
{
  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  color_filter *cf = new color_filter(p);
  palette *old_pal = pal;
  color_filter *old_ct = color_table;
  pal = p;
  color_table = cf;

  JCFont *font = pf_font();
  image *scr = new image((short)640, (short)480);
  window_manager *wm = new window_manager(scr, p, 1 + st_range(255), 1 + st_range(255), 1 + st_range(255), font);
  window_manager *old_eh = eh;
  eh = wm;
  JCFont *old_font = console_font;
  console_font = font;
  property_manager *old_prop = prop;
  prop = new property_manager;

  int old_total = total_objects;
  char **old_names = object_names;
  prof_info *old_list = prof_list;
  jwindow *old_win = prof_win;
  int old_height = prof_height;
  prof_list = NULL;
  prof_win = NULL;

  static const char *pf_xname = "profile x";
  static const char *pf_yname = "profile y";

  for (int round = 0; round < 3; round++)
  {
    int n = 1 + st_range(40);
    total_objects = n;
    object_names = (char **)calloc((size_t)n, sizeof(char *));
    for (int i = 0; i < n; i++) object_names[i] = pf_name();
    st_out("round", round);
    st_out("round.n", n);
    prof_height = (int)st_range(n + 1);

    for (int it = 0; it < 150; it++)
    {
      int op = st_range(12);
      st_out("op", op);
      switch (op)
      {
        case 0: case 1:                // toggle: open when closed, close when open
          profile_toggle();
          pf_obs("toggle");
          break;
        case 2:                        // init (closes a window first when one is open)
          profile_init();
          pf_obs("init");
          break;
        case 3:                        // uninit (idempotent)
          profile_uninit();
          pf_obs("uninit");
          break;
        case 4:                        // reset the times (only with a list)
          if (profiling()) profile_reset();
          pf_obs("reset");
          break;
        case 5: case 6: case 7:        // add time to a random object (only with a list)
          if (profiling())
          {
            int reps = 1 + (int)st_range(6);     // several adds in a row: the same object is hit again
            for (int r = 0; r < reps; r++)
            {
              int k = (int)st_range(n);
              profile_add_time(k, pf_amount());
            }
          }
          pf_obs("add");
          break;
        case 8:                        // update (sort and draw) with the window open
          if (profiling() && prof_win)
            profile_update();
          pf_obs("update");
          break;
        case 9:                        // events: close requests for the window, NULL, a dummy, other types
          {
            event ev;
            int sel = (int)st_range(4);
            ev.type = sel == 3 ? 1 + (int)st_range(12) : 0x100;
            ev.window = sel == 0 ? NULL : sel == 1 ? prof_win : (jwindow *)&pf_dummy;
            int r = profile_handle_event(ev);
            st_out("pf.event.ret", (unsigned long)r);
            pf_obs("event");
          }
          break;
        case 10:                       // new window geometry: prof_height, and the property values read by init
          {
            int which = (int)st_range(3);
            if (which == 0) prof_height = (int)st_range(n + 1);
            else
            {
              double v;
              switch (st_range(7))
              {
                case 0: v = (double)st_range(800); break;
                case 1: v = (double)(int)st_range(800) - 400.0 + 0.75; break;
                case 2: v = -0.5 - (double)st_range(50); break;
                case 3: v = 3.0e9 + (double)st_range(1000); break;
                case 4: v = -3.0e9 - (double)st_range(1000); break;
                case 5: v = 1.0 / 0.0; v = v - v; break;   // NaN
                default: v = (double)st_range(60) * 1.5; break;
              }
              prop->set(which == 1 ? (char *)pf_xname : (char *)pf_yname, v);
            }
            st_out("pf.prop.which", (unsigned long)which);
            pf_obs("prop");
          }
          break;
        default:                       // observe only
          pf_obs("state");
          break;
      }
    }

    profile_uninit();
    pf_obs("round.end");
    for (int i = 0; i < n; i++) free(object_names[i]);
    free(object_names);
  }

  // restore everything the group touched
  profile_uninit();
  prop = old_prop;
  total_objects = old_total;
  object_names = old_names;
  prof_list = old_list;
  prof_win = old_win;
  prof_height = old_height;
  console_font = old_font;
  eh = old_eh;
  pal = old_pal;
  color_table = old_ct;
}
#endif
