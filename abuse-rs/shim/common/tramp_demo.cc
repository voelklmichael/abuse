// Trampolines for demo.c (abuse-rs/src/ports/demo.rs). Each one is the C++ expression that demo.c
// applies to an object whose member is inline in a header or virtual (no symbol to call from Rust):
// net_packet (base->packet), bFILE::open_failure/dtor (virtual), level::name (inline), game::reset_keymap
// (inline), view focus->set_aistate (inline), window_manager::event_waiting/set_mouse_position/push_event
// (inline wrappers over the event_handler), and the `new event` of set_state. No logic beyond demo.c's.
#include <stddef.h>
#include "specs.hpp"
#include "level.hpp"
#include "view.hpp"
#include "game.hpp"
#include "netface.hpp"
#include "jwindow.hpp"
#include "event.hpp"
#include "id.hpp"

extern base_memory_struct *base;   // nfserver.hpp

extern "C" {
int abuse_demo_bfile_open_failure(bFILE *f) { return f->open_failure(); }
void abuse_demo_bfile_delete(bFILE *f) { delete f; }
const char *abuse_demo_level_name(level *lev) { return lev->name(); }
void abuse_demo_level_delete(level *lev) { delete lev; }
void abuse_demo_pk_reset() { base->packet.packet_reset(); }
void abuse_demo_pk_write_byte(unsigned char x) { base->packet.write_byte(x); }
void abuse_demo_pk_write_short(unsigned short x) { base->packet.write_short(x); }
unsigned char *abuse_demo_pk_data() { return base->packet.packet_data(); }
int abuse_demo_pk_size() { return base->packet.packet_size(); }
void abuse_demo_set_mouse_position(int x, int y) { eh->set_mouse_position(x, y); }
int abuse_demo_wm_event_waiting(window_manager *wm) { return wm->event_waiting(); }
void abuse_demo_push_null_event() { eh->push_event(new event(ID_NULL, NULL)); }
void abuse_demo_focus_set_aistate0(view *v) { v->focus->set_aistate(0); }
void abuse_demo_reset_keymap() { the_game->reset_keymap(); }
void abuse_demo_set_input_processing() { base->input_state = INPUT_PROCESSING; }
}
