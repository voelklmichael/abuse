// Trampolines for input.c: the virtual calls on ifield made by the port (dispatched by C++, as the original
// does), the virtual `delete` of a button, and the `wm->push_event(new event(id, data))` expression.
#include "input.hpp"
#include "event.hpp"

extern "C" {
void abuse_input_v_area(ifield *f, int *x1, int *y1, int *x2, int *y2, window_manager *wm) { f->area(*x1, *y1, *x2, *y2, wm); }
void abuse_input_v_draw_first(ifield *f, image *screen, window_manager *wm) { f->draw_first(screen, wm); }
void abuse_input_v_draw(ifield *f, int active, image *screen, window_manager *wm) { f->draw(active, screen, wm); }
void abuse_input_v_handle_event(ifield *f, event *ev, image *screen, window_manager *wm, input_manager *im) { f->handle_event(*ev, screen, wm, im); }
void abuse_input_v_remap(ifield *f, filter *fl) { f->remap(fl); }
char *abuse_input_v_read(ifield *f) { return f->read(); }
void abuse_input_delete_button(button *b) { delete b; }
void abuse_input_push_event(window_manager *wm, int id, void *data) { wm->push_event(new event(id, (char *)data)); }
}
