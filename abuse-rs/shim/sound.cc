// sound.c: the constructors and destructors of sound_effect and song stay in C++ (C1/C2, D1/D2 variants);
// the bodies are in ports/sound.rs.
#include "sound.hpp"

extern "C" {
void abuse_sound_effect_ctor(sound_effect *self, char *filename);
void abuse_sound_effect_dtor(sound_effect *self);
void abuse_song_ctor(song *self, char *filename);
void abuse_song_dtor(song *self);
}

sound_effect::sound_effect(char *filename) { abuse_sound_effect_ctor(this, filename); }
sound_effect::~sound_effect() { abuse_sound_effect_dtor(this); }
song::song(char *filename) { abuse_song_ctor(this, filename); }
song::~song() { abuse_song_dtor(this); }
