// Layout table for the Rust mirror src/types/collide_patch.rs. class collide_patch is defined in
// collide.c only (no header), so its fields are copied here; the ctor/dtor are not needed for offsets.
#include <stddef.h>
#define class struct
class game_object;
class collide_patch
{
  public :
  long total,x1,y1,x2,y2;
  game_object **touch;
  collide_patch *next;
};

extern "C" const unsigned abuse_layout_collide_patch[] = {
  sizeof(collide_patch), offsetof(collide_patch,total), offsetof(collide_patch,x1), offsetof(collide_patch,y1),
  offsetof(collide_patch,x2), offsetof(collide_patch,y2), offsetof(collide_patch,touch), offsetof(collide_patch,next)};
