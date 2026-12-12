#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#include <stdarg.h>
#define class struct
#include "lisp.hpp"

extern "C" const unsigned abuse_layout_lisp_symbol[] = {
  sizeof(lisp_symbol), offsetof(lisp_symbol,type), offsetof(lisp_symbol,value),
  offsetof(lisp_symbol,function), offsetof(lisp_symbol,name), offsetof(lisp_symbol,left),
  offsetof(lisp_symbol,right)};
extern "C" const unsigned abuse_layout_cons_cell[] = {
  sizeof(cons_cell), offsetof(cons_cell,type), offsetof(cons_cell,cdr), offsetof(cons_cell,car)};
