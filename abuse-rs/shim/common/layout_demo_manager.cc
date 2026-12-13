#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // demo_manager's members are private by default; offsetof needs them named
#include "demo.hpp"

extern "C" const unsigned abuse_layout_demo_manager[] = {
  sizeof(demo_manager), offsetof(demo_manager,initial_difficulty), offsetof(demo_manager,record_file),
  offsetof(demo_manager,skip_next), offsetof(demo_manager,state)};
