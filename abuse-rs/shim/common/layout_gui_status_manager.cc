#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "guistat.hpp"

extern "C" const unsigned abuse_layout_gui_status_manager[] = {
  sizeof(gui_status_manager), offsetof(gui_status_manager,wm), offsetof(gui_status_manager,title),
  offsetof(gui_status_manager,last_perc), offsetof(gui_status_manager,first)};
