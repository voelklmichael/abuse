// mouse.c: the constructor and destructor of JCMouse stay in C++ (C1/C2, D1/D2 variants); the bodies are in
// ports/mouse.rs. The trampolines below are the C++ `new image(...)`, `new sprite(...)` and `delete` expressions.
#include "mouse.hpp"

extern "C" {
void abuse_jcmouse_ctor(JCMouse *self, image *screen, palette *pal);
void abuse_jcmouse_dtor(JCMouse *self);
image *abuse_mouse_new_image(unsigned char *data) { return new image(8, 10, data); }
sprite *abuse_mouse_new_sprite(image *screen, image *im) { return new sprite(screen, im, 100, 100); }
void abuse_mouse_delete_image(image *im) { delete im; }
void abuse_mouse_delete_sprite(sprite *sp) { delete sp; }
}

JCMouse::JCMouse(image *Screen, palette *pal) { abuse_jcmouse_ctor(this, Screen, pal); }
JCMouse::~JCMouse() { abuse_jcmouse_dtor(this); }
