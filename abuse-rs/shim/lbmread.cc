// lbmread.c: `new image`, `new palette` and `delete image` stay in C++ (the ctors live in shim/image.cc and
// shim/palette.cc); the logic is in ports/lbmread.rs.
#include "image.hpp"
#include "palette.hpp"

extern "C" image *abuse_lbm_new_image(short w, short h) { return new image(w, h); }
extern "C" palette *abuse_lbm_new_palette(int n) { return new palette(n); }
extern "C" void abuse_lbm_delete_image(image *im) { delete im; }
