// C++ shim for chars.c: the ctor (C1 and C2) and dtor (D1 and D2) stay in C++; their bodies are
// abuse_chars_ctor / abuse_chars_dtor in ports/chars.rs. The other methods are exported from Rust.
#include "chars.hpp"

extern "C" void abuse_chars_ctor(character_type *t, void *args, void *name);
extern "C" void abuse_chars_dtor(character_type *t);

character_type::character_type(void *args, void *name) { abuse_chars_ctor(this, args, name); }
character_type::~character_type() { abuse_chars_dtor(this); }
