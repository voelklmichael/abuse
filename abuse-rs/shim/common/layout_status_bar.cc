#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // status_bar's members (and helpers) are private by default
#include "sbar.hpp"

extern "C" const unsigned abuse_layout_status_bar[] = {
  sizeof(status_bar), offsetof(status_bar,v), offsetof(status_bar,need_rf), offsetof(status_bar,changed_cursor),
  offsetof(status_bar,icon_in_selection), offsetof(status_bar,currently_selected_weapon), offsetof(status_bar,bweap),
  offsetof(status_bar,dweap), offsetof(status_bar,sbar), offsetof(status_bar,sbar_select),
  offsetof(status_bar,sbar_numpad), offsetof(status_bar,bnum)};
