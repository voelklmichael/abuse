// Accessor trampolines for collide.c (check_collisions). level's lists are private members, and
// tx/ty/current_figure are inline in objects.hpp; each accessor returns exactly what the C++ code returns.
#include <stddef.h>
#define private public
#define protected public
#define class struct
#include "objects.hpp"
#include "level.hpp"
#include "items.hpp"

extern "C" {
int abuse_collide_go_tx(game_object *o, int x) { return o->tx(x); }
int abuse_collide_go_ty(game_object *o, int y) { return o->ty(y); }
int abuse_collide_go_direction(game_object *o) { return o->direction; }
figure *abuse_collide_go_current_figure(game_object *o) { return o->current_figure(); }
game_object **abuse_collide_level_attack_list(level *l) { return l->attack_list; }
int abuse_collide_level_attack_total(level *l) { return l->attack_total; }
game_object **abuse_collide_level_target_list(level *l) { return l->target_list; }
int abuse_collide_level_target_total(level *l) { return l->target_total; }
}
