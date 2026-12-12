// Layout table for the Rust mirror src/types/character_type.rs (checked at startup, see src/layout.rs).
#include <stddef.h>
#define class struct
#include "chars.hpp"

extern "C" const unsigned abuse_layout_character_type[] = {
  sizeof(character_type), offsetof(character_type,ts), offsetof(character_type,seq),
  offsetof(character_type,var_index), offsetof(character_type,abil),
  offsetof(character_type,logo), offsetof(character_type,morph_mask)};
