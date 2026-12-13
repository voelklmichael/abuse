// objects.c: game_object ctor/dtor stay in C++ (C1/C2, D1/D2 come for free); the bodies are in ports/objects.rs.
// The implicit simple_object() base constructor runs before the forwarded body, as in the original.
#include "objects.hpp"

extern "C" void abuse_game_object_ctor(game_object *self, int type, int load);
extern "C" void abuse_game_object_dtor(game_object *self);

game_object::game_object(int Type, int load) { abuse_game_object_ctor(this, Type, load); }
game_object::~game_object() { abuse_game_object_dtor(this); }
