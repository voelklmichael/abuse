#include "image.hpp"

extern "C" dirty_rect *abuse_new_dirty_rect(short x1, short y1, short x2, short y2) { return new dirty_rect(x1, y1, x2, y2); }
extern "C" image_descriptor *abuse_new_image_descriptor(short l, short h, int keep, int stat) { return new image_descriptor(l, h, keep, stat); }
extern "C" void abuse_delete_image_descriptor(image_descriptor *d) { delete d; }
