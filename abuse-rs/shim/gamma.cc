// gamma.c: the gray_picker class (ctor, vtable, virtuals) stays in C++; gamma_correct is in ports/gamma.rs.
// The functions below are one-line forwards for what Rust cannot do itself (new/delete of C++ classes,
// inline member accessors).
#include "jwindow.hpp"
#include "lisp.hpp"
#include "scroller.hpp"
#include "id.hpp"
#include "cache.hpp"
#include "language.hpp"
#include "dprint.hpp"
#include "loader2.hpp"
#include "palette.hpp"

extern window_manager *eh;

class gray_picker : public spicker
{
  public :
  int sc;
  virtual void draw_item(window_manager *wm, image *screen, int x, int y, int num, int active)
  { 
    long x2=x+item_width(wm)-1;
    long y2=y+item_height(wm)-1;
    screen->bar(x,y,x2,y2,0);
    screen->bar(x,y,x2-3,y2,sc+num);
    if (active) screen->rectangle(x,y,x2,y2,255);
  }
  void set_pos(int x) { cur_sel=x; }
  virtual int total() { return 32; }
  virtual int item_width(window_manager *wm) { return 12; }
  virtual int item_height(window_manager *wm) { return 20; }
  virtual int activate_on_mouse_move() { return 0; }
  gray_picker(int X, int Y, int ID, int start, int current, ifield *Next) : spicker(X,Y,ID,1,20,0,0,Next)
  { cur_sel=current; sc=start; reconfigure(); cur_sel=current; }    
} ;

extern "C" palette *abuse_gamma_new_palette() { return new palette; }
extern "C" void abuse_gamma_delete_palette(palette *p) { delete p; }
extern "C" int abuse_gamma_wm_bright() { return eh->bright_color(); }
extern "C" int abuse_gamma_wm_medium() { return eh->medium_color(); }
extern "C" int abuse_gamma_wm_dark() { return eh->dark_color(); }
extern "C" void abuse_gamma_wm_set_colors(int hi, int med, int low) { eh->set_colors(hi,med,low); }
extern "C" int abuse_gamma_font_height() { return eh->font()->height(); }
extern "C" int abuse_gamma_event_waiting() { return eh->event_waiting(); }
extern "C" void abuse_gamma_get_event(int *type, int *key, int *id)
{ event ev; eh->get_event(ev); *type=ev.type; *key=ev.key; *id=ev.message.id; }
extern "C" void *abuse_gamma_new_info_field(int x, int y, int id, char *s, ifield *next)
{ return new info_field(x,y,id,s,next); }
extern "C" void *abuse_gamma_new_button(int x, int y, int id, image *img, ifield *next)
{ return new button(x,y,id,img,next); }
extern "C" void *abuse_gamma_new_picker(int x, int y, int id, int start, int current, ifield *next)
{ return new gray_picker(x,y,id,start,current,next); }
extern "C" void abuse_gamma_picker_set_pos(void *p, int x) { ((gray_picker *)p)->set_pos(x); }
extern "C" spicker *abuse_gamma_picker_of(jwindow *w) { return (spicker *)w->inm->get(ID_GREEN_PICKER); }
