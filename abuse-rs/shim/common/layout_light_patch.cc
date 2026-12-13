// Layout table for src/types/light_patch.rs (light.hpp).
#include <stddef.h>
#include "light.hpp"

extern "C" const unsigned abuse_layout_light_patch[] = {
  sizeof(light_patch), offsetof(light_patch,total), offsetof(light_patch,x1), offsetof(light_patch,y1),
  offsetof(light_patch,x2), offsetof(light_patch,y2), offsetof(light_patch,lights), offsetof(light_patch,next)};
