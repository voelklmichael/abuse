// Layout table for types/button.rs (imlib/include/input.hpp: class button). Members before `public:` are private.
#include <stddef.h>
#define class struct
#include "input.hpp"

extern "C" const unsigned abuse_layout_button[] = {
  sizeof(button), offsetof(button,up), offsetof(button,act), offsetof(button,text), offsetof(button,visual),
  offsetof(button,pressed), offsetof(button,act_pict), offsetof(button,act_id)};
