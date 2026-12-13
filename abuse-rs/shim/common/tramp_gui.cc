// Trampolines for gui.c: virtual calls on ifield (dispatched by C++, as the original does), the message
// event `new event(id, data)` and window_manager accessors that the port cannot read without mirroring
// window_manager. Each one is the C++ expression of gui.c, nothing more.
#include "gui.hpp"
#include "jwindow.hpp"
#include "event.hpp"

extern "C" {
void abuse_gui_ifield_area(ifield *f, int *x1, int *y1, int *x2, int *y2, window_manager *wm) { f->area(*x1, *y1, *x2, *y2, wm); }
void abuse_gui_ifield_draw(ifield *f, int active, image *screen, window_manager *wm) { f->draw(active, screen, wm); }
void abuse_gui_ifield_handle_event(ifield *f, event *ev, image *screen, window_manager *wm, input_manager *im) { f->handle_event(*ev, screen, wm, im); }
ifield *abuse_gui_ifield_unlink(ifield *f, int id) { return f->unlink(id); }
void abuse_gui_ifield_delete(ifield *f) { delete f; }
void abuse_gui_push_message(window_manager *wm, int id, void *data) { wm->push_event(new event(id, (char *)data)); }
void *abuse_gui_wm_font(window_manager *wm) { return wm->font(); }
}
