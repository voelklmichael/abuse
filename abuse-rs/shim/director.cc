// director.c: the ctor, the global scene_director and the forwarders for the C++ objects that
// director.c creates and uses (time_marker, the game, the window manager, events) stay in C++.
// The logic is in ports/director.rs.
#include "director.hpp"
#include "game.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "timing.hpp"

extern "C" void abuse_director_ctor(director *d);

director scene_director;

director::director() { abuse_director_ctor(this); }

extern "C" {
time_marker *abuse_director_new_time_marker() { return new time_marker; }
void abuse_director_delete_time_marker(time_marker *t) { delete t; }
view *abuse_director_first_view() { return the_game->first_view; }
void abuse_director_draw_map() { the_game->draw_map(the_game->first_view); }
void abuse_director_pan(int xv, int yv) { the_game->pan(xv, yv); }
JCFont *abuse_director_eh_font() { return eh->font(); }
int abuse_director_eh_bright_color() { return eh->bright_color(); }
void abuse_director_eh_flush_screen() { eh->flush_screen(); }
int abuse_director_eh_event_waiting() { return eh->event_waiting(); }
void abuse_director_get_event(int *type, int *key)
{ event ev; eh->get_event(ev); *type=ev.type; *key=ev.key; }
}
