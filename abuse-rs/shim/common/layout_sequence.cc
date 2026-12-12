#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#include <stdarg.h>
#define class struct
#include "seq.hpp"

extern "C" const unsigned abuse_layout_sequence[] = {
  sizeof(sequence), offsetof(sequence,total), offsetof(sequence,seq)};
