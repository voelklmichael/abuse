// Trampolines for clisp.c (abuse-rs/src/ports/clisp.rs). Each function is the C++ expression that
// clisp.c applies inline (members defined in headers, so no symbol exists for them), returned as the
// same C type, or a pointer to the field so that Rust reads and writes it as C++ does. Also the
// C++ `new`/`delete` of objects whose classes stay in C++. No logic beyond what clisp.c writes.
#include "ant.hpp"
#include "lisp.hpp"
#include "game.hpp"
#include "jrand.hpp"
#include "dev.hpp"
#include "menu.hpp"
#include "chars.hpp"
#include "cop.hpp"
#include "demo.hpp"
#include "chat.hpp"
#include "netcfg.hpp"
#include "level.hpp"
#include "view.hpp"
#include "objects.hpp"
#include "light.hpp"
#include "director.hpp"
#include "specs.hpp"
#include "sound.hpp"
#include "timing.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"
#include "image.hpp"
#include "palette.hpp"

extern "C" {
// ---- game_object (objects.hpp, extend.hpp, chars.hpp) ----
view *abuse_clisp_o_controller(game_object *o) { return o->controller(); }
long abuse_clisp_o_total_objects(game_object *o) { return o->total_objects(); }
game_object *abuse_clisp_o_get_object(game_object *o, int i) { return o->get_object(i); }
light_source *abuse_clisp_o_get_light(game_object *o, int i) { return o->get_light(i); }
long abuse_clisp_o_total_lights(game_object *o) { return o->total_lights(); }
long abuse_clisp_o_total_frames(game_object *o) { return o->total_frames(); }
long abuse_clisp_o_aitype(game_object *o) { return o->aitype(); }
long abuse_clisp_o_aistate(game_object *o) { return o->aistate(); }
void abuse_clisp_o_set_aistate(game_object *o, long s) { o->set_aistate(s); }
long abuse_clisp_o_aistate_time_get(game_object *o) { return o->aistate_time(); }
void abuse_clisp_o_aistate_time_set(game_object *o, int t) { o->set_aistate_time(t); }
long abuse_clisp_o_keep_ai_info(game_object *o) { return o->keep_ai_info(); }
long abuse_clisp_o_picture_width(game_object *o) { return o->picture()->width(); }
long abuse_clisp_o_picture_height(game_object *o) { return o->picture()->height(); }
long abuse_clisp_o_xvel(game_object *o) { return o->xvel(); }
long abuse_clisp_o_yvel(game_object *o) { return o->yvel(); }
void abuse_clisp_o_set_xvel(game_object *o, long v) { o->set_xvel(v); }
void abuse_clisp_o_set_yvel(game_object *o, long v) { o->set_yvel(v); }
void abuse_clisp_o_set_xacel(game_object *o, long v) { o->set_xacel(v); }
void abuse_clisp_o_set_yacel(game_object *o, long v) { o->set_yacel(v); }
long abuse_clisp_o_xacel(game_object *o) { return o->xacel(); }
long abuse_clisp_o_yacel(game_object *o) { return o->yacel(); }
void abuse_clisp_o_set_fx(game_object *o, long v) { o->set_fx(v); }
void abuse_clisp_o_set_fy(game_object *o, long v) { o->set_fy(v); }
void abuse_clisp_o_set_fxvel(game_object *o, long v) { o->set_fxvel(v); }
void abuse_clisp_o_set_fyvel(game_object *o, long v) { o->set_fyvel(v); }
void abuse_clisp_o_set_fxacel(game_object *o, long v) { o->set_fxacel(v); }
void abuse_clisp_o_set_fyacel(game_object *o, long v) { o->set_fyacel(v); }
long abuse_clisp_o_fx(game_object *o) { return o->fx(); }
long abuse_clisp_o_fy(game_object *o) { return o->fy(); }
long abuse_clisp_o_fxvel(game_object *o) { return o->fxvel(); }
long abuse_clisp_o_fyvel(game_object *o) { return o->fyvel(); }
long abuse_clisp_o_fxacel(game_object *o) { return o->fxacel(); }
long abuse_clisp_o_fyacel(game_object *o) { return o->fyacel(); }
long abuse_clisp_o_fade_count(game_object *o) { return o->fade_count(); }
long abuse_clisp_o_fade_dir(game_object *o) { return o->fade_dir(); }
void abuse_clisp_o_set_fade_count(game_object *o, int v) { o->set_fade_count(v); }
void abuse_clisp_o_set_fade_dir(game_object *o, int v) { o->set_fade_dir(v); }
long abuse_clisp_o_hp(game_object *o) { return o->hp(); }
void abuse_clisp_o_set_hp(game_object *o, int v) { o->set_hp(v); }
void abuse_clisp_o_set_gravity(game_object *o, int v) { o->set_gravity(v); }
long abuse_clisp_o_gravity(game_object *o) { return o->gravity(); }
long abuse_clisp_o_morph_status(game_object *o) { return o->morph_status(); }
long abuse_clisp_o_targetable(game_object *o) { return o->targetable(); }
void abuse_clisp_o_set_targetable(game_object *o, int v) { o->set_targetable(v); }
void *abuse_clisp_o_get_fun(character_type *ct, int which) { return ct->get_fun(which); }
long abuse_clisp_seq_length(sequence *s) { return s->length(); }
long abuse_clisp_jrandom(long x) { return jrandom(x); }
character_type *abuse_clisp_new_character_type(void *args, void *sym) { return new character_type(args, sym); }

// ---- view fields and inline members (view.hpp) ----
char *abuse_clisp_v_name(view *v) { return v->name; }
long *abuse_clisp_v_kills(view *v) { return &v->kills; }
long *abuse_clisp_v_tkills(view *v) { return &v->tkills; }
long *abuse_clisp_v_secrets(view *v) { return &v->secrets; }
long *abuse_clisp_v_tsecrets(view *v) { return &v->tsecrets; }
int *abuse_clisp_v_shift_right(view *v) { return &v->shift_right; }
int *abuse_clisp_v_shift_down(view *v) { return &v->shift_down; }
long *abuse_clisp_v_no_xleft(view *v) { return &v->no_xleft; }
long *abuse_clisp_v_no_ytop(view *v) { return &v->no_ytop; }
long *abuse_clisp_v_no_xright(view *v) { return &v->no_xright; }
long *abuse_clisp_v_no_ybottom(view *v) { return &v->no_ybottom; }
long *abuse_clisp_v_last_y(view *v) { return &v->last_y; }
long *abuse_clisp_v_cx1(view *v) { return &v->cx1; }
long *abuse_clisp_v_cy1(view *v) { return &v->cy1; }
long *abuse_clisp_v_cx2(view *v) { return &v->cx2; }
long *abuse_clisp_v_cy2(view *v) { return &v->cy2; }
short *abuse_clisp_v_ambient(view *v) { return &v->ambient; }
int *abuse_clisp_v_freeze_time(view *v) { return &v->freeze_time; }
int *abuse_clisp_v_draw_solid(view *v) { return &v->draw_solid; }
int *abuse_clisp_v_x_suggestion(view *v) { return &v->x_suggestion; }
int *abuse_clisp_v_y_suggestion(view *v) { return &v->y_suggestion; }
int *abuse_clisp_v_b1_suggestion(view *v) { return &v->b1_suggestion; }
int *abuse_clisp_v_b2_suggestion(view *v) { return &v->b2_suggestion; }
int *abuse_clisp_v_b3_suggestion(view *v) { return &v->b3_suggestion; }
int *abuse_clisp_v_pointer_x(view *v) { return &v->pointer_x; }
int *abuse_clisp_v_pointer_y(view *v) { return &v->pointer_y; }
int *abuse_clisp_v_player_number(view *v) { return &v->player_number; }
long *abuse_clisp_v_current_weapon(view *v) { return &v->current_weapon; }
view **abuse_clisp_v_next(view *v) { return &v->next; }
game_object **abuse_clisp_v_focus(view *v) { return &v->focus; }
long abuse_clisp_v_has_weapon(view *v, int w) { return v->has_weapon(w); }
long abuse_clisp_v_key_down(view *v, int k) { return v->key_down(k); }

// ---- light_source fields (light.hpp) ----
long *abuse_clisp_l_inner_radius(light_source *l) { return &l->inner_radius; }
long *abuse_clisp_l_outer_radius(light_source *l) { return &l->outer_radius; }
long *abuse_clisp_l_x(light_source *l) { return &l->x; }
long *abuse_clisp_l_y(light_source *l) { return &l->y; }
long *abuse_clisp_l_xshift(light_source *l) { return &l->xshift; }
long *abuse_clisp_l_yshift(light_source *l) { return &l->yshift; }

// ---- level (level.hpp) ----
char *abuse_clisp_lv_name(level *l) { return l->name(); }
long abuse_clisp_lv_foreground_width(level *l) { return l->foreground_width(); }
long abuse_clisp_lv_foreground_height(level *l) { return l->foreground_height(); }
long abuse_clisp_lv_background_width(level *l) { return l->background_width(); }
long abuse_clisp_lv_background_height(level *l) { return l->background_height(); }
void abuse_clisp_lv_put_fg(level *l, long x, long y, long t) { l->put_fg(x, y, t); }
long abuse_clisp_lv_get_fg(level *l, long x, long y) { return l->get_fg(x, y); }
void abuse_clisp_lv_put_bg(level *l, long x, long y, long t) { l->put_bg(x, y, t); }
long abuse_clisp_lv_get_bg(level *l, long x, long y) { return l->get_bg(x, y); }
long abuse_clisp_lv_tick_counter(level *l) { return l->tick_counter(); }
level *abuse_clisp_new_level(long w, long h, char *name) { return new level(w, h, name); }
void abuse_clisp_delete_level(level *l) { delete l; }

// ---- game, director, demo, event handler, image, font, palette, color filter, song, net ----
long *abuse_clisp_g_zoom(game *g) { return &g->zoom; }
view *abuse_clisp_g_first_view(game *g) { return g->first_view; }
long abuse_clisp_g_key_down(game *g, int k) { return g->key_down(k); }
void abuse_clisp_g_reset_keymap(game *g) { g->reset_keymap(); }
void abuse_clisp_g_set_delay(game *g, int on) { g->set_delay(on); }
void abuse_clisp_dir_set_text_region(director *d, int x1, int y1, int x2, int y2) { d->set_text_region(x1, y1, x2, y2); }
void abuse_clisp_dir_set_frame_speed(director *d, int v) { d->set_frame_speed(v); }
void abuse_clisp_dir_set_scroll_speed(director *d, int v) { d->set_scroll_speed(v); }
void abuse_clisp_dir_set_pan_speed(director *d, int v) { d->set_pan_speed(v); }
void abuse_clisp_dir_set_pan(director *d, int x, int y, int z) { d->set_pan(x, y, z); }
int abuse_clisp_demo_state(demo_manager *d) { return d->current_state(); }
int abuse_clisp_demo_normal() { return demo_manager::NORMAL; }
JCFont *abuse_clisp_eh_font(window_manager *e) { return e->font(); }
long abuse_clisp_eh_dark_color(window_manager *e) { return e->dark_color(); }
long abuse_clisp_eh_medium_color(window_manager *e) { return e->medium_color(); }
long abuse_clisp_eh_bright_color(window_manager *e) { return e->bright_color(); }
void abuse_clisp_eh_set_mouse_shape(window_manager *e, image *im, int x, int y) { e->set_mouse_shape(im, x, y); }
long abuse_clisp_img_width(image *im) { return im->width(); }
long abuse_clisp_img_height(image *im) { return im->height(); }
long abuse_clisp_font_width(JCFont *f) { return f->width(); }
long abuse_clisp_font_height(JCFont *f) { return f->height(); }
unsigned char *abuse_clisp_pal_addr(palette *p) { return (unsigned char *)p->addr(); }
void abuse_clisp_pal_delete(palette *p) { delete p; }
palette *abuse_clisp_new_palette(spec_entry *se, bFILE *fp) { return new palette(se, fp); }
long abuse_clisp_cf_lookup(color_filter *cf, int r, int g, int b) { return cf->lookup_color(r, g, b); }
void abuse_clisp_cf_delete(color_filter *cf) { delete cf; }
color_filter *abuse_clisp_new_color_filter(spec_entry *se, bFILE *fp) { return new color_filter(se, fp); }
song *abuse_clisp_new_song(char *fn) { return new song(fn); }
void abuse_clisp_delete_song(song *s) { delete s; }
spec_directory *abuse_clisp_new_spec_directory(bFILE *fp) { return new spec_directory(fp); }
void abuse_clisp_delete_spec_directory(spec_directory *sd) { delete sd; }
long abuse_clisp_bfile_open_failure(bFILE *fp) { return fp->open_failure(); }
void abuse_clisp_bfile_delete(bFILE *fp) { delete fp; }
time_marker *abuse_clisp_new_time_marker() { return new time_marker(); }
void abuse_clisp_delete_time_marker(time_marker *t) { delete t; }
event *abuse_clisp_new_event() { return new event(); }
void abuse_clisp_delete_event(event *e) { delete e; }
int abuse_clisp_net_state(net_configuration *n) { return n->state; }
int abuse_clisp_net_client() { return net_configuration::CLIENT; }
int abuse_clisp_net_server() { return net_configuration::SERVER; }
int abuse_clisp_net_kills(net_configuration *n) { return n->kills; }
void abuse_clisp_net_set_min_players(net_configuration *n, int v) { n->min_players = v; }
}
