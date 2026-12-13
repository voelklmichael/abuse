#include "palette.hpp"

// xwdread.c:489 `delete pal` (palette dtor + operator delete)
extern "C" void abuse_xwdread_delete_palette(palette *p) { delete p; }
