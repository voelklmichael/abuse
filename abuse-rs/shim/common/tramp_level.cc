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
figure *abuse_level_go_current_figure(game_object *o) { return o->current_figure(); }
int abuse_level_go_tx(game_object *o, int x) { return o->tx(x); }
int abuse_level_go_ty(game_object *o, int y) { return o->ty(y); }
int abuse_level_go_picture_height(game_object *o) { return o->picture()->height(); }
int abuse_level_go_has_sequence(game_object *o, int s) { return o->has_sequence((character_state)s); }

// light_source (owned by the light mirror): only the `known` flag is read
int abuse_level_light_known(light_source *l) { return l->known; }

// view
view *abuse_level_view_new(game_object *focus, view *next, int number) { return new view(focus, next, number); }
void abuse_level_view_delete(view *v) { delete v; }

// area_controller
area_controller *abuse_level_area_new(long x, long y, long w, long h, area_controller *next)
{ return new area_controller(x, y, w, h, next); }
void abuse_level_area_delete(area_controller *a) { delete a; }

// game / window_manager / fonts
view *abuse_level_game_first_view() { return the_game->first_view; }
void abuse_level_game_set_first_view(view *v) { the_game->first_view = v; }
int abuse_level_game_ftile_width() { return the_game->ftile_width(); }
int abuse_level_game_ftile_height() { return the_game->ftile_height(); }
foretile *abuse_level_game_get_fg(int x) { return the_game->get_fg(x); }
void abuse_level_game_need_refresh() { the_game->need_refresh(); }
int abuse_level_eh_bright_color() { return eh->bright_color(); }
JCFont *abuse_level_eh_font() { return eh->font(); }
int abuse_level_font_height(JCFont *f) { return f->height(); }
int abuse_level_font_width(JCFont *f) { return f->width(); }

// image
image *abuse_level_image_new(short w, short h) { return new image(w, h); }
void abuse_level_image_delete(image *im) { delete im; }
unsigned char *abuse_level_image_scan_line(image *im, short y) { return im->scan_line(y); }
int abuse_level_image_width(image *im) { return im->width(); }
int abuse_level_image_height(image *im) { return im->height(); }

// stack_stat / stat_man
void abuse_level_stat_push(char *st) { if (stat_man) stat_man->push(st, NULL); }
void abuse_level_stat_pop() { if (stat_man) stat_man->pop(); }
void abuse_level_stat_update(int x) { stat_man->update(x); }

// song
song *abuse_level_song_new(char *name) { return new song(name); }
void abuse_level_song_delete(song *s) { delete s; }

// cache_list (cash is a global object; its address is taken in Rust)
int abuse_level_cash_prof_is_on() { return cash.prof_is_on(); }
}
