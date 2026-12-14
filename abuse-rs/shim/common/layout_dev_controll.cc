// Layout table for the Rust mirror src/types/dev_controll.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#define class struct   // dev_controll's members are private by default; offsetof needs them named
#include "dev.hpp"

extern "C" const unsigned abuse_layout_dev_controll[] = {
  sizeof(dev_controll), offsetof(dev_controll,edit_object), offsetof(dev_controll,selected_object),
  offsetof(dev_controll,ai_object), offsetof(dev_controll,search_object), offsetof(dev_controll,link_object),
  offsetof(dev_controll,edit_light), offsetof(dev_controll,selected_light), offsetof(dev_controll,pal_wins),
  offsetof(dev_controll,pwin_list), offsetof(dev_controll,total_pals), offsetof(dev_controll,state),
  offsetof(dev_controll,area_x1), offsetof(dev_controll,area_y1), offsetof(dev_controll,area_x2),
  offsetof(dev_controll,area_y2), offsetof(dev_controll,current_area), offsetof(dev_controll,last_area_click),
  offsetof(dev_controll,backw), offsetof(dev_controll,forew), offsetof(dev_controll,commandw),
  offsetof(dev_controll,modew), offsetof(dev_controll,omenu), offsetof(dev_controll,oedit),
  offsetof(dev_controll,ledit), offsetof(dev_controll,music_window), offsetof(dev_controll,pmenu),
  offsetof(dev_controll,show_menu), offsetof(dev_controll,lightw), offsetof(dev_controll,aiw),
  offsetof(dev_controll,ambw), offsetof(dev_controll,tbw), offsetof(dev_controll,area_win),
  offsetof(dev_controll,search_window), offsetof(dev_controll,memprof), offsetof(dev_controll,fg_w),
  offsetof(dev_controll,bg_w), offsetof(dev_controll,fg_scale), offsetof(dev_controll,bg_scale),
  offsetof(dev_controll,yellow)};
