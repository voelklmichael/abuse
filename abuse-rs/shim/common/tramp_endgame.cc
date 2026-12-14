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
void abuse_endgame_eh_push_show_sell() { eh->push_event(new event(ID_SHOW_SELL, NULL)); }
// p_ref(void *&ref) / ~p_ref(): endgame.c keeps the p_ref object on the stack; Rust does the same ctor/dtor pair
}
