// morpher.c: morph_char ctor and draw stay in C++ (the class has a vptr); logic is in ports/morpher.rs.
#include "morpher.hpp"

extern "C" void abuse_morph_char_ctor(morph_char *m, game_object *who, int to_type, void (*stat_fun)(int), int anneal, int frames);
extern "C" void abuse_morph_char_draw(morph_char *m, game_object *who, view *v);

morph_char::morph_char(game_object *who, int to_type, void (*stat_fun)(int), int anneal, int frames)
{ abuse_morph_char_ctor(this, who, to_type, stat_fun, anneal, frames); }
void morph_char::draw(game_object *who, view *v) { abuse_morph_char_draw(this, who, v); }
