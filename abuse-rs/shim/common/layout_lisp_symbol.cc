// Layout table for src/types/lisp_symbol.rs (lisp.hpp lisp_symbol).
#include <stddef.h>
#include "macs.hpp"
#include "lisp.hpp"

extern "C" const unsigned abuse_layout_lisp_symbol[] = {
  sizeof(lisp_symbol), offsetof(lisp_symbol,type), offsetof(lisp_symbol,value), offsetof(lisp_symbol,function),
  offsetof(lisp_symbol,name), offsetof(lisp_symbol,left), offsetof(lisp_symbol,right)};
