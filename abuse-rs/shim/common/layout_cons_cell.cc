// Layout table for src/types/cons_cell.rs (lisp.hpp cons_cell).
#include <stddef.h>
#include "macs.hpp"
#include "lisp.hpp"

extern "C" const unsigned abuse_layout_cons_cell[] = {
  sizeof(cons_cell), offsetof(cons_cell,type), offsetof(cons_cell,cdr), offsetof(cons_cell,car)};
