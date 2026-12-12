#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "filter.hpp"

extern "C" const unsigned abuse_layout_filter[] = {
  sizeof(filter), offsetof(filter,fdat), offsetof(filter,nc)};
extern "C" const unsigned abuse_layout_color_filter[] = {
  sizeof(color_filter), offsetof(color_filter,color_table)};
