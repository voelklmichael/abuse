#ifdef HEADLESS
// sound (headless stub): sound_effect and song objects, their trace calls, sound_init/uninit, set_music_volume.
// Every trace call is written by hl_trace_sound to a fresh trace file (opened here with -trace), and the new
// bytes after each call are printed, so the arguments of each call are compared. The file is only written by
// these calls during the group. The object state is observed through song::playing()/name() and the trace.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "sound.hpp"
#include "headless.h"
void set_music_volume(int volume);      // sound.c (not declared in sound.hpp)

namespace {
long trace_pos=0;
char trace_path[512];

// print the trace bytes written since the last call
void show_trace(const char *tag)
{
  FILE *f=fopen(trace_path,"rb");
  if (!f) { st_out("trace_missing",0); return; }
  fseek(f,trace_pos,SEEK_SET);
  char buf[1024];
  size_t n=fread(buf,1,sizeof(buf),f);
  fclose(f);
  trace_pos+=n;
  printf("%s [%u]\n",tag,(unsigned)n);
  fwrite(buf,1,n,stdout);
}

void rand_name(char *s)
{
  int len=st_range(40);
  for (int i=0;i<len;i++)
  {
    unsigned r=st_range(40);
    s[i]= r<26 ? 'a'+r : (r<36 ? '0'+(r-26) : (r==36 ? '/' : (r==37 ? '.' : (r==38 ? '_' : '-'))));
  }
  s[len]=0;
}
}

ST_TEST(sound)
{
  const char *tmp=getenv("ABUSE_TMP_PATH");
  snprintf(trace_path,sizeof(trace_path),"%shl_sound_trace.txt",tmp ? tmp : "/tmp/");
  char *targv[]={(char *)"abuse",(char *)"-trace",trace_path};
  hl_parse_args(3,targv);           // trace_fp now writes to trace_path (line buffered)
  trace_pos=0;

  // ---- init / options / uninit ----
  char *iargv[]={(char *)"abuse",(char *)"-sound",NULL};
  st_out("init",sound_init(2,iargv));
  st_out("init0",sound_init(0,NULL));
  print_sound_options();
  sound_uninit();
  show_trace("init");

  // ---- sound_effect ----
  for (int i=0;i<300;i++)
  {
    char name[64];
    rand_name(name);
    sound_effect e(name);
    int vol=(int)st_rand()%400-100, pitch=(int)st_rand()%1000-200, pan=(int)st_rand()%300-50;
    if (i%10==0) { vol=127; pitch=128; pan=128; }
    if (i%17==0) { vol=(int)st_rand(); pitch=(int)st_rand(); pan=-(int)st_rand(); }
    e.play(vol,pitch,pan);
    show_trace("fx");
    e.play();                          // default arguments: 127, 128, 128
    show_trace("fx_default");
  }
  // an empty name and a long name
  {
    sound_effect e0("");
    e0.play(1,2,3);
    show_trace("fx_empty");
    char longname[300];
    memset(longname,'q',sizeof(longname)-1);
    longname[sizeof(longname)-1]=0;
    sound_effect e1(longname);
    e1.play(0,0,0);
    show_trace("fx_long");
  }

  // ---- song ----
  for (int i=0;i<300;i++)
  {
    char name[64];
    rand_name(name);
    {
      song s(name);
      st_out("playing_new",s.playing());
      st_out("name_len",strlen(s.name()));
      st_bytes("name",s.name(),strlen(s.name())+1);
      show_trace("song_ctor");
      int op=st_range(6);
      if (op<2) { unsigned char v=(unsigned char)st_rand(); s.play(v); st_out("play_v",v); }
      else if (op==2) { s.play(); }
      else if (op==3) { s.set_volume((int)st_rand()%300-100); }
      else if (op==4) { s.stop((long)st_rand()%5000); }
      else { s.stop(); }
      st_out("playing",s.playing());
      show_trace("song_op");
      if (i%3==0) { s.play(127); s.stop(0); st_out("playing_after_stop",s.playing()); }
      if (i%4==0) { s.play(200); }                   // destructor stops a playing song
    }
    show_trace("song_dtor");
  }
  // ---- music volume ----
  for (int i=0;i<40;i++)
  {
    set_music_volume((int)st_rand()%300-100);
    show_trace("musvol");
  }
  // ---- explicit volume edges ----
  set_music_volume(0); show_trace("musvol_0");
  set_music_volume(-2147483647-1); show_trace("musvol_min");
  set_music_volume(2147483647); show_trace("musvol_max");
  fflush(stdout);
}
#endif
