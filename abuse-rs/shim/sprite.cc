// Forwarders: sprite ctor/dtor/vtable stay in C++; logic is in ports/sprite.rs.
#include "sprite.hpp"

extern "C" void abuse_sprite_ctor(sprite *s, image *Screen, image *Visual, int X, int Y);
extern "C" void abuse_sprite_dtor(sprite *s);

sprite::sprite(image *Screen, image *Visual, int X, int Y) { abuse_sprite_ctor(this, Screen, Visual, X, Y); }
sprite::~sprite() { abuse_sprite_dtor(this); }
