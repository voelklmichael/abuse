#include <stddef.h>
#include <stdio.h>
#define class struct
#include "timing.hpp"

extern "C" const unsigned abuse_layout_time_marker[] = {
  sizeof(time_marker), offsetof(time_marker,seconds), offsetof(time_marker,micro_seconds)};
