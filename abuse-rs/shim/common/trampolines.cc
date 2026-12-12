// C++ side of the Rust boundary (PLAN.md 3.2): trampolines for virtual calls
// Rust needs to make.  Always linked when any port is enabled; every
// trampoline is a one-liner and shrinks away in step 4.
#include "specs.hpp"

extern "C" int abuse_bfile_file_size(bFILE *f) { return f->file_size(); }
