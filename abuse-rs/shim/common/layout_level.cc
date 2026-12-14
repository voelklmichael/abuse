#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // level's members are private by default; offsetof needs them named
#include "level.hpp"
#include "objects.hpp"

extern "C" const unsigned abuse_layout_area_controller[] = {
  sizeof(area_controller), offsetof(area_controller,x), offsetof(area_controller,y), offsetof(area_controller,w),
  offsetof(area_controller,h), offsetof(area_controller,active), offsetof(area_controller,ambient),
  offsetof(area_controller,view_xoff), offsetof(area_controller,view_yoff), offsetof(area_controller,ambient_speed),
  offsetof(area_controller,view_xoff_speed), offsetof(area_controller,view_yoff_speed), offsetof(area_controller,next)};

extern "C" const unsigned abuse_layout_level_go[] = {
  sizeof(game_object), offsetof(game_object,next), offsetof(game_object,next_active), offsetof(game_object,lvars)};

extern "C" const unsigned abuse_layout_level[] = {
  sizeof(level), offsetof(level,map_fg), offsetof(level,map_bg), offsetof(level,bg_width), offsetof(level,bg_height),
  offsetof(level,fg_width), offsetof(level,fg_height), offsetof(level,Name), offsetof(level,first_name),
  offsetof(level,total_objs), offsetof(level,first), offsetof(level,first_active), offsetof(level,last),
  offsetof(level,attack_list), offsetof(level,attack_list_size), offsetof(level,attack_total),
  offsetof(level,target_list), offsetof(level,target_list_size), offsetof(level,target_total),
  offsetof(level,block_list), offsetof(level,block_list_size), offsetof(level,block_total),
  offsetof(level,all_block_list), offsetof(level,all_block_list_size), offsetof(level,all_block_total),
  offsetof(level,ctick), offsetof(level,area_list)};
