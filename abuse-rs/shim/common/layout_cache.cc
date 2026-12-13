// Layout tables for the Rust mirrors in src/types/cache.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#define class struct
#include "cache.hpp"

extern "C" const unsigned abuse_layout_cache_item[] = {
  sizeof(cache_item), offsetof(cache_item,data), offsetof(cache_item,last_access), offsetof(cache_item,type),
  offsetof(cache_item,file_number), offsetof(cache_item,offset)};
extern "C" const unsigned abuse_layout_crced_file[] = {
  sizeof(crced_file), offsetof(crced_file,crc_calculated), offsetof(crced_file,crc), offsetof(crced_file,filename)};
extern "C" const unsigned abuse_layout_crc_manager[] = {
  sizeof(crc_manager), offsetof(crc_manager,total_files), offsetof(crc_manager,files)};
extern "C" const unsigned abuse_layout_cache_list[] = {
  sizeof(cache_list), offsetof(cache_list,list), offsetof(cache_list,total), offsetof(cache_list,last_registered),
  offsetof(cache_list,last_access), offsetof(cache_list,poll_start_access), offsetof(cache_list,last_file),
  offsetof(cache_list,fp), offsetof(cache_list,cache_file), offsetof(cache_list,cache_read_file),
  offsetof(cache_list,last_dir), offsetof(cache_list,last_offset), offsetof(cache_list,lcache_number),
  offsetof(cache_list,used), offsetof(cache_list,ful), offsetof(cache_list,prof_data)};
