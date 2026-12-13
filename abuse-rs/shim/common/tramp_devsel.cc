// Trampolines for the virtual calls that ports/devsel.rs makes (dynamic dispatch stays in C++).
#include "devsel.hpp"

extern "C" void abuse_devsel_vset_x(void *o, int x, image *screen, window_manager *wm) { ((scroller *)o)->set_x(x,screen,wm); }
extern "C" void abuse_devsel_vscroll_event(void *o, int newx, image *screen, window_manager *wm) { ((tile_picker *)o)->scroll_event(newx,screen,wm); }
