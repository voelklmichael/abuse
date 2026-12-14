// Layout tables for types/ifield.rs, types/ico_button.rs, types/ico_switch_button.rs.
#include <stddef.h>
#define class struct   // ifield/ico_button/ico_switch_button have private members by default
#include "gui.hpp"

extern "C" const unsigned abuse_layout_ifield[] = {
  sizeof(ifield), offsetof(ifield,x), offsetof(ifield,y), offsetof(ifield,id), offsetof(ifield,next)};

extern "C" const unsigned abuse_layout_ico_button[] = {
  sizeof(ico_button), offsetof(ico_button,up), offsetof(ico_button,act),
  offsetof(ico_button,u), offsetof(ico_button,d), offsetof(ico_button,ua), offsetof(ico_button,da),
  offsetof(ico_button,activate_id), offsetof(ico_button,key)};

extern "C" const unsigned abuse_layout_ico_switch_button[] = {
  sizeof(ico_switch_button), offsetof(ico_switch_button,blist),
  offsetof(ico_switch_button,cur_but), offsetof(ico_switch_button,act)};
