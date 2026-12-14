// Layout table for src/types/light_source.rs (light.hpp).
#include <stddef.h>
#include "light.hpp"

extern "C" const unsigned abuse_layout_light_source[] = {
  sizeof(light_source), offsetof(light_source,type), offsetof(light_source,x), offsetof(light_source,xshift),
  offsetof(light_source,y), offsetof(light_source,yshift), offsetof(light_source,outer_radius),
  offsetof(light_source,mul_div), offsetof(light_source,inner_radius), offsetof(light_source,x1),
  offsetof(light_source,y1), offsetof(light_source,x2), offsetof(light_source,y2),
  offsetof(light_source,known), offsetof(light_source,next)};
