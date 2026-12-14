#ifdef HEADLESS
// property (property.c): set/get (number and string, with defaults), getd, save, load of
// save output and of hand-written files (spacing, quoting, numbers). Observes return values and
// file bytes as hashes. Names come from a small pool so overwrite (set on existing) is exercised.
// Not covered: the error paths of load() (missing '=', bad number, missing quote) call exit(1).
#include <stdio.h>
#include <string.h>
#include <dirent.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "property.hpp"
#include "specs.hpp"      // get_filename_prefix(): open_FILE prefixes relative names

#define PR_FILE "property_selftest.tmp"

// real path of PR_FILE as open_FILE sees it (for fopen/remove)
static const char *pr_path()
{
  static char buf[400];
  sprintf(buf,"%s%s",get_filename_prefix() ? get_filename_prefix() : "",PR_FILE);
  return buf;
}
static const char *pr_names[8]={"alpha","beta","gamma delta","k","zz","a b c","trail ","long_name_0123"};
static char pr_chars[]="abcXYZ019 =.-_";

static void pr_str(char *dst)
{
  int n=st_range(40);
  for (int i=0;i<n;i++) dst[i]=pr_chars[st_range(sizeof(pr_chars)-1)];
  dst[n]=0;
}

static double pr_num()
{
  int k=st_range(6);
  if (k==0) return (double)(int)st_rand();
  if (k==1) return (double)(int)st_rand()/1024.0;
  if (k==2) return -(double)st_range(100);
  if (k==3) return 0.0;
  return ((double)(int)st_rand())/1024.0/(1+st_range(7));
}

static void pr_get_all(property_manager *pm, const char *tag)
{
  for (int i=0;i<8;i++)
  {
    char *nm=(char *)pr_names[i];
    double d=pm->get(nm,-1.5);
    char *s=pm->get(nm,(char *)"dflt");
    char key[64];
    sprintf(key,"%s.num",tag);   st_bytes(key,&d,8);
    sprintf(key,"%s.str",tag);
    if (s) st_bytes(key,s,strlen(s)+1); else st_out(key,0);
    sprintf(key,"%s.getd",tag);  st_out(key,(unsigned long)(unsigned)pm->getd(nm,7));
  }
}

// property_manager::load (property.c) never fcloses the FILE it opens, so every load leaves one descriptor
// open. The driver closes those descriptors after each load (the descriptors that point at PR_FILE); the
// FILE objects are never used again, so this changes no output. Without it a few hundred loads exhaust the
// descriptor table, and glibc aborts on FD_SET/FD_CLR for fd >= FD_SETSIZE in tcpip.
static void pr_close_leaked_loads()
{
  DIR *d=opendir("/proc/self/fd");
  if (!d) return;
  struct dirent *e;
  while ((e=readdir(d)))
  {
    char *end;
    long fd=strtol(e->d_name,&end,10);
    if (*end || fd<3) continue;
    char link[64],target[512];
    sprintf(link,"/proc/self/fd/%ld",fd);
    ssize_t n=readlink(link,target,sizeof(target)-1);
    if (n<0) continue;
    target[n]=0;
    size_t tl=strlen(target), pl=strlen(PR_FILE);
    if (tl>=pl && strcmp(target+tl-pl,PR_FILE)==0) close((int)fd);
  }
  closedir(d);
}

static void pr_read_file(const char *path, unsigned char *buf, unsigned *len)
{
  FILE *fp=fopen(path,"rb");
  *len=0;
  if (fp)
  {
    *len=(unsigned)fread(buf,1,4000,fp);
    fclose(fp);
  }
}

static void pr_write_line(FILE *fp)
{
  // hand-written file line: name, optional spaces, '=', optional spaces, value
  int nm=st_range(8);
  fputs(pr_names[nm],fp);
  for (int i=st_range(3);i>0;i--) fputc(' ',fp);
  fputc('=',fp);
  for (int i=st_range(3);i>0;i--) fputc(' ',fp);
  if (st_range(2))
  {
    char s[64];
    pr_str(s);
    fprintf(fp,"\"%s\"\n",s);
  }
  else fprintf(fp,"%g\n",pr_num());
}

ST_TEST(property)
{
  for (int iter=0; iter<1200; iter++)
  {
    property_manager pm;      // inline ctor; the dtor at scope end frees every node
    int nops=1+st_range(24);
    st_out("prop.nops",(unsigned long)nops);
    for (int op=0; op<nops; op++)
    {
      char *nm=(char *)pr_names[st_range(8)];
      int kind=st_range(10);
      if (kind<=2)
      {
        double v=pr_num();
        st_bytes("prop.set_num.v",&v,8);
        pm.set(nm,v);
      }
      else if (kind<=4)
      {
        char s[64];
        pr_str(s);
        st_bytes("prop.set_str.v",s,strlen(s)+1);
        pm.set(nm,(char *)s);
      }
      else if (kind==5)
      {
        double d=pm.get(nm,(double)st_range(50)-25.0);
        st_bytes("prop.get_num",&d,8);
      }
      else if (kind==6)
      {
        char *s=pm.get(nm,(char *)"dflt");
        if (s) st_bytes("prop.get_str",s,strlen(s)+1); else st_out("prop.get_str",0);
      }
      else if (kind==7)
      {
        st_out("prop.getd",(unsigned long)(unsigned)pm.getd(nm,st_range(100)));
      }
      else if (kind==8)
      {
        // save, then reload the file into a fresh manager
        unsigned char b[4000];
        unsigned n=0;
        pm.save((char *)PR_FILE);
        pr_read_file(pr_path(),b,&n);
        st_out("prop.file.len",(unsigned long)n);
        st_bytes("prop.file",b,n);
        property_manager pm2;
        pm2.load((char *)PR_FILE);
        pr_close_leaked_loads();
        pr_get_all(&pm2,"prop.reload");
        remove(pr_path());
      }
      else
      {
        // hand-written file, loaded into a fresh manager
        FILE *fp=fopen(pr_path(),"wb");
        int lines=1+st_range(6);
        for (int i=0;i<lines;i++) pr_write_line(fp);
        fclose(fp);
        property_manager pm3;
        pm3.load((char *)PR_FILE);
        pr_close_leaked_loads();
        pr_get_all(&pm3,"prop.load");
        remove(pr_path());
      }
    }
    pr_get_all(&pm,"prop.final");
  }
  st_out("prop.done",1);
}
#endif
