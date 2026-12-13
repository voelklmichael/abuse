// lisp_gc.c: the GC stacks are grow_stack globals whose constructors (jmalloc) ran as C++ static
// initialisers. The Rust side owns the globals; this forwards the construction to Rust at the same point.
#include "macs.hpp"

extern "C" void abuse_lisp_gc_init_stacks();

static struct abuse_lisp_gc_static_init {
  abuse_lisp_gc_static_init() { abuse_lisp_gc_init_stacks(); }
} abuse_lisp_gc_static_init_obj;
