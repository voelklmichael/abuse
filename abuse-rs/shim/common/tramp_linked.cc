#include "linked.hpp"

extern "C" int abuse_linked_node_compare(linked_node *p, void *n1, int field) { return p->compare(n1, field); }
extern "C" void abuse_linked_node_delete(linked_node *p) { delete p; }
