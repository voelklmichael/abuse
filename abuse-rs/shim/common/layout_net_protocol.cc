#include <stddef.h>
#include <stdio.h>
#define class struct
#define private public
#include "sock.hpp"

extern "C" const unsigned abuse_layout_net_protocol[] = {
  sizeof(net_protocol), offsetof(net_protocol,debug_setting), offsetof(net_protocol,next)};
