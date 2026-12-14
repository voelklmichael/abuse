#include <stddef.h>
#include <stdio.h>
#define class struct   // director's members are private by default
#include "director.hpp"

extern "C" const unsigned abuse_layout_director[] = {
  sizeof(director), offsetof(director,tleft), offsetof(director,ttop), offsetof(director,tright),
  offsetof(director,tbottom), offsetof(director,text_y), offsetof(director,text_step), offsetof(director,pan_xv),
  offsetof(director,pan_yv), offsetof(director,pan_steps), offsetof(director,frame_speed),
  offsetof(director,scroll_speed), offsetof(director,pan_speed), offsetof(director,scene_abort),
  offsetof(director,text), offsetof(director,pan_time), offsetof(director,frame_time), offsetof(director,text_time)};
