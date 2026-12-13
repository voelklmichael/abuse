// C++ calls that ports/chars.rs makes: new/delete of C++ classes that stay in C++ (sequence,
// named_field), cash.reg for the logo, game_object::lvars, and the l_ptr_stack that p_ref pushes.
#include "chars.hpp"
#include "objects.hpp"
#include "cache.hpp"
#include "lisp_gc.hpp"

extern "C" {
void *abuse_chars_new_sequence(char *fn, void *e) { return new sequence(fn, e, NULL); }
void abuse_chars_delete_sequence(sequence *s) { delete s; }
void *abuse_chars_new_named_field(char *real, char *fake) { return new named_field(real, fake); }
void abuse_chars_delete_named_field(named_field *f) { delete f; }
long abuse_chars_reg_logo(char *fn, char *o) { return cash.reg(fn, o, SPEC_IMAGE, 1); }
long *abuse_chars_obj_lvars(game_object *o) { return o->lvars; }
void abuse_chars_push_ref(void **r) { l_ptr_stack.push(r); }
void abuse_chars_pop_ref() { l_ptr_stack.pop(1); }
}
