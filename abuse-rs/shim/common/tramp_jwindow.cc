// Trampolines for ports/jwindow.rs: virtual calls on ifield (dispatched by C++, as jwindow.c does), the C++
// `new`/`delete` of classes that stay in C++ (their ctors and dtors are in shim/jwindow.cc), and the
// window_manager/event_handler accessors that are inline in the headers (has_mouse, mouse_sprite, drawx).
#include <stddef.h>
#include "jwindow.hpp"
#include "event.hpp"
#include "filter.hpp"

extern "C" {
void abuse_jwindow_ifield_area(ifield *f, int *x1, int *y1, int *x2, int *y2, window_manager *wm) { f->area(*x1, *y1, *x2, *y2, wm); }
void abuse_jwindow_ifield_draw_first(ifield *f, image *screen, window_manager *wm) { f->draw_first(screen, wm); }
void abuse_jwindow_ifield_draw(ifield *f, int active, image *screen, window_manager *wm) { f->draw(active, screen, wm); }
void abuse_jwindow_ifield_handle_event(ifield *f, event *ev, image *screen, window_manager *wm, input_manager *im)
{ f->handle_event(*ev, screen, wm, im); }
int abuse_jwindow_ifield_selectable(ifield *f) { return f->selectable(); }
void abuse_jwindow_ifield_remap(ifield *f, filter *fl) { f->remap(fl); }
ifield *abuse_jwindow_ifield_find(ifield *f, int id) { return f->find(id); }
ifield *abuse_jwindow_ifield_unlink(ifield *f, int id) { return f->unlink(id); }
void abuse_jwindow_delete_ifield(ifield *f) { delete f; }

jwindow *abuse_jwindow_new(int X, int Y, int L, int H, window_manager *wm, ifield *fields, char *Name)
{ return new jwindow(X, Y, L, H, wm, fields, Name); }
void abuse_jwindow_delete(jwindow *j) { delete j; }
input_manager *abuse_jwindow_new_input_manager(image *screen, window_manager *wm, ifield *first)
{ return new input_manager(screen, wm, first); }
image *abuse_jwindow_new_image(short w, short h) { return new image(w, h, NULL, 2); }
event_handler *abuse_jwindow_new_event_handler(image *screen, palette *pal) { return new event_handler(screen, pal); }

int abuse_jwindow_has_mouse(window_manager *wm) { return wm->has_mouse(); }
void abuse_jwindow_mouse_info(window_manager *wm, image **pic, image **save, int *mx, int *my)
{
  *pic = wm->eh->mouse_sprite()->visual;
  *save = wm->eh->mouse_sprite()->save;
  *mx = wm->eh->mouse->drawx();
  *my = wm->eh->mouse->drawy();
}
}
