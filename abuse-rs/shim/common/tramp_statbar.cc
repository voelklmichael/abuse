// Accessor trampolines for statbar.c: game/level/window state and inline methods that the port
// must not mirror (game, level, game_object, event handler). Each returns what the C++ expression returns.
#include "game.hpp"
#include "level.hpp"
#include "objects.hpp"
#include "jwindow.hpp"

extern "C" {
int abuse_statbar_playing_state() { return playing_state(the_game->state); }
unsigned long abuse_statbar_tick_counter() { return current_level->tick_counter(); }
void abuse_statbar_set_mouse_shape(image *im, int centerx, int centery) { eh->set_mouse_shape(im, centerx, centery); }
int abuse_statbar_hp(game_object *o) { return o->hp(); }
}
