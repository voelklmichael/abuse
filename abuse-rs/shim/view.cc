// Forwarders: the ctor and dtor of class view stay in C++ (g++ emits the C1/C2/D1/D2 variants); the
// logic is in ports/view.rs. Everything else in view.c is ported as free `_ZN4view...` symbols.
#include "view.hpp"

extern "C" {
void abuse_view_ctor(view *v, game_object *Focus, view *Next, int number);
void abuse_view_dtor(view *v);
}

view::view(game_object *Focus, view *Next, int number) { abuse_view_ctor(this, Focus, Next, number); }
view::~view() { abuse_view_dtor(this); }
