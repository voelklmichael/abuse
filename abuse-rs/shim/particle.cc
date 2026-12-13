// particle.c: the classes' ctors/dtors (and the C++ new/delete of them) stay in C++; logic is in ports/particle.rs.
#include "macs.hpp"
#include "particle.hpp"
#include "view.hpp"

extern "C" void abuse_part_frame_init(part_frame *f, bFILE *fp);
extern "C" void abuse_part_frame_fini(part_frame *f);
extern "C" void abuse_part_sequence_init(part_sequence *s, void *args);

part_frame::part_frame(bFILE *fp) { abuse_part_frame_init(this, fp); }
part_frame::~part_frame() { abuse_part_frame_fini(this); }
part_sequence::part_sequence(void *args) { abuse_part_sequence_init(this, args); }

extern "C" part_sequence *abuse_new_part_sequence(void *args) { return new part_sequence(args); }
extern "C" void abuse_delete_part_sequence(part_sequence *s) { delete s; }
extern "C" part_animation *abuse_new_part_animation(part_sequence *s, long x, long y, int dir)
{ return new part_animation(s, x, y, dir, NULL); }
extern "C" void abuse_delete_part_animation(part_animation *p) { delete p; }

// view members/methods used by draw_panims (view.c)
extern "C" long abuse_view_xoff(view *v) { return v->xoff(); }
extern "C" long abuse_view_yoff(view *v) { return v->yoff(); }
extern "C" long abuse_view_cx1(view *v) { return v->cx1; }
extern "C" long abuse_view_cy1(view *v) { return v->cy1; }
