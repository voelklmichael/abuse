#ifdef HEADLESS
// devsel (devsel.c): tile_picker ctor, picw/pich/total, get/set_current, recenter, scroll_event and
// handle_inside_event, with random geometry, mouse positions and colours.
// Covered: SPEC_CHARACTER pickers (total_objects is random but every scroll starts at or after t, so no
// character is drawn and no figure is touched) and pickers of unregistered types (default branches).
// Not covered headlessly (review-only): the SPEC_FORETILE / SPEC_BACKTILE branches of picw, pich, total,
// get/set_current and scroll_event: they need the tile cache with game data (cash.foret/backt, the_game).
// The SPEC_CHARACTER branch that draws a character needs loaded character types (figures): also review-only.
#include <stdio.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "devsel.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "image.hpp"
#include "objects.hpp"

extern window_manager *eh;

static window_manager *ds_wm()
{
  window_manager *wm=(window_manager *)calloc(1,sizeof(window_manager));
  wm->hi=st_range(256); wm->med=st_range(256); wm->low=st_range(256); wm->bk=st_range(256);
  return wm;
}

ST_TEST(devsel)
{
  const int SW=200,SH=160;
  image *screen=new image(SW,SH);
  window_manager *old_eh=eh;
  int old_total=total_objects;
  int old_fg=cur_fg,old_bg=cur_bg,old_char=cur_char;

  for (int it=0;it<300;it++)
  {
    window_manager *wm=ds_wm();
    eh=ds_wm();                              // scroll_event blacks out with the global eh, not wm
    int type = (it%2==0) ? 7 : (int)(st_range(27)<5 ? st_range(5) : 8+st_range(22));
    total_objects=st_range(12);
    int X=st_range(60),Y=st_range(60),ID=st_range(100);
    int scale=1+st_range(4),sh=1+st_range(5),wid=1+st_range(6);
    tile_picker *tp=new tile_picker(X,Y,ID,type,wm,scale,sh,wid,NULL);
    st_out("total",tp->total());
    st_out("picw",tp->picw()); st_out("pich",tp->pich());
    st_out("cur",tp->get_current());
    st_out("sx",tp->sx); st_out("t",tp->t);

    screen->clear(0);
    int lo = (type==7) ? tp->t : -3;           // a scroll never starts below a character index
    tp->scroll_event(lo+st_range(10),screen,wm); // first: sets the scroll position used by handle_inside_event
    st_bytes("scr_init",screen->scan_line(0),SW*SH);

    for (int op=0;op<8;op++)
    {
      switch (st_range(4))
      {
        case 0 :                                 // scroll
        {
          int newx = (type==7 ? tp->t : -3) + (int)st_range(10);
          if (type==7 && st_range(2)) cur_char=newx+(int)st_range(sh*wid); // highlighted cell, drawn blank
          tp->scroll_event(newx,screen,wm);
          st_out("scroll",newx);
          st_bytes("scr",screen->scan_line(0),SW*SH);
        } break;
        case 1 :                                 // mouse button (sometimes another event type)
        {
          event ev;
          int pw=tp->picw(), ph=tp->pich();
          ev.type = st_range(8)==0 ? (int)st_range(6) : EV_MOUSE_BUTTON;
          ev.mouse_move.x = X+(int)st_range(2*pw*wid+1)-pw*wid;
          ev.mouse_move.y = Y+(int)st_range(2*ph*sh+1)-ph*sh;
          tp->handle_inside_event(ev,screen,wm,NULL);
          st_out("cur_after_mouse",tp->get_current());
          st_out("cur_char",cur_char);
          st_bytes("scr",screen->scan_line(0),SW*SH);
        } break;
        case 2 :                                 // recenter (set_x must not scroll into a character)
        {
          if (type==7)
          {
            int c=tp->get_current(), n=tp->t;
            if (c<0) c=0;
            if (c>=n) c=n-1;
            tp->sx=c;
          }
          else tp->sx=(int)st_range(5)-2;
          tp->recenter(screen,wm);
          st_out("sx_after_recenter",tp->sx);
          st_bytes("scr",screen->scan_line(0),SW*SH);
        } break;
        case 3 :
        {
          if (type==7) cur_char=(int)st_range(30)-5;
          tp->set_current((int)st_range(30)-5);
          st_out("cur_set",tp->get_current());
        } break;
      }
    }
    int x1,y1,x2,y2;
    tp->area(x1,y1,x2,y2,wm);
    st_out("area",(unsigned long)(x1+y1*3+x2*5+y2*7));
    st_out("globals",(unsigned long)(cur_fg+cur_bg*3+cur_char*5));
  }
  eh=old_eh;
  total_objects=old_total;
  cur_fg=old_fg; cur_bg=old_bg; cur_char=old_char;
  delete screen;
}
#endif
