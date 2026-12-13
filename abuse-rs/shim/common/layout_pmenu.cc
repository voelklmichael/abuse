#include <stddef.h>
#define class struct   // pmenu: all members are private by default
#include "pmenu.hpp"

extern "C" const unsigned abuse_layout_pmenu[] = {
  sizeof(pmenu), offsetof(pmenu,wm), offsetof(pmenu,bar), offsetof(pmenu,top), offsetof(pmenu,active)};
