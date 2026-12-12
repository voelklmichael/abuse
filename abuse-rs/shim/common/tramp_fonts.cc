#include "fonts.hpp"

extern "C" trans_image *abuse_new_trans_image(image *im, char *name) { return new trans_image(im, name); }
extern "C" void abuse_delete_trans_image(trans_image *t) { delete t; }
