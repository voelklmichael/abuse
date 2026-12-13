#include "extend.hpp"
#include "objects.hpp"

extern "C" unsigned char abuse_game_object_flags(game_object *o) { return o->flags(); }
extern "C" void abuse_game_object_set_flags(game_object *o, unsigned char f) { o->set_flags(f); }
