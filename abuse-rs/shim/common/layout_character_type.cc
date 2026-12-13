// Layout table for the Rust mirror src/types/character_type.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#define class struct
#include "chars.hpp"

extern "C" const unsigned abuse_layout_character_type[] = {
  sizeof(character_type), offsetof(character_type,ts), offsetof(character_type,tiv), offsetof(character_type,tv),
  offsetof(character_type,seq), offsetof(character_type,seq_syms), offsetof(character_type,vars),
  offsetof(character_type,var_index), offsetof(character_type,abil), offsetof(character_type,fun_table),
  offsetof(character_type,logo), offsetof(character_type,morph_mask), offsetof(character_type,morph_power),
  offsetof(character_type,rangex), offsetof(character_type,rangey), offsetof(character_type,draw_rangex),
  offsetof(character_type,draw_rangey), offsetof(character_type,cflags), offsetof(character_type,total_fields),
  offsetof(character_type,fields)};
