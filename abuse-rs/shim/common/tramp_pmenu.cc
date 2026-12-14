// Trampolines for pmenu.c: the C++ `delete` expressions (they run the destructors) and the
// `wm->push_event(new event(...))` expression that the Rust code cannot express itself.
#include <stddef.h>
#include "jwindow.hpp"
#include "event.hpp"
#include "pmenu.hpp"
extern "C" {
void abuse_pmenu_item_delete(pmenu_item *p) { delete p; }
void abuse_psub_menu_delete(psub_menu *s) { delete s; }
void abuse_pmenu_push_event(window_manager *wm, int id, void *data)
{ wm->push_event(new event(id, (char *)data)); }
}
