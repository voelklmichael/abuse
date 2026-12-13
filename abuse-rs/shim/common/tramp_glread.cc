// glread.c: `delete sub` and `delete pal` are virtual-destructor calls (image and palette keep their
// destructors in C++). No logic beyond the delete.
#include "image.hpp"
#include "palette.hpp"

extern "C" void abuse_glread_delete_image(image *im) { delete im; }
extern "C" void abuse_glread_delete_palette(palette *p) { delete p; }
