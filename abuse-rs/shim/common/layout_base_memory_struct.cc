#include <stddef.h>
#include <stdio.h>
#define class struct
#include "netface.hpp"

extern "C" const unsigned abuse_layout_base_memory_struct[] = {
  sizeof(base_memory_struct), offsetof(base_memory_struct,packet), offsetof(base_memory_struct,last_packet),
  offsetof(base_memory_struct,mem_lock), offsetof(base_memory_struct,calc_crcs), offsetof(base_memory_struct,get_lsf),
  offsetof(base_memory_struct,wait_reload), offsetof(base_memory_struct,need_reload), offsetof(base_memory_struct,input_state),
  offsetof(base_memory_struct,current_tick), offsetof(base_memory_struct,join_list)};
