// Forwarders: ctor/vtable of text_status_manager stay in C++; logic is in ports/status.rs.
#include "status.hpp"

extern "C" void abuse_status_ctor(text_status_manager *t);
extern "C" void abuse_status_push(text_status_manager *t, char *name, visual_object *show);
extern "C" void abuse_status_update(text_status_manager *t, int percentage);
extern "C" void abuse_status_pop(text_status_manager *t);

text_status_manager::text_status_manager() { abuse_status_ctor(this); }
void text_status_manager::push(char *name, visual_object *show) { abuse_status_push(this, name, show); }
void text_status_manager::update(int percentage) { abuse_status_update(this, percentage); }
void text_status_manager::pop() { abuse_status_pop(this); }
