// layout of join_struct (netface.hpp) for ports/innet.rs.
#include <stddef.h>
#include <stdio.h>
#include "netface.hpp"

extern "C" const unsigned abuse_layout_join_struct[] = {
  sizeof(join_struct), offsetof(join_struct,client_id), offsetof(join_struct,name), offsetof(join_struct,next)};
