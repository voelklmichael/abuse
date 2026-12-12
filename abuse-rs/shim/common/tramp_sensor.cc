// Accessor trampolines for sensor.c (game_object/view members and inline methods, objects.hpp/extend.hpp/view.hpp).
// game_object is too large to mirror; each accessor returns exactly what the C++ inline method returns.
#include "objects.hpp"
#include "view.hpp"

extern "C" {
long abuse_go_x(game_object *o) { return o->x; }
long abuse_go_y(game_object *o) { return o->y; }
int abuse_go_state(game_object *o) { return o->state; }
unsigned short abuse_go_aistate(game_object *o) { return o->aistate(); }
unsigned short abuse_go_hp(game_object *o) { return o->hp(); }
void abuse_go_set_aistate(game_object *o, unsigned short s) { o->set_aistate(s); }
long abuse_go_xvel(game_object *o) { return o->xvel(); }
long abuse_go_yvel(game_object *o) { return o->yvel(); }
long abuse_go_xacel(game_object *o) { return o->xacel(); }
long abuse_go_yacel(game_object *o) { return o->yacel(); }
long *abuse_go_lvars(game_object *o) { return o->lvars; }
game_object *abuse_view_focus(view *v) { return v->focus; }
view *abuse_view_next(view *v) { return v->next; }
}
