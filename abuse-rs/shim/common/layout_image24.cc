#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "image24.hpp"

extern "C" const unsigned abuse_layout_image24[] = {
  sizeof(image24), offsetof(image24,w), offsetof(image24,h), offsetof(image24,data)};
