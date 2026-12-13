// Accessor trampolines for the inline methods that automap.c calls (jwindow frame rectangle, level
// size and row pointer, game first_view, window_manager font/colour, event fields). ports/automap.rs uses them.
#include "game.hpp"
#include "level.hpp"
#include "jwindow.hpp"
#include "event.hpp"

extern "C" {
int abuse_automap_first_view_x() { return the_game->first_view->x_center(); }
int abuse_automap_first_view_y() { return the_game->first_view->y_center(); }
image *abuse_automap_win_screen(jwindow *j) { return j->screen; }
int abuse_automap_win_x1(jwindow *j) { return j->x1(); }
int abuse_automap_win_y1(jwindow *j) { return j->y1(); }
int abuse_automap_win_x2(jwindow *j) { return j->x2(); }
int abuse_automap_win_y2(jwindow *j) { return j->y2(); }
int abuse_automap_fg_width(level *l) { return l->foreground_width(); }
int abuse_automap_fg_height(level *l) { return l->foreground_height(); }
unsigned short *abuse_automap_fgline(level *l, int y) { return l->get_fgline(y); }
int abuse_automap_eh_medium_color() { return eh->medium_color(); }
JCFont *abuse_automap_eh_font() { return eh->font(); }
jwindow *abuse_automap_ev_window(event *e) { return e->window; }
int abuse_automap_ev_type(event *e) { return e->type; }
int abuse_automap_ev_key(event *e) { return e->key; }
}
