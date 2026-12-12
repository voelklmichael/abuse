#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // members are private by default; make them public for offsetof
#include "linked.hpp"

extern "C" const unsigned abuse_layout_linked_node[] = {
  sizeof(linked_node), offsetof(linked_node,nextp), offsetof(linked_node,lastp)};
extern "C" const unsigned abuse_layout_linked_list[] = {
  sizeof(linked_list), offsetof(linked_list,fn), offsetof(linked_list,cn),
  offsetof(linked_list,nn), offsetof(linked_list,sortby)};
