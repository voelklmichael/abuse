// Accessor trampolines for view.c: inline methods of game_object, level, game, status_bar,
// demo_manager, the packet in the shared base struct, and operator new/delete of classes that stay
// in C++. Each returns exactly what the C++ inline method / expression returns; no logic.
#include "system.h"
#include "view.hpp"
#include "objects.hpp"
#include "level.hpp"
#include "game.hpp"
#include "sbar.hpp"
#include "demo.hpp"
#include "nfserver.hpp"
#include "chars.hpp"

extern "C" {
// game_object
long abuse_view_obj_x(game_object *o) { return o->x; }
long abuse_view_obj_y(game_object *o) { return o->y; }
void abuse_view_obj_set_x(game_object *o, long v) { o->x = v; }
void abuse_view_obj_set_y(game_object *o, long v) { o->y = v; }
unsigned short abuse_view_obj_hp(game_object *o) { return o->hp(); }
view *abuse_view_obj_controller(game_object *o) { return o->controller(); }
void abuse_view_obj_set_controller(game_object *o, view *v) { o->set_controller(v); }
void abuse_view_obj_set_aistate(game_object *o, unsigned short s) { o->set_aistate(s); }
int abuse_view_obj_total_objects(game_object *o) { return o->total_objects(); }
game_object *abuse_view_obj_get_object(game_object *o, int i) { return o->get_object(i); }
long *abuse_view_obj_lvars(game_object *o) { return o->lvars; }
// figures[o->otype]->tv
int abuse_view_obj_tv(game_object *o) { return figures[o->otype]->tv; }
// figures[o->otype]->get_fun(OFUN_CONSTRUCTOR)
void *abuse_view_obj_ctor_fun(game_object *o) { return figures[o->otype]->get_fun(OFUN_CONSTRUCTOR); }
void abuse_view_obj_set_state_stopped(game_object *o) { o->set_state(stopped); }

// level / game / sbar / demo / packet
unsigned long abuse_view_tick_counter() { return current_level->tick_counter(); }
int abuse_view_game_state() { return the_game->state; }
void abuse_view_game_draw_default() { the_game->draw(); }
void abuse_view_game_draw(int scene_mode) { the_game->draw(scene_mode); }
void abuse_view_sbar_associate(view *v) { sbar.associate(v); }
void abuse_view_sbar_need_refresh() { sbar.need_refresh(); }
int abuse_view_demo_state() { return demo_man.current_state(); }
void abuse_view_packet_write_byte(unsigned char x) { base->packet.write_byte(x); }
void abuse_view_packet_write_short(unsigned short x) { base->packet.write_short(x); }
void abuse_view_packet_write_long(unsigned long x) { base->packet.write_long(x); }

// new / delete
view *abuse_view_new(game_object *focus, view *next, int number) { return new view(focus, next, number); }
void abuse_view_delete(view *v) { delete v; }
object_node *abuse_view_new_object_node(game_object *me, object_node *next) { return new object_node(me, next); }
void abuse_view_delete_object_node(object_node *o) { delete o; }
}
