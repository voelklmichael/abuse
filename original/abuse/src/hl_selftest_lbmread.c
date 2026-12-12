#ifdef HEADLESS
// lbmread (imlib/lbmread.c): synthetic IFF/ILBM files, own RLE encoder.  read_lbm() ignores its filename and
// always opens /cam/amur/set/city/city1.lbm; this driver interposes fopen() to redirect exactly that path to a
// per-process file in /tmp (everything else goes to fopen64).
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "lbmread.hpp"

extern "C" FILE *fopen64(const char *name, const char *mode);
static char lb_redirect[100];
extern "C" FILE *fopen(const char *name, const char *mode)
{
  if (lb_redirect[0] && !strcmp(name,"/cam/amur/set/city/city1.lbm")) name=lb_redirect;
  return fopen64(name,mode);
}

static unsigned char lb[200000];   // the file
static int ln;
static unsigned char bd[200000];   // BODY payload
static int bn;
static void lb_b(int v) { lb[ln++]=(unsigned char)v; }
static void lb_be16(int v) { lb_b((v>>8)&255); lb_b(v&255); }
static void lb_be32(unsigned v) { lb_b((v>>24)&255); lb_b((v>>16)&255); lb_b((v>>8)&255); lb_b(v&255); }
static void lb_tag(const char *t) { for (int i=0;i<4;i++) lb_b(t[i]); }
static void lb_patch32(int at, unsigned v)
{ lb[at]=(v>>24)&255; lb[at+1]=(v>>16)&255; lb[at+2]=(v>>8)&255; lb[at+3]=v&255; }

static void lb_bmhd(int w, int h, int compr)
{
  lb_tag("BMHD"); lb_be32(20);
  lb_be16(w); lb_be16(h); lb_be16(st_range(65536)); lb_be16(st_range(65536));
  lb_b(st_range(256)); lb_b(st_range(256)); lb_b(compr); lb_b(st_range(256));
  lb_be16(st_range(65536)); lb_b(st_range(256)); lb_b(st_range(256));
  lb_be16(st_range(65536)); lb_be16(st_range(65536));
}

static void lb_junk(void)
{
  static const char *tags[]={"ANNO","TEXT","GRAB","DPPS","CRNG"};
  int n=st_range(40);
  lb_tag(tags[st_range(5)]); lb_be32(n);
  for (int i=0;i<n;i++) lb_b(st_range(256));
  if (n&1) lb_b(0);
}

static void lb_cmap(void)
{
  lb_tag("CMAP"); lb_be32(768);
  for (int i=0;i<768;i++) lb_b(st_range(256));
}

// one row, RLE: literal runs (c=0..127 -> c+1 bytes), repeat runs (c=129..255 -> 257-c copies), no-op 0x80
static void lb_rle_row(int w)
{
  int rem=w;
  while (rem>0)
  {
    if (st_range(8)==0) bd[bn++]=0x80;
    if (rem>=2 && st_range(2))
    {
      int maxk= rem<128 ? rem : 128;
      int k=2+st_range(maxk-1);
      bd[bn++]=257-k;
      bd[bn++]=st_range(256);
      rem-=k;
    }
    else
    {
      int maxk= rem<128 ? rem : 128;
      int k=1+st_range(maxk);
      bd[bn++]=k-1;
      for (int i=0;i<k;i++) bd[bn++]=st_range(256);
      rem-=k;
    }
  }
}

static void lb_body(int w, int h, int compr)
{
  bn=0;
  if (compr==0)
    for (int i=0;i<w*h;i++) bd[bn++]=st_range(256);
  else
    for (int y=0;y<h;y++) lb_rle_row(w);
  lb_tag("BODY"); lb_be32(bn);
  for (int i=0;i<bn;i++) lb_b(bd[i]);
  if (bn&1) lb_b(0);
}

static void st_img_obs(image *im, int w, int h, int compr)
{
  st_out("lbm.wh",((unsigned)im->width()<<16)|(unsigned short)im->height());
  if (compr==0) st_bytes("lbm.img",im->scan_line(0),w);      // uncompressed: only row 0 is defined (see C++ bug)
  else for (int y=0;y<h;y++) st_bytes("lbm.img",im->scan_line(y),w);
}

ST_TEST(lbmread)
{
  st_seed(0x6c626d);
  char fn[100];
  sprintf(fn,"/tmp/hl_lbm_%d.lbm",(int)getpid());
  strcpy(lb_redirect,fn);
  char dummy[16]="city1.lbm";
  for (int it=0;it<3000;it++)
  {
    ln=0; bn=0;
    int kind=st_range(16);
    int w=1+st_range(it%7==0 ? 300 : 40), h=1+st_range(it%5==0 ? 40 : 8);
    int r=st_range(10);
    int compr= r<4 ? 0 : (r<8 ? 1 : 2+st_range(254));
    if (kind==6 && compr==0) compr=1;
    int bodyat=-1, trunc=0;

    // FORM header: "FORM", size (patched below), "PBM " (or "ILBM" for kind 1)
    if (kind==0) lb_tag(st_range(2) ? "FORX" : "form"); else lb_tag("FORM");
    lb_be32(0);
    lb_tag(kind==1 ? "ILBM" : "PBM ");

    if (kind==2) { int n=st_range(4); for (int i=0;i<n;i++) lb_junk(); }
    else if (kind==3) lb_body(w,h,compr);            // BODY without BMHD: skipped, no image
    else if (kind==4)                                // BMHD with w==0 or h==0: BODY skipped
    {
      if (st_range(2)) w=0; else h=0;
      lb_bmhd(w,h,compr);
      lb_body(w ? w : 1,h ? h : 1,compr);
    }
    else if (kind==5) { lb_bmhd(w,h,compr); lb_cmap(); if (st_range(2)) lb_junk(); }
    else
    {
      int nj=st_range(3);
      for (int i=0;i<nj;i++) lb_junk();
      lb_bmhd(w,h,compr);
      if (st_range(3)==0) lb_junk();
      if (st_range(3)==0) lb_cmap();
      if (st_range(4)==0) lb_junk();
      bodyat=ln;
      lb_body(w,h,compr);
      if (st_range(16)==0) lb_body(w,h,compr);   // a second BODY deletes the first image
      if (kind==6) trunc=bodyat+8+1+st_range(bn>1 ? bn-1 : 1);   // cut inside the BODY payload
    }

    int total=ln;
    if (kind==6 && trunc && total>trunc) { ln=trunc; total=ln; }
    int v=total-8;
    if (kind==7) v-=1+st_range(20);
    else if (kind!=6 && st_range(8)==0) v+=1+st_range(20);
    lb_patch32(4,(unsigned)v);
    if (kind!=6) for (int i=0;i<1024;i++) lb_b(0);    // padding so that the parser never reads past EOF

    FILE *f=fopen(fn,"wb");
    fwrite(lb,1,ln,f);
    fclose(f);

    palette *p0=NULL, *pal=NULL;
    if (st_range(3)==0)
    {
      p0=new palette(2);
      unsigned char *c=(unsigned char *)p0->addr();
      for (int i=0;i<6;i++) c[i]=st_range(256);
      pal=p0;
    }
    clear_errors();
    image *im=read_lbm(dummy,pal);
    st_out("lbm.ret",im!=NULL);
    st_out("lbm.err",(unsigned long)last_error());
    if (im) st_img_obs(im,im->width(),im->height(),compr);
    if (pal==p0) st_out("lbm.palsame",1); else st_out("lbm.palsame",0);
    if (pal)
    {
      st_out("lbm.pal",pal->pal_size());
      st_bytes("lbm.pal",pal->addr(),pal->pal_size()*3);
    }
    else st_out("lbm.pal",0xffffffffUL);
    if (im) delete im;
    if (pal && pal!=p0) delete pal;
    if (p0) delete p0;
  }
  unlink(fn);
}
#endif
