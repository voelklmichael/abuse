// video.c: trampolines for the C++ `new` and `delete` expressions of video.c (logic stays in ports/video.rs).
#include "video.hpp"
#include "palette.hpp"

extern "C" {
image *abuse_video_new_screen(unsigned int w, unsigned int h) { return new image(w, h, NULL, 2); }
void abuse_video_delete_image(image *im) { delete im; }
void abuse_video_delete_palette(palette *p) { delete p; }
void abuse_video_delete_dirty(dirty_rect *q) { delete q; }
}
