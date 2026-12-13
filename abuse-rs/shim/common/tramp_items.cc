// Trampolines for new/delete expressions in items.c whose classes stay in C++ (no logic).
#include "items.hpp"

extern "C" point_list *abuse_items_new_point_list(bFILE *fp) { return new point_list(fp); }
extern "C" boundary *abuse_items_new_boundary(bFILE *fp, char *er_name) { return new boundary(fp, er_name); }
extern "C" boundary *abuse_items_new_boundary_copy(boundary *p) { return new boundary(p); }
extern "C" palette *abuse_items_new_palette(bFILE *fp) { return new palette(fp); }
extern "C" void abuse_items_delete_image(image *im) { delete im; }
extern "C" void abuse_items_delete_palette(palette *p) { delete p; }
