// Layout table for the Rust mirror src/types/tile_picker.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#include <stdio.h>
#define private public
#define protected public
#define class struct
#include "devsel.hpp"

extern "C" const unsigned abuse_layout_tile_picker[] = {
  sizeof(tile_picker), offsetof(tile_picker,x), offsetof(tile_picker,y), offsetof(tile_picker,id),
  offsetof(tile_picker,next), offsetof(tile_picker,l), offsetof(tile_picker,h), offsetof(tile_picker,drag),
  offsetof(tile_picker,vert), offsetof(tile_picker,last_click), offsetof(tile_picker,t), offsetof(tile_picker,sx),
  offsetof(tile_picker,th), offsetof(tile_picker,last_sel), offsetof(tile_picker,type), offsetof(tile_picker,scale),
  offsetof(tile_picker,wid), offsetof(tile_picker,rev)};
