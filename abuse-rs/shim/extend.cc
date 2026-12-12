// extend.c: ctor stays in C++ (C1/C2); logic is in Rust. default_simple is a static-init global,
// so its definition (and its ctor call) stays here as well.
#include "extend.hpp"

extern "C" void abuse_simple_object_ctor(simple_object *self);

simple_object::simple_object() { abuse_simple_object_ctor(this); }

simple_object default_simple;
