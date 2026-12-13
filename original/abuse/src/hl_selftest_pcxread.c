#ifdef HEADLESS
// PCX reader/writer (imlib/pcxread.c): synthetic files in /tmp, own RLE encoder
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "image24.hpp"
#include "palette.hpp"
#include "specs.hpp"
#include "pcxread.hpp"

static void px_path(char *p, const char *tag) { sprintf(p,"/tmp/hl_pcx_%s_%d.pcx",tag,(int)getpid()); }

static void px_img(const char *tag, image *im)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,((unsigned)im->width()<<16)|(unsigned)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width());
}
static void px_img24(const char *tag, image24 *im)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,((unsigned)im->width()<<16)|(unsigned)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width()*3);
}
static void px_pal(const char *tag, palette *p)
{
  if (!p) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,p->pal_size());
  st_bytes(tag,p->addr(),p->pal_size()*3);
}
static void px_file_hash(const char *tag, const char *fn)
{
  FILE *f=fopen(fn,"rb");
  if (!f) { st_out(tag,0xfeedface); return; }
  static unsigned char b[40000]; int n=fread(b,1,sizeof(b),f); fclose(f);
  st_out(tag,n); st_bytes(tag,b,n);
}

static unsigned char px_buf[200000];
static int px_n;
static void pb(int v) { px_buf[px_n++]=v; }
static void ps(int v) { pb(v&255); pb((v>>8)&255); }

static void px_header(int manu, int planes, int bpp, int w, int h, int xmin, int ymin)
{
  px_n=0;
  pb(manu); pb(st_range(6)); pb(1); pb(bpp);
  ps(xmin); ps(ymin); ps(xmin+w-1); ps(ymin+h-1);
  ps(st_range(65536)); ps(st_range(65536));
  for (int i=0;i<48;i++) pb(st_range(256));
  pb(st_range(256)); pb(planes);
  ps(w); ps(st_range(3));
  for (int i=0;i<58;i++) pb(st_range(256));
}

// encode one scan line (w values written to px_buf), values come from vals[]; allows
// zero-length runs, runs of 1 for values >=0xc0 and a final run crossing the line end
// (extra pixels are overwritten later by the next line)
static void px_encode_line(const unsigned char *vals, int w, int extra_ok)
{
  int pos=0;
  while (pos<w)
  {
    if (st_range(12)==0) { pb(0xc0); pb(st_range(256)); }          // empty run
    int n=1;
    while (pos+n<w && vals[pos+n]==vals[pos] && n<63) n++;
    if (n==1 && vals[pos]<0xc0 && st_range(8)) pb(vals[pos]);
    else
    {
      int nn=n;
      if (pos+n==w && extra_ok>0 && st_range(3)==0 && n<63)
      { nn=n+1+st_range(extra_ok<63-n ? extra_ok : 63-n); }  // crosses the line end
      pb(0xc0|nn); pb(vals[pos]);
    }
    pos+=n;
  }
}

static void px_fill_line(unsigned char *v, int w, int mode)
{
  int i=0;
  while (i<w)
  {
    int run=1+(st_range(3)==0 ? st_range(70) : st_range(4));
    int val;
    int m=st_range(5);
    if (mode==1) val= m==0 ? st_range(4) : 0xbd+st_range(8);
    else val= m==0 ? 0xc0 : (m==1 ? 0x3f+st_range(3) : (m==2 ? 255 : st_range(256)));
    if (val>255) val=255;
    for (int k=0;k<run && i<w;k++) v[i++]=val;
  }
}

static void px_write_buf(const char *fn)
{
  FILE *f=fopen(fn,"wb"); fwrite(px_buf,1,px_n,f); fclose(f);
}

ST_TEST(pcxread)
{
  st_seed(0x706378);
  char fn[100]; px_path(fn,"r");
  for (int it=0;it<1500;it++)
  {
    int is24=st_range(3)==0;
    int w=1+st_range(it%6==0 ? 150 : 12), h=1+st_range(it%4==0 ? 20 : 6);
    int xmin=st_range(4)==0 ? st_range(300) : 0, ymin=st_range(300);
    int bad=st_range(12)==0 ? 1+st_range(4) : 0;
    int manu= bad==1 ? 9+st_range(3)*2 : 10;
    int planes=is24 ? 3 : 1, bpp=8;
    if (bad==2) planes=2+st_range(3)*2;
    if (bad==3) bpp=1+st_range(4)*2;
    if (bad==4) planes=4;
    px_header(manu,planes,bpp,w,h,xmin,ymin);
    int mode=st_range(2);
    unsigned char line[2][200][3];
    for (int y=0;y<h;y++)
    {
      int extra= y<h-1 ? ((h-1-y)*w<63 ? (h-1-y)*w : 63) : 0;
      if (is24)
        for (int p=0;p<3;p++)
        {
          unsigned char v[200];
          px_fill_line(v,w,mode);
          px_encode_line(v,w,extra);
        }
      else
      {
        unsigned char v[200];
        px_fill_line(v,w,mode);
        px_encode_line(v,w,extra);
      }
    }
    (void)line;
    if (!is24)
    {
      int pm=st_range(4);
      if (pm<2) { pb(12); for (int i=0;i<768;i++) pb(st_range(256)); }
      else if (pm==2) { pb(st_range(12)); for (int i=0;i<50;i++) pb(st_range(256)); }
      else if (pm==3 && st_range(2)) { pb(13+st_range(200)); }
    }
    px_write_buf(fn);
    char t[64];
    (void)last_error();
    st_out("type",PCX_file_type(fn));
    st_out("type.err",last_error());
    (void)last_error();
    palette *pal=NULL;
    image *im=read_PCX(fn,pal);
    sprintf(t,"r8.%d",it); px_img(t,im);
    sprintf(t,"r8.pal%d",it); px_pal(t,pal);
    st_out("r8.err",last_error());
    image24 *i24=read_PCX24(fn);
    sprintf(t,"r24.%d",it); px_img24(t,i24);
    st_out("r24.err",last_error());
    if (im) delete im;
    if (pal) delete pal;
    if (i24) delete i24;
  }
  // header-only edge cases
  (void)last_error();
  st_out("nofile",PCX_file_type((char*)"/nonexistent_dir_hl/x.pcx"));
  st_out("nofile.err",last_error());
  { palette *pp=NULL; st_out("nofile8",read_PCX((char*)"/nonexistent_dir_hl/x.pcx",pp)==NULL); st_out("nofile24",read_PCX24((char*)"/nonexistent_dir_hl/x.pcx")==NULL); }
  (void)last_error();
  { FILE *f=fopen(fn,"wb"); fclose(f); }
  st_out("empty",PCX_file_type(fn));
  st_out("empty.err",last_error());
  for (int k=0;k<4;k++)
  {
    px_header(10,1,8,3,2,0,0);
    px_n=k==0 ? 1 : (k==1 ? 4 : (k==2 ? 64 : 127));
    px_write_buf(fn);
    (void)last_error();
    st_out("short",PCX_file_type(fn));
    st_out("short.err",last_error());
  }
  unlink(fn);
}

ST_TEST(pcxwrite)
{
  st_seed(0x706377);
  char fn[100]; px_path(fn,"w");
  for (int it=0;it<800;it++)
  {
    int w=1+st_range(it%5==0 ? 200 : 14), h=1+st_range(it%4==0 ? 12 : 5);
    image *im=new image(w,h);
    int mode=st_range(3);
    for (int y=0;y<h;y++)
    {
      unsigned char v[256];
      px_fill_line(v,w,mode==2 ? 1 : 0);
      unsigned char *s=im->scan_line(y);
      for (int x=0;x<w;x++) s[x]= mode==1 ? (unsigned char)st_range(256) : v[x];
    }
    palette *pal=new palette;
    for (int i=0;i<256;i++) pal->set(i,st_range(256),st_range(256),st_range(256));
    (void)last_error();
    write_PCX(im,pal,fn);
    st_out("write.err",last_error());
    char t[64]; sprintf(t,"write.%d",it);
    px_file_hash(t,fn);
    st_out("wtype",PCX_file_type(fn));
    palette *p2=NULL;
    image *r=read_PCX(fn,p2);
    sprintf(t,"rt.%d",it); px_img(t,r);
    px_pal("rt.pal",p2);
    int same=r!=NULL && r->width()==w && r->height()==h;
    for (int y=0;same && y<h;y++) if (memcmp(r->scan_line(y),im->scan_line(y),w)) same=0;
    st_out("rt.same",same);
    if (p2) delete p2;
    if (r) delete r;
    delete im; delete pal;
  }
  image *im=new image(2,2); palette *pal=new palette;
  (void)last_error();
  write_PCX(im,pal,(char*)"/nonexistent_dir_hl/x.pcx");
  st_out("write.fail.err",last_error());
  delete im; delete pal;
  unlink(fn);
}
#endif
