#include <stddef.h>
#define class struct   // pmenu_item: hotkey is private by default
#include "pmenu.hpp"

extern "C" const unsigned abuse_layout_pmenu_item[] = {
  sizeof(pmenu_item), offsetof(pmenu_item,hotkey), offsetof(pmenu_item,n), offsetof(pmenu_item,on_off),
  offsetof(pmenu_item,sub), offsetof(pmenu_item,id), offsetof(pmenu_item,xp), offsetof(pmenu_item,next)};
