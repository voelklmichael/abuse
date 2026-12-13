#ifdef HEADLESS
// GIF reader (imlib/gifread.c): synthetic GIF87a files in /tmp produced by an own LZW encoder.
// The pixel decoder (decoder.c) stays C++ in both builds; what is compared is the header/palette/
// error handling of read_gif.  Image bytes the decoder never writes are uninitialised memory, so only
// positions the decoder writes are hashed (positions are derived from a model of its line logic).
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "gifread.hpp"

// read_gif calls fclose(fp) twice on its success path (use after free): glibc aborts with "double free".
// While gf_guard is set this interposer swallows a repeated fclose of the same FILE (and counts calls),
// so the successful path can be observed.  Outside the guard it is a transparent forwarder.
#include <dlfcn.h>
static int gf_guard, gf_closes;
static FILE *gf_last_closed;
extern "C" int fclose(FILE *fp)
{
  static int (*real)(FILE *);
  if (!real) real=(int (*)(FILE *))dlsym(RTLD_NEXT,"fclose");
  if (gf_guard)
  {
    gf_closes++;
    if (fp==gf_last_closed) return -1;
    gf_last_closed=fp;
  }
  return real(fp);
}
static image *gf_read(char *fn, palette *&pal)
{
  gf_guard=1; gf_closes=0; gf_last_closed=NULL;
  image *im=read_gif(fn,pal);
  gf_guard=0;
  st_out("closes",gf_closes);
  return im;
}

static void gf_path(char *p, const char *tag) { sprintf(p,"/tmp/hl_gif_%s_%d.gif",tag,(int)getpid()); }

static unsigned char gf_buf[400000];
static int gf_n;
static void gb(int v) { gf_buf[gf_n++]=v; }
static void gs(int v) { gb(v&255); gb((v>>8)&255); }

// ---- LZW encoder (decoder-synchronised code width) ----
static unsigned char gf_lz[300000];
static int gf_lzn, gf_acc, gf_accbits;
static void lz_put(int code, int width)
{
  gf_acc|=code<<gf_accbits; gf_accbits+=width;
  while (gf_accbits>=8) { gf_lz[gf_lzn++]=gf_acc&255; gf_acc>>=8; gf_accbits-=8; }
}
static int gf_dict[4096*2][2];      // [slot] = {prefix, ch}
static int gf_hash[1<<16];          // open addressing, stores slot+1
static void lz_hreset() { memset(gf_hash,0,sizeof(gf_hash)); }
static int lz_find(int prefix, int ch, int nslots, int first)
{
  unsigned h=(prefix*31u+ch*7919u)&0xffff;
  while (gf_hash[h]) { int s=gf_hash[h]-1; if (gf_dict[s][0]==prefix && gf_dict[s][1]==ch) return s; h=(h+1)&0xffff; }
  (void)nslots;(void)first;
  return -1;
}
static void lz_add(int prefix, int ch, int slot)
{
  unsigned h=(prefix*31u+ch*7919u)&0xffff;
  while (gf_hash[h]) h=(h+1)&0xffff;
  gf_dict[slot][0]=prefix; gf_dict[slot][1]=ch; gf_hash[h]=slot+1;
}

// encode pix[0..n) with minimum code size c; clear_rate: 0=never extra clears, else 1/clear_rate per code
static void lz_encode(const unsigned char *pix, int n, int c, int clear_rate, int dbl_clear, int no_end)
{
  int clear=1<<c, ending=clear+1, newcodes=ending+1;
  int cs=c+1, top=1<<cs, dslot=newcodes, enext=newcodes;
  int first_after_clear=1;
  gf_lzn=0; gf_acc=0; gf_accbits=0;
  lz_hreset();
  #define EMIT(code) do { lz_put((code),cs); \
      if (first_after_clear) first_after_clear=0; \
      else { if (dslot<top) dslot++; if (dslot>=top && cs<12) { top<<=1; cs++; } } } while(0)
  #define EMIT_CLEAR() do { lz_put(clear,cs); cs=c+1; top=1<<cs; dslot=newcodes; enext=newcodes; first_after_clear=1; lz_hreset(); } while(0)
  EMIT_CLEAR();
  if (dbl_clear) EMIT_CLEAR();
  if (n>0)
  {
    int cur=pix[0];
    for (int i=1;i<n;i++)
    {
      int ch=pix[i];
      int s=lz_find(cur,ch,enext,newcodes);
      if (s>=0) { cur=s+newcodes; continue; }
      EMIT(cur);
      lz_add(cur,ch,enext-newcodes); enext++;
      cur=ch;
      if (enext>=4096 || (clear_rate && st_range(clear_rate)==0)) EMIT_CLEAR();
    }
    EMIT(cur);
  }
  if (!no_end) { lz_put(ending,cs); }
  if (gf_accbits) { gf_lz[gf_lzn++]=gf_acc&255; gf_acc=0; gf_accbits=0; }
}

static int gf_global_start, gf_global_n, gf_local_start, gf_local_n, gf_data_start;

static void gf_pixels(unsigned char *pix, int n, int maxv, int mode)
{
  int i=0;
  while (i<n)
  {
    int run, val;
    switch (mode)
    {
      case 0: run=1; val=st_range(maxv); break;                               // noise
      case 1: run=1+st_range(20); val=st_range(maxv); break;                  // runs
      case 2: run=1+(st_range(3)==0 ? st_range(300) : st_range(3)); val=st_range(maxv<3 ? maxv : 3); break;
      default: run=1; val=(i%7+i/13)%maxv; break;                             // pattern
    }
    for (int k=0;k<run && i<n;k++) pix[i++]=val;
  }
}

// builds one file in gf_buf; returns pixel count n via *npix, sets w,h
static unsigned char gf_pix[60000];
static int gf_npix;
static void gf_build(int w, int h, int mode)
{
  gf_n=0;
  const char *magic="GIF87a";
  for (int i=0;i<6;i++) gb(magic[i]);
  gs(st_range(65536)); gs(st_range(65536));            // screen size (ignored)
  int gflag=st_range(2), gbits=st_range(8);
  gb((gflag?128:0)|(st_range(8)<<4)|(st_range(2)?8:0)|gbits);   // bit 3 and 4-6 free, size bits (low 3) = gbits
  // note: the loader uses (color_info&0x0f) so bit 3 must stay clear
  gf_n--; gb((gflag?128:0)|(st_range(8)<<4)|gbits);
  gb(st_range(256)); gb(st_range(256));
  gf_global_start=gf_n; gf_global_n=0;
  if (gflag) { gf_global_n=2<<gbits; for (int i=0;i<gf_global_n*3;i++) gb(st_range(256)); }
  else gf_global_start=-1;
  // junk before the image separator, never ','
  int junk=st_range(3)==0 ? st_range(20) : 0;
  for (int i=0;i<junk;i++) { int v; do v=st_range(256); while (v==',' ); gb(v); }
  if (st_range(3)==0)                                   // graphic control extension
  { gb(0x21); gb(0xf9); gb(4); gb(st_range(256)&0xf3); gb(st_range(40)); gb(0); gb(st_range(40)); gb(0); }
  gb(',');
  gs(st_range(65536)); gs(st_range(65536)); gs(w); gs(h);
  int lflag=st_range(3)==0, lbits=st_range(8), interlace=st_range(2);
  gb((lflag?128:0)|(interlace?64:0)|(st_range(8)<<3&0x30)|lbits);
  gf_local_start=-1; gf_local_n=0;
  if (lflag) { gf_local_start=gf_n; gf_local_n=2<<lbits; for (int i=0;i<gf_local_n*3;i++) gb(st_range(256)); }
  gf_data_start=gf_n;
  int c=2+st_range(8);                                   // min code size 2..9
  int maxv=1<<c;
  int total=h+(h-1)*w;
  int r=st_range(8);
  int n= r<5 ? total : (r==5 ? 1+st_range(total) : (r==6 ? total+1+st_range(2*w+3) : 1));
  if (h==1 && n>1 && r==6) n=1+st_range(w);
  if (n>60000) n=60000;
  gf_npix=n;
  gf_pixels(gf_pix,n,maxv,mode);
  lz_encode(gf_pix,n,c,st_range(3)==0 ? 1+st_range(200) : 0,st_range(8)==0,st_range(10)==0);
  gb(c);
  int pos=0;
  while (pos<gf_lzn)
  {
    int len=st_range(4)==0 ? 1+st_range(255) : 255; if (len>gf_lzn-pos) len=gf_lzn-pos;
    gb(len); memcpy(gf_buf+gf_n,gf_lz+pos,len); gf_n+=len; pos+=len;
  }
  gb(0);
}

static void gf_write(const char *fn, int len)
{
  FILE *f=fopen(fn,"wb"); if (len>0) fwrite(gf_buf,1,len,f); fclose(f);
}

static void gf_report(const char *tag, image *im, palette *pal, int w, int h, int npix, int full,
                      int T)
{
  char t[64];
  st_out("err",last_error());
  if (!im) { st_out("im",0xdeadbeef); }
  else
  {
    st_out("im",((unsigned)im->width()<<16)|(unsigned)im->height());
    if (full)
    {
      // positions written by the decoder: first line holds h pixels, later lines w pixels (image is w+1 wide)
      int W=im->width(), H=im->height();
      static unsigned char mark[70000]; int tot=W*H;
      if (tot<(int)sizeof(mark))
      {
        memset(mark,0,tot);
        for (int k=0;k<npix;k++)
        {
          int pos;
          if (k<H) pos=k;
          else { int r=k-H, y=1+r/(W-1); pos= y<H ? y*W+r%(W-1) : (H-1)*W+r%(W-1); }
          if (pos<tot) mark[pos]=1;
        }
        unsigned char *d=im->scan_line(0); unsigned hsh=2166136261u;
        for (int i=0;i<tot;i++) if (mark[i]) { hsh=(hsh^d[i])*16777619u; hsh=(hsh^(i&255))*16777619u; }
        sprintf(t,"%s.px",tag); st_out(t,hsh);
      }
    }
  }
  (void)w;(void)h;(void)T;
  if (!pal) st_out("pal",0xdeadbeef);
  else
  {
    st_out("pal",pal->pal_size());
  }
}

static void gf_palbytes(palette *pal, int T)
{
  if (!pal) return;
  int start=-1,n=0;
  if (gf_local_start>=0 && T>=gf_local_start) { start=gf_local_start; n=gf_local_n; }
  else if (gf_global_start>=0 && T>=gf_global_start) { start=gf_global_start; n=gf_global_n; }
  if (start<0) return;
  int avail=T-start; if (avail>n*3) avail=n*3;
  if (avail>pal->pal_size()*3) avail=pal->pal_size()*3;
  st_out("pal.n",avail);
  st_bytes("pal.b",pal->addr(),avail);
}

ST_TEST(gifread)
{
  st_seed(0x676966);
  char fn[100]; gf_path(fn,"r");
  for (int it=0;it<1200;it++)
  {
    int big=it%25==0;
    int w=1+st_range(big ? 90 : 14), h=1+st_range(big ? 60 : 9);
    if (it%7==0) { h=1+st_range(40); w=1+st_range(3); }          // tall: first line longer than width
    gf_build(w,h,st_range(4));
    int len=gf_n;
    int cut=-1;
    if (it%5==1) cut=st_range(gf_data_start+1);                    // truncation in header/palettes
    else if (it%5==2) cut=gf_data_start+st_range(len-gf_data_start+1);   // truncation in the pixel data
    if (cut>=0) len=cut;
    gf_write(fn,len);
    palette *pal=NULL;
    (void)last_error();
    image *im=gf_read(fn,pal);
    char tag[32]; sprintf(tag,"gif%d",it);
    gf_report(tag,im,pal,w,h,gf_npix, cut<0 || cut==gf_n, len);
    gf_palbytes(pal,len);
    st_out("sizes",im ? ((unsigned)w<<16|(unsigned)h) : 0);
    if (im) delete im;
    if (pal) delete pal;
    if (it%50==3)                                            // pre-set pal pointer is overwritten / kept
    {
      gf_write(fn,len);
      palette *pre=new palette(7); palette *keep=pre;
      image *i2=gf_read(fn,pre);
      st_out("pre.same",pre==keep);
      st_out("pre.err",last_error());
      if (pre && pre!=keep) delete pre;
      delete keep;
      if (i2) delete i2;
    }
  }
  // wrong magic bytes, bad code sizes, odd header values
  for (int it=0;it<300;it++)
  {
    gf_build(1+st_range(8),1+st_range(8),st_range(4));
    int kind=it%6;
    if (kind==0) gf_buf[3]='8'+(st_range(2)?1:0), gf_buf[4]='9';                    // GIF89a / GIF98a
    if (kind==1) gf_buf[5]='b';
    if (kind==2) gf_buf[st_range(6)]^=1<<st_range(7);
    if (kind==3) gf_buf[gf_data_start]= st_range(2)?1:10+st_range(200);              // bad code size
    if (kind==4) { for (int i=0;i<6;i++) gf_buf[i]=0; }
    if (kind==5) { gf_buf[0]='g'; }
    gf_write(fn,gf_n);
    palette *pal=NULL;
    (void)last_error();
    image *im=gf_read(fn,pal);
    gf_report("bad",im,pal,0,0,0,0,gf_n);
    if (im) delete im;
    if (pal) delete pal;
  }
  // very short / missing / empty files
  (void)last_error();
  { palette *pal=NULL; image *im=gf_read((char*)"/nonexistent_dir_hl/x.gif",pal);
    st_out("nofile",im==NULL); st_out("nofile.err",last_error()); st_out("nofile.pal",pal==NULL); }
  for (int k=0;k<14;k++)
  {
    gf_build(3,3,0);
    gf_write(fn,k);
    palette *pal=NULL; (void)last_error();
    image *im=gf_read(fn,pal);
    st_out("short.im",im==NULL); st_out("short.err",last_error()); st_out("short.pal",pal==NULL);
    if (im) delete im;
    if (pal) delete pal;
  }
  unlink(fn);
}
#endif
