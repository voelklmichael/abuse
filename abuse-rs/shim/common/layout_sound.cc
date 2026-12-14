#include <stddef.h>
#include <stdio.h>
#define class struct
#include "sound.hpp"

extern "C" const unsigned abuse_layout_sound_effect[] = {
  sizeof(sound_effect), offsetof(sound_effect,size), offsetof(sound_effect,data)};
extern "C" const unsigned abuse_layout_song[] = {
  sizeof(song), offsetof(song,Name), offsetof(song,data), offsetof(song,song_id)};
