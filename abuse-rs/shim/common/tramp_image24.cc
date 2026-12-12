#include "image.hpp"

extern "C" image *abuse_new_image(short w, short h) { return new image(w, h); }
