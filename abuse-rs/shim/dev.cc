// C++ shim for dev.c (PLAN.md step 4.2). The logic is in ports/dev.rs. What stays in C++: the constructors and
// destructor of dev_controll (forwarded to Rust), dev_term (its constructor is inline in dev.hpp, its vtable
// comes from the one virtual it defines, execute, which forwards to Rust), and the C++ `new`/`delete`
// expressions the port needs (property_manager, dev_term, the button/info_field windows of confirm_quit).
#include <stdio.h>
#include "dev.hpp"
#include "jwindow.hpp"
#include "property.hpp"
#include "input.hpp"
#include "id.hpp"

extern "C" {
void abuse_dev_controll_ctor(dev_controll *d);
void abuse_dev_controll_dtor(dev_controll *d);
void abuse_dev_term_execute(console *con, dev_controll *dv, char *st);
}

dev_controll::dev_controll() { abuse_dev_controll_ctor(this); }
dev_controll::~dev_controll() { abuse_dev_controll_dtor(this); }
void dev_term::execute(char *st) { abuse_dev_term_execute((console *)this, dv, st); }

extern "C" {
void *abuse_dev_new_term(int w, int h, dev_controll *d) { return new dev_term(w, h, d); }
property_manager *abuse_dev_new_prop() { return new property_manager; }
void abuse_dev_delete_prop(property_manager *p) { delete p; }
ifield *abuse_dev_new_button_img(int x, int y, int id, image *img, ifield *next) { return new button(x, y, id, img, next); }
ifield *abuse_dev_new_button_txt(int x, int y, int id, char *text, ifield *next) { return new button(x, y, id, text, next); }
ifield *abuse_dev_new_info(int x, int y, int id, char *text, ifield *next) { return new info_field(x, y, id, text, next); }
}
extern "C" void abuse_dev_delete_image(image *i) { delete i; }
