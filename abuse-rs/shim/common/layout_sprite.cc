#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "sprite.hpp"

extern "C" const unsigned abuse_layout_sprite[] = {
  sizeof(sprite), offsetof(sprite,visual), offsetof(sprite,screen), offsetof(sprite,save), offsetof(sprite,x), offsetof(sprite,y)};
extern "C" const unsigned abuse_layout_sprite_controller[] = {
  sizeof(sprite_controller), offsetof(sprite_controller,sprites)};
