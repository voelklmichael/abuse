// morpher.c: `delete` of these objects runs their real C++ destructors (image: virtual, jfree(data),
// jfree(movers)); Rust calls these instead of operator delete.
#include "image.hpp"
#include "timage.hpp"
#include "supmorph.hpp"

extern "C" void abuse_morpher_delete_image(image *i) { delete i; }
extern "C" void abuse_morpher_delete_trans_image(trans_image *t) { delete t; }
extern "C" void abuse_morpher_delete_super_morph(super_morph *s) { delete s; }

// morph_char::~morph_char() { if (mor) delete mor; } (the C++ destructor of smorph_player runs here)
extern "C" void abuse_morpher_delete_smorph_player(smorph_player *p) { delete p; }
