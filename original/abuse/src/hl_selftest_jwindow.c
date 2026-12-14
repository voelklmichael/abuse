#ifdef HEADLESS
// jwindow (imlib/jwindow.c): frame_top/bottom/left/right and set_frame_size with the jw_* globals; the ifield
// destructor and vtable; input_manager (every method: add, unlink with nested children, get, remap, redraw,
// clear_current, allow_no_selections, handle_event with and without a window, TAB cycling, grab_focus and
// release_focus with and without a window); window_manager (new_window with random positions, sizes, names and
// field lists, close/hide/show, hide_windows/show_windows, move/resize, grab, window_in_area, flush_screen with the
// mouse sprite, get_event for every event type through the inputing and dragging states, frame_suppress) and
// jwindow (ctor, redraw, resize, set_moveability, local_close).
// Fixtures: fields are a test subclass (tjf) whose virtuals log their calls, paint on the screen they are given and
// react to events with a random mode (ignore, spurious, key change, grab); rectangles, selectability, ids and
// nested children are random. Several windows per round on a 320x200 screen, a random frame size per round, a
// random mouse position (the headless mouse always exists, so flush always draws the cursor).
// Observed: return values, window geometry and flags, list order (by creation index), the events handed back, the
// virtual calls the fields receive, key_state for a few keys, and FNV hashes of the screen and of every window
// screen after each flush/redraw.
// Isolation: the jw_* globals are saved and restored; every object is deleted by its owner (windows, input managers
// and their fields, the window manager, the font, the palette); events are drained before a round ends.
// Not reached: has_mouse()==0 branches of flush_screen (the headless mouse always exists). Coverage was not
// measured with gcov (the selftest coverage build needs the exit-flush fix).
// C++ bugs preserved (not inputs of this test): close/hide/move/resize of a window that is not in the list, a
// TAB with no selectable field (the C++ cycles forever), a key outside 0..511 in get_event.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "hl_selftest.hpp"
#include "event.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "video.hpp"
#include "filter.hpp"
#define class struct   // input_manager and window_manager members are read here (private in C++)
#include "jwindow.hpp"

extern int jw_left, jw_right, jw_top, jw_bottom;   // jwindow.c globals (saved and restored by the test)

#define JW_SW 320
#define JW_SH 200
#define JW_ROUNDS 24
#define JW_OPS 60
#define JW_MAXW 128
#define JW_BUF (560*560)

static unsigned char jw_buf[JW_BUF];
static jwindow *jw_win[JW_MAXW];       // every window created in the round (NULL once closed), creation order
static int jw_nwin;
static jwindow *jw_orphan[JW_MAXW];    // windows unlinked by hide_window (they stay allocated until the round ends)
static int jw_norphan;
static char jw_names[JW_MAXW][12];
static unsigned char jw_flt_store[16]; // only its address is passed to remap; the test fields never read it

// a test field: logs its virtual calls, paints a rectangle, reacts to events by mode
class tjf : public ifield
{
public:
  int tag, ax1, ay1, ax2, ay2, sel, col, mode;
  tjf *child;
  tjf() { child=NULL; }
  ~tjf() { if (child) delete child; }
  void area(int &x1, int &y1, int &x2, int &y2, window_manager *wm)
  { st_out("t.area", (unsigned long)tag); x1=ax1; y1=ay1; x2=ax2; y2=ay2; }
  void draw_first(image *screen, window_manager *wm)
  { st_out("t.draw_first", (unsigned long)tag); paint(screen, 0); }
  void draw(int active, image *screen, window_manager *wm)
  { st_out("t.draw", (unsigned long)(tag*2+(active?1:0))); paint(screen, active); }
  void handle_event(event &ev, image *screen, window_manager *wm, input_manager *im)
  {
    st_out("t.handle.type", (unsigned long)ev.type);
    st_out("t.handle.key", (unsigned long)ev.key);
    st_out("t.handle.xy", (unsigned long)(ev.mouse_move.x*65536+(ev.mouse_move.y&0xffff)));
    switch (mode)
    {
      case 1: ev.type=EV_SPURIOUS; break;
      case 2: ev.key=7; break;
      case 3: im->grab_focus(this); break;     // the field takes the focus (released by the test afterwards)
      default: break;
    }
  }
  int selectable() { return sel; }
  void remap(filter *f) { st_out("t.remap", (unsigned long)(tag*2+(f?1:0))); }
  char *read() { return (char *)"t"; }
  ifield *unlink(int uid)
  {
    if (!child) return NULL;
    if (child->id==uid) { ifield *c=child; child=NULL; return c; }
    return child->unlink(uid);
  }
  void paint(image *screen, int active)
  { screen->bar((short)ax1, (short)ay1, (short)ax2, (short)ay2, (unsigned char)(active ? col|1 : col)); }
};

#define EVTYPES 7
static const int jw_evtype[EVTYPES]={ EV_MOUSE_MOVE, EV_MOUSE_BUTTON, EV_KEY, EV_KEYRELEASE, EV_REDRAW, EV_SPURIOUS, EV_MOUSE_BUTTON };

static int jw_rnd(int n) { return (int)st_range((unsigned)n); }

static int jw_widx(jwindow *j)
{
  if (!j) return -1;
  for (int i=0;i<jw_nwin;i++) if (jw_win[i]==j) return i;
  return -2;
}

static int jw_fidx(ifield *f)
{
  if (!f) return -1;
  return ((tjf *)f)->tag;
}

static void jw_forget(jwindow *j)
{
  for (int i=0;i<jw_nwin;i++) if (jw_win[i]==j) jw_win[i]=NULL;
}

static int jw_count_linked(window_manager *wm)
{
  int n=0;
  for (jwindow *p=wm->first;p;p=p->next) n++;
  return n;
}

// the k-th linked window (NULL if there are none)
static jwindow *jw_pick_linked(window_manager *wm)
{
  int n=jw_count_linked(wm);
  if (!n) return NULL;
  int k=jw_rnd(n);
  jwindow *p=wm->first;
  while (k-- > 0) p=p->next;
  return p;
}

static void jw_obs_list(const char *tag, window_manager *wm)
{
  int n=0;
  for (jwindow *p=wm->first;p && n<JW_MAXW;p=p->next,n++) st_out(tag, (unsigned long)jw_widx(p));
  st_out("list.len", (unsigned long)n);
}

static void jw_obs_win(const char *tag, jwindow *j)
{
  st_out(tag, (unsigned long)jw_widx(j));
  st_out("w.x", (unsigned long)(long)j->x);
  st_out("w.y", (unsigned long)(long)j->y);
  st_out("w.l", (unsigned long)(long)j->l);
  st_out("w.h", (unsigned long)(long)j->h);
  st_out("w.hidden", (unsigned long)j->property.hidden);
  st_out("w.moveable", (unsigned long)j->property.moveable);
  st_out("w.backg", (unsigned long)(long)j->backg);
  st_out("w.name", (unsigned long)(j->name ? strlen(j->name) : 999));
}

static void jw_hash(const char *tag, image *im)
{
  int w=im->width(), h=im->height();
  if (w*h>(int)sizeof(jw_buf)) { st_out(tag, 0xbad); return; }
  for (int y=0;y<h;y++) memcpy(jw_buf+y*w, im->scan_line(y), w);
  st_bytes(tag, jw_buf, w*h);
}

// screen and every linked window's screen
static void jw_hash_all(window_manager *wm, image *scr)
{
  jw_hash("jw.scr", scr);
  int n=0;
  for (jwindow *p=wm->first;p && n<JW_MAXW;p=p->next,n++)
    jw_hash("jw.win", p->screen);
}

static JCFont *jw_font(void)
{
  image *lt=new image(8*32-1,13*8-1);
  for (int y=0;y<lt->height();y++)
    for (int x=0;x<lt->width();x++)
      lt->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *f=new JCFont(lt);
  delete lt;
  return f;
}

static tjf *jw_new_field(int tag)
{
  tjf *f=new tjf();
  f->tag=tag;
  f->id=jw_rnd(6);
  f->ax1=jw_rnd(44)-3;
  f->ay1=jw_rnd(44)-3;
  f->ax2=f->ax1+jw_rnd(52)-2;
  f->ay2=f->ay1+jw_rnd(32)-2;
  f->sel=jw_rnd(3)!=0;
  f->col=jw_rnd(256);
  f->mode=jw_rnd(6)==0 ? jw_rnd(4) : 0;
  f->x=0; f->y=0; f->next=NULL;
  if (jw_rnd(5)==0)
  {
    tjf *c=new tjf();
    c->tag=tag+100;
    c->id=jw_rnd(6);
    c->ax1=jw_rnd(20); c->ay1=jw_rnd(20); c->ax2=c->ax1+jw_rnd(20); c->ay2=c->ay1+jw_rnd(10);
    c->sel=1; c->col=jw_rnd(256); c->mode=0; c->x=0; c->y=0; c->next=NULL;
    f->child=c;
  }
  return f;
}

// a head-inserted chain of 0..max-1 fields
static ifield *jw_chain(int tag0, int max)
{
  ifield *head=NULL;
  int n=jw_rnd(max);
  for (int i=0;i<n;i++)
  {
    tjf *f=jw_new_field(tag0+i);
    f->next=head;
    head=f;
  }
  return head;
}

static int jw_any_selectable(ifield *f)
{
  for (;f;f=f->next) if (f->selectable()) return 1;
  return 0;
}

// an input manager's grab never outlives the call that set it (a grab on a freed field would be a C++ crash)
static void jw_release_im(input_manager *im)
{
  if (im->grab) im->release_focus();
}

static void jw_random_event(event &ev, window_manager *wm)
{
  ev.type=jw_evtype[jw_rnd(EVTYPES)];
  ev.mouse_move.x=jw_rnd(JW_SW+40)-20;
  ev.mouse_move.y=jw_rnd(JW_SH+40)-20;
  jwindow *p=jw_pick_linked(wm);
  ev.mouse_button=jw_rnd(3);
  if (p && jw_rnd(2))
  {
    ev.mouse_move.x=p->x+jw_rnd(p->l+6)-3;
    ev.mouse_move.y=p->y+jw_rnd(p->h+6)-3;
  }
  if (p && jw_rnd(3)==0)
  {
    // a click on the title bar: left button at the close zone's edge (x offset 10..12) or further right
    // (a window move), the rest of the time a release or a press elsewhere
    ev.type=jw_rnd(4) ? EV_MOUSE_BUTTON : EV_MOUSE_MOVE;
    ev.mouse_button=jw_rnd(4) ? 1 : 0;
    ev.mouse_move.x=p->x+(jw_rnd(2) ? 10+jw_rnd(3) : jw_rnd(p->l));
    ev.mouse_move.y=p->y+jw_rnd(frame_top()>0 ? frame_top() : 1);   // a row of the title bar
  }
  switch (jw_rnd(8))
  {
    case 0: ev.key=27; break;                     // ESC closes the window under the mouse
    case 1: ev.key='a'+jw_rnd(5); break;
    case 2: ev.key=(jw_rnd(2) ? 4 : 0); break;    // a key whose value is an event type
    default: ev.key=jw_rnd(128); break;
  }
  if (ev.key==9) ev.key=10;                        // TAB is sent deliberately, and only where a selectable field exists
  ev.key_special.alt=0; ev.key_special.ctrl=0; ev.key_special.shift=0;
  ev.redraw.x1=jw_rnd(JW_SW)-10; ev.redraw.y1=jw_rnd(JW_SH)-10;
  ev.redraw.x2=ev.redraw.x1+jw_rnd(80); ev.redraw.y2=ev.redraw.y1+jw_rnd(60);
  ev.redraw.start=NULL;
  ev.window=NULL;
  ev.window_position.x=0; ev.window_position.y=0;
}

static void jw_obs_event(const char *tag, event &ev)
{
  st_out(tag, (unsigned long)ev.type);
  st_out("ev.key", (unsigned long)ev.key);
  st_out("ev.button", (unsigned long)ev.mouse_button);
  st_out("ev.xy", (unsigned long)(ev.mouse_move.x*65536+(ev.mouse_move.y&0xffff)));
  st_out("ev.win", (unsigned long)jw_widx((jwindow *)ev.window));
  st_out("ev.winpos", (unsigned long)(ev.window_position.x*65536+(ev.window_position.y&0xffff)));
}

// the window manager only hands out events it has queued (an empty queue would spin the headless clock)
static void jw_drain(window_manager *wm, int max)
{
  for (int k=0; k<max && wm->event_waiting(); k++)
  {
    event ev;
    wm->get_event(ev);
    jw_obs_event("ev.get", ev);
    if (ev.type==EV_CLOSE_WINDOW && ev.window && jw_rnd(2))
    {
      jwindow *j=(jwindow *)ev.window;
      st_out("ev.close", (unsigned long)jw_widx(j));
      wm->close_window(j);
      jw_forget(j);
    }
  }
  for (jwindow *p=wm->first;p;p=p->next) jw_release_im(p->inm);
}

static void jw_push(window_manager *wm, int n)
{
  for (int k=0;k<n;k++)
  {
    event *e=new event();
    jw_random_event(*e, wm);
    wm->push_event(e);
  }
}

// ends a drag: a button-0 release is what the user does; the drag window is then no longer dragged
static void jw_end_drag(window_manager *wm)
{
  if (wm->state!=window_manager::dragging) return;
  event *e=new event();
  e->type=EV_MOUSE_BUTTON; e->mouse_button=0; e->key=0;
  e->mouse_move.x=0; e->mouse_move.y=0; e->window=NULL; e->window_position.x=0; e->window_position.y=0;
  wm->push_event(e);
  jw_drain(wm, 1);
}

static jwindow *jw_create(window_manager *wm)
{
  ifield *fields=NULL;
  if (jw_rnd(4)) fields=jw_chain(10*jw_nwin, 5);
  int X=jw_rnd(340)-70, Y=jw_rnd(240)-70;
  // a third of the sizes are small or negative (the minimum-size clamps, the L<=0 paths)
  int L=jw_rnd(3)==0 ? jw_rnd(22)-5 : jw_rnd(150)-25;
  int H=jw_rnd(3)==0 ? jw_rnd(20)-5 : jw_rnd(120)-25;
  char *name;
  int slot=jw_nwin % JW_MAXW;
  switch (jw_rnd(4))
  {
    case 0: name=NULL; break;
    case 1: name=(char *)""; break;
    case 2: name=(char *)" "; break;
    default: sprintf(jw_names[slot], "w%d", jw_rnd(100)); name=jw_names[slot]; break;
  }
  st_out("create.args", (unsigned long)((X+70)*1000+(Y+70)));
  jwindow *j=wm->new_window(X, Y, L, H, fields, name);
  if (jw_nwin<JW_MAXW) jw_win[jw_nwin++]=j;
  jw_obs_win("create.ret", j);
  return j;
}

// hide_window needs a window that is in the list, and no drag or grab that still points at it
static void jw_hide(window_manager *wm, jwindow *j)
{
  jw_end_drag(wm);
  if (wm->grab==j) wm->release_focus();
  st_out("op.hide", (unsigned long)jw_widx(j));
  wm->hide_window(j);
  if (jw_norphan<JW_MAXW) jw_orphan[jw_norphan++]=j;
  jw_obs_list("hide.list", wm);
}

static void jw_close(window_manager *wm, jwindow *j)
{
  st_out("op.close", (unsigned long)jw_widx(j));
  wm->close_window(j);
  jw_forget(j);
  jw_obs_list("close.list", wm);
}

// standalone input manager on the screen: every method, owning its fields
static void jw_standalone(window_manager *wm, image *scr)
{
  ifield *head=jw_chain(300, 6);
  input_manager *im=new input_manager(scr, wm, head);
  st_out("im.new.active", (unsigned long)(jw_fidx(im->active)+1));
  int nops=20+jw_rnd(12);
  for (int op=0; op<nops; op++)
  {
    int which=jw_rnd(10);
    switch (which)
    {
      case 0:                                   // add: kept only when selectable, otherwise the caller frees it
      {
        tjf *f=jw_new_field(400+op);
        int sel=f->selectable();
        im->add(f);
        st_out("im.add", (unsigned long)(sel*1000+f->tag));
        if (!sel) delete f;
        break;
      }
      case 1:                                   // unlink: the caller owns the returned field (and its children)
      {
        int id=jw_rnd(6);
        ifield *r=im->unlink(id);
        st_out("im.unlink", (unsigned long)(jw_fidx(r)+1));
        if (r) delete r;
        break;
      }
      case 2:
      {
        ifield *r=im->get(jw_rnd(6));
        st_out("im.get", (unsigned long)(jw_fidx(r)+1));
        break;
      }
      case 3:
        im->remap((filter *)jw_flt_store);
        jw_hash("im.remap.scr", scr);
        break;
      case 4:
        im->allow_no_selections();
        st_out("im.allow", 1);
        break;
      case 5:
        im->clear_current();
        st_out("im.clear.active", (unsigned long)(jw_fidx(im->active)+1));
        break;
      case 6:
        im->redraw();
        jw_hash("im.redraw.scr", scr);
        break;
      case 7:                                   // handle_event without a window (j == NULL)
      {
        event ev;
        jw_random_event(ev, wm);
        if (jw_any_selectable(im->first) && jw_rnd(3)==0) { ev.type=EV_KEY; ev.key=9; }   // TAB cycles to a selectable field
        im->handle_event(ev, NULL, wm);
        jw_obs_event("im.handle", ev);
        jw_release_im(im);
        jw_hash("im.handle.scr", scr);
        break;
      }
      case 8:                                   // grab a field and drop it again
      {
        ifield *f=im->first;
        int k=jw_rnd(4);
        while (f && k-- > 0) f=f->next;
        im->grab_focus(f);
        st_out("im.grab", (unsigned long)(jw_fidx(im->grab)+1));
        im->release_focus();
        st_out("im.release", (unsigned long)(jw_fidx(im->grab)+1));
        break;
      }
      case 9:
        st_out("im.current", (unsigned long)(jw_fidx(im->current())+1));
        break;
      default:
        im->allow_no_selections();
        st_out("im.allow", 2);
        break;
    }
    jw_release_im(im);
  }
  delete im;                                  // frees the fields it owns (and their children)
}

static void jw_window_ops(window_manager *wm, image *scr)
{
  for (int op=0; op<JW_OPS; op++)
  {
    switch (jw_rnd(18))
    {
      case 0:
        if (jw_count_linked(wm)<8) jw_create(wm);
        break;
      case 1:
      {
        jwindow *j=jw_pick_linked(wm);
        if (j) jw_close(wm, j);
        break;
      }
      case 2:
      {
        jwindow *j=jw_pick_linked(wm);
        if (j && jw_norphan<JW_MAXW-1) jw_hide(wm, j);
        break;
      }
      case 3:                                   // show any window (an orphan stays unlinked)
      {
        int k=jw_rnd(jw_nwin+1);
        jwindow *j=(k<jw_nwin) ? jw_win[k] : NULL;
        if (j) { wm->show_window(j); st_out("op.show", (unsigned long)jw_widx(j)); }
        break;
      }
      case 4:
        wm->hide_windows();
        jw_obs_list("hide_all.list", wm);
        break;
      case 5:
        wm->show_windows();
        jw_obs_list("show_all.list", wm);
        break;
      case 6:
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        int x=jw_rnd(JW_SW+60)-40, y=jw_rnd(JW_SH+60)-40;
        jw_end_drag(wm);
        wm->move_window(j, x, y);
        st_out("op.move", (unsigned long)jw_widx(j));
        jw_obs_win("move.win", j);
        break;
      }
      case 7:
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        jw_end_drag(wm);
        int l=20+jw_rnd(120), h=14+jw_rnd(100);
        wm->resize_window(j, l, h);
        jw_obs_win("resize.win", j);
        break;
      }
      case 8:
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        wm->grab_focus(j);
        st_out("op.grab", (unsigned long)jw_widx(wm->grab));
        if (jw_rnd(2)) { wm->release_focus(); st_out("op.release", (unsigned long)jw_widx(wm->grab)); }
        break;
      }
      case 9:
      {
        int x1=jw_rnd(JW_SW)-20, y1=jw_rnd(JW_SH)-20;
        int x2=x1+jw_rnd(120)-10, y2=y1+jw_rnd(90)-10;
        jwindow *p=jw_pick_linked(wm);
        if (p && jw_rnd(2))                      // an edge of a window: the rectangle touches its last row or column
        {
          x1=p->x+p->l-1+jw_rnd(3)-1; y1=p->y+p->h-1+jw_rnd(3)-1;
          x2=x1+jw_rnd(12); y2=y1+jw_rnd(12);
        }
        st_out("wm.in_area", (unsigned long)(wm->window_in_area(x1, y1, x2, y2)));
        break;
      }
      case 10:
        wm->flush_screen();
        jw_hash_all(wm, scr);
        break;
      case 11:
        jw_push(wm, 1+jw_rnd(6));
        jw_drain(wm, 64);
        break;
      case 12:
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        j->set_moveability(jw_rnd(2));
        j->redraw(jw_rnd(256), jw_rnd(256), jw_rnd(256), wm->frame_font());
        jw_hash("jw.redraw.win", j->screen);
        st_out("jw.moveable", (unsigned long)j->property.moveable);
        break;
      }
      case 13:
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        int l=jw_rnd(90)+18, h=jw_rnd(70)+12;
        j->resize(l, h);
        jw_obs_win("jw.resize", j);
        break;
      }
      case 14:                                  // a window's own input manager: grab, add, unlink
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        input_manager *im=(input_manager *)j->inm;
        int which=jw_rnd(3);
        if (which==0)
        {
          tjf *f=jw_new_field(500+op);
          int sel=f->selectable();
          im->add(f);
          st_out("wi.add", (unsigned long)(sel*1000+f->tag));
          if (!sel) delete f;
        }
        else if (which==1)
        {
          ifield *r=im->unlink(jw_rnd(6));
          st_out("wi.unlink", (unsigned long)(jw_fidx(r)+1));
          if (r) delete r;
        }
        else if (im->first)
        {
          im->grab_focus(im->first);
          st_out("wi.grab", (unsigned long)(jw_fidx(im->grab)+1));
          im->release_focus();
        }
        jw_release_im(im);
        jw_hash("wi.scr", j->screen);
        break;
      }
      case 15:
        wm->set_frame_suppress(jw_rnd(3)==0);
        st_out("wm.suppress", (unsigned long)wm->frame_suppress);
        break;
      case 16:
      {
        jwindow *j=jw_pick_linked(wm);
        if (!j) break;
        j->local_close();
        st_out("jw.local_close", (unsigned long)jw_widx(j));
        break;
      }
      default:
      {
        st_out("wm.key", (unsigned long)wm->key_pressed(jw_rnd(128)));
        jw_end_drag(wm);
        break;
      }
    }
    jw_obs_list("op.list", wm);
  }
}

static void jw_frames(void)
{
  set_frame_size(jw_rnd(14)-2);
  st_out("frame.top", (unsigned long)frame_top());
  st_out("frame.bottom", (unsigned long)frame_bottom());
  st_out("frame.left", (unsigned long)frame_left());
  st_out("frame.right", (unsigned long)frame_right());
}

static void jw_round(int round)
{
  jw_frames();
  jw_nwin=0;
  jw_norphan=0;
  for (int i=0;i<JW_MAXW;i++) { jw_win[i]=NULL; jw_orphan[i]=NULL; }

  image *scr=new image((short)JW_SW,(short)JW_SH,NULL,1);
  palette *pal=new palette(256);
  JCFont *font[2];
  font[0]=jw_font();
  font[1]=jw_font();
  window_manager *wm=new window_manager(scr, pal, jw_rnd(256), jw_rnd(256), jw_rnd(256), font[0]);
  wm->set_frame_font(font[1]);
  wm->set_frame_suppress(jw_rnd(4)==0);
  image *cursor=new image(6+jw_rnd(4),8+jw_rnd(4),NULL,1);   // owned by the mouse from here on
  for (int y=0;y<cursor->height();y++)
    for (int x=0;x<cursor->width();x++)
      cursor->putpixel((short)x,(short)y,(char)(1+jw_rnd(255)));
  wm->set_mouse_shape(cursor, jw_rnd(3), jw_rnd(3));
  wm->set_mouse_position(jw_rnd(JW_SW), jw_rnd(JW_SH));
  st_out("wm.has_mouse", (unsigned long)wm->has_mouse());
  st_out("wm.bk", (unsigned long)(long)wm->black());
  jw_hash("jw.scr0", scr);

  jw_standalone(wm, scr);

  int nwin=3+jw_rnd(4);
  for (int i=0;i<nwin;i++) jw_create(wm);
  jw_obs_list("start.list", wm);
  jw_hash_all(wm, scr);

  jw_window_ops(wm, scr);

  // leave nothing behind: orphans are not in the list (delete them), then the window manager closes the rest
  jw_end_drag(wm);
  for (int i=0;i<jw_norphan;i++) delete jw_orphan[i];
  st_out("round.orphans", (unsigned long)jw_norphan);
  delete wm;
  delete scr;
  delete font[0];
  delete font[1];
  st_out("round.done", (unsigned long)round);
}

ST_TEST(jwindow)
{
  int sv_l=jw_left, sv_r=jw_right, sv_t=jw_top, sv_b=jw_bottom;
  st_out("jw.init.left", (unsigned long)(long)sv_l);
  st_out("jw.init.right", (unsigned long)(long)sv_r);
  st_out("jw.init.top", (unsigned long)(long)sv_t);
  st_out("jw.init.bottom", (unsigned long)(long)sv_b);
  for (int round=0; round<JW_ROUNDS; round++)
    jw_round(round);
  jw_left=sv_l; jw_right=sv_r; jw_top=sv_t; jw_bottom=sv_b;
  st_out("jwindow.done", JW_ROUNDS);
}
#endif
