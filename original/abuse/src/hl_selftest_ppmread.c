#ifdef HEADLESS
// ppm reader/writer (imlib/ppmread.c): synthetic P6/P3 files in /tmp
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "ppmread.hpp"

static void pp_path(char *p, const char *tag) { sprintf(p,"/tmp/hl_ppm_%s_%d.ppm",tag,(int)getpid()); }

static void pp_pstate(const char *tag, palette *p)
{
  int n=p->pal_size();
  st_bytes(tag,p->addr(),n*3);
  unsigned h=2166136261u;
  for (int i=0;i<n;i++) { h^=(p->used(i)!=0); h*=16777619u; }
  char t[64]; sprintf(t,"%s.used",tag);
  st_out(t,h);
}

static void pp_img(const char *tag, image *im)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,((unsigned)im->width()<<16)|(unsigned)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width());
}

static void pp_file_hash(const char *tag, const char *fn)
{
  FILE *f=fopen(fn,"rb");
  if (!f) { st_out(tag,0xfeedface); return; }
  unsigned char b[8192]; int n=fread(b,1,sizeof(b),f); fclose(f);
  st_out(tag,n); st_bytes(tag,b,n);
}

// write a header token; sometimes preceded by a comment line, random whitespace
static void pp_ws(FILE *f)
{
  static const char *w[]={" ","\n","\t","  ","\r\n"," \n"};
  fputs(w[st_range(6)],f);
}
static void pp_comment(FILE *f)
{
  if (st_range(4)==0)
  {
    static const char *c[]={"# a comment\n","#x\n","# 12 34 56\n","#\n"};
    fputs(c[st_range(4)],f);
  }
}

static void pp_gen(const char *fn, int w, int h, int maxc, int style, int nouter)
{
  FILE *f=fopen(fn,"wb");
  if (style==1) { fputs("P3 1 1 255\n",f); fputc(1,f); fputc(2,f); fputc(3,f); fclose(f); return; } // P3: rejected
  if (style==2) { fputs("P6 ab12 3 255\n",f); fclose(f); return; }  // non numeric
  if (style==3) { fputs("",f); fclose(f); return; }                 // empty file
  fputs("P6",f);
  int v[3]={w,h,maxc};
  for (int i=0;i<3;i++)
  {
    pp_ws(f); pp_comment(f);
    fprintf(f,"%d",v[i]);
    if (i<2 && st_range(2)) { pp_ws(f); }
    else if (i<2) fputc(' ',f);
  }
  fputc('\n',f);        // consumed by fgets(buf,30,fp) in read_ppm
  int ncol=1+st_range(nouter);
  unsigned char pool[64][3];
  for (int i=0;i<ncol;i++) for (int k=0;k<3;k++) pool[i][k]=st_range(256);
  for (int y=0;y<h;y++) for (int x=0;x<w;x++)
  {
    int c=st_range(ncol);
    for (int k=0;k<3;k++)
    {
      unsigned char b=ncol==64 ? (unsigned char)st_range(256) : pool[c][k];
      if (st_range(30)==0) b=st_range(2) ? 0 : 255;
      fputc(b,f);
    }
  }
  fclose(f);
}

ST_TEST(ppmread)
{
  st_seed(0x707068);
  char fn[100]; pp_path(fn,"r");
  int types[4]={0,PPM_REG,PPM_R3G3B2,PPM_BW};
  for (int it=0;it<1500;it++)
  {
    int style=st_range(20)==0 ? 1+st_range(3) : 0;
    int w=1+st_range(it%7==0 ? 40 : 9), h=1+st_range(it%5==0 ? 30 : 7);
    int maxc=st_range(4)==0 ? 255 : 1+st_range(255);
    int pt=types[st_range(4)];
    pp_gen(fn,w,h,maxc,style,st_range(3)==0 ? 64 : 1+st_range(12));
    palette *pal=NULL;
    int pre=st_range(3);
    if (pre)
    {
      pal=new palette;
      int n=st_range(pre==2 ? 200 : 20);
      for (int i=0;i<n;i++) pal->add_color(st_range(256),st_range(256),st_range(256));
    }
    image *im=read_ppm(fn,pal,pt);
    char t[64];
    sprintf(t,"read.%d",it); pp_img(t,im);
    st_out("read.err",last_error());
    if (pal) { sprintf(t,"read.pal%d",it); pp_pstate(t,pal); }
    else st_out("read.nopal",1);
    if (im) delete im;
    if (pal) delete pal;
  }
  unlink(fn);
}

ST_TEST(ppmwrite)
{
  st_seed(0x707077);
  char fn[100]; pp_path(fn,"w");
  for (int it=0;it<600;it++)
  {
    int w=1+st_range(it%6==0 ? 50 : 12), h=1+st_range(it%4==0 ? 30 : 9);
    image *im=new image(w,h);
    for (int y=0;y<h;y++) { unsigned char *s=im->scan_line(y); for (int x=0;x<w;x++) s[x]=st_range(5)==0 ? 255 : st_range(256); }
    palette *pal=new palette;
    for (int i=0;i<256;i++) pal->set(i,st_range(256),st_range(256),st_range(256));
    write_ppm(im,pal,fn);
    st_out("write.err",last_error());
    char t[64]; sprintf(t,"write.%d",it);
    pp_file_hash(t,fn);
    // round trip
    palette *p2=NULL;
    image *r=read_ppm(fn,p2,it%2 ? PPM_REG : PPM_R3G3B2);
    sprintf(t,"rt.%d",it); pp_img(t,r);
    if (p2) { pp_pstate("rt.pal",p2); delete p2; }
    st_out("rt.err",last_error());
    if (r) delete r;
    delete im; delete pal;
  }
  // unwritable target
  image *im=new image(2,2); palette *pal=new palette;
  for (int i=0;i<4;i++) im->scan_line(0)[i%2]=i;
  write_ppm(im,pal,(char*)"/nonexistent_dir_hl/x.ppm");
  st_out("write.fail.err",last_error());
  delete im; delete pal;
  unlink(fn);
}
#endif
