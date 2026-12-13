#include <stddef.h>
#define class struct
#include "property.hpp"
#undef class

extern "C" const unsigned abuse_layout_property_manager[] = {
  sizeof(property_manager), offsetof(property_manager,first)};
