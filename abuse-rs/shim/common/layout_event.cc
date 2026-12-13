#include <stddef.h>
#include "event.hpp"

extern "C" const unsigned abuse_layout_event[] = {
  sizeof(event), offsetof(event,type), offsetof(event,mouse_button), offsetof(event,key), offsetof(event,key_special),
  offsetof(event,redraw.x1), offsetof(event,redraw.start), offsetof(event,window), offsetof(event,window_position.x),
  offsetof(event,message.id), offsetof(event,message.data)};
