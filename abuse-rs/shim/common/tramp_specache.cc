#include "specache.hpp"

// C++ `new spec_directory(fp)` for specache.c (the ctor itself stays in shim/specs.cc).
// bFILE open_failure()/delete are shared with tramp_specs.cc.
extern "C" spec_directory *abuse_specache_new_sd(bFILE *fp) { return new spec_directory(fp); }
