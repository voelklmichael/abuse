#ifdef HEADLESS
// pmenu (imlib/pmenu.c): every function of pmenu, pmenu_item and psub_menu, through the public API and
// the private members (read with `#define class struct`). Fixtures: a window_manager on a 320x200 screen
// with random JCFont glyphs (as review_uimisc), random colours, random menu trees (names incl. empty
// strings and NULL separators in submenus, on_off flags, hotkeys incl. -1, xp positions, submenus nested
// two deep), random clip rectangles and window positions, random mouse/key/other events.
// Observed: return values, item/menu fields, window geometry (x, y, l, h, moveable), the pixels of the
// screen and of every window the menus touch (FNV hash of the rows), and the events the menus queue
// (type, message id, which item the data pointer names). Items are identified by their index in the
// round's creation order, never by pointer.
// Not reached: nothing structural; the paths that need a NULL window (psub_menu::handle_event before its
// first draw) are not called because they crash in the C++ too.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "hl_selftest.hpp"
#include "jwindow.hpp"
#include "event.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "video.hpp"
#define class struct   // pmenu, pmenu_item and psub_menu have private members (read here)
#include "pmenu.hpp"

extern window_manager *eh;   // game.c global (window_manager::get_event and new_window use it)

#define PM_SW 320
#define PM_SH 200
#define PM_MAXI 256
#define PM_MAXS 64
#define PM_ROUNDS 40

static unsigned char pm_buf[640*480];
static pmenu_item *pm_all[PM_MAXI];     // every item created in the current round, creation order
static int pm_nall;
static psub_menu *pm_subs[PM_MAXS];     // every submenu created in the current round
static int pm_nsub;
static char pm_names[PM_MAXI][24];      // names are copied by the constructors, so these can be reused
static int pm_nname;
static char *pm_onoff_vals[3]={ (char *)"*", (char *)"", (char *)"+" };   // not owned by the items
static window_manager *pm_wm;
static image *pm_scr;

static void pm_hash(const char *tag, image *im)
{
  int w=im->width(), h=im->height();
  if (w*h>(int)sizeof(pm_buf)) { st_out(tag,0xbad); return; }
  for (int y=0;y<h;y++) memcpy(pm_buf+y*w, im->scan_line(y), w);
  st_bytes(tag, pm_buf, w*h);
}

static int pm_index_of(pmenu_item *p)
{
  if (!p) return -1;
  for (int i=0;i<pm_nall;i++) if (pm_all[i]==p) return i;
  return -2;
}

static int pm_sub_index_of(psub_menu *s)
{
  if (!s) return -1;
  for (int i=0;i<pm_nsub;i++) if (pm_subs[i]==s) return i;
  return -2;
}

static JCFont *pm_font(void)
{
  image *lt=new image(8*32-1,13*8-1);
  for (int y=0;y<lt->height();y++)
    for (int x=0;x<lt->width();x++)
      lt->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *f=new JCFont(lt);
  delete lt;
  return f;
}

// a name from a small alphabet; len 0 (empty string) is allowed
static char *pm_name(int len_max)
{
  char *buf=pm_names[pm_nname % PM_MAXI];
  pm_nname++;
  int n=st_range(len_max+1);
  for (int i=0;i<n;i++) buf[i]="abcxyzAB 01"[st_range(10)];
  buf[n]=0;
  return buf;
}

static int pm_hotkey(void)
{
  switch (st_range(6))
  {
    case 0: return -1;
    case 1: return 'a'+st_range(5);
    case 2: return st_range(10);
    case 3: return 4;       // EV_KEY value, a key that is also an event type
    default: return st_range(300)-20;
  }
}

static pmenu_item *pm_new_leaf(int id, char *name, int xp, pmenu_item *next)
{
  char *onoff = st_range(3)==0 ? NULL : pm_onoff_vals[st_range(3)];
  pmenu_item *p=new pmenu_item(id,name,onoff,pm_hotkey(),next);
  p->xp=xp;
  pm_all[pm_nall++]=p;
  return p;
}

// builds a chain of 1..max_n items; top-level items always have names (pmenu's itemw calls strlen);
// submenu items may be separators (NULL names). depth limits nesting.
static pmenu_item *pm_build(int max_n, int top_level, int depth)
{
  int n=1+st_range(max_n);
  pmenu_item *head=NULL;
  for (int i=0;i<n;i++)
  {
    int xp = st_range(4)==0 ? st_range(60)-5 : -1;
    int kind=st_range(5);
    pmenu_item *p;
    if (kind==0 && depth<2)
    {
      psub_menu *s=new psub_menu(pm_build(4,0,depth+1),NULL);
      if (pm_nsub<PM_MAXS) pm_subs[pm_nsub++]=s;
      p=new pmenu_item(pm_name(10),s,head,st_range(2) ? -1 : st_range(60));
      pm_all[pm_nall++]=p;
    }
    else
    {
      char *name = (!top_level && st_range(6)==0) ? NULL : pm_name(11);
      p=pm_new_leaf(st_range(20),name,xp,head);
    }
    head=p;
  }
  return head;
}

// the chain built by pm_build is owned by whoever holds the head (the pmenu, a psub, or the test)
static void pm_free_chain(pmenu_item *p)
{
  while (p)
  {
    pmenu_item *nx=p->next;
    delete p;
    p=nx;
  }
}

static void pm_obs_items(const char *tag, pmenu_item *p)
{
  for (; p; p=p->next)
  {
    st_out(tag, (unsigned long)(pm_index_of(p)+2));
    st_out("it.id", (unsigned long)p->id);
    st_out("it.xp", (unsigned long)p->xp);
    st_out("it.hotkey", (unsigned long)p->hotkey);
    st_out("it.onoff", p->on_off ? (unsigned long)(*p->on_off+1000) : 0xffffffffUL);
    st_out("it.sub", p->sub ? 1 : 0);
    if (p->n) printf("it.name %s\n", p->n); else printf("it.name (null)\n");
  }
}

// the find functions of pmenu_item / psub_menu look at one item (and its submenu); walk the chain here
static pmenu_item *pm_chain_find_id(pmenu_item *p, int id)
{
  for (; p; p=p->next) { pmenu_item *r=p->find_id(id); if (r) return r; }
  return NULL;
}

static pmenu_item *pm_chain_find_key(pmenu_item *p, int key)
{
  for (; p; p=p->next) { pmenu_item *r=p->find_key(key); if (r) return r; }
  return NULL;
}

// an item of a submenu whose draw/handle must not crash: a submenu item needs its window while it is active
static int pm_item_ready(pmenu_item *p)
{
  return !p->sub || p->sub->win;
}

static pmenu_item *item_num_of(psub_menu *s, int x)
{
  pmenu_item *p=s->first;
  while (x-- > 0 && p) p=p->next;   // only called with x >= 0
  return p;
}

static void pm_drain(void)
{
  for (int k=0; k<64 && eh->event_waiting(); k++)
  {
    event e;
    eh->get_event(e);
    st_out("ev.type", (unsigned long)e.type);
    if (e.type==EV_MESSAGE)
    {
      st_out("ev.id", (unsigned long)e.message.id);
      st_out("ev.item", (unsigned long)(pm_index_of((pmenu_item *)e.message.data)+2));
    }
  }
}

// a coordinate near [base, base+span], biased to the edges where the menus branch
static int pm_coord(int base, int span)
{
  switch (st_range(5))
  {
    case 0: return base-1+(int)st_range(2);
    case 1: return base+span-1+(int)st_range(3);
    case 2: return base+span+(int)st_range(2)-1;
    default: return base+(int)st_range(span+1);
  }
}

static int itemx_of(pmenu *m, pmenu_item *p, window_manager *wm)
{
  return m->itemx(p, wm);
}

static int itemw_of(pmenu_item *p, window_manager *wm)
{
  return (int)strlen(p->n)*wm->font()->width()+2;   // pmenu.hpp itemw (inline)
}

static void pm_event(event &ev, jwindow *win_a, jwindow *win_b, int bx, int by, int bw, int bh)
{
  static const int types[]={EV_MOUSE_MOVE, EV_MOUSE_MOVE, EV_MOUSE_BUTTON, EV_KEY, EV_MOUSE_BUTTON, EV_REDRAW, EV_SPURIOUS, EV_KEY_SPECIAL};
  ev.type=types[st_range(8)];
  ev.mouse_move.x=pm_coord(bx,bw);
  ev.mouse_move.y=pm_coord(by,bh);
  ev.mouse_button=st_range(3);
  ev.key = st_range(2) ? pm_hotkey() : st_range(4)+'a';
  switch (st_range(4))
  {
    case 0: ev.window=NULL; break;
    case 1: ev.window=win_a; break;
    case 2: ev.window=win_b; break;
    default: ev.window=NULL; break;
  }
}

ST_TEST(pmenu)
{
  image *old_screen=screen;
  window_manager *old_eh=eh;

  pm_scr=new image((short)PM_SW,(short)PM_SH,NULL,1);
  memset(pm_scr->scan_line(0),0,PM_SW*PM_SH);
  screen=pm_scr;
  palette *pal=new palette(256);
  JCFont *font[2];
  font[0]=pm_font();
  font[1]=pm_font();
  pm_wm=new window_manager(pm_scr,pal,200,100,50,font[0]);
  eh=pm_wm;
  pm_hash("pm.scr0", pm_scr);

  for (int round=0; round<PM_ROUNDS; round++)
  {
    pm_nall=0; pm_nsub=0; pm_nname=0;
    window_manager *wm=pm_wm;
    wm->hi=st_range(256); wm->med=st_range(256); wm->low=st_range(256); wm->bk=st_range(256);
    wm->fnt=font[st_range(2)];
    st_out("round", round);

    // ---- pmenu_item constructors, find_id / find_key, own_event (no window yet)
    pmenu_item *list=pm_build(6,1,0);
    pm_obs_items("it", list);
    for (int id=0; id<22; id++)
      st_out("find_id.item", (unsigned long)(pm_index_of(pm_chain_find_id(list,id))+2));
    for (int key=-2; key<12; key++)
      st_out("find_key.item", (unsigned long)(pm_index_of(pm_chain_find_key(list,key))+2));
    st_out("find_key.big", (unsigned long)(pm_index_of(pm_chain_find_key(list,4))+2));
    st_out("find_key.minus", (unsigned long)(pm_index_of(pm_chain_find_key(list,-1))+2));
    for (int i=0;i<pm_nsub;i++)
    {
      for (int id=0; id<22; id+=3)
        st_out("sub.find_id", (unsigned long)(pm_index_of(pm_subs[i]->find_id(id))+2));
      for (int key=-1; key<12; key+=2)
        st_out("sub.find_key", (unsigned long)(pm_index_of(pm_subs[i]->find_key(key))+2));
    }

    // ---- psub_menu::calc_size on the standalone submenus (uses the window manager's font)
    for (int i=0;i<pm_nsub;i++)
    {
      int w=-1, h=-1;
      pm_subs[i]->calc_size(w,h,wm);
      st_out("calc.w", (unsigned long)w);
      st_out("calc.h", (unsigned long)h);
      int wa=0, ha=0;
      pm_subs[i]->calc_size(wa,ha,wm);
      st_out("calc.again", (unsigned long)(wa+ha));
    }

    // ---- standalone psub_menu::draw / own_event / hide / handle_event / pmenu_item draws
    jwindow *par=wm->new_window(st_range(200), st_range(120), 30+st_range(120), 20+st_range(60), NULL, NULL);
    st_out("par.x", (unsigned long)par->x);
    st_out("par.y", (unsigned long)par->y);
    for (int i=0;i<pm_nsub;i++)
    {
      psub_menu *s=pm_subs[i];
      int px = st_range(4)==0 ? st_range(60)-10 : st_range(120);
      int py = st_range(4)==0 ? st_range(60)-10 : st_range(90);
      s->draw(par, px, py, wm);
      st_out("sub.win", s->win ? 1 : 0);
      // boundary sweep of psub_menu::handle_event: the menu window is [win.x, win.x+w) x [win.y, win.y+h)
      if (s->win && (s->active==-1 || pm_item_ready(item_num_of(s,s->active))))
      {
        int sw=0, sh=0;
        s->calc_size(sw,sh,wm);
        int dxs[7]={ -1, 0, 1, sw-1, sw, sw+1, sw/2 };
        int dys[7]={ -1, 0, 1, sh-1, sh, sh+1, sh/2 };
        for (int a=0;a<7;a++)
          for (int b=0;b<7;b++)
          {
            event ev;
            ev.type = (a+b)&1 ? EV_MOUSE_MOVE : EV_MOUSE_BUTTON;
            ev.mouse_move.x = s->win->x + dxs[a];
            ev.mouse_move.y = s->win->y + dys[b];
            ev.window = NULL;
            if (!s->win) break;
            st_out("sweep.sub", (unsigned long)(s->active+2));
            st_out("sweep.sub.ret", (unsigned long)s->handle_event(par, 0, 0, wm, ev));
            st_out("sweep.sub.active", (unsigned long)(s->active+2));
            pm_drain();
          }
      }
      if (s->win)
      {
        st_out("sub.win.x", (unsigned long)s->win->x);
        st_out("sub.win.y", (unsigned long)s->win->y);
        st_out("sub.win.l", (unsigned long)s->win->l);
        st_out("sub.win.h", (unsigned long)s->win->h);
        st_out("sub.win.moveable", s->win->property.moveable);
      }
      pm_hash("sub.draw.win", s->win ? s->win->screen : par->screen);
      pm_hash("sub.draw.scr", pm_scr);
      for (int k=0; k<8; k++)
      {
        event ev;
        pm_event(ev, s->win, par, s->win ? s->win->x : 0, s->win ? s->win->y : 0,
                 s->win ? s->win->l : 0, s->win ? s->win->h : 0);
        st_out("sub.own", s->own_event(ev));
        // psub_menu::handle_event needs its window and an active item whose submenu (if any) is open
        if (s->win && (s->active==-1 || pm_item_ready(item_num_of(s,s->active))))
        {
          int r=s->handle_event(par, px, py, wm, ev);
          st_out("sub.handle", (unsigned long)r);
          st_out("sub.active", (unsigned long)s->active);
          pm_hash("sub.handle.win", s->win->screen);
          pm_drain();
        }
      }
      // the item draws: active and inactive, top and side, with a random parent
      pmenu_item *it=s->first;
      for (; it; it=it->next)
      {
        int x = st_range(100)-5, y = st_range(100)-5, w = st_range(80)-2, top = st_range(2), act = st_range(2);
        jwindow *parent = (s->win && st_range(2)) ? s->win : par;
        // an item with a submenu is drawn active only: a hidden submenu under an item that psub_menu
        // still believes is active would make the later psub_menu::handle_event dereference a NULL window
        if (it->sub) act=1;
        it->draw(parent, x, y, w, top, wm, act);
        pm_hash("item.draw.win", parent->screen);
        if (!it->sub) { it->draw_self(parent, x, y, w, top, wm, act); pm_hash("item.draw_self.win", parent->screen); }
        event ev;
        pm_event(ev, par, s->win, par->x, par->y, par->l, par->h);
        st_out("item.own", it->own_event(ev));
        if (pm_item_ready(it))
          st_out("item.handle", it->handle_event(parent, x, y, w, top, wm, ev));
        st_out("item.find", (unsigned long)(pm_index_of(pm_chain_find_id(it,st_range(20)))+2));
        pm_drain();
      }
      // a submenu's own window is claimed by its parent item's submenu (psub_menu::own_event recursion)
      for (pmenu_item *it2=s->first; it2; it2=it2->next)
        if (it2->sub && it2->sub->win)
        {
          event ev;
          pm_event(ev, par, NULL, 0, 0, 0, 0);
          ev.window = it2->sub->win;
          st_out("nested.own", (unsigned long)s->own_event(ev));
          st_out("nested.item.own", (unsigned long)it2->own_event(ev));
        }
      if (s->win && st_range(2)) { s->hide(par, st_range(60), st_range(60), wm); st_out("sub.hidden", s->win ? 1 : 0); }
      else if (s->win) { s->hide(par, st_range(60), st_range(60), wm); st_out("sub.hidden2", 1); }
      st_out("sub.after", s->win ? 1 : 0);
      pm_hash("sub.hide.scr", pm_scr);
    }
    // a hide when the submenu has no window is a no-op on the window list
    wm->close_window(par);

    // ---- pmenu: constructor, move, itemx, inarea, draw, handle_event
    pmenu_item *top=list;
    int cx1=st_range(160), cx2=cx1+20+st_range(140);
    int cy1=st_range(100), cy2=cy1+10+st_range(90);
    if (cx2>PM_SW-1) cx2=PM_SW-1;
    if (cy2>PM_SH-1) cy2=PM_SH-1;
    pm_scr->set_clip(cx1,cy1,cx2,cy2);
    int X = st_range(4)==0 ? cx1 : st_range(cx2-20+1 > 0 ? cx2-20+1 : 1);
    int Y = st_range(PM_SH);
    pmenu *m=new pmenu(X,Y,top,pm_scr,wm);
    st_out("menu.bar.x", (unsigned long)m->bar->x);
    st_out("menu.bar.y", (unsigned long)m->bar->y);
    st_out("menu.bar.l", (unsigned long)m->bar->l);
    st_out("menu.bar.h", (unsigned long)m->bar->h);
    st_out("menu.bar.moveable", m->bar->property.moveable);
    st_out("menu.active", m->active ? 1 : 0);
    pm_hash("menu.ctor.bar", m->bar->screen);
    pm_hash("menu.ctor.scr", pm_scr);
    for (pmenu_item *p=top; p; p=p->next)
      st_out("menu.itemx", (unsigned long)m->itemx(p,wm));

    int nmove=2+st_range(3);
    for (int k=0;k<nmove;k++)
    {
      int nx=st_range(PM_SW+40)-20, ny=st_range(PM_SH+40)-20;
      m->move(nx,ny);
      st_out("menu.move.x", (unsigned long)m->bar->x);
      st_out("menu.move.y", (unsigned long)m->bar->y);
    }
    pm_hash("menu.move.scr", pm_scr);

    m->draw(pm_scr, wm, st_range(2));      // empty in C++ and Rust: must not touch the screen
    pm_hash("menu.draw.scr", pm_scr);

    for (int k=0;k<24;k++)
    {
      int mx = pm_coord(m->bar->x, m->bar->l);
      int my = pm_coord(m->bar->y, m->bar->h);
      pmenu_item *r=m->inarea(mx,my,pm_scr,wm);
      st_out("menu.inarea", (unsigned long)(pm_index_of(r)+2));
    }
    // inarea on a point outside the bar, and on the bar's own corners
    st_out("menu.inarea.corner", (unsigned long)(pm_index_of(m->inarea(m->bar->x,m->bar->y,pm_scr,wm))+2));
    st_out("menu.inarea.far", (unsigned long)(pm_index_of(m->inarea(-100,-100,pm_scr,wm))+2));

    // boundary sweep of pmenu_item::handle_event for every top item: the hit band is
    // [x, x+w) x [y, y+font height+2) with y = bar y + 1 (parent-relative 1), and the sub branch
    // only runs when the item has a submenu window
    {
      int fh=wm->font()->height();
      for (pmenu_item *p=top; p; p=p->next)
      {
        if (!pm_item_ready(p)) continue;
        int ix=itemx_of(m,p,wm), iw=itemw_of(p,wm);
        for (int j=-2;j<=3;j++)
          for (int k=-1;k<=iw;k+=(iw>3 ? iw/3 : 1))
          {
            event ev;
            ev.type = st_range(2) ? EV_MOUSE_BUTTON : EV_MOUSE_MOVE;
            ev.mouse_move.x = m->bar->x + ix + k;
            ev.mouse_move.y = m->bar->y + 1 + fh + 2 + j;
            ev.window=NULL;
            st_out("sweep.item", (unsigned long)(p->sub ? 2 : 1));
            st_out("sweep.item.ret", (unsigned long)p->handle_event(m->bar, ix, 1, iw, 1, wm, ev));
            pm_drain();
          }
      }
    }

    int nev=30+st_range(30);
    for (int k=0;k<nev;k++)
    {
      event ev;
      jwindow *side = NULL;
      for (pmenu_item *p=top; p; p=p->next)
        if (p->sub && p->sub->win && st_range(2)) { side=p->sub->win; break; }
      pm_event(ev, m->bar, side, m->bar->x, m->bar->y, m->bar->l, m->bar->h);
      int r=m->handle_event(ev, pm_scr, wm);
      st_out("menu.handle", (unsigned long)r);
      st_out("menu.handle.active", (unsigned long)(pm_index_of(m->active)+2));
      pm_hash("menu.handle.bar", m->bar->screen);
      pm_hash("menu.handle.scr", pm_scr);
      pm_drain();
    }
    // the menu's own window is the only window that lets an event through when nothing is active
    if (m->active) { m->active=NULL; }
    {
      event ev;
      pm_event(ev, m->bar, NULL, m->bar->x, m->bar->y, m->bar->l, m->bar->h);
      ev.window=m->bar;
      st_out("menu.handle.bar_win", (unsigned long)m->handle_event(ev,pm_scr,wm));
      pm_drain();
      ev.window=NULL;
      st_out("menu.handle.no_win", (unsigned long)m->handle_event(ev,pm_scr,wm));
    }
    // a key that matches a top item's hotkey (or a submenu's), and a few that match nothing
    for (int key=-1; key<12; key++)
    {
      event ev;
      ev.type=EV_KEY; ev.key=key; ev.window=m->bar;
      st_out("menu.key", (unsigned long)m->handle_event(ev,pm_scr,wm));
      pm_drain();
    }
    pm_hash("menu.keys.scr", pm_scr);

    delete m;                               // closes the bar and deletes every item (and submenu)
    pm_hash("menu.dtor.scr", pm_scr);

    // an empty menu: inarea finds no item, and the mouse and keys are not for it
    {
      pmenu *e=new pmenu(st_range(100),st_range(100),NULL,pm_scr,wm);
      st_out("empty.bar.h", (unsigned long)e->bar->h);
      for (int k=0;k<6;k++)
        st_out("empty.inarea", (unsigned long)(pm_index_of(e->inarea(pm_coord(e->bar->x,e->bar->l),pm_coord(e->bar->y,e->bar->h),pm_scr,wm))+2));
      event ev;
      pm_event(ev, e->bar, NULL, e->bar->x, e->bar->y, e->bar->l, e->bar->h);
      st_out("empty.handle", (unsigned long)e->handle_event(ev,pm_scr,wm));
      ev.window=e->bar;
      st_out("empty.handle.bar", (unsigned long)e->handle_event(ev,pm_scr,wm));
      pm_drain();
      delete e;
      pm_hash("empty.dtor.scr", pm_scr);
    }

    // the chain (and every submenu under it) was deleted by ~pmenu; nothing else owns them
    pm_nsub=0;
    pm_nall=0;
    pm_drain();
    st_out("round.done", round);
  }

  // leave the global window manager and screen as they were
  delete pm_wm;
  pm_wm=NULL;
  eh=old_eh;
  screen=old_screen;
  delete pm_scr;
  st_out("pmenu.done", PM_ROUNDS);
}
#endif
