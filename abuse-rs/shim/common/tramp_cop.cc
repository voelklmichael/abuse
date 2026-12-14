// Trampoline for cop.c: palette delete. The other cop.c accessors moved to Rust (ports/cop.rs, PLAN 4.5);
// this goes with the delete phase (palette's destructor).
#include "palette.hpp"

extern "C" {
void abuse_cop_palette_delete(palette *p) { delete p; }
}
