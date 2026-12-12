#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "supmorph.hpp"

extern "C" const unsigned abuse_layout_trans_image[] = {
  sizeof(trans_image), offsetof(trans_image,data), offsetof(trans_image,w), offsetof(trans_image,h)};
extern "C" const unsigned abuse_layout_super_morph[] = {
  sizeof(super_morph), offsetof(super_morph,t), offsetof(super_morph,movers), offsetof(super_morph,w), offsetof(super_morph,h)};
extern "C" const unsigned abuse_layout_stepper[] = {
  sizeof(stepper), offsetof(stepper,x), offsetof(stepper,y), offsetof(stepper,r), offsetof(stepper,g), offsetof(stepper,b),
  offsetof(stepper,dx), offsetof(stepper,dy), offsetof(stepper,dr), offsetof(stepper,dg), offsetof(stepper,db)};
extern "C" const unsigned abuse_layout_smorph_player[] = {
  sizeof(smorph_player), offsetof(smorph_player,steps), offsetof(smorph_player,hole), offsetof(smorph_player,w),
  offsetof(smorph_player,h), offsetof(smorph_player,f_left), offsetof(smorph_player,t)};
