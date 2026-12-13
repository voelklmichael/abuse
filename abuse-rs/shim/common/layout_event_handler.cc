#include <stddef.h>
#include <stdio.h>
#define class struct
#include "event.hpp"

extern "C" const unsigned abuse_layout_event_handler[] = {
  sizeof(event_handler), offsetof(event_handler,sc), offsetof(event_handler,mhere), offsetof(event_handler,ewaiting),
  offsetof(event_handler,last_keystat), offsetof(event_handler,last_key), offsetof(event_handler,events),
  offsetof(event_handler,mouse)};
