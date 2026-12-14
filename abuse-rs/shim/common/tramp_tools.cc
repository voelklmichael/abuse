#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "tools.hpp"

extern "C" void abuse_tools_delete_palette(palette *p) { delete p; }
extern "C" void *abuse_tools_tail(tool_picker *t) { return &t->map; }
extern "C" void abuse_tools_delete_filter(filter *f) { delete f; }
extern "C" void abuse_tools_delete_visual(visual_object *v) { delete v; }
extern "C" filter *abuse_tools_new_filter(palette *a, palette *b) { return new filter(a, b); }
extern "C" int abuse_tools_vis_width(visual_object *v, window_manager *wm) { return v->width(wm); }
extern "C" int abuse_tools_vis_height(visual_object *v, window_manager *wm) { return v->height(wm); }
extern "C" void abuse_tools_vis_draw(visual_object *v, image *s, int x, int y, window_manager *wm, filter *f) { v->draw(s, x, y, wm, f); }

// layout of the tail members of tool_picker, relative to &map
extern "C" const unsigned abuse_layout_tool_picker[] = {
  offsetof(tool_picker,old_pal) + sizeof(palette *) - offsetof(tool_picker,map),
  0,
  offsetof(tool_picker,icons) - offsetof(tool_picker,map),
  offsetof(tool_picker,ids) - offsetof(tool_picker,map),
  offsetof(tool_picker,total_icons) - offsetof(tool_picker,map),
  offsetof(tool_picker,iw) - offsetof(tool_picker,map),
  offsetof(tool_picker,ih) - offsetof(tool_picker,map),
  offsetof(tool_picker,old_pal) - offsetof(tool_picker,map)};

// tool_picker::note_new_current: `wm->push_event(new event(id, NULL))`
extern "C" void abuse_tools_push_id_event(window_manager *wm, int id) { wm->push_event(new event(id, NULL)); }
