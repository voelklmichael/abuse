// Accessor trampolines for level.c: new/delete expressions of classes that stay in C++ and inline
// members whose bodies are not worth re-deriving. Each one returns exactly what the C++ inline
// method (or the expression) does; no logic.
#include "objects.hpp"
#include "view.hpp"
#include "level.hpp"
#include "game.hpp"
#include "chars.hpp"
#include "image.hpp"
#include "fonts.hpp"
#include "jwindow.hpp"
#include "status.hpp"
#include "cache.hpp"
#include "sound.hpp"
#include "light.hpp"
#include "items.hpp"

extern "C" {
// game_object
game_object *abuse_level_go_new(int type, int load) { return new game_object(type, load); }
void abuse_level_go_delete(game_object *o) { delete o; }

// light_source (owned by the light mirror): only the `known` flag is read

// view
view *abuse_level_view_new(game_object *focus, view *next, int number) { return new view(focus, next, number); }
void abuse_level_view_delete(view *v) { delete v; }

// area_controller
area_controller *abuse_level_area_new(long x, long y, long w, long h, area_controller *next)
{ return new area_controller(x, y, w, h, next); }
void abuse_level_area_delete(area_controller *a) { delete a; }

// game / window_manager / fonts
int abuse_level_game_ftile_width() { return the_game->ftile_width(); }
int abuse_level_game_ftile_height() { return the_game->ftile_height(); }
foretile *abuse_level_game_get_fg(int x) { return the_game->get_fg(x); }

// image
image *abuse_level_image_new(short w, short h) { return new image(w, h); }
void abuse_level_image_delete(image *im) { delete im; }

// stack_stat / stat_man
void abuse_level_stat_push(char *st) { if (stat_man) stat_man->push(st, NULL); }
void abuse_level_stat_pop() { if (stat_man) stat_man->pop(); }
void abuse_level_stat_update(int x) { stat_man->update(x); }

// song
song *abuse_level_song_new(char *name) { return new song(name); }
void abuse_level_song_delete(song *s) { delete s; }

// cache_list (cash is a global object; its address is taken in Rust)
}
