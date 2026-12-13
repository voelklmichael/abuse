// Forwarders: the ctor, the vtable (emitted here, push is the key function) and the virtual methods of
// gui_status_manager stay in C++; the logic is in ports/guistat.rs.
#include "guistat.hpp"

extern "C" void abuse_guistat_ctor(gui_status_manager *m, window_manager *wm);
extern "C" void abuse_guistat_push(gui_status_manager *m, char *name, visual_object *show);
extern "C" void abuse_guistat_update(gui_status_manager *m, int percentage);
extern "C" void abuse_guistat_pop(gui_status_manager *m);
extern "C" void abuse_guistat_force_display(gui_status_manager *m);

gui_status_manager::gui_status_manager(window_manager *WM) { abuse_guistat_ctor(this, WM); }
void gui_status_manager::push(char *name, visual_object *show) { abuse_guistat_push(this, name, show); }
void gui_status_manager::update(int percentage) { abuse_guistat_update(this, percentage); }
void gui_status_manager::pop() { abuse_guistat_pop(this); }
void gui_status_manager::force_display() { abuse_guistat_force_display(this); }
