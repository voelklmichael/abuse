#include <stddef.h>
#include "packet.hpp"

extern "C" const unsigned abuse_layout_packet[] = {
  sizeof(packet), offsetof(packet,buf), offsetof(packet,buf_size), offsetof(packet,ro),
  offsetof(packet,wo), offsetof(packet,rend), offsetof(packet,pre_size)};
