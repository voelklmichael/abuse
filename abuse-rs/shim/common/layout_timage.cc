#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "timage.hpp"

extern "C" const unsigned abuse_layout_trans_image[] = {
  sizeof(trans_image), offsetof(trans_image,data), offsetof(trans_image,w), offsetof(trans_image,h)};
