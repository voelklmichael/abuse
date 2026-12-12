#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "specs.hpp"
#include "palette.hpp"

extern "C" const unsigned abuse_layout_spec_entry[] = {
  sizeof(spec_entry), offsetof(spec_entry,name), offsetof(spec_entry,size), offsetof(spec_entry,offset), offsetof(spec_entry,type)};
extern "C" const unsigned abuse_layout_quant_node[] = {
  sizeof(quant_node), offsetof(quant_node,padre), offsetof(quant_node,tot), offsetof(quant_node,children),
  offsetof(quant_node,red), offsetof(quant_node,green), offsetof(quant_node,blue)};
extern "C" const unsigned abuse_layout_quant_palette[] = {
  sizeof(quant_palette), offsetof(quant_palette,level), offsetof(quant_palette,root), offsetof(quant_palette,nc), offsetof(quant_palette,mx)};
