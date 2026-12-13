// Layout table for the Rust mirror src/types/foretile.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#include "items.hpp"

extern "C" const unsigned abuse_layout_foretile[] = {
  sizeof(foretile), offsetof(foretile,im), offsetof(foretile,next), offsetof(foretile,damage),
  offsetof(foretile,ylevel), offsetof(foretile,points), offsetof(foretile,micro_image)};
