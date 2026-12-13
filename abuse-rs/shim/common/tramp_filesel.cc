// filesel.c: trampolines for the virtual calls that ports/filesel.rs makes (dynamic dispatch stays in C++).
#include "scroller.hpp"

extern "C" void abuse_filesel_varea(void *o, int *x1, int *y1, int *x2, int *y2, window_manager *wm)
{ ((scroller *)o)->area(*x1,*y1,*x2,*y2,wm); }
extern "C" void abuse_filesel_vdraw_first(void *o, image *screen, window_manager *wm) { ((scroller *)o)->draw_first(screen,wm); }
extern "C" int abuse_filesel_vitem_width(void *o, window_manager *wm) { return ((spicker *)o)->item_width(wm); }
extern "C" int abuse_filesel_vitem_height(void *o, window_manager *wm) { return ((spicker *)o)->item_height(wm); }
