// Trampolines for the virtual calls that ports/scroller.rs makes (dynamic dispatch stays in C++).
// The scroller-level ones dispatch on the object's real class (spicker and pick_list override them).
#include "scroller.hpp"

extern "C" {
void abuse_scroller_v_area(scroller *o, int *x1, int *y1, int *x2, int *y2, window_manager *wm) { o->area(*x1, *y1, *x2, *y2, wm); }
void abuse_scroller_v_area_config(scroller *o, window_manager *wm) { o->area_config(wm); }
void abuse_scroller_v_draw(scroller *o, int active, image *screen, window_manager *wm) { o->draw(active, screen, wm); }
void abuse_scroller_v_scroll_event(scroller *o, int newx, image *screen, window_manager *wm) { o->scroll_event(newx, screen, wm); }
void abuse_scroller_v_handle_inside_event(scroller *o, event *ev, image *screen, window_manager *wm, input_manager *inm)
{ o->handle_inside_event(*ev, screen, wm, inm); }
int abuse_scroller_v_activate_on_mouse_move(scroller *o) { return o->activate_on_mouse_move(); }
void abuse_scroller_v_handle_left(scroller *o, image *screen, window_manager *wm, input_manager *inm) { o->handle_left(screen, wm, inm); }
void abuse_scroller_v_handle_right(scroller *o, image *screen, window_manager *wm, input_manager *inm) { o->handle_right(screen, wm, inm); }
void abuse_scroller_v_handle_up(scroller *o, image *screen, window_manager *wm, input_manager *inm) { o->handle_up(screen, wm, inm); }
void abuse_scroller_v_handle_down(scroller *o, image *screen, window_manager *wm, input_manager *inm) { o->handle_down(screen, wm, inm); }

int abuse_spicker_v_total(spicker *o) { return o->total(); }
int abuse_spicker_v_item_width(spicker *o, window_manager *wm) { return o->item_width(wm); }
int abuse_spicker_v_item_height(spicker *o, window_manager *wm) { return o->item_height(wm); }
void abuse_spicker_v_draw_item(spicker *o, window_manager *wm, image *screen, int x, int y, int num, int active)
{ o->draw_item(wm, screen, x, y, num, active); }
void abuse_spicker_v_draw_background(spicker *o, window_manager *wm, image *screen) { o->draw_background(wm, screen); }
int abuse_spicker_v_ok_to_select(spicker *o, int num) { return o->ok_to_select(num); }
void abuse_spicker_v_note_selection(spicker *o, window_manager *wm, image *screen, input_manager *inm, int x)
{ o->note_selection(wm, screen, inm, x); }
void abuse_spicker_v_note_new_current(spicker *o, window_manager *wm, image *screen, input_manager *inm, int x)
{ o->note_new_current(wm, screen, inm, x); }
}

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
