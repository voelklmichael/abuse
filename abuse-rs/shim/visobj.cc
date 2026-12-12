// visobj.c: vtables/ctor stay in C++; logic is in Rust (ports/visobj.rs).
#include "visobj.hpp"

extern "C" void abuse_visobj_image_draw(image_visual *t, image *screen, int x, int y, window_manager *wm, filter *f);
extern "C" void abuse_visobj_string_ctor(string_visual *t, char *string, int Color);
extern "C" int abuse_visobj_string_width(string_visual *t, window_manager *wm);
extern "C" int abuse_visobj_string_height(string_visual *t, window_manager *wm);
extern "C" void abuse_visobj_string_draw(string_visual *t, image *screen, int x, int y, window_manager *wm, filter *f);

void image_visual::draw(image *screen, int x, int y, window_manager *wm, filter *f)
{ abuse_visobj_image_draw(this, screen, x, y, wm, f); }
string_visual::string_visual(char *string, int Color) { abuse_visobj_string_ctor(this, string, Color); }
int string_visual::width(window_manager *wm) { return abuse_visobj_string_width(this, wm); }
int string_visual::height(window_manager *wm) { return abuse_visobj_string_height(this, wm); }
void string_visual::draw(image *screen, int x, int y, window_manager *wm, filter *f)
{ abuse_visobj_string_draw(this, screen, x, y, wm, f); }
