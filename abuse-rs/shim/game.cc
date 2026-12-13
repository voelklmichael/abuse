// C++ shim for game.c. The port's functions are in ports/game.rs; this file keeps what must stay C++:
// game::game / game::~game (forwarders to Rust) and the C++ `new`/`delete` expressions and inline member
// calls that the port calls through abuse_game_* trampolines. No logic lives here beyond forwarding.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "game.hpp"
#include "dev.hpp"
#include "id.hpp"
#include "timing.hpp"
#include "cache.hpp"
#include "lisp.hpp"
#include "lisp_gc.hpp"
#include "demo.hpp"
#include "guistat.hpp"
#include "pmenu.hpp"
#include "chat.hpp"
#include "netcfg.hpp"
#include "nfserver.hpp"
#include "sbar.hpp"
#include "event.hpp"
#include "specs.hpp"
#include "level.hpp"
#include "view.hpp"
#include "jwindow.hpp"
#include "console.hpp"

extern "C" {
void abuse_game_ctor(game *g, int argc, char **argv);
void abuse_game_dtor(game *g);
}

game::game(int argc, char **argv) { abuse_game_ctor(this, argc, argv); }
game::~game() { abuse_game_dtor(this); }

extern "C" {

// base (nfserver.hpp: base_memory_struct *base)
void *abuse_game_base_join_list() { return (void *)base->join_list; }
void abuse_game_base_packet_reset() { base->packet.packet_reset(); }
void abuse_game_base_set_current_tick(unsigned char v) { base->current_tick = v; }
void abuse_game_base_set_input_state(int v) { base->input_state = v; }
void abuse_game_base_set_mem_lock(int v) { base->mem_lock = v; }
void abuse_game_base_write_byte(unsigned char v) { base->packet.write_byte(v); }
void abuse_game_base_write_short(short v) { base->packet.write_short(v); }
int abuse_game_net_state() { return main_net_cfg->state; }

// bFILE / jFILE
void *abuse_game_new_jfile(char *name, char *mode) { return new jFILE(name, mode); }
void abuse_game_delete_bfile(void *fp) { delete (bFILE *)fp; }
int abuse_game_bfile_open_failure(void *fp) { return ((bFILE *)fp)->open_failure(); }

// cache (cash is one global object)
int abuse_game_cash_in_use() { return cash.in_use(); }
int abuse_game_cash_prof_is_on() { return cash.prof_is_on(); }

// chat / dev / demo
int abuse_game_chat_event(event *ev) { return chat->chat_event(*ev); }
void abuse_game_chat_toggle() { chat->toggle(); }
int abuse_game_dev_cont_tbw() { return dev_cont->tbw != NULL; }
int abuse_game_demo_state() { return demo_man.state; }
int abuse_game_demo_current_state() { return demo_man.current_state(); }

// lisp user / pointer stacks (lisp_gc.cc)
void abuse_game_l_user_stack_push(void *p) { l_user_stack.push(p); }
void abuse_game_l_user_stack_pop(int n) { l_user_stack.pop(n); }
void abuse_game_l_user_stack_clean_up() { l_user_stack.clean_up(); }
void abuse_game_l_ptr_stack_clean_up() { l_ptr_stack.clean_up(); }

// `new` expressions
void *abuse_game_new_button(int x, int y, int id, char *name, void *next) { return new button(x, y, id, name, (ifield *)next); }
void *abuse_game_new_info_field(int x, int y, int id, char *text, void *next) { return new info_field(x, y, id, text, (ifield *)next); }
JCFont *abuse_game_new_jcfont(image *im) { return new JCFont(im); }
image *abuse_game_new_image_size(int w, int h) { return new image(w, h); }
image *abuse_game_new_image_entry(void *e, void *fp) { return new image((spec_entry *)e, (bFILE *)fp); }
palette *abuse_game_new_palette_entry(void *e, void *fp) { return new palette((spec_entry *)e, (bFILE *)fp); }
level *abuse_game_new_level_name(int w, int h, char *name) { return new level(w, h, name); }
level *abuse_game_new_level_sd(void *sd, void *fp, char *name) { return new level((spec_directory *)sd, (bFILE *)fp, name); }
void *abuse_game_new_song(char *name) { return new song(name); }
time_marker *abuse_game_new_time_marker() { return new time_marker; }
view *abuse_game_new_view(void *focus, view *next, int lock) { return new view((game_object *)focus, next, lock); }

// `delete` expressions
void abuse_game_delete_character_type(void *t) { delete (character_type *)t; }
void abuse_game_delete_color_filter(void *p) { delete (color_filter *)p; }
void abuse_game_delete_game_object(void *o) { delete (game_object *)o; }
void abuse_game_delete_image(image *p) { delete p; }
void abuse_game_delete_jfont(JCFont *p) { delete p; }
void abuse_game_delete_level(level *l) { delete l; }
void abuse_game_delete_net_config(void *p) { delete (net_configuration *)p; }
void abuse_game_delete_palette(palette *p) { delete p; }
void abuse_game_delete_song(void *p) { delete (song *)p; }
void abuse_game_delete_time_marker(time_marker *p) { delete p; }
void abuse_game_delete_view(view *v) { delete v; }
void abuse_game_delete_window_manager(window_manager *p) { delete p; }
void abuse_game_delete_chat(void *p) { delete (chat_console *)p; }
void abuse_game_delete_dev_term(void *p) { delete (dev_term *)p; }
// dev_console is a dev_term: C++ converts it to its console base (offset 4), so Rust gets the base pointer here
void *abuse_game_dev_console_base() { return (console *)dev_console; }
void abuse_game_delete_crc(void *p) { delete (crc_manager *)p; }
void abuse_game_delete_dev_controll(void *p) { delete (dev_controll *)p; }
void abuse_game_delete_pmenu(void *p) { delete (pmenu *)p; }
void abuse_game_delete_stat_man(void *p) { delete (status_manager *)p; }

// inline member calls
void abuse_game_game_object_set_controller_null(void *o) { ((game_object *)o)->set_controller(NULL); }
void abuse_game_gui_status_set_title(void *g, char *title) { ((gui_status_manager *)g)->set_window_title(title); }
int abuse_game_has_mouse(window_manager *wm) { return wm->has_mouse(); }
void abuse_game_level_mark_seen(level *l, int x, int y) { l->mark_seen(x, y); }
unsigned short abuse_game_level_get_fg(level *l, int x, int y) { return l->get_fg(x, y); }
unsigned short abuse_game_level_get_bg(level *l, int x, int y) { return l->get_bg(x, y); }
void abuse_game_level_put_fg(level *l, int x, int y, unsigned short t) { l->put_fg(x, y, t); }
void abuse_game_level_put_bg(level *l, int x, int y, unsigned short t) { l->put_bg(x, y, t); }
unsigned long abuse_game_level_tick_counter(level *l) { return l->tick_counter(); }
unsigned short *abuse_game_level_get_fgline(level *l, int y) { return l->get_fgline(y); }
unsigned short *abuse_game_level_get_bgline(level *l, int y) { return l->get_bgline(y); }
void abuse_game_scene_set_abort(int v) { scene_director.set_abort(v); }
void abuse_game_set_mouse_shape(window_manager *wm, image *im, int x, int y) { wm->set_mouse_shape(im, x, y); }
void abuse_game_event_init(event *ev) { ::new (ev) event(); }

// more `new`/`delete` expressions used by ports/game.rs
game *abuse_game_new_game(int argc, char **argv) { return new game(argc, argv); }
void abuse_game_delete_game(game *g) { delete g; }
void *abuse_game_new_dev_controll() { return new dev_controll; }
void *abuse_game_new_text_status_manager() { return new text_status_manager; }
void *abuse_game_new_gui_status_manager(window_manager *wm) { return new gui_status_manager(wm); }
void *abuse_game_new_chat_console(window_manager *wm, JCFont *font, int a, int b) { return new chat_console(wm, font, a, b); }
window_manager *abuse_game_new_window_manager(image *screen, palette *p, int bright, int med, int dark, JCFont *font) { return new window_manager(screen, p, bright, med, dark, font); }
void abuse_game_push_new_event(window_manager *wm, int id, void *data) { wm->push_event(new event(id, (char *)data)); }

}
