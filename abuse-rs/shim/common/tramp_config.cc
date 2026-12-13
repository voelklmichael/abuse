// config.c: game::key_down is an inline member in game.hpp; Rust calls it through this one-line forward.
#include "game.hpp"

extern "C" int abuse_config_key_down(game *g, int key) { return g->key_down(key); }
