// Accessor trampolines for cop.c (player/AI gameplay). game_object, view, level, figure, palette,
// image, window_manager and JCFont members and inline methods are read through these; each one
// returns exactly what the C++ inline method (or the field) returns. Out-of-line methods are
// called from Rust directly by their mangled names. p_ref's inline push/pop are forwarded to
// l_ptr_stack (same as shim/lisp_opt.cc).
#include "objects.hpp"
#include "view.hpp"
#include "level.hpp"
#include "chars.hpp"
#include "palette.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"
#include "image.hpp"
#include "lisp_gc.hpp"

extern "C" {
// lisp_gc.hpp p_ref
void abuse_cop_p_push(void **ref) { l_ptr_stack.push(ref); }
void abuse_cop_p_pop() { l_ptr_stack.pop(1); }

// game_object: fields (by address, so Rust reads and writes them with the C++ width)
long *abuse_cop_go_x(game_object *o) { return &o->x; }
long *abuse_cop_go_y(game_object *o) { return &o->y; }
signed char *abuse_cop_go_direction(game_object *o) { return &o->direction; }
unsigned short *abuse_cop_go_otype(game_object *o) { return &o->otype; }
int *abuse_cop_go_state(game_object *o) { return (int *)&o->state; }
short *abuse_cop_go_current_frame(game_object *o) { return &o->current_frame; }
long *abuse_cop_go_lvars(game_object *o) { return o->lvars; }
game_object *abuse_cop_go_next_active(game_object *o) { return o->next_active; }

// game_object: inline methods
int abuse_cop_go_total(game_object *o) { return o->total_objects(); }
game_object *abuse_cop_go_get(game_object *o, int i) { return o->get_object(i); }
view *abuse_cop_go_controller(game_object *o) { return o->controller(); }
int abuse_cop_go_targetable(game_object *o) { return o->targetable(); }
long abuse_cop_go_xvel(game_object *o) { return o->xvel(); }
long abuse_cop_go_yvel(game_object *o) { return o->yvel(); }
void abuse_cop_go_set_xvel(game_object *o, long v) { o->set_xvel(v); }
void abuse_cop_go_set_yvel(game_object *o, long v) { o->set_yvel(v); }
void abuse_cop_go_set_xacel(game_object *o, long v) { o->set_xacel(v); }
void abuse_cop_go_set_yacel(game_object *o, long v) { o->set_yacel(v); }
void abuse_cop_go_set_fxvel(game_object *o, unsigned char v) { o->set_fxvel(v); }
void abuse_cop_go_set_fyvel(game_object *o, unsigned char v) { o->set_fyvel(v); }
void abuse_cop_go_set_gravity(game_object *o, int v) { o->set_gravity(v); }
unsigned short abuse_cop_go_aistate(game_object *o) { return o->aistate(); }
void abuse_cop_go_set_aistate(game_object *o, unsigned short s) { o->set_aistate(s); }
unsigned short abuse_cop_go_aistate_time(game_object *o) { return o->aistate_time(); }
void abuse_cop_go_set_aistate_time(game_object *o, unsigned short t) { o->set_aistate_time(t); }
unsigned short abuse_cop_go_hp(game_object *o) { return o->hp(); }
unsigned char abuse_cop_go_aitype(game_object *o) { return o->aitype(); }
unsigned char abuse_cop_go_fade_count(game_object *o) { return o->fade_count(); }
void abuse_cop_go_set_fade_count(game_object *o, unsigned char f) { o->set_fade_count(f); }
int abuse_cop_go_picture_height(game_object *o) { return o->picture()->height(); }

// level
unsigned long abuse_cop_level_tick(level *l) { return l->tick_counter(); }
game_object *abuse_cop_level_first_active(level *l) { return l->first_active_object(); }

// view (fields by address; the int fields are the C++ `int`s)
int *abuse_cop_view_freeze_time(view *v) { return &v->freeze_time; }
int *abuse_cop_view_pointer_x(view *v) { return &v->pointer_x; }
int *abuse_cop_view_pointer_y(view *v) { return &v->pointer_y; }
int *abuse_cop_view_current_weapon(view *v) { return &v->current_weapon; }
int *abuse_cop_view_kills(view *v) { return &v->kills; }
int *abuse_cop_view_tkills(view *v) { return &v->tkills; }
int *abuse_cop_view_player_number(view *v) { return &v->player_number; }
int *abuse_cop_view_pan_y(view *v) { return &v->pan_y; }
int *abuse_cop_view_last_y(view *v) { return &v->last_y; }
int *abuse_cop_view_cx1(view *v) { return &v->cx1; }
int *abuse_cop_view_cy1(view *v) { return &v->cy1; }
int *abuse_cop_view_cx2(view *v) { return &v->cx2; }
int *abuse_cop_view_cy2(view *v) { return &v->cy2; }
char *abuse_cop_view_name(view *v) { return v->name; }
view *abuse_cop_view_next(view *v) { return v->next; }
game_object *abuse_cop_view_focus(view *v) { return v->focus; }
int abuse_cop_view_key_down(view *v, int k) { return v->key_down(k); }

// figures[otype] (chars.hpp)
int abuse_cop_figure_unactive_shield(int otype) { return figures[otype]->get_cflag(CFLAG_UNACTIVE_SHIELD); }
int abuse_cop_figure_hurtable(int otype) { return figures[otype]->get_cflag(CFLAG_HURTABLE); }
void *abuse_cop_figure_user_fun(int otype) { return figures[otype]->get_fun(OFUN_USER_FUN); }

// palette (palette.hpp): addr() is inline, delete is a virtual-dtor call
void *abuse_cop_pal_addr(palette *p) { return p->addr(); }
void abuse_cop_palette_delete(palette *p) { delete p; }

// image, window_manager, JCFont
int abuse_cop_image_width(image *im) { return im->width(); }
int abuse_cop_image_height(image *im) { return im->height(); }
JCFont *abuse_cop_wm_font(window_manager *wm) { return wm->font(); }
int abuse_cop_wm_bright(window_manager *wm) { return wm->bright_color(); }
int abuse_cop_wm_medium(window_manager *wm) { return wm->medium_color(); }
int abuse_cop_wm_dark(window_manager *wm) { return wm->dark_color(); }
void abuse_cop_wm_set_mouse(window_manager *wm, int x, int y) { wm->set_mouse_position(x, y); }
int abuse_cop_font_height(JCFont *f) { return f->height(); }
int abuse_cop_font_width(JCFont *f) { return f->width(); }
}
