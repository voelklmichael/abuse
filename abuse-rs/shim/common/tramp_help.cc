// Accessor trampolines for help.c (event, game, net_configuration and image members/inline methods).
#include "event.hpp"
#include "game.hpp"
#include "netcfg.hpp"
#include "image.hpp"

extern "C" {
int abuse_ev_type(event *e) { return e->type; }
int abuse_ev_key(event *e) { return e->key; }
void *abuse_ev_window(event *e) { return e->window; }
int abuse_game_state(game *g) { return g->state; }
void abuse_game_set_state(game *g, int s) { g->state = s; }
int abuse_netcfg_state(net_configuration *n) { return n->state; }
int abuse_image_width(image *im) { return im->width(); }
int abuse_image_height(image *im) { return im->height(); }
}
