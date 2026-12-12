#include "image.hpp"

extern "C" image *abuse_image_new_wh(short w, short h) { return new image(w, h); }
