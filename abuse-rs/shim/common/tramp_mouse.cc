// Trampolines for mouse.c: the C++ `new image(...)`, `new sprite(...)` and `delete` expressions.
#include "mouse.hpp"
extern "C" {
image *abuse_mouse_new_image(unsigned char *data) { return new image(8, 10, data); }
sprite *abuse_mouse_new_sprite(image *screen, image *im) { return new sprite(screen, im, 100, 100); }
void abuse_mouse_delete_image(image *im) { delete im; }
void abuse_mouse_delete_sprite(sprite *sp) { delete sp; }
}
