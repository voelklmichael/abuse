#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // game's members are private by default; offsetof needs them named
#include "game.hpp"

extern "C" const unsigned abuse_layout_game[] = {
  sizeof(game), offsetof(game,fnt), offsetof(game,finished), offsetof(game,bg_top), offsetof(game,fg_top),
  offsetof(game,bright_color), offsetof(game,med_color), offsetof(game,dark_color),
  offsetof(game,morph_bright_color), offsetof(game,morph_med_color), offsetof(game,morph_dark_color),
  offsetof(game,last_time), offsetof(game,fps), offsetof(game,mapname), offsetof(game,command),
  offsetof(game,help_text), offsetof(game,refresh), offsetof(game,mousex), offsetof(game,mousey),
  offsetof(game,help_text_frames), offsetof(game,has_joystick), offsetof(game,no_delay), offsetof(game,top_menu),
  offsetof(game,joy_win), offsetof(game,last_input), offsetof(game,game_font), offsetof(game,keymap),
  offsetof(game,nplayers), offsetof(game,first_view), offsetof(game,old_view), offsetof(game,state),
  offsetof(game,zoom)};
