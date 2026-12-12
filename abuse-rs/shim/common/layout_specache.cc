#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#define class struct
#include "specache.hpp"

extern "C" const unsigned abuse_layout_specache_node[] = {
  sizeof(spec_directory_cache::filename_node), offsetof(spec_directory_cache::filename_node,left),
  offsetof(spec_directory_cache::filename_node,right), offsetof(spec_directory_cache::filename_node,next),
  offsetof(spec_directory_cache::filename_node,fn), offsetof(spec_directory_cache::filename_node,sd),
  offsetof(spec_directory_cache::filename_node,size)};
extern "C" const unsigned abuse_layout_specache_cache[] = {
  sizeof(spec_directory_cache), offsetof(spec_directory_cache,fn_root), offsetof(spec_directory_cache,fn_list),
  offsetof(spec_directory_cache,size)};
