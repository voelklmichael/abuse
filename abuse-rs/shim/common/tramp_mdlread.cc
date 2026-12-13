#include "palette.hpp"

// mdlread.c:38 `delete np` on a palette: the deleting destructor is virtual (linked_node has a virtual dtor).
extern "C" void abuse_palette_delete(palette *p) { delete p; }
