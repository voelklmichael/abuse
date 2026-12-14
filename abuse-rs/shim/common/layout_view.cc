#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // view's members are private by default; offsetof needs them named
#include "view.hpp"
#include "objects.hpp"
#include "level.hpp"

extern "C" const unsigned abuse_layout_view[] = {
  sizeof(view), offsetof(view,suggest), offsetof(view,cx1), offsetof(view,cy1), offsetof(view,cx2), offsetof(view,cy2),
  offsetof(view,god), offsetof(view,weapons), offsetof(view,current_weapon), offsetof(view,focus),
  offsetof(view,pointer_x), offsetof(view,pointer_y), offsetof(view,ambient), offsetof(view,pan_x),
  offsetof(view,last_type), offsetof(view,tkills), offsetof(view,next)};

extern "C" const unsigned abuse_layout_view_object_node[] = {
  sizeof(object_node), offsetof(object_node,me), offsetof(object_node,next)};
extern "C" const unsigned abuse_layout_view_area_controller[] = {
  sizeof(area_controller), offsetof(area_controller,ambient), offsetof(area_controller,view_xoff), offsetof(area_controller,view_yoff),
  offsetof(area_controller,ambient_speed), offsetof(area_controller,view_xoff_speed), offsetof(area_controller,view_yoff_speed),
  offsetof(area_controller,next)};
