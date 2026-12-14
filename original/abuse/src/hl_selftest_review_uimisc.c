#ifdef HEADLESS
// review_uimisc: independent review drivers for endgame.c (make_mask_lines), director.c (the pan timer's
// (int)(diff*1000) test in director::wait). Observations only; no pointers.
// review_mask_sweep: make_mask_lines on one-row masks of every length 1..300 and map widths 0..300; one hash line
// per length over all remap values (the x87 sqrt/truncation path of endgame.o).
// review_director_trunc: director::wait with one pan step and pan_speed 0..80 under a virtual clock whose frame
// step makes every diff an exact number of milliseconds; observes the clock when the pan fires (the iteration
// count depends on (int)(diff*1000) > pan_speed).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#define class struct   // director, view, game, window_manager, console: members private by default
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
#define protected public   // console::con_win (protected) is the event window in the driver
#include "console.hpp"
#undef protected

extern window_manager *eh;             // game.c global (console.c flushes through it)
extern unsigned char *white_light;     // light.c
extern long long hl_clock_us;          // headless timing.c (virtual clock)
extern long hl_frame_us;               // headless timing.c (virtual clock step per frame)
void lisp_init(long, long);
void lisp_uninit();
void *jmalloc(long size, char *name);  // jmalloc.hpp
void jfree(void *p);

struct rv_mask_line     // endgame.c:24
{
  int x,size;
  unsigned short *remap;
  unsigned char *light;
};
struct rv_mask_line *make_mask_lines(image *mask, int map_width);

ST_TEST(review_mask_sweep)
{
  static unsigned short buf[300*300];
  for (int s=1;s<=300;s++)
  {
    int n=0;
    for (int mw=0;mw<=300;mw++)
    {
      image *m=new image((short)s,(short)1);
      for (int x=0;x<s;x++) m->putpixel((short)x,0,(char)(1+x%255));
      struct rv_mask_line *p=make_mask_lines(m,mw);
      for (int x=0;x<s;x++) buf[n++]=p[0].remap[x];
      st_out("rv.mask.size",(unsigned long)p[0].size);
      jfree(p[0].remap); jfree(p[0].light); jfree(p);
      delete m;
    }
    st_bytes("rv.mask.remap",buf,n*2);
  }
}

ST_TEST(review_director_trunc)
{
  const int SW=320, SH=200;
  lisp_init(0xf000,0x400000);            // symbols for make_find_symbol("pan")
  image *old_screen=screen;
  image *scr=new image((short)SW,(short)SH,NULL,(short)1);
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
  title_screen=-1;            // draw_map returns at once: no title, no level
  level *old_level=current_level;
  current_level=NULL;
  game *old_game=the_game;
  game *g=(game *)calloc(1,sizeof(game));
  view *v=(view *)calloc(1,sizeof(view));
  v->cx1=0; v->cy1=0; v->cx2=SW-1; v->cy2=SH-1;
  g->first_view=v;
  the_game=g;

  long old_fu=hl_frame_us;
  void *pan_sym=make_find_symbol((char *)"pan");
  static const long frames[]={950, 930, 1050, 66667};
  for (int fi=0; fi<4; fi++)
    for (int sp=0; sp<=80; sp++)
    {
      director &d=scene_director;
      hl_frame_us=frames[fi];
      hl_clock_us=0;
      d.set_abort(0);
      d.scroll_text(NULL);
      d.set_pan_speed(sp);
      d.set_pan(0,0,1);
      v->pan_x=0; v->pan_y=0;
      d.wait(pan_sym);
      st_out("rv.dir.frame",(unsigned long)frames[fi]);
      st_out("rv.dir.speed",(unsigned long)sp);
      st_out("rv.dir.clock",(unsigned long)hl_clock_us);
      st_out("rv.dir.pan_steps",(unsigned long)d.pan_steps);
    }
  hl_frame_us=old_fu;

  the_game=old_game;
  current_level=old_level;
  title_screen=old_title;
  eh=old_eh;
  white_light=old_wl;
  screen=old_screen;
  lisp_uninit();
}

// review_shell_overflow: shell_term::handle_event with 300 printable keys (console.c:216 writes shcmd[x+1] with
// x = strlen(shcmd) = 299 on the 300th key, one byte past the 300-byte shcmd). The object is placement-new'd in a
// buffer filled with 0xAA so the bytes after shcmd are observable. Observed: the return values, the length and the
// bytes at shcmd[0..316) (the bytes from 300 on are outside shcmd).
ST_TEST(review_shell_overflow)
{
  unsigned long saved_xres=xres, saved_yres=yres;
  window_manager *saved_eh=eh;
  xres=640; yres=480;
  image *scr=new image(640,480,NULL,1);
  image *letters=new image(32*2-1,8*2-1,NULL,1);
  JCFont *f=new JCFont(letters);
  palette *pal=new palette(256);
  window_manager *wm=new window_manager(scr,pal,1,2,3,f);
  eh=wm;
  unsigned char *buf=(unsigned char *)malloc(sizeof(shell_term)+16);
  memset(buf,0xAA,sizeof(shell_term)+16);
  shell_term *sh=new (buf) shell_term(wm,f,20,5,(char *)"sh");
  sh->show();
  st_out("rv.shell.showing",sh->showing());
  for (int k=0;k<300;k++)
  {
    event ev;
    ev.window=sh->con_win;
    ev.type=EV_KEY;
    ev.key=32+(k%95);                    // space..'~': printable
    int ret=sh->handle_event(ev,wm);
    st_out("rv.shell.ret",(unsigned long)ret);
    st_out("rv.shell.len",(unsigned long)strlen(sh->shcmd));
  }
  st_bytes("rv.shell.shcmd",sh->shcmd,300);
  for (int i=0;i<16;i++)
    st_out("rv.shell.after",(unsigned long)((unsigned char *)sh->shcmd)[300+i]);
  sh->~shell_term();
  free(buf);
  xres=saved_xres; yres=saved_yres; eh=saved_eh;
}

#endif
