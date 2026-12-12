// version.c (port version): show_verinfo() via dprintf hook and the stderr notice (major_version<1).
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"

void show_verinfo(int argc, char **argv);
void set_dprinter(void (*stat_fun)(char *));
extern uchar major_version, minor_version;

static void vi_line(char *s)
{
  st_bytes("version.dprint",s,strlen(s));
  st_out("version.dlen",strlen(s));
}

ST_TEST(version)
{
  uchar sm=major_version, sn=minor_version;
  set_dprinter(vi_line);
  for (int i=0;i<60;i++)
  {
    major_version=st_range(4);
    minor_version=st_range(256);
    st_out("version.major",major_version);
    st_out("version.minor",minor_version);
    show_verinfo(i,NULL);
    if (major_version<1)
    {
      // the notice goes to stderr: capture it through a temporary file on fd 2
      FILE *tf=tmpfile();
      fflush(stderr);
      int saved=dup(2);
      dup2(fileno(tf),2);
      show_verinfo(0,NULL);
      fflush(stderr);
      dup2(saved,2);
      close(saved);
      long n=ftell(tf);
      rewind(tf);
      char *buf=(char *)malloc(n+1);
      size_t got=fread(buf,1,n,tf);
      st_bytes("version.stderr",buf,got);
      st_out("version.stderr_len",got);
      free(buf);
      fclose(tf);
    }
  }
  set_dprinter(NULL);
  major_version=sm;
  minor_version=sn;
}
