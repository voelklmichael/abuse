#include <stddef.h>
#include "jwindow.hpp"

extern "C" const unsigned abuse_layout_jwindow[] = {
  sizeof(jwindow), offsetof(jwindow,property), offsetof(jwindow,next), offsetof(jwindow,name), offsetof(jwindow,x),
  offsetof(jwindow,y), offsetof(jwindow,l), offsetof(jwindow,h), offsetof(jwindow,backg), offsetof(jwindow,screen),
  offsetof(jwindow,inm), offsetof(jwindow,local_info)};
