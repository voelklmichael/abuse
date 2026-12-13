// Trampolines for netcfg.c (src/ports/netcfg.rs): `new`/`delete` of the widgets, the virtual ifield/net_address/
// net_protocol calls, and the inline accessors of image, JCFont and window_manager. One expression each.
#include <new>
#include "netcfg.hpp"
#include "sock.hpp"
#include "timing.hpp"
#include "event.hpp"
#include "fonts.hpp"
#include "input.hpp"

extern "C" {
// ifield (virtual) and the widgets' constructors
void abuse_netcfg_ifield_area(ifield *i, int *x1, int *y1, int *x2, int *y2, window_manager *wm) { i->area(*x1, *y1, *x2, *y2, wm); }
char *abuse_netcfg_ifield_read(ifield *i) { return i->read(); }
void abuse_netcfg_delete_ifield(ifield *i) { delete i; }
ifield *abuse_netcfg_new_text_field(int x, int y, int id, char *label, char *tmpl, char *value, ifield *next)
{ return new text_field(x, y, id, label, tmpl, value, next); }
ifield *abuse_netcfg_new_info_field(int x, int y, int id, char *label, ifield *next)
{ return new info_field(x, y, id, label, next); }
button *abuse_netcfg_new_button(int x, int y, int id, char *label, ifield *next) { return new button(x, y, id, label, next); }
button *abuse_netcfg_new_button_img(int x, int y, int id, image *im, ifield *next) { return new button(x, y, id, im, next); }
button_box *abuse_netcfg_new_button_box(int x, int y, int id, int n, button *b, ifield *next)
{ return new button_box(x, y, id, n, b, next); }
void abuse_netcfg_button_push(button *b) { b->push(); }
void abuse_netcfg_button_box_add(button_box *b, button *x) { b->add_button(x); }
void abuse_netcfg_button_box_arrange(button_box *b, window_manager *wm) { b->arrange_left_right(wm); }

// input_manager: the C1/D1 pair is called directly by name; these are the other calls
ifield *abuse_netcfg_im_get(input_manager *i, int id) { return i->get(id); }
void abuse_netcfg_im_add(input_manager *i, ifield *f) { i->add(f); }
void abuse_netcfg_im_redraw(input_manager *i) { i->redraw(); }
void abuse_netcfg_im_handle_event(input_manager *i, event *ev, window_manager *wm) { i->handle_event(*ev, NULL, wm); }

// bFILE, image, JCFont, window_manager, event
int abuse_netcfg_bfile_open_failure(bFILE *f) { return f->open_failure(); }
void abuse_netcfg_bfile_delete(bFILE *f) { delete f; }
void abuse_netcfg_delete_image(image *im) { delete im; }
image *abuse_netcfg_image_copy(image *im) { return im->copy(); }
int abuse_netcfg_image_width(image *im) { return im->width(); }
int abuse_netcfg_image_height(image *im) { return im->height(); }
unsigned char *abuse_netcfg_image_scan_line(image *im, int y) { return im->scan_line(y); }
void abuse_netcfg_image_put(image *src, image *dst, int x, int y) { src->put_image(dst, x, y); }
void abuse_netcfg_font_put_string(JCFont *f, image *dst, int x, int y, char *st, int color) { f->put_string(dst, x, y, st, color); }
int abuse_netcfg_font_width(JCFont *f) { return f->width(); }
int abuse_netcfg_font_height(JCFont *f) { return f->height(); }
int abuse_netcfg_wm_event_waiting(window_manager *wm) { return wm->event_waiting(); }
JCFont *abuse_netcfg_wm_font(window_manager *wm) { return wm->font(); }
int abuse_netcfg_wm_black(window_manager *wm) { return wm->black(); }
int abuse_netcfg_wm_bright_color(window_manager *wm) { return wm->bright_color(); }
int abuse_netcfg_wm_medium_color(window_manager *wm) { return wm->medium_color(); }
void abuse_netcfg_event_init(event *ev) { new (ev) event(); }
void abuse_netcfg_event_dtor(event *ev) { ev->~event(); }
void abuse_netcfg_event_set_key(event *ev, int type, int key) { ev->type = type; ev->key = key; }
void abuse_netcfg_event_set_msg(event *ev, int id) { ev->type = EV_MESSAGE; ev->message.id = id; ev->message.data = NULL; }

// net_protocol / net_address (virtual)
net_address *abuse_netcfg_find_address(net_protocol *p, int port, char *name) { return p->find_address(port, name); }
void abuse_netcfg_reset_find_list(net_protocol *p) { p->reset_find_list(); }
void abuse_netcfg_set_port(net_address *a, int port) { a->set_port(port); }
int abuse_netcfg_addr_equal(net_address *a, net_address *b) { return a->equal(b); }
void abuse_netcfg_store_string(net_address *a, char *st, int len) { a->store_string(st, len); }
void abuse_netcfg_delete_addr(net_address *a) { delete a; }
}
extern "C" void abuse_netcfg_image_clear(image *im) { im->clear(); }
