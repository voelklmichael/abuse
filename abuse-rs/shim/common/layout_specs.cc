#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "specs.hpp"

extern "C" const unsigned abuse_layout_jfile[] = {
  sizeof(jFILE), offsetof(jFILE,fname), offsetof(jFILE,tmp_write_name), offsetof(jFILE,access), offsetof(jFILE,fd),
  offsetof(jFILE,flags), offsetof(jFILE,start_offset), offsetof(jFILE,file_length), offsetof(jFILE,current_offset)};
extern "C" const unsigned abuse_layout_spec_directory[] = {
  sizeof(spec_directory), offsetof(spec_directory,total), offsetof(spec_directory,entries), offsetof(spec_directory,data),
  offsetof(spec_directory,size)};
