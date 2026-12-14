#ifdef HEADLESS
// XWD and BMP readers/writers (imlib/xwdread.c): synthetic files in /tmp (pid-unique names) written by
// our own encoders. The C++ globals of xwdread.c are saved and restored around the group, and the
// last error code too. Only inputs the C++ accepts are used: an invalid readxwd input would exit() or
// dereference NULL in both builds, so error paths are driven through getinit() directly.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "image24.hpp"
#include "palette.hpp"
#include "xwdread.hpp"

// xwdread.c globals and file-local functions (same definitions, C++ linkage)
struct BMP_header
{
  char id[2];
  long filesize;
  short reserved[2];
  long headersize,infosize,width,height;
  short biplanes,bits;
  long bicompression, bisizeimage, bixpelspermeter, biypelspermeter,
       biclrused,biclrimportant;
};
extern BMP_header bmp;
extern int bits_per_item, bits_used, bit_shift, bits_per_pixel, pixel_mask;
extern int bit_order, byte_swap;
extern char buf[4];
extern unsigned char *byteP;
extern unsigned short *shortP;
extern unsigned long *longP;
image *getinit(FILE *file, palette *&pal, int *padrightP);
void getimage(FILE *file, image *im, int pad);
int getpixnum(FILE *file);
short bs_short(short s);
int bs_int(int i);
long bs_long(long l);
int read_BMP_header(FILE *fp);
int write_BMP_header(FILE *fp);

struct xw_state
{
  BMP_header b;
  int ibi, ibu, ibs, ibp, ipm, ibo, ibsw;
  char b4[4];
  unsigned char *bp;
  unsigned short *sp;
  unsigned long *lp;
};
static void xw_save(xw_state &s)
{
  s.b=bmp; s.ibi=bits_per_item; s.ibu=bits_used; s.ibs=bit_shift; s.ibp=bits_per_pixel;
  s.ipm=pixel_mask; s.ibo=bit_order; s.ibsw=byte_swap; memcpy(s.b4,buf,4);
  s.bp=byteP; s.sp=shortP; s.lp=longP;
}
static void xw_restore(const xw_state &s)
{
  bmp=s.b; bits_per_item=s.ibi; bits_used=s.ibu; bit_shift=s.ibs; bits_per_pixel=s.ibp;
  pixel_mask=s.ipm; bit_order=s.ibo; byte_swap=s.ibsw; memcpy(buf,s.b4,4);
  byteP=s.bp; shortP=s.sp; longP=s.lp;
}

static char xw_path[100];
static void xw_path_init(const char *tag) { sprintf(xw_path,"/tmp/hl_xwd_%s_%d.bin",tag,(int)getpid()); }

static void xw_img(const char *tag, image *im)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,((unsigned)im->width()<<16)|(unsigned)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width());
}
static void xw_img24(const char *tag, image24 *im)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,((unsigned)im->width()<<16)|(unsigned)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width()*3);
}
static void xw_pal(const char *tag, palette *p)
{
  if (!p) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,p->pal_size());
  st_bytes(tag,p->addr(),p->pal_size()*3);
}
static void xw_globals(const char *tag)
{
  st_out(tag,bits_per_item); st_out(tag,bits_used); st_out(tag,bit_shift);
  st_out(tag,bits_per_pixel); st_out(tag,pixel_mask); st_out(tag,bit_order);
  st_out(tag,byte_swap); st_bytes(tag,buf,4);
}
static void xw_bmp_globals(const char *tag)
{
  st_out(tag,(unsigned long)(unsigned char)bmp.id[0]); st_out(tag,(unsigned long)(unsigned char)bmp.id[1]);
  st_out(tag,bmp.filesize); st_out(tag,bmp.reserved[0]); st_out(tag,bmp.reserved[1]);
  st_out(tag,bmp.headersize); st_out(tag,bmp.infosize); st_out(tag,bmp.width); st_out(tag,bmp.height);
  st_out(tag,bmp.biplanes); st_out(tag,bmp.bits); st_out(tag,bmp.bicompression);
  st_out(tag,bmp.bisizeimage); st_out(tag,bmp.bixpelspermeter); st_out(tag,bmp.biypelspermeter);
  st_out(tag,bmp.biclrused); st_out(tag,bmp.biclrimportant);
}

// ---- byte buffer used by the encoders ----
static unsigned char xb[70000];
static int xn;
static void xb_put(unsigned long v, int nbytes, int be)   // v in nbytes, big or little endian
{
  for (int i=0;i<nbytes;i++)
  {
    int sh= be ? (nbytes-1-i)*8 : i*8;
    xb[xn++]=(unsigned char)(v>>sh);
  }
}
static void xb_rand(int n) { for (int i=0;i<n;i++) xb[xn++]=(unsigned char)st_range(256); }
static void xb_write(const char *fn)
{
  FILE *f=fopen(fn,"wb");
  if (f) { fwrite(xb,1,xn,f); fclose(f); }
}

// X11 XWD file: 25 xwdval fields (100 bytes), junk up to 800 bytes, colormap, pixel bits
struct xwp
{
  int be, W, H, bpp, unit, ncol, jn, bpl_extra, depth, bad;
};
// bad: 0 valid, 1 bad version, 2 junk cut short, 3 pixmap_depth>8, 4 bits_per_rgb>8, 5 ncolors>256,
//      6 pixmap_format!=ZPixmap, 7 bitmap_unit not 8/16/32, 8 colormap cut short, 9 pixel data cut short
static int xw_make(const struct xwp &p)
{
  unsigned long f[25];
  int bpl=(p.W*p.bpp+7)/8+p.bpl_extra;
  xn=0;
  f[0]=100+p.jn;
  f[1]=7;
  f[2]=2;
  f[3]=p.depth;
  f[4]=p.W; f[5]=p.H; f[6]=0; f[7]=st_range(2); f[8]=p.unit; f[9]=st_range(2); f[10]=8;
  f[11]=p.bpp; f[12]=bpl; f[13]=st_range(6);
  f[14]=st_rand()&0xffffff; f[15]=st_rand()&0xffffff; f[16]=st_rand()&0xffffff;
  f[17]=8; f[18]=p.ncol; f[19]=p.ncol; f[20]=p.W; f[21]=p.H;
  f[22]=(unsigned long)(long)(st_range(200)-100); f[23]=(unsigned long)(long)(st_range(200)-100);
  f[24]=st_range(4);
  if (p.bad==1)
  {
    do f[1]=st_rand(); while (f[1]==7 || f[1]==0x07000000UL);
  }
  if (p.bad==3) f[3]=9+st_range(5);
  if (p.bad==4) f[17]=9+st_range(3);
  if (p.bad==5) f[19]=257+st_range(10);
  if (p.bad==6) f[2]= st_range(2) ? 0 : (st_range(2) ? 1 : 3);
  if (p.bad==7) f[8]= st_range(2) ? 4 : (st_range(2) ? 12 : 64);
  for (int i=0;i<25;i++) xb_put(f[i],4,p.be);
  xb_rand(p.jn);
  int ncol=p.ncol;
  if (p.bad==8) ncol= ncol>1 ? 1+st_range(ncol-1) : 0;   // fewer entries than colormap_entries
  for (int i=0;i<ncol;i++)
  {
    xb_put(i,4,1);                      // pixel: big-endian on purpose (see xwdread.c colormap swaps)
    xb_put(st_range(65536),2,1); xb_put(st_range(65536),2,1); xb_put(st_range(65536),2,1);
    xb_rand(2);
  }
  if (p.bad==8) return xn;              // file ends inside the colormap (no pixel bytes that could be read as entries)
  int npix=p.H*bpl+16;
  if (p.bad==9) npix=(p.H*bpl)/2;
  xb_rand(npix);
  if (p.bad==2) xn=100+p.jn/2;          // file ends inside the junk
  return xn;
}

// BMP header (54 bytes, little endian)
static void xb_bmp_header(int id0, int id1, long filesize, long width, long height, int bits)
{
  xn=0;
  xb_put((unsigned char)id0,1,0); xb_put((unsigned char)id1,1,0);
  xb_put(filesize,4,0); xb_put(0,2,0); xb_put(0,2,0);
  xb_put(40,4,0); xb_put(40,4,0);
  xb_put(width,4,0); xb_put(height,4,0);
  xb_put(1,2,0); xb_put(bits,2,0);
  for (int i=0;i<6;i++) xb_put(0,4,0);
}

static int xw_round4(int v) { return (v+3)&~3; }

// readxwd: the whole reader on a valid file; the result is observed and freed
static void xw_read_full(const char *tag, const char *fn)
{
  palette *pal=NULL;
  image *im=readxwd((char *)fn,pal);
  xw_img(tag,im);
  xw_pal(tag,pal);
  xw_globals(tag);
  if (im) delete im;
  if (pal) delete pal;
}

// getinit + (getpixnum loop | getimage) on a file; error code and results observed
static void xw_getinit(const char *tag, const char *fn, int mode, int pixels)
{
  FILE *f=fopen(fn,"rb");
  palette *pal=NULL;
  int pad=-99;
  (void)last_error();
  image *im=getinit(f,pal,&pad);
  st_out(tag,im ? 1 : 0);
  st_out(tag,pad);
  st_out(tag,last_error());
  st_out(tag,pal ? 1 : 0);
  if (im)
  {
    xw_globals(tag);
    if (mode==0)
      for (int k=0;k<pixels;k++) st_out(tag,getpixnum(f));
    else
    {
      getimage(f,im,pad);
      xw_img(tag,im);
      xw_pal(tag,pal);
    }
    xw_globals(tag);
    delete im;
    if (pal) delete pal;
    fclose(f);
  }
  // getinit closes the file itself on its error paths
}

ST_TEST(xwdread)
{
  xw_state s0;
  xw_save(s0);
  short e0=last_error();
  xw_path_init("main");
  char fn[100];
  strcpy(fn,xw_path);
  st_seed(0x78776400);

  // 1. byte swapping helpers
  for (int it=0;it<2000;it++)
  {
    unsigned v=st_rand();
    short s=(short)(v&0xffff);
    st_out("bs.short",(unsigned short)bs_short(s));
    st_out("bs.int",(unsigned)bs_int((int)v));
    st_out("bs.long",(unsigned)bs_long((long)v));
  }
  { short es[]={0,1,-1,0x7fff,(short)0x8000,0x100}; int ei[]={0,1,-1,0x7fffffff,(int)0x80000000,0x1000000};
    for (int i=0;i<6;i++) { st_out("bs.edge",(unsigned short)bs_short(es[i])); st_out("bs.edge",(unsigned)bs_int(ei[i])); st_out("bs.edge",(unsigned)bs_long(ei[i])); } }

  // 2. readxwd on valid files (both byte orders, all supported depths/units, padding, short pixel data)
  for (int it=0;it<400;it++)
  {
    struct xwp p;
    p.be=st_range(2);
    p.W=1+st_range(it%5==0 ? 70 : 20);
    p.H=1+st_range(it%4==0 ? 30 : 8);
    int bppc=st_range(10);
    p.bpp= bppc<4 ? 1+st_range(8) : (bppc<8 ? 8 : (bppc==8 ? 1+st_range(32) : 1));
    if (st_range(3)==0) p.bpp=1<<st_range(4);       // 1,2,4,8 (typical)
    p.unit= st_range(3)==0 ? 8 : (st_range(2) ? 16 : 32);
    p.ncol=1+st_range(256);
    p.jn= st_range(3)==0 ? st_range(801) : 0;
    p.bpl_extra= st_range(4)==0 ? st_range(4) : 0;
    p.depth=8; p.bad= (it%13==0) ? 9 : 0;
    xw_make(p);
    xb_write(fn);
    xw_read_full("rx",fn);
    xw_getinit("gi",fn,it%2,40);
  }

  // 3. getinit error paths (no pixel reads; the file is closed by getinit)
  for (int it=0;it<240;it++)
  {
    struct xwp p;
    p.be=st_range(2);
    p.W=1+st_range(12); p.H=1+st_range(6);
    p.bpp=1+st_range(8); p.unit=8*(1+st_range(4)); if (p.unit>32) p.unit=32;
    p.ncol=1+st_range(64);
    p.jn=4+st_range(40);
    p.bpl_extra=0; p.depth=8;
    p.bad=1+(it%8);
    xw_make(p);
    xb_write(fn);
    xw_getinit("ge",fn,0,0);
  }
  // 3b. the unsupported-bitmap_unit path with a fixed good file otherwise
  { struct xwp p={0,4,4,8,16,4,4,8,8,0}; p.bad=7; xw_make(p); xb_write(fn); xw_getinit("ge7",fn,0,0); }
  // 3c. nonexistent file: fopen NULL is not testable here (readxwd exits), getinit is not reached

  // 4. bit unpacker on hand-made streams (getpixnum with exhausted files, getimage with explicit pad)
  for (int it=0;it<120;it++)
  {
    struct xwp p;
    p.be=st_range(2);
    p.W=1+st_range(16); p.H=1+st_range(6);
    p.bpp=1+st_range(32);
    p.unit= st_range(2) ? 32 : (st_range(2) ? 16 : 8);
    p.ncol=1+st_range(16);
    p.jn=st_range(4)==0 ? st_range(60) : 0;
    p.bpl_extra=st_range(3);
    p.depth=8; p.bad= st_range(4)==0 ? 9 : 0;
    if (p.bpp>p.unit && st_range(2)) p.bpp=1+st_range(p.unit);
    xw_make(p);
    xb_write(fn);
    xw_getinit("gp",fn,0,p.W*p.H+8);     // more getpixnum() calls than pixels, into exhausted data
    xw_getinit("gm",fn,1,0);             // getimage with the header pad
  }

  // 5. BMP header round trip (write_BMP_header / read_BMP_header on the bmp global)
  for (int it=0;it<300;it++)
  {
    bmp.id[0]=(char)st_range(256); bmp.id[1]=(char)st_range(256);
    bmp.filesize=(long)st_rand(); bmp.reserved[0]=(short)st_rand(); bmp.reserved[1]=(short)st_rand();
    bmp.headersize=(long)st_rand(); bmp.infosize=(long)st_rand(); bmp.width=(long)st_rand();
    bmp.height=(long)st_rand(); bmp.biplanes=(short)st_rand(); bmp.bits=(short)st_rand();
    bmp.bicompression=(long)st_rand(); bmp.bisizeimage=(long)st_rand();
    bmp.bixpelspermeter=(long)st_rand(); bmp.biypelspermeter=(long)st_rand();
    bmp.biclrused=(long)st_rand(); bmp.biclrimportant=(long)st_rand();
    if (it%7==0) { bmp.filesize=0; bmp.width=-1; bmp.height=0x80000000L; }
    FILE *f=fopen(fn,"wb");
    st_out("bh.write",write_BMP_header(f));
    fclose(f);
    xw_bmp_globals("bh.before");
    memset(&bmp,0,sizeof(bmp));
    f=fopen(fn,"rb");
    st_out("bh.read",read_BMP_header(f));
    fclose(f);
    xw_bmp_globals("bh.after");
  }
  // 5b. short / empty headers: read_BMP_header stops at the first short read (no uninitialised reads)
  for (int k=0;k<1;k++)
  {
    FILE *f=fopen(fn,"wb");
    fclose(f);
    f=fopen(fn,"rb");
    memset(&bmp,0,sizeof(bmp));
    st_out("bh.short",read_BMP_header(f));
    fclose(f);
  }

  // 5c. bmp_bits on complete headers with various ids and depths, and on nonexistent/empty files
  for (int it=0;it<200;it++)
  {
    int ids[4][2]={{'B','M'},{'B','M'},{'X',st_range(256)},{st_range(256),'M'}};
    int c=st_range(4);
    int bits= st_range(3)==0 ? st_range(40) : (st_range(2) ? 8 : 24);
    xb_bmp_header(ids[c][0],ids[c][1],st_rand(),st_range(100),st_range(100),bits);
    xb_write(fn);
    st_out("bits",bmp_bits(fn));
    xw_bmp_globals("bits.g");
  }
  st_out("bits.none",bmp_bits((char *)"/nonexistent_dir_hl/x.bmp"));
  { FILE *f=fopen(fn,"wb"); fclose(f); }
  st_out("bits.empty",bmp_bits(fn));

  // 5d. read_bmp24 on complete 24-bit files (dims rounded up to a multiple of 4)
  for (int it=0;it<120;it++)
  {
    int W=1+st_range(it%3==0 ? 60 : 12), H=1+st_range(it%4==0 ? 20 : 6);
    int Wr=xw_round4(W), Hr=xw_round4(H);
    xb_bmp_header('B','M',54+Wr*Hr*3,W,H,24);
    if (it%11==0) xb[28]=8;             // not 24 bit: NULL
    xb_rand(Wr*Hr*3);
    xb_write(fn);
    image24 *im=read_bmp24(fn);
    xw_img24("b24",im);
    if (im) delete im;
  }
  st_out("b24.none",read_bmp24((char *)"/nonexistent_dir_hl/x.bmp")==NULL);
  for (int k=0;k<3;k++)
  {
    xb_bmp_header(k==0 ? 'B' : 'X','M',54,4,4,24);
    xb_write(fn);
    image24 *im=read_bmp24(fn);
    st_out("b24.bad",im ? 1 : 0);
    if (im) delete im;
  }

  // 5e. read_bmp (8 bit) on complete files, dims rounded up
  for (int it=0;it<120;it++)
  {
    int W=1+st_range(it%3==0 ? 60 : 12), H=1+st_range(it%4==0 ? 20 : 6);
    int Wr=xw_round4(W), Hr=xw_round4(H);
    xb_bmp_header('B','M',54+1024+Wr*Hr,W,H,it%9==0 ? 24 : 8);
    xb_rand(1024);
    xb_rand(Wr*Hr);
    xb_write(fn);
    palette *pal=NULL;
    image *im=read_bmp(pal,fn);
    xw_img("b8",im);
    xw_pal("b8.pal",pal);
    if (im) delete im;
    if (pal) delete pal;
  }
  { palette *pn=NULL; st_out("b8.none",read_bmp(pn,(char *)"/nonexistent_dir_hl/x.bmp")==NULL); }

  // 5f. write_bmp then read back: widths multiple of 4 (write_bmp copies bytes*4 bytes per row, so
  // other widths would read past the row, into uninitialised heap)
  for (int it=0;it<60;it++)
  {
    int W=4*(1+st_range(it%3==0 ? 12 : 3)), H=1+st_range(it%4==0 ? 20 : 6);
    image *im=new image(W,H);
    for (int y=0;y<H;y++) for (int x=0;x<W;x++) im->scan_line(y)[x]=(unsigned char)st_range(256);
    palette *pal=new palette(256);
    for (int i=0;i<256;i++) pal->set(i,st_range(256),st_range(256),st_range(256));
    write_bmp(im,pal,fn);
    xw_bmp_globals("wb.g");
    FILE *f=fopen(fn,"rb");
    static unsigned char back[200000];
    int n=fread(back,1,sizeof(back),f);
    fclose(f);
    st_out("wb.size",n);
    st_bytes("wb.file",back,n);
    palette *p2=NULL;
    image *r=read_bmp(p2,fn);
    xw_img("wb.img",r);
    xw_pal("wb.pal",p2);
    if (r) delete r;
    if (p2) delete p2;
    delete im;
    delete pal;
  }

  unlink(fn);
  xw_restore(s0);
  set_error(e0);
}
#endif
