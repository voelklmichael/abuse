#ifdef HEADLESS
// text_gui (Linux build): change_dir, nice_copy (stub), modify_install_path.
// show_yes_no / nice_menu / nice_input read stdin and are not exercised here.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <fcntl.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"
#include "text_gui.hpp"

static void tg_pathcat(char *out, const char *a, const char *b)
{
  strcpy(out,a);
  strcat(out,"/");
  strcat(out,b);
}

ST_TEST(text_gui)
{
  char base[1024],sA[1100],sB[1100],sP[1024],cwd[1100];
  if (!getcwd(base,sizeof(base))) return;
  tg_pathcat(sA,base,"tgA");
  tg_pathcat(sB,sA,"tgB");
  strcpy(sP,base);
  char *slash=strrchr(sP,'/');
  if (slash && slash!=sP) *slash=0; else strcpy(sP,"/");

  mkdir("tgA",S_IRWXU);
  mkdir("tgA/tgB",S_IRWXU);

  // change_dir: the path is passed to chdir twice (text_gui.c:31); for a relative path the
  // second call fails, so the result is 0 although the first call moved into the directory.
  const char *paths[11];
  paths[0]="tgA";  paths[1]="tgA/tgB";  paths[2]="tgA/tgB/..";  paths[3]=".";
  paths[4]="..";   paths[5]="nope";     paths[6]="tgA/none";    paths[7]="";
  paths[8]="/";    paths[9]="tgA/../tgA"; paths[10]=base;
  for (int it=0;it<300;it++)
  {
    const char *p=(it<11) ? paths[it] : paths[st_range(11)];
    int ret=change_dir((char *)p);
    if (!getcwd(cwd,sizeof(cwd))) cwd[0]=0;
    int where;
    if (!strcmp(cwd,base)) where=0;
    else if (!strcmp(cwd,sA)) where=1;
    else if (!strcmp(cwd,sB)) where=2;
    else if (!strcmp(cwd,sP)) where=3;
    else if (!strcmp(cwd,"/")) where=4;
    else where=5;
    st_out("text_gui.change_dir",(unsigned long)((ret<<4)|where));
    if (chdir(base)!=0) return;   // restore the working directory for the next case
  }

  // nice_copy: stub on Linux, always 0 and never creates the destination.
  FILE *f=fopen("tgsrc","wb");
  if (f) { fwrite("abc",1,3,f); fclose(f); }
  const char *srcs[3];
  srcs[0]="tgsrc"; srcs[1]="nosuch"; srcs[2]="tgA";
  for (int it=0;it<60;it++)
  {
    unlink("tgdst");
    int ret=nice_copy((char *)"title",(char *)srcs[st_range(3)],(char *)"tgdst");
    st_out("text_gui.nice_copy.ret",(unsigned long)ret);
    st_out("text_gui.nice_copy.created",access("tgdst",F_OK)==0);
  }

  // modify_install_path: a no-op on Linux; the buffer must be unchanged.
  for (int it=0;it<60;it++)
  {
    unsigned char buf[65];
    int n=1+st_range(64);
    for (int i=0;i<n;i++) buf[i]=(unsigned char)st_rand();
    buf[n]=0;
    st_bytes("text_gui.modify_install_path.before",buf,n+1);
    modify_install_path((char *)buf);
    st_bytes("text_gui.modify_install_path.after",buf,n+1);
  }
  chdir(base);
}
#endif
