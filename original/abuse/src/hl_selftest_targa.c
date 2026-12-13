#ifdef HEADLESS
// load_targa (imlib/targa.c): 32 bit raw/RLE TGA loader, files synthesised in /tmp
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "specs.hpp"
#include "targa.hpp"

static unsigned char tg_buf[400000];
static int tg_n;
static void pb(int v) { tg_buf[tg_n++]=v; }
static void ps(int v) { pb(v&255); pb((v>>8)&255); }

static void tg_header(int id, int cmap, int type, int w, int h, int bpp)
{
  tg_n=0;
  pb(id); pb(cmap); pb(type);
  ps(st_range(65536)); ps(st_range(65536)); pb(st_range(256));
  ps(st_range(65536)); ps(st_range(65536));
  ps(w); ps(h); pb(bpp); pb(st_range(256));
}

static void tg_pix(int a_mode, const unsigned char *rgb)
{
  // B G R A
  pb(rgb[2]); pb(rgb[1]); pb(rgb[0]);
  int a = a_mode==0 ? 0 : (a_mode==1 ? 255 : st_range(256));
  pb(a);
}

static void tg_rndpix(unsigned char *rgb)
{
  int m=st_range(4);
  for (int i=0;i<3;i++) rgb[i]= m==0 ? (st_range(2)*255) : (m==1 ? st_range(4)*85 : st_range(256));
}

static palette *tg_pal(int round)
{
  palette *p=new palette(256);
  for (int i=0;i<256;i++)
  {
    if (round%3==0) p->set(i,st_range(256),st_range(256),st_range(256));
    else if (round%3==1) p->set(i,(i*3)&255,(i*5)&255,i);
    else p->set(i,i&0x3f,st_range(256),st_range(2)*255);
    if (st_range(4)) p->set_used(i); else p->set_unused(i);
  }
  return p;
}

static void tg_write(const char *path)
{
  FILE *f=fopen(path,"wb");
  fwrite(tg_buf,1,tg_n,f);
  fclose(f);
}

static void tg_obs(const char *tag, image *im, int hashpix)
{
  if (!im) { st_out(tag,0xdead); return; }
  st_out(tag,(im->width()<<16)^(unsigned short)im->height());
  if (hashpix)
    for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width());
  delete im;
}

// RLE body for w*h pixels; packets never cross a row boundary (the C++ would overrun the row)
static void tg_rle_body(int w, int h, int alpha_mode, int style)
{
  unsigned char last[3]={1,2,3};
  for (int y=0;y<h;y++)
  {
    int x=0;
    while (x<w)
    {
      int left=w-x;
      int n=1+st_range(style==0 ? 4 : (style==1 ? 128 : 20));
      if (n>left) n=left;
      if (st_range(2))
      {
        pb(0x80|(n-1));
        unsigned char c[3];
        if (st_range(3)==0) memcpy(c,last,3); else tg_rndpix(c);   // repeats exercise the colour cache
        memcpy(last,c,3);
        int am=alpha_mode; if (am==3) am=st_range(3)==0 ? 0 : 1;
        tg_pix(am==3?2:am,c);
      }
      else
      {
        pb(n-1);
        for (int i=0;i<n;i++)
        {
          unsigned char c[3]; tg_rndpix(c);
          int am=alpha_mode; if (am==3) am=st_range(3)==0 ? 0 : 1;
          tg_pix(am==3?2:am,c);
        }
      }
      x+=n;
    }
  }
}

ST_TEST(targa_load)
{
  char path[128];
  sprintf(path,"/tmp/abuse_st_targa_%d.tga",(int)getpid());
  char miss[128];
  sprintf(miss,"/tmp/abuse_st_targa_missing_%d.tga",(int)getpid());
  unlink(miss);

  // missing file
  { palette *p=tg_pal(0); tg_obs("missing",load_targa(miss,p),1); delete p; }

  for (int round=0;round<400;round++)
  {
    palette *p=tg_pal(round);
    int w,h;
    int sz=st_range(5);
    if (sz==0) { w=1; h=1+st_range(5); }
    else if (sz==1) { w=1+st_range(8); h=1+st_range(8); }
    else if (sz==2) { w=100+st_range(300); h=1+st_range(6); }
    else if (sz==3) { w=128; h=1+st_range(4); }
    else { w=1+st_range(40); h=1+st_range(40); }
    int style=st_range(3);
    int am=st_range(4);   // 0 transparent, 1 opaque, 2 random alpha, 3 transparent/opaque mix
    char tag[32]; sprintf(tag,"rle%d",round&7);

    tg_header(st_range(2)?0:st_range(30),0,10,w,h,32);
    tg_rle_body(w,h,am,style);
    tg_write(path);
    tg_obs(tag,load_targa(path,p),1);
    delete p;
  }

  // raw / uncompressed type 2: loader reads nothing after the header (pixels are not defined), observe size only
  for (int round=0;round<40;round++)
  {
    palette *p=tg_pal(round);
    int w=1+st_range(50),h=1+st_range(50);
    tg_header(st_range(256),0,2,w,h,32);
    for (int i=0;i<w*h;i++) { unsigned char c[3]; tg_rndpix(c); tg_pix(2,c); }
    tg_write(path);
    tg_obs("raw",load_targa(path,p),0);
    delete p;
  }

  // rejected headers
  for (int round=0;round<200;round++)
  {
    palette *p=tg_pal(round);
    int w=1+st_range(10),h=1+st_range(10);
    int kind=st_range(5);
    int cmap=0,type=10,bpp=32;
    if (kind==0) cmap=st_range(2)?1:1+st_range(255);
    else if (kind==1) { do type=st_range(256); while (type==2 || type==10); }
    else if (kind==2) { do bpp=st_range(256); while (bpp==32); }
    else if (kind==3) { cmap=1+st_range(255); type=st_range(256); bpp=st_range(256); }
    else { type=st_range(2)?2:10; bpp=24; }
    tg_header(st_range(256),cmap,type,w,h,bpp);
    tg_rle_body(w,h,2,0);
    tg_write(path);
    char tag[32]; sprintf(tag,"reject%d",kind);
    tg_obs(tag,load_targa(path,p),1);
    delete p;
  }

  // header only / empty files
  { palette *p=tg_pal(1);
    tg_n=0; tg_write(path); tg_obs("empty",load_targa(path,p),0);
    delete p; }

  unlink(path);
}
#endif
