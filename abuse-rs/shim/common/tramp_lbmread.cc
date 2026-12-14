// Trampolines for lbmread.c: the C++ `new image`, `new palette` and `delete image` expressions (the classes stay
// in C++ for their ctors; the logic is in ports/lbmread.rs).
#include "image.hpp"
#include "palette.hpp"
extern "C" image *abuse_lbm_new_image(short w, short h) { return new image(w, h); }
extern "C" palette *abuse_lbm_new_palette(int n) { return new palette(n); }
extern "C" void abuse_lbm_delete_image(image *im) { delete im; }
