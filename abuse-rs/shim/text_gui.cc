// text_gui.c: K_avail has an empty body on Linux (undefined behaviour in the C++ source, and no caller
// in the headless build: install.c is not built). Kept as in the original so the symbol matches.
#include "text_gui.hpp"

long K_avail(char *path) { }
