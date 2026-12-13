#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#define class struct   // shell_term: shcmd is default-private
#include "console.hpp"

extern "C" const unsigned abuse_layout_shell_term[] = {
  sizeof(shell_term), offsetof(shell_term,shcmd)};
