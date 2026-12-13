#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // members are private by default; make them public for offsetof
#include "extend.hpp"
#include "view.hpp"
#include "light.hpp"
#include "objects.hpp"

extern "C" const unsigned abuse_layout_simple_object[] = {
  sizeof(simple_object), offsetof(simple_object,Fade_dir), offsetof(simple_object,Fade_count), offsetof(simple_object,Fade_max), offsetof(simple_object,Flags), offsetof(simple_object,grav_on), offsetof(simple_object,targetable_on), offsetof(simple_object,Xvel), offsetof(simple_object,Yvel), offsetof(simple_object,Xacel), offsetof(simple_object,Yacel), offsetof(simple_object,Fx), offsetof(simple_object,Fy), offsetof(simple_object,Fxvel), offsetof(simple_object,Fyvel), offsetof(simple_object,Fxacel), offsetof(simple_object,Fyacel), offsetof(simple_object,Aitype), offsetof(simple_object,Aistate), offsetof(simple_object,Aistate_time), offsetof(simple_object,Hp), offsetof(simple_object,Mp), offsetof(simple_object,Fmp), offsetof(simple_object,Frame_dir), offsetof(simple_object,tobjs), offsetof(simple_object,tlights), offsetof(simple_object,objs), offsetof(simple_object,link), offsetof(simple_object,lights), offsetof(simple_object,Controller), offsetof(simple_object,mc), offsetof(simple_object,x), offsetof(simple_object,y), offsetof(simple_object,last_x), offsetof(simple_object,last_y), offsetof(simple_object,direction), offsetof(simple_object,active), offsetof(simple_object,otype), offsetof(simple_object,state), offsetof(simple_object,current_frame),};
// view::focus and light_source::known are written from Rust (through these byte offsets)
extern "C" const unsigned abuse_layout_extend_offs[] = {
  offsetof(view,focus), offsetof(light_source,known)};
extern "C" const unsigned abuse_layout_game_object[] = {
  sizeof(game_object), offsetof(game_object,next), offsetof(game_object,next_active), offsetof(game_object,lvars)};
extern "C" const unsigned abuse_layout_object_node[] = {
  sizeof(object_node), offsetof(object_node,me), offsetof(object_node,next)};
