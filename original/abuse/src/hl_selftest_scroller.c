#ifdef HEADLESS
// scroller (imlib/scroller.c): scroller, spicker (through a subclass that supplies the pure virtuals and
// records its callbacks) and pick_list, through their public API, the protected helpers and the virtuals.
// Reached with `#define class struct` (the members are private/protected). Fixtures: a calloc'd
// window_manager with a JCFont and a calloc'd event_handler (pushed events are counted on its list),
// a real input_manager (grab/release observed), a real image screen. Observed: the returned values, the
// state fields, the callbacks, the pushed events and a FNV hash of the screen after each drawing call.
// The arrow rows past the bitmap in draw_first are masked (sc_mask_arrows): undefined in C++.
// Vertical plain scrollers: the scroll_event text is undefined in C++ (xo unset): empty clip (sc_clear_for).
// Not reached: spicker::draw_item of the base class (the subclass overrides it); scroll_event with
// t==0 for spicker (the port reads select[-1] there, which is undefined in C++ too); the negative
// newx paths of spicker (also undefined); show_icon is driven with a clip inside the screen only.
// Uninitialised members (scroller::last_click, spicker/pick_list last_sel before the first scroll_event)
// are not read before the first draw_first/set_x.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#define class struct     // scroller, spicker, pick_list, input_manager, event_handler: private/protected members
#define private public
#define protected public
#include "scroller.hpp"
#include "fonts.hpp"
#include "event.hpp"
#include "keys.hpp"
#include "jwindow.hpp"

int lis_sort(void const *a, void const *b);   // scroller.c (ported)
void show_icon(image *screen, window_manager *wm, int x, int y, int icw, int ich, unsigned char *buf);  // scroller.c

#define SC_SW 320
#define SC_SH 240

// Virtual calls on the pure-virtual interface of spicker: a subclass with fixed item sizes that
// reports its callbacks.
struct sc_picker : public spicker
{
  int items, iw, ih, okmask;
  sc_picker(int X, int Y, int ID, int Rows, int Cols, int Vert, int Multi, int Items)
    : spicker(X, Y, ID, Rows, Cols, Vert, Multi, NULL)
  { items=Items; iw=5+st_range(12); ih=4+st_range(10); okmask=st_range(4); }
  void draw_item(window_manager *wm, image *screen, int x, int y, int num, int active)
  {
    st_out("sc.draw_item.num", (unsigned long)(num&0xffff)|(active ? 0x10000ul : 0));
    st_out("sc.draw_item.xy", ((unsigned long)(x&0xffff)<<16)|(unsigned long)(y&0xffff));
    screen->bar((short)x,(short)y,(short)(x+iw-2),(short)(y+ih-2),
                (unsigned char)(active ? wm->bright_color() : wm->medium_color()));
  }
  int total() { return items; }
  int item_width(window_manager *wm) { return iw; }
  int item_height(window_manager *wm) { return ih; }
  void note_selection(window_manager *wm, image *screen, input_manager *inm, int x) { st_out("sc.note_selection", x); }
  void note_new_current(window_manager *wm, image *screen, input_manager *inm, int x) { st_out("sc.note_new_current", x); }
  int ok_to_select(int num) { return ((num+okmask)%3)!=0; }
};

static window_manager *sc_wm(JCFont *f)
{
  window_manager *wm=(window_manager *)calloc(1,sizeof(window_manager));
  wm->fnt=f; wm->wframe_fnt=f;
  wm->hi=1+st_range(255); wm->med=1+st_range(255); wm->low=1+st_range(255); wm->bk=st_range(256);
  wm->eh=(event_handler *)calloc(1,sizeof(event_handler));
  return wm;
}

static void sc_hash(const char *n, image *s)
{
  st_bytes(n,s->scan_line(0),s->width()*s->height());
}

static void sc_clear(image *s)
{
  s->set_clip(0,0,SC_SW-1,SC_SH-1);
  s->clear(st_range(256));
}

// Before any scroll_event of a plain vertical scroller (scroller::scroll_event, vert branch) the text x is
// never set in C++ (the frame slot is read uninitialised), so the text is undefined: those calls run with an
// empty clip (state still compared; the arrows, bars and wiget of vertical scrollers are compared in
// draw/draw_wiget/show_icon, which do not scroll).
static void sc_clear_for(scroller *s, image *screen)
{
  sc_clear(screen);
  if (s->vert) screen->set_clip(1,1,0,0);
}

static void sc_btn(event &ev, int x, int y, int b)
{ ev.type=EV_MOUSE_BUTTON; ev.mouse_move.x=x; ev.mouse_move.y=y; ev.mouse_button=b; ev.key=0; }
static void sc_move(event &ev, int x, int y)
{ ev.type=EV_MOUSE_MOVE; ev.mouse_move.x=x; ev.mouse_move.y=y; ev.mouse_button=st_range(2); ev.key=0; }
static void sc_key(event &ev, int k)
{ ev.type=EV_KEY; ev.key=k; ev.mouse_move.x=0; ev.mouse_move.y=0; ev.mouse_button=0; }

// pushed events: count and first message id (then the list is emptied)
static void sc_pushes(const char *n, window_manager *wm, void *data)
{
  int nn=wm->eh->events.nn;
  st_out(n,nn);
  if (nn>0)
  {
    event *e=(event *)wm->eh->events.fn;
    st_out("sc.push.id",e->message.id);
    st_out("sc.push.self",e->message.data==(char *)data);
    memset(&wm->eh->events,0,sizeof(linked_list));
  }
}

// st_range(d) for a possibly empty range
static int sc_pick(int d) { return d>0 ? (int)st_range(d) : 0; }

// a random point near one of the scroller's controls (arrows, dragger, wiget) or anywhere
static void sc_point(scroller *s, window_manager *wm, int *px, int *py)
{
  int x1,y1,x2,y2;
  switch (st_range(6))
  {
    case 0: *px=s->b1x()+s->bw()/2+(int)st_range(3)-1; *py=s->b1y()+s->bh()/2+(int)st_range(3)-1; break;
    case 1: *px=s->b2x()+s->bw()/2+(int)st_range(3)-1; *py=s->b2y()+s->bh()/2+(int)st_range(3)-1; break;
    case 2: s->dragger_area(x1,y1,x2,y2);
            *px=x1-2+sc_pick(x2-x1+5); *py=y1-2+sc_pick(y2-y1+5); break;
    case 3: s->wig_area(x1,y1,x2,y2);
            *px=x1-1+sc_pick(x2-x1+3); *py=y1-1+sc_pick(y2-y1+3); break;
    case 4: *px=s->x+(int)st_range(s->l+4)-2; *py=s->y+(int)st_range(s->h+4)-2; break;
    default: *px=(int)st_range(SC_SW+40)-20; *py=(int)st_range(SC_SH+40)-20; break;
  }
}

// draw_first draws the arrows with show_icon(icw = bw-4, ich = bh-4) from a bitmap of 80 bytes: the rows past
// 80/icw read the bytes after the bitmap (C++: data of other objects, or a remap index of 107 on the stack),
// so those pixels are undefined in C++ and are masked (set to 0) in the observation of both builds.
static void sc_mask_arrows(scroller *s, image *screen)
{
  int icw=s->bw()-4, ich=s->bh()-4;
  int rows_in=80/icw;
  int ox[2]={s->b1x()+2, s->b2x()+2}, oy[2]={s->b1y()+2, s->b2y()+2};
  for (int a=0;a<2;a++)
    for (int r=rows_in;r<ich;r++)
      for (int c=0;c<icw;c++)
      {
        int x=ox[a]+c, y=oy[a]+r;
        if (x>=0 && y>=0 && x<SC_SW && y<SC_SH) screen->putpixel(x,y,0);
      }
}

// one-line state dump after an event on a scroller-like object
static void sc_state(const char *n, scroller *s, input_manager *inm)
{
  st_out(n,(unsigned long)(s->sx+1000));
  st_out("sc.drag",(unsigned long)(s->drag+1000));
  st_out("sc.grab",inm->grab==(ifield *)s);
}

ST_TEST(scroller)
{
  image *screen=new image((short)SC_SW,(short)SC_SH);
  image *lt=new image(8*32-1,13*8-1);
  for (int y=0;y<lt->height();y++)
    for (int x=0;x<lt->width();x++)
      lt->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *font=new JCFont(lt);
  delete lt;

  for (int it=0; it<120; it++)
  {
    window_manager *wm=sc_wm(font);
    input_manager *inm=new input_manager(screen,wm,NULL);
    int x1,y1,x2,y2;

    // ---- plain scroller ----
    {
      int vert=st_range(2);
      int L=st_range(8)==0 ? st_range(3) : 12+st_range(120);
      int H=st_range(8)==0 ? st_range(3) : 12+st_range(90);
      int T=st_range(5)==0 ? st_range(2) : st_range(40);
      scroller *s=new scroller(st_range(40),st_range(40),it,L,H,vert,T,NULL);
      st_out("s.l",s->l); st_out("s.h",s->h); st_out("s.t",s->t); st_out("s.vert",s->vert);
      s->area(x1,y1,x2,y2,wm);
      st_out("s.area",(unsigned long)(x1+1000)|((unsigned long)(y1+1000)<<12)|((unsigned long)(x2+1000)<<24));
      st_out("s.area.y2",y2);
      st_out("s.bh",s->bh()); st_out("s.bw",s->bw());
      st_out("s.b1x",s->b1x()); st_out("s.b1y",s->b1y()); st_out("s.b2x",s->b2x()); st_out("s.b2y",s->b2y());
      st_out("s.darea",s->darea());
      st_bytes("s.b1",s->b1(),80);
      st_bytes("s.b2",s->b2(),80);
      s->dragger_area(x1,y1,x2,y2);
      st_out("s.dragger",(unsigned long)(x1+1000)|((unsigned long)(y1+1000)<<12)|((unsigned long)(x2+1000)<<24));
      st_out("s.dragger.y2",y2);
      s->wig_area(x1,y1,x2,y2);
      st_out("s.wig.x1",x1); st_out("s.wig.y1",y1); st_out("s.wig.x2",x2); st_out("s.wig.y2",y2);
      for (int k=0;k<4;k++)
        st_out("s.mouse_to_drag",(unsigned long)s->mouse_to_drag(st_range(SC_SW)-20,st_range(SC_SH)-20));
      st_out("s.activate",s->activate_on_mouse_move());

      sc_clear(screen); s->draw(st_range(2),screen,wm); sc_hash("s.draw",screen);
      s->sx = st_range(T+2);
      sc_clear_for(s,screen); s->draw_first(screen,wm); sc_mask_arrows(s,screen); sc_hash("s.draw_first",screen);
      st_out("s.sx.first",s->sx);
      for (int k=0;k<4;k++)
      {
        sc_clear(screen); s->draw_wiget(screen,wm,st_range(2)); sc_hash("s.draw_wiget",screen);
      }

      for (int k=0;k<36;k++)
      {
        event ev;
        int px,py;
        sc_point(s,wm,&px,&py);
        switch (st_range(4))
        {
          case 0: case 1: sc_btn(ev,px,py,st_range(3)==0 ? 0 : 1); break;
          case 2: sc_move(ev,px,py); break;
          default:
            { static const int keys[6]={JK_LEFT,JK_RIGHT,JK_UP,JK_DOWN,JK_ENTER,'x'};
              sc_key(ev,keys[st_range(6)]); }
        }
        if (k==20 && (st_range(2))) { ev.type=EV_MOUSE_BUTTON; ev.mouse_button=0; }   // release while dragging
        sc_clear_for(s,screen);
        s->handle_event(ev,screen,wm,inm);
        sc_state("s.ev.sx",s,inm);
        sc_hash("s.ev",screen);
      }

      for (int k=0;k<6;k++)
      {
        sc_clear_for(s,screen);
        switch (st_range(4))
        {
          case 0: s->handle_left(screen,wm,inm); break;
          case 1: s->handle_right(screen,wm,inm); break;
          case 2: s->handle_up(screen,wm,inm); break;
          default: s->handle_down(screen,wm,inm); break;
        }
        sc_state("s.dir.sx",s,inm);
        sc_hash("s.dir",screen);
      }
      for (int k=0;k<6;k++)
      {
        sc_clear_for(s,screen);
        s->set_x(st_range(T+4)-2,screen,wm);
        sc_state("s.set_x.sx",s,inm);
        sc_hash("s.set_x",screen);
      }
      for (int k=0;k<4;k++)
      {
        sc_clear_for(s,screen);
        s->scroll_event(st_range(120)-10,screen,wm);
        sc_hash("s.scroll_event",screen);
      }
      s->set_size(st_range(60),st_range(40));   // inline setter
      st_out("s.set_size.l",s->l);
      delete s;
    }

    // ---- spicker through the subclass ----
    {
      int Rows=1+st_range(4), Cols=1+st_range(4), Vert=st_range(2), Multi=st_range(2);
      int Items=1+st_range(30);
      sc_picker *p=new sc_picker(st_range(40),st_range(40),it,Rows,Cols,Vert,Multi,Items);
      p->reconfigure();
      st_out("p.t",p->t); st_out("p.sx",p->sx); st_out("p.r",p->r); st_out("p.c",p->c);
      st_out("p.vis",p->vis());
      p->area(x1,y1,x2,y2,wm);
      st_out("p.area",(unsigned long)(x1+1000)|((unsigned long)(y1+1000)<<12)|((unsigned long)(x2+1000)<<24));
      st_out("p.l",p->l); st_out("p.h",p->h);
      if (Multi)
      {
        for (int k=0;k<12;k++)
        {
          int idx=st_range(Items);
          p->set_select(idx,st_range(2));
          st_out("p.get_select",(unsigned long)p->get_select(idx));
        }
        st_out("p.first_selected",p->first_selected());
      } else
      {
        p->set_select(st_range(Items),0);
        st_out("p.single.sel",p->first_selected());
        st_out("p.single.get",p->get_select(st_range(Items)));
      }
      sc_clear(screen); p->draw_first(screen,wm); sc_mask_arrows(p,screen); sc_hash("p.draw_first",screen);
      sc_clear(screen); p->draw_background(wm,screen); sc_hash("p.draw_background",screen);
      sc_clear(screen); p->set_x(st_range(Items),screen,wm); sc_hash("p.set_x",screen);
      st_out("p.set_x.cur",p->cur_sel);

      for (int k=0;k<36;k++)
      {
        event ev;
        int px,py;
        sc_point(p,wm,&px,&py);
        switch (st_range(4))
        {
          case 0: case 1: sc_btn(ev,px,py,st_range(3)==0 ? 0 : 1); break;
          case 2: sc_move(ev,px,py); break;
          default:
            { static const int keys[4]={JK_LEFT,JK_RIGHT,JK_UP,JK_DOWN};
              sc_key(ev,keys[st_range(4)]); }
        }
        sc_clear(screen);
        p->handle_event(ev,screen,wm,inm);
        st_out("p.ev.cur",p->cur_sel+1000);
        st_out("p.ev.last",p->last_sel+1000);
        sc_state("p.ev.sx",p,inm);
        st_out("p.ev.last_click",p->last_click+1000);
        sc_hash("p.ev",screen);
      }
      for (int k=0;k<8;k++)
      {
        sc_clear(screen);
        switch (st_range(4))
        {
          case 0: p->handle_up(screen,wm,inm); break;
          case 1: p->handle_down(screen,wm,inm); break;
          case 2: p->handle_left(screen,wm,inm); break;
          default: p->handle_right(screen,wm,inm); break;
        }
        st_out("p.dir.cur",p->cur_sel+1000);
        sc_state("p.dir.sx",p,inm);
        sc_hash("p.dir",screen);
      }
      for (int k=0;k<4;k++)
      {
        sc_clear(screen);
        p->scroll_event(st_range(Items),screen,wm);
        sc_hash("p.scroll_event",screen);
      }
      // handle_inside_event directly, with the item index at both edges and inside
      for (int k=0;k<4;k++)
      {
        event ev;
        sc_move(ev,(int)st_range(SC_SW),(int)st_range(SC_SH));
        sc_clear(screen);
        p->handle_inside_event(ev,screen,wm,inm);
        sc_hash("p.inside",screen);
      }
      // reconfigure with a new item count (the selection bit array is reallocated)
      p->items=st_range(30)+1;
      p->reconfigure();
      st_out("p.reconf.t",p->t); st_out("p.reconf.sx",p->sx); st_out("p.reconf.cur",p->cur_sel);
      if (Multi) st_out("p.reconf.first",p->first_selected());
      delete p;
    }

    // ---- pick_list ----
    {
      int N=1+st_range(12);
      char **names=(char **)malloc(sizeof(char *)*N);
      for (int i=0;i<N;i++)
      {
        int len=st_range(7);
        names[i]=(char *)malloc(len+1);
        for (int k=0;k<len;k++) names[i][k]='a'+st_range(4);
        names[i][len]=0;
      }
      image *tex=st_range(3)==0 ? NULL : new image((short)(4+st_range(10)),(short)(3+st_range(8)));
      if (tex) for (int y=0;y<tex->height();y++) for (int x=0;x<tex->width();x++) tex->putpixel(x,y,st_range(256));
      int th=1+st_range(6);
      int start=st_range(N);
      pick_list *pl=new pick_list(st_range(40),st_range(40),it+100,th,names,N,start,NULL,tex);
      st_out("pl.t",pl->t); st_out("pl.wid",pl->wid); st_out("pl.th",pl->th); st_out("pl.cur",pl->cur_sel);
      st_out("pl.sx",pl->sx);
      for (int i=0;i<N;i++) st_out("pl.number",pl->lis[i].number);
      for (int i=0;i<N;i++) st_out("pl.first",(unsigned long)(unsigned char)pl->lis[i].name[0]);
      pl->area(x1,y1,x2,y2,wm);
      st_out("pl.area",(unsigned long)(x1+1000)|((unsigned long)(y1+1000)<<12)|((unsigned long)(x2+1000)<<24));
      st_out("pl.l",pl->l); st_out("pl.h",pl->h);
      st_out("pl.selection",pl->get_selection());

      sc_clear(screen); pl->draw_first(screen,wm); sc_mask_arrows(pl,screen); sc_hash("pl.draw_first",screen);
      for (int k=0;k<40;k++)
      {
        event ev;
        int px,py;
        int row=st_range(th+2);
        switch (st_range(7))
        {
          case 0: case 1: sc_btn(ev,pl->x+st_range(pl->l+2),pl->y+row*(font->height()+1)+st_range(font->height()+1)-2,st_range(2)); break;
          case 2: sc_move(ev,pl->x+st_range(pl->l+2),pl->y+row*(font->height()+1)+st_range(font->height()+1)-2); break;
          case 3: sc_key(ev,JK_ENTER); break;
          case 4: sc_key(ev,JK_UP); break;
          case 5: sc_key(ev,JK_DOWN); break;
          default: sc_key(ev,'a'+st_range(4)); break;
        }
        if (st_range(4)==0) { sc_point(pl,wm,&px,&py); sc_btn(ev,px,py,1); }
        sc_clear(screen);
        pl->handle_event(ev,screen,wm,inm);
        st_out("pl.ev.cur",pl->cur_sel+1000);
        st_out("pl.ev.sx",pl->sx+1000);
        st_out("pl.ev.last",pl->last_sel+1000);
        st_out("pl.ev.kht",pl->key_hist_total);
        st_out("pl.ev.grab",inm->grab==(ifield *)pl);
        sc_pushes("pl.pushes",wm,pl);
        sc_hash("pl.ev",screen);
      }
      for (int k=0;k<10;k++)
      {
        sc_clear(screen);
        if (st_range(2)) pl->handle_up(screen,wm,inm); else pl->handle_down(screen,wm,inm);
        st_out("pl.dir.cur",pl->cur_sel+1000);
        st_out("pl.dir.sx",pl->sx+1000);
        sc_hash("pl.dir",screen);
      }
      for (int k=0;k<4;k++)
      {
        sc_clear(screen);
        pl->scroll_event(st_range(N),screen,wm);
        sc_hash("pl.scroll_event",screen);
      }
      for (int k=0;k<3;k++)
      {
        event ev;
        sc_key(ev,'a'+st_range(4));
        pl->handle_inside_event(ev,screen,wm,inm);
        st_out("pl.inside.kht",pl->key_hist_total);
      }
      st_out("pl.selection",pl->get_selection());
      delete pl;
      if (tex) delete tex;
      for (int i=0;i<N;i++) free(names[i]);
      free(names);
    }

    // ---- pick_list key history up to its 20-character limit (names long enough to match every prefix) ----
    {
      char *kn[3];
      for (int i=0;i<3;i++)
      {
        int len=18+st_range(7);
        kn[i]=(char *)malloc(len+1);
        for (int k=0;k<len;k++) kn[i][k]='a';
        kn[i][len]=0;
      }
      pick_list *kp=new pick_list(st_range(40),st_range(40),it+200,4,kn,3,0,NULL,NULL);
      sc_clear(screen); kp->draw_first(screen,wm); sc_mask_arrows(kp,screen); sc_hash("kp.draw_first",screen);
      for (int k=0;k<24;k++)
      {
        event ev;
        sc_key(ev,'a');
        sc_clear(screen);
        kp->handle_event(ev,screen,wm,inm);
        st_out("kp.kht",kp->key_hist_total);
        st_out("kp.cur",kp->cur_sel+1000);
        sc_hash("kp.ev",screen);
      }
      delete kp;
      for (int i=0;i<3;i++) free(kn[i]);
    }

    // ---- lis_sort (qsort comparator) on random pairs ----
    for (int k=0;k<6;k++)
    {
      pick_list_item a, b;
      char bufa[8], bufb[8];
      for (int i=0;i<7;i++) { bufa[i]='a'+st_range(3); bufb[i]='a'+st_range(3); }
      bufa[st_range(7)]=0; bufb[st_range(7)]=0; bufa[7]=bufb[7]=0;
      a.name=bufa; a.number=0; b.name=bufb; b.number=1;
      int r=lis_sort(&a,&b);
      st_out("lis_sort",r<0 ? 0 : (r>0 ? 2 : 1));
    }

    // ---- show_icon on a random clip inside the screen ----
    for (int k=0;k<4;k++)
    {
      unsigned char icon[10*8];
      int icw=1+st_range(10), ich=1+st_range(80/icw);   // in-bounds bitmap only (see sc_mask_arrows)
      for (int i=0;i<80;i++) icon[i]=st_range(3);
      int cx1=st_range(SC_SW/2), cy1=st_range(SC_SH/2);
      int cx2=cx1+st_range(SC_SW-cx1), cy2=cy1+st_range(SC_SH-cy1);
      sc_clear(screen);
      screen->set_clip((short)cx1,(short)cy1,(short)cx2,(short)cy2);
      show_icon(screen,wm,st_range(SC_SW+20)-10,st_range(SC_SH+20)-10,icw,ich,icon);
      sc_hash("show_icon",screen);
      screen->set_clip(0,0,SC_SW-1,SC_SH-1);
    }

    delete inm;
    free(wm->eh);
    free(wm);
  }
  delete font;
  delete screen;
}
#endif
