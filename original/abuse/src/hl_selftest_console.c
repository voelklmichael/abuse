// console.c (port console): console and shell_term on a real window_manager (windows are created on a headless
// screen). Covers the constructors (lastx/lasty, screen fill), put_char over all 256 byte values, backspace, enter,
// put_string/printf (wrap, scroll), do_cr, draw_char/draw_cursor/redraw, show/hide/toggle (window creation; hide
// remembers the window position), the shell_term ctor/prompt/execute and handle_event (typed keys, enter, backspace,
// non-key and foreign-window events). Observed after each op: cx, cy, lastx/lasty, showing(), the console screen,
// the window pixels, the shell command line. Not reached: nothing that needs input; the 300-byte shcmd overflow
// (shcmd[x+1] at x=299) is not exercised (typed lines are forced to end before 200 characters).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "video.hpp"
#define protected public
#define class struct   // console, shell_term: shcmd is default-private
#include "console.hpp"
#include "image.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "event.hpp"
#include "keys.hpp"

extern window_manager *eh;   // game.c global: console.c flushes through it (setup.c sets it in the game)

#define CS_SW 640
#define CS_SH 480

static palette *cs_pal(void)
{
  palette *p=new palette(256);
  color *c=(color *)p->addr();
  for (int i=0;i<256;i++)
  {
    c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand();
  }
  return p;
}

static void cs_win(const char *tag, console *c)
{
  st_out(tag,c->showing());
  if (c->showing())
  {
    image *wi=c->con_win->screen;
    st_bytes(tag,wi->scan_line(0),(int)wi->width()*(int)wi->height());
  }
}

static void cs_obs(const char *tag, console *c)
{
  st_out("console.op.cx",(unsigned long)c->cx);
  st_out("console.op.cy",(unsigned long)c->cy);
  st_out("console.op.lastx",(unsigned long)c->lastx);
  st_out("console.op.lasty",(unsigned long)c->lasty);
  st_bytes("console.screen",c->screen,c->w*c->h);
  cs_win(tag,c);
}

ST_TEST(console)
{
  unsigned long saved_xres=xres, saved_yres=yres;
  window_manager *saved_eh=eh;
  xres=CS_SW; yres=CS_SH;     // the constructor centres the console on the screen (game.c sets these)
  for (int round=0;round<8;round++)
  {
    palette *pal=cs_pal();
    image *scr=new image(CS_SW,CS_SH,NULL,1);   // a descriptor: the headless flush tracks dirty rectangles
    int tl=1+st_range(4), th=1+st_range(4);
    image *letters=new image(32*tl-1,8*th-1,NULL,1);
    JCFont *f=new JCFont(letters);
    window_manager *wm=new window_manager(scr,pal,1+st_range(255),1+st_range(255),1+st_range(255),f);
    eh=wm;

    int w=1+st_range(30), h=1+st_range(10);
    console *c=new console(wm,f,w,h,"con");
    st_out("console.w",c->w); st_out("console.h",c->h);
    st_out("console.ctor.lastx",(unsigned long)c->lastx); st_out("console.ctor.lasty",(unsigned long)c->lasty);
    st_bytes("console.ctor_screen",c->screen,c->w*c->h);
    for (int op=0;op<80;op++)
    {
      int k=st_range(14);
      char s[128];
      switch (k)
      {
        case 0: c->put_char((char)st_range(256)); break;
        case 1: c->put_char(st_range(2) ? '\n' : JK_ENTER); break;
        case 2: c->put_char(JK_BACKSPACE); break;
        case 3:
        {
          int n=st_range(2*w+2);          // at most two lines of text
          for (int i=0;i<n;i++) s[i]=(char)(32+st_range(95));
          s[n]=0;
          c->put_string(s);
        } break;
        case 4: c->printf("%u|%x|", st_range(100000), st_range(4096)); break;
        case 5: c->do_cr(); break;
        case 6: c->draw_char(st_range(w),st_range(h),(char)st_range(256)); break;
        case 7: c->draw_cursor(); break;
        case 8: c->redraw(); break;
        case 9: c->show(); break;
        case 10: c->hide(); break;
        case 11: c->toggle(); break;
        default: c->put_char((char)(32+st_range(95))); break;
      }
      st_out("console.op",k);
      cs_obs("console.win",c);
    }
    delete c;
    st_out("console.deleted",1);

    // shell_term: ctor writes the prompt; handle_event on keys; the window is optional (events for NULL are ignored)
    shell_term *sh=new shell_term(wm,f,1+st_range(30),1+st_range(8),"sh");
    st_out("shell.w",sh->w); st_out("shell.h",sh->h);
    st_bytes("shell.ctor_screen",sh->screen,sh->w*sh->h);
    if (st_range(2)) sh->show();
    for (int ev_i=0;ev_i<120;ev_i++)
    {
      event ev;
      int r=st_range(12);
      int len=(int)strlen(sh->shcmd);
      if (r==10) { sh->toggle(); }
      else if (r==11) { char t[16]; int n=st_range(12); for (int i=0;i<n;i++) t[i]=(char)(32+st_range(95)); t[n]=0; sh->execute(t); }
      else if (r==9) { sh->prompt(); }
      else
      {
        ev.window = st_range(8)==0 ? NULL : sh->con_win;   // a foreign window gets ev.window NULL here
        if (st_range(6)==0) ev.type=EV_SPURIOUS;
        else
        {
          ev.type=EV_KEY;
          int kk=st_range(10);
          if (len>=200) ev.key=JK_ENTER;
          else if (kk<5) ev.key=32+st_range(95);
          else if (kk<6) ev.key=JK_BACKSPACE;
          else if (kk<7) ev.key=JK_ENTER;
          else ev.key=st_range(300);          // 256..299 and control codes: not printable
        }
        int ret=sh->handle_event(ev,wm);
        st_out("shell.ret",ret);
      }
      st_out("shell.op",r);
      st_out("shell.cx",sh->cx); st_out("shell.cy",sh->cy);
      st_out("shell.showing",sh->showing());
      st_bytes("shell.screen",sh->screen,sh->w*sh->h);
      st_out("shell.len",strlen(sh->shcmd));
      st_bytes("shell.shcmd",sh->shcmd,strlen(sh->shcmd)+1);
    }
    delete sh;
    st_bytes("console.root",scr->scan_line(0),CS_SW*CS_SH);
    // free this round's objects (the window manager, its windows and its event handler go with it; the global
    // eh must not point at the object being deleted)
    eh=saved_eh;
    delete wm; delete f; delete letters; delete scr; delete pal;
  }
  xres=saved_xres; yres=saved_yres; eh=saved_eh;
}
