#include <stddef.h>
#define protected public
#include "console.hpp"

extern "C" const unsigned abuse_layout_console[] = {
  sizeof(console), offsetof(console,lastx), offsetof(console,lasty), offsetof(console,w), offsetof(console,h),
  offsetof(console,cx), offsetof(console,cy), offsetof(console,fnt), offsetof(console,screen),
  offsetof(console,con_win), offsetof(console,wm), offsetof(console,name)};
