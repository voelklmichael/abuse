// C++ shim for dev.c (PLAN.md step 4.2). The logic is in ports/dev.rs. What stays here is only `new dev_term`:
// dev_term's constructor is inline in dev.hpp and its vtable comes from the virtual execute (dev.c), so the C++
// `new` expression stays in C++. The other `new`/`delete` expressions of dev.c are written in ports/dev.rs.
#include "dev.hpp"

extern "C" {
void *abuse_dev_new_term(int w, int h, dev_controll *d) { return new dev_term(w, h, d); }
}
