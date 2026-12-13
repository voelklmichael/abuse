#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "visobj.hpp"

extern "C" const unsigned abuse_layout_string_visual[] = {
  sizeof(string_visual), offsetof(string_visual,st), offsetof(string_visual,color), offsetof(string_visual,w), offsetof(string_visual,h)};
