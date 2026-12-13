#ifdef HEADLESS
// include (imlib/include.c): write_include to temp files
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "include.hpp"

static void hash_file(const char *tag, const char *fn)
{
  FILE *f=fopen(fn,"rb");
  if (!f) { st_out(tag,0xdead); return; }
  static unsigned char buf[400000];
  int n=fread(buf,1,sizeof(buf),f);
  fclose(f);
  st_out(tag,n);
  st_bytes(tag,buf,n);
}

ST_TEST(include_write)
{
  st_seed(777);
  char fn[64];
  sprintf(fn,"/tmp/st_include_%d.h",(int)getpid());
  const char *names[]={"abc","Hello World","x1y2z3","ZZ_top","a-b.c","","_","AzZa09","name with spaces!!","\x01\x7f""q"};
  for (int k=0;k<400;k++)
  {
    int w,h;
    int m=st_range(10);
    if (m==0) { w=1; h=1; }
    else if (m==1) { w=15; h=1+st_range(4); }
    else if (m==2) { w=1+st_range(3); h=15; }
    else if (m==3) { w=16; h=15; }
    else if (m==4) { w=0; h=st_range(3); }
    else if (m==5) { w=st_range(3); h=0; }
    else { w=1+st_range(40); h=1+st_range(40); }
    image *im=new image(w,h);
    for (int y=0;y<h;y++)
    {
      unsigned char *s=im->scan_line(y);
      for (int x=0;x<w;x++) s[x]=(st_range(4)==0)?255*st_range(2):st_range(256);
    }
    palette *pal=new palette(256);
    for (int i=0;i<256;i++)
      pal->set(i,st_range(256),st_range(256),st_range(256));
    if (k%7==0) for (int i=0;i<256;i++) pal->set(i,i,255-i,(i&1)*255);
    char name[200];
    if (st_range(3)==0) strcpy(name,names[st_range(10)]);
    else
    {
      int l=st_range(60);
      for (int i=0;i<l;i++) name[i]=st_range(3)?(char)(32+st_range(95)):(char)st_range(256);
      name[l]=0;
      for (int i=0;i<l;i++) if (!name[i]) name[i]='q';
    }
    unlink(fn);
    write_include(im,pal,fn,name);
    st_out("err",current_error());
    hash_file("first",fn);
    if (st_range(2))   // append case
    {
      image *im2=new image(1+st_range(20),1+st_range(20));
      for (int y=0;y<im2->height();y++)
        for (int x=0;x<im2->width();x++) im2->putpixel(x,y,st_range(256));
      write_include(im2,pal,fn,names[st_range(10)]);
      hash_file("second",fn);
      delete im2;
    }
    unlink(fn);
    delete im; delete pal;
  }
}
#endif
