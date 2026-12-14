// Trampolines for event.c: the C++ `new`/`delete` expressions of event.c (the classes stay in C++).
#include "event.hpp"
extern "C" {
JCMouse *abuse_event_new_mouse(image *screen, palette *pal) { return new JCMouse(screen, pal); }
void abuse_event_delete_mouse(JCMouse *m) { delete m; }
event *abuse_event_new() { return new event; }
void abuse_event_delete(event *e) { delete e; }
}
