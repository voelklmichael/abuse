// Layout table for the Rust mirror src/types/points.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#include "points.hpp"

extern "C" const unsigned abuse_layout_point_list[] = {
  sizeof(point_list), offsetof(point_list,tot), offsetof(point_list,data)};
