// morpher.c: `delete` of an image goes through its virtual destructor; Rust calls this.
#include "image.hpp"

extern "C" void abuse_morpher_delete_image(image *i) { delete i; }
