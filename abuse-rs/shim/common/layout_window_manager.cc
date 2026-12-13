#include <stddef.h>
#include "jwindow.hpp"

extern "C" const unsigned abuse_layout_window_manager[] = {
  sizeof(window_manager), offsetof(window_manager,eh), offsetof(window_manager,first), offsetof(window_manager,grab),
  offsetof(window_manager,screen), offsetof(window_manager,mouse_pic), offsetof(window_manager,mouse_save),
  offsetof(window_manager,pal), offsetof(window_manager,hi), offsetof(window_manager,med), offsetof(window_manager,low),
  offsetof(window_manager,bk), offsetof(window_manager,key_state), offsetof(window_manager,state),
  offsetof(window_manager,drag_mousex), offsetof(window_manager,drag_mousey), offsetof(window_manager,frame_suppress),
  offsetof(window_manager,drag_window), offsetof(window_manager,fnt), offsetof(window_manager,wframe_fnt)};
