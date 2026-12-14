#include <stddef.h>
#include <stdio.h>
#define class struct
#include "mouse.hpp"

extern "C" const unsigned abuse_layout_JCMouse[] = {
  sizeof(JCMouse), offsetof(JCMouse,here), offsetof(JCMouse,but), offsetof(JCMouse,sp), offsetof(JCMouse,screen),
  offsetof(JCMouse,lx), offsetof(JCMouse,ly), offsetof(JCMouse,lbut), offsetof(JCMouse,mx), offsetof(JCMouse,my),
  offsetof(JCMouse,cx), offsetof(JCMouse,cy)};
