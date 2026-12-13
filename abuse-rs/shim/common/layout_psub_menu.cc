#include <stddef.h>
#define class struct   // psub_menu: all members are private by default
#include "pmenu.hpp"

extern "C" const unsigned abuse_layout_psub_menu[] = {
  sizeof(psub_menu), offsetof(psub_menu,first), offsetof(psub_menu,next), offsetof(psub_menu,active),
  offsetof(psub_menu,wm), offsetof(psub_menu,win)};
