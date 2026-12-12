// Layout tables for the Rust mirrors in src/types/*.rs (checked at startup, see src/layout.rs).
// One table per mirrored class: {sizeof, offsetof(field)...}, same field order as the Rust side.
#define private public
#define protected public
#include <stddef.h>
#include "specs.hpp"

extern "C" const unsigned abuse_layout_bfile[] = {
  sizeof(bFILE), offsetof(bFILE,rbuf), offsetof(bFILE,wbuf), offsetof(bFILE,rbuf_start),
  offsetof(bFILE,rbuf_end), offsetof(bFILE,rbuf_size), offsetof(bFILE,wbuf_end), offsetof(bFILE,wbuf_size)};
