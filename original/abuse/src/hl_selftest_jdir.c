// imlib/port/unix/jdir.c (port jdir): get_directory on a fixture directory (files, subdirectories, a symlink
// to a directory), on an empty directory and on a missing path. Prints the counts, every name in the order
// returned, the classification, and whether the working directory is restored afterwards.
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <dirent.h>
#include "hl_selftest.hpp"
#include "jdir.hpp"
#include "jmalloc.hpp"

namespace {
void jd_write(const char *path, int n)
{
  FILE *f=fopen(path,"w");
  if (!f) return;
  for (int i=0;i<n;i++) fputc('a'+i%26,f);
  fclose(f);
}

void jd_report(const char *tag, char *path)
{
  char cwd0[512], cwd1[512];
  getcwd(cwd0,sizeof(cwd0));
  char **files=NULL, **dirs=NULL;
  int tfiles=-1, tdirs=-1;
  get_directory(path,files,tfiles,dirs,tdirs);
  st_out(tag,(unsigned long)tfiles*1000+(unsigned long)tdirs);
  // the names of both lists are printed in the order returned (readdir order of the same directory)
  for (int i=0;i<tfiles;i++) { st_out("jdir.file",(unsigned long)strlen(files[i])); st_bytes("jdir.file.name",files[i],strlen(files[i])); jfree(files[i]); }
  for (int i=0;i<tdirs;i++) { st_out("jdir.dir",(unsigned long)strlen(dirs[i])); st_bytes("jdir.dir.name",dirs[i],strlen(dirs[i])); jfree(dirs[i]); }
  if (tfiles>0) jfree(files);
  if (tdirs>0) jfree(dirs);
  getcwd(cwd1,sizeof(cwd1));
  st_out("jdir.cwd_restored",strcmp(cwd0,cwd1)==0);
}
}

ST_TEST(jdir)
{
  const char *root="jdir_fixture";
  char cwd_before[512];
  getcwd(cwd_before,sizeof(cwd_before));
  mkdir(root,0755);
  char p[256];
  int nfiles=(int)st_range(6);
  for (int i=0;i<nfiles;i++) { sprintf(p,"%s/f%d.dat",root,i); jd_write(p,(int)st_range(40)); }
  int ndirs=(int)st_range(4);
  for (int i=0;i<ndirs;i++) { sprintf(p,"%s/d%d",root,i); mkdir(p,0755); }
  sprintf(p,"%s/link",root); symlink("d0",p);     // a symlink to a directory: opendir follows it
  char rp[256];
  sprintf(rp,"%s",root);
  jd_report("jdir.full",rp);

  // an empty directory
  mkdir("jdir_empty",0755);
  jd_report("jdir.empty",(char *)"jdir_empty");
  // a missing path: opendir fails and the outputs stay NULL
  jd_report("jdir.missing",(char *)"jdir_no_such_dir");

  // cleanup (every entry of the fixture)
  for (int i=0;i<nfiles;i++) { sprintf(p,"%s/f%d.dat",root,i); unlink(p); }
  for (int i=0;i<ndirs;i++) { sprintf(p,"%s/d%d",root,i); rmdir(p); }
  sprintf(p,"%s/link",root); unlink(p);
  rmdir(root);
  rmdir("jdir_empty");
  char cwd_after[512];
  getcwd(cwd_after,sizeof(cwd_after));
  st_out("jdir.cwd_same_as_start",strcmp(cwd_before,cwd_after)==0);
}
