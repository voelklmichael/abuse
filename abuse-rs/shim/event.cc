// event.c: the constructor and destructor of event_handler stay in C++ (C1/C2, D1/D2 variants; the implicit
// member constructors and destructors of sprite_controller and linked_list run there). The bodies are in
// ports/event.rs. The trampolines are the C++ `new`/`delete` expressions of event.c.
#include "event.hpp"

extern "C" {
void abuse_event_handler_ctor(event_handler *self, image *screen, palette *pal);
void abuse_event_handler_dtor(event_handler *self);
JCMouse *abuse_event_new_mouse(image *screen, palette *pal) { return new JCMouse(screen, pal); }
void abuse_event_delete_mouse(JCMouse *m) { delete m; }
event *abuse_event_new() { return new event; }
void abuse_event_delete(event *e) { delete e; }
}

event_handler::event_handler(image *screen, palette *pal) { abuse_event_handler_ctor(this, screen, pal); }
event_handler::~event_handler() { abuse_event_handler_dtor(this); }
