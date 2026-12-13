// text_gui.c: p_ref (lisp_gc.hpp) is an RAII push/pop on l_ptr_stack; Rust calls these explicitly.
#include "macs.hpp"
#include "lisp.hpp"
#include "lisp_gc.hpp"

extern "C" void abuse_text_gui_pref_push(void **ref) { l_ptr_stack.push(ref); }
extern "C" void abuse_text_gui_pref_pop() { l_ptr_stack.pop(1); }
