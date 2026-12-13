// Layout tables for the Rust mirrors src/types/scroller.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#include <stdio.h>
#define private public
#define protected public
#define class struct
#include "scroller.hpp"

extern "C" const unsigned abuse_layout_scroller[] = {
  sizeof(scroller), offsetof(scroller,x), offsetof(scroller,y), offsetof(scroller,id),
  offsetof(scroller,next), offsetof(scroller,l), offsetof(scroller,h), offsetof(scroller,drag),
  offsetof(scroller,vert), offsetof(scroller,last_click), offsetof(scroller,t), offsetof(scroller,sx)};

extern "C" const unsigned abuse_layout_spicker[] = {
  sizeof(spicker), offsetof(spicker,x), offsetof(spicker,y), offsetof(spicker,id),
  offsetof(spicker,next), offsetof(spicker,l), offsetof(spicker,h), offsetof(spicker,drag),
  offsetof(spicker,vert), offsetof(spicker,last_click), offsetof(spicker,t), offsetof(spicker,sx),
  offsetof(spicker,r), offsetof(spicker,c), offsetof(spicker,m), offsetof(spicker,last_sel),
  offsetof(spicker,cur_sel), offsetof(spicker,select)};

extern "C" const unsigned abuse_layout_pick_list[] = {
  sizeof(pick_list), offsetof(pick_list,x), offsetof(pick_list,y), offsetof(pick_list,id),
  offsetof(pick_list,next), offsetof(pick_list,l), offsetof(pick_list,h), offsetof(pick_list,drag),
  offsetof(pick_list,vert), offsetof(pick_list,last_click), offsetof(pick_list,t), offsetof(pick_list,sx),
  offsetof(pick_list,last_sel), offsetof(pick_list,cur_sel), offsetof(pick_list,th), offsetof(pick_list,wid),
  offsetof(pick_list,lis), offsetof(pick_list,key_hist), offsetof(pick_list,key_hist_total), offsetof(pick_list,tex)};
