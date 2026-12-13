// Forwarder: image24 ctor stays in C++ (C1/C2 variants); logic is in ports/image24.rs.
#include "image24.hpp"

extern "C" void abuse_image24_ctor(image24 *t, unsigned short width, unsigned short height, unsigned char *buffer);

image24::image24(unsigned short width, unsigned short height, unsigned char *buffer) { abuse_image24_ctor(this, width, height, buffer); }
