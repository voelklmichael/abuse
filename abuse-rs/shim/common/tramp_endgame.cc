// Accessor trampolines for endgame.c: the event handler (eh) calls, which are inline in the C++ headers or
// go through window_manager, the l_ptr_stack push/pop behind p_ref, and the `new event` of share_end.
// Each one is the C++ expression of endgame.c, unchanged.
#include <stddef.h>
#include "game.hpp"
#include "id.hpp"
#include "jwindow.hpp"
#include "event.hpp"
#include "lisp_gc.hpp"

extern "C" {
int abuse_endgame_eh_event_waiting() { return eh->event_waiting(); }
void abuse_endgame_eh_get_event(event *ev) { eh->get_event(*ev); }
void abuse_endgame_eh_flush_screen() { eh->flush_screen(); }
void abuse_endgame_eh_set_mouse_shape(image *im, int centerx, int centery) { eh->set_mouse_shape(im, centerx, centery); }
JCFont *abuse_endgame_eh_font() { return eh->font(); }
int abuse_endgame_eh_bright_color() { return eh->bright_color(); }
void abuse_endgame_eh_push_show_sell() { eh->push_event(new event(ID_SHOW_SELL, NULL)); }
int abuse_endgame_font_height(JCFont *f) { return f->height(); }
// p_ref(void *&ref) / ~p_ref(): endgame.c keeps the p_ref object on the stack; Rust does the same ctor/dtor pair
void abuse_endgame_pref_push(void **ref) { l_ptr_stack.push(ref); }
void abuse_endgame_pref_pop() { l_ptr_stack.pop(1); }
}
