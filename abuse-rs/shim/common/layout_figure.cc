// Layout table for the Rust mirror src/types/figure.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#define class struct
#include "items.hpp"

extern "C" const unsigned abuse_layout_figure[] = {
  sizeof(figure), offsetof(figure,forward), offsetof(figure,backward), offsetof(figure,xcfg),
  offsetof(figure,advance), offsetof(figure,hit), offsetof(figure,f_damage), offsetof(figure,b_damage)};
