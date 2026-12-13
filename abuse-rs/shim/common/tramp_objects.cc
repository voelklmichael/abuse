// Trampolines for objects.c: l_ptr_stack push/pop (p_ref and grow_stack<void*> are inline), and the
// profiling bookkeeping, which is a float (x87) computation: `profile_add_time(otype, now.diff_time(prof1))`
// is kept as the literal C++ expression so the double -> float conversion happens exactly as in g++.
#include "objects.hpp"
#include "lisp_gc.hpp"
#include "profile.hpp"
#include "timing.hpp"

extern "C" {
void abuse_objects_ptr_push(void **ref) { l_ptr_stack.push(ref); }
void abuse_objects_ptr_pop(long n) { l_ptr_stack.pop(n); }

time_marker *abuse_objects_prof_begin() { return new time_marker; }
// `time_marker now; profile_add_time(this->otype, now.diff_time(prof1)); delete prof1;`
void abuse_objects_prof_end_obj(game_object *o, time_marker *prof1)
{
  time_marker now;
  profile_add_time(o->otype, now.diff_time(prof1));
  delete prof1;
}
// same, with the `type` parameter (create())
void abuse_objects_prof_end_type(int type, time_marker *prof1)
{
  time_marker now;
  profile_add_time(type, now.diff_time(prof1));
  delete prof1;
}
}
