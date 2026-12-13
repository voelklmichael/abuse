// C++ shim for automap.c: the constructor (C1 and C2) stays in C++; its body is abuse_automap_ctor in
// ports/automap.rs. The methods draw/toggle_window/handle_event are exported from Rust directly.
#include "automap.hpp"

extern "C" void abuse_automap_ctor(automap *a, level *l, int width, int height);

automap::automap(level *l, int width, int height) { abuse_automap_ctor(this, l, width, height); }
