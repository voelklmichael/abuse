#include <stddef.h>
#include <stdio.h>
#define class struct
#include "netface.hpp"

extern "C" const unsigned abuse_layout_net_packet[] = {
  sizeof(net_packet), offsetof(net_packet,data)};
