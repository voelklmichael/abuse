#ifdef HEADLESS
// director (director.c): text_draw (word-wrapping text through JCFont and the clip), director::scroll_text,
// the ctor and the global scene_director, and director::wait (pan and text-scroll timers, key events).
// Fixtures: a random letter image for a JCFont, a window_manager on a random screen (with its event_handler),
// a calloc'd game whose first_view is a calloc'd view. title_screen is -1 and there is no current_level, so
// draw_map returns at once and wait()'s own state (pan, text, speeds, abort) is what changes.
// Observed: text_draw's return value, the screen after each call (FNV hash) and the clip (restored), the
// director fields after each wait, the view's pan, and the virtual clock (headless timing.c), which advances
// on every time_marker construction and every frame, so a different number of timer reads or frames shows.
// Not reached: the_game's real draw_map (needs a level), and the mouse branch of window_manager::flush_screen.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // director, view, game, window_manager: members private by default
#include "hl_selftest.hpp"
#include "director.hpp"
#include "game.hpp"
#include "view.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "timing.hpp"
#include "level.hpp"
#include "loader2.hpp"
#include "video.hpp"
#include "keys.hpp"
#include "lisp.hpp"

extern unsigned char *white_light;   // light.c
extern long long hl_clock_us;        // headless timing.c (virtual clock)
int text_draw(int y, int x1, int y1, int x2, int y2, char *buf, JCFont *font, unsigned char *cmap, char color);
void lisp_init(long, long);
void lisp_uninit();

#define TD_SW 320
#define TD_SH 200
static unsigned char td_px[TD_SW*TD_SH];
static char td_text[9000];

static void td_hash(const char *tag, image *im)
{
  int w=im->width(), h=im->height();
  for (int y=0;y<h;y++) memcpy(td_px+y*w, im->scan_line(y), w);
  st_bytes(tag, td_px, w*h);
}

// random text: letters, spaces, tabs, CR/LF, and the two-character "\n" break the renderer understands
static void td_gen(char *s, int len)
{
  int n=0;
  for (int i=0;i<len;i++)
  {
    int r=st_range(40);
    if (r==0) { s[n++]='\\'; s[n++]='n'; }
    else if (r==1) s[n++]=' ';
    else if (r==2) s[n++]='\t';
    else if (r==3) s[n++]=(st_range(2) ? '\r' : '\n');
    else if (r==4) s[n++]='\\';         // a lone backslash
    else s[n++]='a'+st_range(26);
  }
  s[n]=0;
}

static void td_clip_hash(image *scr, const char *tag)
{
  short x1,y1,x2,y2;
  scr->get_clip(x1,y1,x2,y2);
  st_out(tag, (unsigned long)(unsigned short)x1);
  st_out(tag, (unsigned long)(unsigned short)y1);
  st_out(tag, (unsigned long)(unsigned short)x2);
  st_out(tag, (unsigned long)(unsigned short)y2);
}

static void td_cases(image *scr, JCFont *font)
{
  for (int it=0; it<300; it++)
  {
    // random screen content and a random (ordered) clip for the call
    for (int y=0;y<TD_SH;y++)
    {
      unsigned char *s=scr->scan_line(y);
      for (int x=0;x<TD_SW;x++) s[x]=st_range(3) ? 0 : st_range(256);
    }
    int cx1=st_range(TD_SW), cy1=st_range(TD_SH);
    scr->set_clip(cx1,cy1,cx1+st_range(TD_SW-cx1),cy1+st_range(TD_SH-cy1));
    td_clip_hash(scr, "td.clip_before");

    int y=(int)st_range(260)-30;
    int x1=(int)st_range(340)-10, y1=(int)st_range(220)-10;
    int x2=x1+1+(int)st_range(340), y2=y1+1+(int)st_range(220);
    char *buf;
    if (st_range(40)==0) buf=NULL;
    else if (st_range(60)==0)
    {
      // word_size is a short: 8192 letters * 8 px wrap to exactly 0, so the word above the region moves x by 0
      // (a clamped count would move it off screen); then a short word that must land at the same x
      memset(td_text, 'A'+st_range(26), 8192); strcpy(td_text+8192, " xyz"); buf=td_text;
    }
    else { td_gen(td_text, (int)st_range(120)); buf=td_text; }
    unsigned char *cmap=white_light+st_range(32)*256;
    char color=(char)st_range(256);

    int rv=text_draw(y,x1,y1,x2,y2,buf,font,cmap,color);
    st_out("td.rv", (unsigned long)rv);
    td_hash("td.screen", scr);
    td_clip_hash(scr, "td.clip_after");
  }
}

static void dir_observe(const char *tag, director *d, view *v, image *scr)
{
  st_out(tag, (unsigned long)hl_clock_us);
  st_out("dir.text_y", (unsigned long)d->text_y);
  st_out("dir.text_step", (unsigned long)d->text_step);
  st_out("dir.scroll_speed", (unsigned long)d->scroll_speed);
  st_out("dir.pan_speed", (unsigned long)d->pan_speed);
  st_out("dir.frame_speed", (unsigned long)d->frame_speed);
  st_out("dir.pan_steps", (unsigned long)d->pan_steps);
  st_out("dir.scene_abort", (unsigned long)d->scene_abort);
  st_out("dir.text_null", d->text==NULL);
  st_out("dir.pan_time_null", d->pan_time==NULL);
  st_out("dir.text_time_null", d->text_time==NULL);
  st_out("dir.frame_time_null", d->frame_time==NULL);
  st_out("dir.view_pan_x", (unsigned long)v->pan_x);
  st_out("dir.view_pan_y", (unsigned long)v->pan_y);
  td_hash("dir.screen", scr);
}

static void dir_push_key(int key)
{
  event *e=new event();
  e->type=EV_KEY;
  e->key=key;
  eh->eh->push_event(e);
}

static void dir_cases(image *scr)
{
  static const char *lines[]={"hello world", "the quick brown fox\\njumps over", "pan\ttext\r\nnext",
                              "a", "x y z w", "scroll me up please"};
  static char tbuf[400];
  void *pan_sym=make_find_symbol((char *)"pan");
  void *text_sym=make_find_symbol((char *)"text");
  static char dummy_arg_storage;
  void *dummy_arg=&dummy_arg_storage;
  view *v=the_game->first_view;

  // the ctor (shim -> abuse_director_ctor) on a heap object: only the fields the ctor sets are observed
  director *fresh=new director();
  st_out("dir.ctor.tleft", (unsigned long)fresh->tleft);
  st_out("dir.ctor.pan_xv", (unsigned long)fresh->pan_xv);
  st_out("dir.ctor.pan_yv", (unsigned long)fresh->pan_yv);
  st_out("dir.ctor.text_step", (unsigned long)fresh->text_step);
  st_out("dir.ctor.frame_speed", (unsigned long)fresh->frame_speed);
  st_out("dir.ctor.scroll_speed", (unsigned long)fresh->scroll_speed);
  st_out("dir.ctor.pan_speed", (unsigned long)fresh->pan_speed);
  st_out("dir.ctor.scene_abort", (unsigned long)fresh->scene_abort);
  delete fresh;

  // the global is constructed by static initialisation (shim/director.cc)
  st_out("dir.global.text_step", (unsigned long)scene_director.text_step);
  st_out("dir.global.frame_speed", (unsigned long)scene_director.frame_speed);
  st_out("dir.global.scroll_speed", (unsigned long)scene_director.scroll_speed);
  st_out("dir.global.pan_speed", (unsigned long)scene_director.pan_speed);
  st_out("dir.global.scene_abort", (unsigned long)scene_director.scene_abort);

  static const int keys[]={JK_UP, JK_DOWN, JK_LEFT, JK_RIGHT, 'x', JK_UP, JK_DOWN};
  for (int it=0; it<250; it++)
  {
    director &d=scene_director;
    if (st_range(10)) d.set_abort(0);
    d.set_text_region((int)st_range(20)-5, (int)st_range(20)-5, (int)st_range(20)-5, (int)st_range(20)-5);
    // speeds near 66 ms (one frame) make the (int)(diff*1000) > speed comparisons come out equal sometimes
    d.set_frame_speed((int)st_range(200));
    d.set_scroll_speed(st_range(4)==0 ? 20*(int)st_range(12) : st_range(2) ? 55+(int)st_range(20) : (int)st_range(260));
    d.set_pan_speed(st_range(2) ? 55+(int)st_range(20) : (int)st_range(200));
    d.set_pan((int)st_range(9)-4, (int)st_range(9)-4, (int)st_range(5));
    v->pan_x=0; v->pan_y=0;

    if (st_range(5)==0) d.scroll_text(NULL);
    else
    {
      td_gen(tbuf, (int)st_range(200));
      d.scroll_text(tbuf);
    }
    st_out("dir.scroll_text_y", (unsigned long)d.text_y);

    // queued events are all taken by the first pass of wait(); ESC/ENTER end it, others only steer the speeds
    int n=(int)st_range(4);
    for (int k=0;k<n;k++)
    {
      if (st_range(12)==0) dir_push_key(JK_ESC);
      else if (st_range(10)==0) dir_push_key(JK_ENTER);
      else if (st_range(15)==0) { event *e=new event(); e->type=1; eh->eh->push_event(e); }
      else dir_push_key(keys[st_range(7)]);
    }

    void *arg;
    switch (st_range(3))
    {
      case 0: arg=pan_sym; break;
      case 1: arg=text_sym; break;
      default: arg=dummy_arg; dir_push_key(JK_ENTER); break;   // no pan/text symbol: only a key can end it
    }
    d.wait(arg);
    dir_observe("dir.wait", &d, v, scr);
  }
}

ST_TEST(director)
{
  const int SW=TD_SW, SH=TD_SH;
  lisp_init(0xf000,0x400000);            // symbols for make_find_symbol("pan"/"text")
  image *old_screen=screen;
  image *scr=new image((short)SW,(short)SH,NULL,(short)1);   // descriptor: the headless update_dirty needs it
  screen=scr;

  image *lt=new image(8*32-1,13*8-1);
  for (int y=0;y<lt->height();y++)
    for (int x=0;x<lt->width();x++)
      lt->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *font=new JCFont(lt);
  delete lt;

  static unsigned char wl[256*64];
  for (int i=0;i<256*64;i++) wl[i]=st_range(256);
  unsigned char *old_wl=white_light;
  white_light=wl;

  palette *pal=new palette(256);
  window_manager *old_eh=eh;
  eh=new window_manager(scr,pal,200,100,50,font);

  int old_title=title_screen;
  title_screen=-1;            // draw_map returns right after its clip handling: no title, no level
  level *old_level=current_level;
  current_level=NULL;
  game *old_game=the_game;
  game *g=(game *)calloc(1,sizeof(game));
  view *v=(view *)calloc(1,sizeof(view));
  v->cx1=0; v->cy1=0; v->cx2=SW-1; v->cy2=SH-1;
  g->first_view=v;
  the_game=g;

  td_cases(scr, font);
  dir_cases(scr);

  the_game=old_game;
  current_level=old_level;
  title_screen=old_title;
  eh=old_eh;
  white_light=old_wl;
  screen=old_screen;
  lisp_uninit();
}

#endif
