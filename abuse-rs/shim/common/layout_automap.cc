#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // automap's members are private by default
#include "automap.hpp"

extern "C" const unsigned abuse_layout_automap[] = {
  sizeof(automap), offsetof(automap,automap_window), offsetof(automap,cur_lev), offsetof(automap,tick),
  offsetof(automap,w), offsetof(automap,h), offsetof(automap,old_dx), offsetof(automap,old_dy)};
