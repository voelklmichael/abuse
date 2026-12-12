#include "visobj.hpp"

extern "C" JCFont *abuse_wm_font(window_manager *wm) { return wm->font(); }
extern "C" int abuse_font_width(JCFont *f) { return f->width(); }
extern "C" int abuse_font_height(JCFont *f) { return f->height(); }
extern "C" int abuse_filter_get_mapping(filter *f, int color) { return f->get_mapping(color); }
