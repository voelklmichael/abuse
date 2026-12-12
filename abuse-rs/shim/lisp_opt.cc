// lisp_opt.c uses p_ref (lisp_gc.hpp), whose push/pop are inline templates over l_ptr_stack.
// These forward to them so Rust can keep the same GC root registration.
#include "macs.hpp"
#include "lisp.hpp"
#include "lisp_gc.hpp"

extern "C" {
void abuse_lisp_opt_push(void **ref) { l_ptr_stack.push(ref); }
void abuse_lisp_opt_pop() { l_ptr_stack.pop(1); }
}
