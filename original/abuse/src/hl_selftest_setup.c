// setup.c (port setup): on Linux only the `#else` branch of setup.c is built, and it is an empty function
// (`void setup(int argc, char **argv) { ; }`; the Watcom sound-configuration branch is not compiled).
// Driven 300 times with random argc (-2..8), random argv arrays (including argv==NULL, which the C++ body
// never reads) and random printable argument strings in private buffers. Observed: the return (the loop
// continues; the count is printed at the end), any change to argc or to an argument byte or argv pointer
// (compared with a memcpy snapshot), jmalloc_max_size (set to a known value first, restored after), and the existence of the sound
// configuration files (sndcard.cfg, setup.exe, snd_cfg.lsp) in the working directory. Any output from setup
// itself (stdout) shows up in the diff. Not observed: the Watcom branch (not compiled in this build).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"

void setup(int argc, char **argv);
extern int jmalloc_max_size;

#define SU_ITERS 300
#define SU_ARGS 8
#define SU_LEN 24

static char su_buf[SU_ARGS][SU_LEN];
static char su_copy[SU_ARGS][SU_LEN];
static char *su_argv[SU_ARGS+1];
static char *su_argv_copy[SU_ARGS+1];
static const char *su_words[]={"abuse","-nosound","-setup","-selftest","","-d","data/","-nosound","x"};

static void su_fill(void)
{
  memset(su_buf,0,sizeof su_buf);
  for (int i=0;i<SU_ARGS;i++)
  {
    if (st_range(4)==0)
      strcpy(su_buf[i],su_words[st_range(9)]);
    else
    {
      int n=st_range(SU_LEN-1);
      for (int j=0;j<n;j++) su_buf[i][j]=(char)(32+st_range(95));
    }
    su_argv[i]=su_buf[i];
  }
  su_argv[SU_ARGS]=NULL;
}

static void su_file(const char *name)
{
  struct stat sb;
  st_out(name, stat(name,&sb)==0 ? 1 : 0);
}

ST_TEST(setup)
{
  unsigned long calls=0, args_changed=0, argc_changed=0, argv_changed=0;
  int jm0=jmalloc_max_size;
  jmalloc_max_size=1234567;              // known nonzero value (the group may start with any value)
  st_seed(0x5e7u);
  su_file("sndcard.cfg"); su_file("setup.exe"); su_file("snd_cfg.lsp");
  for (int it=0;it<SU_ITERS;it++)
  {
    su_fill();
    int argc=(int)st_range(11)-2;
    char **argv=su_argv;
    if (st_range(10)==0) argv=NULL;        // legal: the C++ body never dereferences argv
    memcpy(su_copy,su_buf,sizeof su_buf);
    memcpy(su_argv_copy,su_argv,sizeof su_argv);
    int argc0=argc;
    setup(argc,argv);
    calls++;
    if (argc!=argc0) argc_changed++;
    if (memcmp(su_copy,su_buf,sizeof su_buf)) args_changed++;
    if (memcmp(su_argv_copy,su_argv,sizeof su_argv)) argv_changed++;
  }
  st_out("setup.calls", calls);
  st_out("setup.args_changed", args_changed);
  st_out("setup.argc_changed", argc_changed);
  st_out("setup.argv_changed", argv_changed);
  st_out("setup.jmalloc_max_size", jmalloc_max_size);
  jmalloc_max_size=jm0;
  su_file("sndcard.cfg"); su_file("setup.exe"); su_file("snd_cfg.lsp");
}
