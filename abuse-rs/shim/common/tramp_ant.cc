// Accessor trampolines for ant.c (game_object/level/view/window/image members and inline methods from
// objects.hpp, extend.hpp, level.hpp, view.hpp, jwindow.hpp, fonts.hpp, image.hpp, lisp_gc.hpp).
// game_object is too large to mirror; each accessor returns exactly what the C++ inline method returns,
// or a pointer to the field, so that Rust writes through it as C++ does. No logic here.
#include "objects.hpp"
#include "level.hpp"
#include "view.hpp"
#include "game.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"
#include "image.hpp"
#include "lisp_gc.hpp"

extern "C" {
// ---- game_object (objects.hpp, extend.hpp) ----
long *abuse_ant_x(game_object *o) { return &o->x; }
long *abuse_ant_y(game_object *o) { return &o->y; }
signed char *abuse_ant_direction(game_object *o) { return &o->direction; }
int abuse_ant_state(game_object *o) { return o->state; }
unsigned short abuse_ant_otype(game_object *o) { return o->otype; }
unsigned char abuse_ant_aitype(game_object *o) { return o->aitype(); }
unsigned short abuse_ant_aistate(game_object *o) { return o->aistate(); }
unsigned short abuse_ant_aistate_time(game_object *o) { return o->aistate_time(); }
void abuse_ant_set_aistate(game_object *o, unsigned short s) { o->set_aistate(s); }
unsigned short abuse_ant_hp(game_object *o) { return o->hp(); }
long abuse_ant_xvel(game_object *o) { return o->xvel(); }
long abuse_ant_yvel(game_object *o) { return o->yvel(); }
void abuse_ant_set_xvel(game_object *o, long v) { o->set_xvel(v); }
void abuse_ant_set_yvel(game_object *o, long v) { o->set_yvel(v); }
void abuse_ant_set_xacel(game_object *o, long v) { o->set_xacel(v); }
void abuse_ant_set_gravity(game_object *o, int v) { o->set_gravity(v); }
void abuse_ant_set_targetable(game_object *o, unsigned char v) { o->set_targetable(v); }
unsigned char abuse_ant_total_objects(game_object *o) { return o->total_objects(); }
game_object *abuse_ant_get_object(game_object *o, int i) { return o->get_object(i); }
long *abuse_ant_lvars(game_object *o) { return o->lvars; }
game_object *abuse_ant_next_active(game_object *o) { return o->next_active; }

// ---- level (level.hpp) ----
game_object *abuse_ant_first_active(level *l) { return l->first_active_object(); }
char *abuse_ant_original_name(level *l) { return l->original_name(); }

// ---- view (view.hpp) ----
game_object *abuse_ant_view_focus(view *v) { return v->focus; }
view *abuse_ant_view_next(view *v) { return v->next; }

// ---- lisp_gc.hpp: p_ref's constructor and destructor (the RAII scope is kept by the Rust caller) ----
void abuse_ant_ptr_push(void **ref) { l_ptr_stack.push(ref); }
void abuse_ant_ptr_pop() { l_ptr_stack.pop(1); }

// ---- show_stats: window manager, fonts, images (jwindow.hpp, event.hpp, fonts.hpp, image.hpp) ----
void abuse_ant_eh_set_mouse(int x, int y) { eh->set_mouse_position(x, y); }
JCFont *abuse_ant_eh_font() { return eh->font(); }
int abuse_ant_eh_bright_color() { return eh->bright_color(); }
int abuse_ant_eh_medium_color() { return eh->medium_color(); }
int abuse_ant_eh_dark_color() { return eh->dark_color(); }
int abuse_ant_font_width(JCFont *f) { return f->width(); }
int abuse_ant_font_height(JCFont *f) { return f->height(); }
int abuse_ant_image_width(image *im) { return im->width(); }
int abuse_ant_image_height(image *im) { return im->height(); }
}
