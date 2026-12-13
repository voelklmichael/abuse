// tools.c: ctor/dtor/vtable of tool_picker stay in C++; logic is in ports/tools.rs.
#include "tools.hpp"

extern "C" void abuse_tools_ctor(tool_picker *t, visual_object **Icons, int *Ids, int total_ic,
                                 palette *icon_palette, palette *pal, window_manager *wm);
extern "C" void abuse_tools_dtor(tool_picker *t);
extern "C" void abuse_tools_draw_item(tool_picker *t, window_manager *wm, image *screen, int x, int y, int num, int active);

tool_picker::~tool_picker() { abuse_tools_dtor(this); }

tool_picker::tool_picker(int X, int Y, int ID, int show_h, visual_object **Icons, int *Ids, int total_ic,
                         palette *icon_palette, palette *pal, window_manager *wm, ifield *Next) :
  spicker(X,Y,ID,show_h,1,1,0,Next)
{ abuse_tools_ctor(this, Icons, Ids, total_ic, icon_palette, pal, wm); }

void tool_picker::draw_item(window_manager *wm, image *screen, int x, int y, int num, int active)
{ abuse_tools_draw_item(this, wm, screen, x, y, num, active); }
