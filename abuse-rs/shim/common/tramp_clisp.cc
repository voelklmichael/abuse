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
light_source *abuse_clisp_o_get_light(game_object *o, int i) { return o->get_light(i); }
long abuse_clisp_jrandom(long x) { return jrandom(x); }
character_type *abuse_clisp_new_character_type(void *args, void *sym) { return new character_type(args, sym); }

// ---- view fields and inline members (view.hpp) ----

// ---- light_source fields (light.hpp) ----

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
void abuse_clisp_g_reset_keymap(game *g) { g->reset_keymap(); }
void abuse_clisp_g_set_delay(game *g, int on) { g->set_delay(on); }
void abuse_clisp_dir_set_text_region(director *d, int x1, int y1, int x2, int y2) { d->set_text_region(x1, y1, x2, y2); }
void abuse_clisp_dir_set_frame_speed(director *d, int v) { d->set_frame_speed(v); }
void abuse_clisp_dir_set_scroll_speed(director *d, int v) { d->set_scroll_speed(v); }
void abuse_clisp_dir_set_pan_speed(director *d, int v) { d->set_pan_speed(v); }
void abuse_clisp_dir_set_pan(director *d, int x, int y, int z) { d->set_pan(x, y, z); }
int abuse_clisp_demo_state(demo_manager *d) { return d->current_state(); }
int abuse_clisp_demo_normal() { return demo_manager::NORMAL; }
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
}
