// scroller.c: the three class ctors, the vtables (emitted here, the key functions are defined here) and the
// virtual methods stay in C++; each is a one-line forward to ports/scroller.rs. The accessors at the end are
// one-line forwards for inline C++ members (window_manager colours and font, JCFont sizes) and for `new event`.
#include "scroller.hpp"
#include "fonts.hpp"
#include "jwindow.hpp"
#include "event.hpp"

extern "C" {
void abuse_scroller_ctor(scroller *o, int X, int Y, int ID, int L, int H, int Vert, int Total_items, ifield *Next);
void abuse_scroller_area(scroller *o, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
void abuse_scroller_draw(scroller *o, int active, image *screen, window_manager *wm);
void abuse_scroller_draw_first(scroller *o, image *screen, window_manager *wm);
void abuse_scroller_handle_event(scroller *o, event *ev, image *screen, window_manager *wm, input_manager *inm);
void abuse_scroller_scroll_event(scroller *o, int newx, image *screen, window_manager *wm);
void abuse_scroller_handle_up(scroller *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_scroller_handle_down(scroller *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_scroller_handle_left(scroller *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_scroller_handle_right(scroller *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_scroller_set_x(scroller *o, int x, image *screen, window_manager *wm);

void abuse_spicker_ctor(spicker *o, int Rows, int Cols, int MultiSelect);
void abuse_spicker_area_config(spicker *o, window_manager *wm);
void abuse_spicker_scroll_event(spicker *o, int newx, image *screen, window_manager *wm);
void abuse_spicker_handle_inside_event(spicker *o, event *ev, image *screen, window_manager *wm, input_manager *inm);
void abuse_spicker_draw_background(spicker *o, window_manager *wm, image *screen);
void abuse_spicker_handle_up(spicker *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_spicker_handle_down(spicker *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_spicker_handle_left(spicker *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_spicker_handle_right(spicker *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_spicker_set_x(spicker *o, int x, image *screen, window_manager *wm);

void abuse_pick_list_ctor(pick_list *o, int height, char **List, int num_entries, int start_yoffset, image *texture);
void abuse_pick_list_area_config(pick_list *o, window_manager *wm);
void abuse_pick_list_handle_inside_event(pick_list *o, event *ev, image *screen, window_manager *wm, input_manager *inm);
void abuse_pick_list_scroll_event(pick_list *o, int newx, image *screen, window_manager *wm);
void abuse_pick_list_handle_up(pick_list *o, image *screen, window_manager *wm, input_manager *inm);
void abuse_pick_list_handle_down(pick_list *o, image *screen, window_manager *wm, input_manager *inm);
}

// ---- scroller ----
scroller::scroller(int X, int Y, int ID, int L, int H, int Vert, int Total_items, ifield *Next)
{ abuse_scroller_ctor(this, X, Y, ID, L, H, Vert, Total_items, Next); }

void scroller::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm)
{ abuse_scroller_area(this, &x1, &y1, &x2, &y2, wm); }

void scroller::draw_first(image *screen, window_manager *wm)
{ abuse_scroller_draw_first(this, screen, wm); }

void scroller::draw(int active, image *screen, window_manager *wm)
{ abuse_scroller_draw(this, active, screen, wm); }

void scroller::handle_event(event &ev, image *screen, window_manager *wm, input_manager *inm)
{ abuse_scroller_handle_event(this, &ev, screen, wm, inm); }

void scroller::scroll_event(int newx, image *screen, window_manager *wm)
{ abuse_scroller_scroll_event(this, newx, screen, wm); }

void scroller::handle_up(image *screen, window_manager *wm, input_manager *inm)
{ abuse_scroller_handle_up(this, screen, wm, inm); }

void scroller::handle_down(image *screen, window_manager *wm, input_manager *inm)
{ abuse_scroller_handle_down(this, screen, wm, inm); }

void scroller::handle_left(image *screen, window_manager *wm, input_manager *inm)
{ abuse_scroller_handle_left(this, screen, wm, inm); }

void scroller::handle_right(image *screen, window_manager *wm, input_manager *inm)
{ abuse_scroller_handle_right(this, screen, wm, inm); }

void scroller::set_x(int x, image *screen, window_manager *wm)
{ abuse_scroller_set_x(this, x, screen, wm); }

// ---- spicker ----
spicker::spicker(int X, int Y, int ID, int Rows, int Cols, int Vert, int MultiSelect, ifield *Next)
     : scroller(X,Y,ID,2,2,Vert,0,Next)
{ abuse_spicker_ctor(this, Rows, Cols, MultiSelect); }

void spicker::area_config(window_manager *wm)
{ abuse_spicker_area_config(this, wm); }

void spicker::scroll_event(int newx, image *screen, window_manager *wm)
{ abuse_spicker_scroll_event(this, newx, screen, wm); }

void spicker::handle_inside_event(event &ev, image *screen, window_manager *wm, input_manager *inm)
{ abuse_spicker_handle_inside_event(this, &ev, screen, wm, inm); }

void spicker::draw_background(window_manager *wm, image *screen)
{ abuse_spicker_draw_background(this, wm, screen); }

void spicker::handle_up(image *screen, window_manager *wm, input_manager *inm)
{ abuse_spicker_handle_up(this, screen, wm, inm); }

void spicker::handle_down(image *screen, window_manager *wm, input_manager *inm)
{ abuse_spicker_handle_down(this, screen, wm, inm); }

void spicker::handle_left(image *screen, window_manager *wm, input_manager *inm)
{ abuse_spicker_handle_left(this, screen, wm, inm); }

void spicker::handle_right(image *screen, window_manager *wm, input_manager *inm)
{ abuse_spicker_handle_right(this, screen, wm, inm); }

void spicker::set_x(int x, image *screen, window_manager *wm)
{ abuse_spicker_set_x(this, x, screen, wm); }

// ---- pick_list ----
pick_list::pick_list(int X, int Y, int ID, int height,
	    char **List, int num_entries, int start_yoffset, ifield *Next, image *texture)
     : scroller(X,Y,ID,2,2,1,0,Next)
{ abuse_pick_list_ctor(this, height, List, num_entries, start_yoffset, texture); }

void pick_list::area_config(window_manager *wm)
{ abuse_pick_list_area_config(this, wm); }

void pick_list::handle_inside_event(event &ev, image *screen, window_manager *wm, input_manager *inm)
{ abuse_pick_list_handle_inside_event(this, &ev, screen, wm, inm); }

void pick_list::scroll_event(int newx, image *screen, window_manager *wm)
{ abuse_pick_list_scroll_event(this, newx, screen, wm); }

void pick_list::handle_up(image *screen, window_manager *wm, input_manager *inm)
{ abuse_pick_list_handle_up(this, screen, wm, inm); }

void pick_list::handle_down(image *screen, window_manager *wm, input_manager *inm)
{ abuse_pick_list_handle_down(this, screen, wm, inm); }

// ---- accessors for inline C++ members (no logic) ----
extern "C" {
int abuse_scroller_wm_black(window_manager *wm) { return wm->black(); }
int abuse_scroller_wm_bright(window_manager *wm) { return wm->bright_color(); }
int abuse_scroller_wm_medium(window_manager *wm) { return wm->medium_color(); }
int abuse_scroller_wm_dark(window_manager *wm) { return wm->dark_color(); }
void *abuse_scroller_wm_font(window_manager *wm) { return wm->font(); }
int abuse_scroller_font_width(void *f) { return ((JCFont *)f)->width(); }
int abuse_scroller_font_height(void *f) { return ((JCFont *)f)->height(); }
void abuse_scroller_push_list_event(window_manager *wm, int id, void *data) { wm->push_event(new event(id, (char *)data)); }
}
