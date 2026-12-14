// Layout table for types/input_manager.rs (input_manager has private members in C++).
#include <stddef.h>
#define class struct   // input_manager has private members by default
#include "jwindow.hpp"

extern "C" const unsigned abuse_layout_input_manager[] = {
  sizeof(input_manager), offsetof(input_manager,screen), offsetof(input_manager,first), offsetof(input_manager,active),
  offsetof(input_manager,grab), offsetof(input_manager,wm), offsetof(input_manager,cur),
  offsetof(input_manager,no_selections_allowed)};
