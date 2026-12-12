// Headless backend: sound is stubbed, but every call is written to the trace
// because sound triggers are observable game behaviour.
#include "sound.hpp"
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include "headless.h"

sound_effect::sound_effect(char *filename)
{ data=(void *)strcpy((char *)malloc(strlen(filename)+1),filename); }

sound_effect::~sound_effect()
{ free(data); }

void sound_effect::play(int volume, int pitch, int panpot)
{ hl_trace_sound("sfx",(char *)data,volume,pitch,panpot); }

int sound_init(int argc, char **argv) { return 0; }
void sound_uninit() { ; }
void print_sound_options() { ; }

void song::set_volume(int vol) { hl_trace_sound("songvol","",vol,0,0); }

song::song(char *filename)
{
  data=NULL;
  Name=strcpy((char *)malloc(strlen(filename)+1),filename);
  song_id=0;
}

song::~song()
{
  if (playing()) stop();
  if (data) free(data);
  free(Name);
}

void song::play(unsigned char volume)
{ hl_trace_sound("song",Name,volume,0,0); song_id=1; }

void song::stop(long fadeout_time)
{ hl_trace_sound("songstop",Name,(int)fadeout_time,0,0); song_id=0; }

int song::playing() { return song_id; }

void set_music_volume(int volume) { hl_trace_sound("musvol","",volume,0,0); }
