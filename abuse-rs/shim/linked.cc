// linked.c: ctor/dtor stay in C++ (C1/C2, D1/D2 variants); logic is in Rust.
#include "linked.hpp"

extern "C" void abuse_linked_list_ctor(linked_list *self, linked_node *first);
extern "C" void abuse_linked_list_dtor(linked_list *self);

linked_list::linked_list(linked_node *first) { abuse_linked_list_ctor(this, first); }
linked_list::~linked_list() { abuse_linked_list_dtor(this); }
