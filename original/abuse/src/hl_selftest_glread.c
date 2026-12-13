#ifdef HEADLESS
// GL reader (imlib/glread.c): read_glfont, read_pic, read_clp on synthetic files in /tmp.
// The generators keep the C++ inside its defined behaviour: every file holds exactly the bytes the
// reader asks for (no EOF reads), the block lengths sum to at most w*h (no write past the image),
// glyph lines are exactly the sub-image width (no spill, no uninitialised bytes), and only pixels the
// reader writes are hashed (the first T pixels, T = sum of block lengths; images are malloc'd, not zeroed).
// Known C++ hazards deliberately not generated: read_glfont with size==0 and first==0 loops forever
// (unsigned char wrap), read_pic/read_clp on a missing file dereference NULL, read_pic with h==0 and a
// non-empty block writes before the image.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "glread.hpp"

extern unsigned char current_background;   // image.c clear(-1) reads it; pinned and restored below

static char gl_path[100];
static void gl_setpath(const char *tag) { sprintf(gl_path,"/tmp/hl_glr_%s_%d.bin",tag,(int)getpid()); }

static unsigned char gb[300000];
static int gn;
static void gb_b(int v) { gb[gn++]=(unsigned char)(v&255); }
static void gb_w(int v) { gb_b(v&255); gb_b((v>>8)&255); }
static void gb_write(void)
{
  FILE *f=fopen(gl_path,"wb");
  if (!f) return;
  fwrite(gb,1,gn,f);
  fclose(f);
}

// whole image data (rows are contiguous: scan_line(y) = data+y*width); hashes the first n pixels
static void gl_img(const char *tag, image *im, int n)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,((unsigned)im->width()<<16)|(unsigned)im->height());
  st_out(tag,n);
  if (n>0) st_bytes(tag,im->scan_line(0),n);
}

// picture decoder order: rows from the bottom (yy starts at h and is decremented before each row),
// each row left to right; only the first T pixels in that order are written
static unsigned char gl_order[40000];
static void gl_img_decoded(const char *tag, image *im, int n)
{
  if (!im) { st_out(tag,0xdeadbeef); return; }
  int w=im->width(), h=im->height(), k=0;
  st_out(tag,((unsigned)w<<16)|(unsigned)h);
  st_out(tag,n);
  for (int row=h-1; row>=0 && k<n; row--)
  {
    int c = n-k < w ? n-k : w;
    memcpy(gl_order+k,im->scan_line(row),c);
    k+=c;
  }
  if (n>0) st_bytes(tag,gl_order,n);
}

static void gl_pal(const char *tag, palette *p)
{
  if (!p) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,p->pal_size());                  // size() is bytes+2 (file-size helper), not the colour count
  st_bytes(tag,p->addr(),p->pal_size()*3);
}

static void gl_font_test(void)
{
  st_seed(0x676c66);
  gl_setpath("f");
  unsigned char bg_save=current_background;
  current_background=0;
  (void)last_error();
  for (int it=0;it<500;it++)
  {
    // width, height >= 1: jmalloc(0) image data makes jfree print "bad pointer" and corrupts the heap
    int height=1+st_range(12);
    int width=1+st_range(14);
    int gsize=width*height+st_range(height);      // gsize/height == width
    int size= st_range(8)==0 ? 0 : 1+st_range(40);
    int first= st_range(256);
    if (st_range(8)) { if (first+size>255) first=255-size; }
    if (size==0 && first==0) first=1;             // size==0 && first==0 loops forever in C++
    int bad= st_range(10)==0;                     // size+first>255: error path, no glyph data read
    if (bad) { if (size==0) size=1; first=256-size+st_range(size); if (first>255) first=255; }
    gn=0;
    gb_w(st_range(65536));                         // length (unused)
    gb_b(size); gb_b(first); gb_b(width); gb_b(height); gb_b(gsize);
    if (!bad)
      for (int g=0;g<size;g++)
        for (int y=0;y<height;y++)
          for (int x=0;x<width;x++) gb_b(st_range(4)==0 ? 0 : st_range(256));
    gb_write();
    char t[64];
    image *im=read_glfont(gl_path);
    sprintf(t,"font.%d",it);
    if (im) gl_img(t,im,im->width()*im->height());
    else st_out(t,0xdeadbeef);
    st_out("font.err",last_error());
    if (im) delete im;
  }
  // missing file: NULL, no error
  st_out("font.nofile",read_glfont((char*)"/nonexistent_dir_hl/x.fnt")==NULL);
  st_out("font.nofile.err",last_error());
  // a full 256-glyph font with the widest glyph
  gn=0; gb_w(0); gb_b(255); gb_b(0); gb_b(7); gb_b(9); gb_b(63);
  for (int i=0;i<255*7*9;i++) gb_b(st_range(256));
  gb_write();
  { image *im=read_glfont(gl_path); if (im) gl_img("font.full",im,im->width()*im->height()); else st_out("font.full",0); st_out("font.full.err",last_error()); if (im) delete im; }
  current_background=bg_save;
  (void)last_error();
  unlink(gl_path);
}

// fills gb with one picture file; the blocks decode to exactly lens[b] pixels each
static void gl_pic_file(int w, int h, int marker, int esize, int bpp, int nb, int *lens, int *escs)
{
  gn=0;
  gb_b('B'); gb_b('M');
  gb_w(w); gb_w(h);
  for (int i=0;i<4;i++) gb_b(st_range(256));
  gb_b(bpp);
  gb_b(marker);
  gb_b(st_range(256));                        // vmode
  gb_w(st_range(65536));                      // edesc
  gb_w(esize);
  for (int i=0;i<esize;i++) gb_b(st_range(256));
  gb_w(nb);
  for (int b=0;b<nb;b++)
  {
    int esc=escs[b], rem=lens[b];
    gb_w(st_range(65536));                    // bufsize (only printed on an unreachable path)
    gb_w(rem);
    gb_b(esc);
    while (rem>0)
    {
      int kind=st_range(10);
      int v=st_range(256);
      if (kind<4 || v==esc)                   // literal (never the escape byte)
      {
        if (v==esc) v=(esc+1)&255;
        gb_b(v); rem--;
      }
      else if (kind<8)                        // escape run of k pixels (may overshoot the block)
      {
        int k= st_range(4)==0 ? 1+st_range(255) : 1+st_range(6);
        gb_b(esc); gb_b(k); gb_b(v); rem-=k;
      }
      else                                    // long run, count 0..65535 (0 writes nothing)
      {
        int sn= st_range(4)==0 ? st_range(65536) : st_range(300);
        gb_b(esc); gb_b(0); gb_w(sn); gb_b(v); rem-=sn;
      }
    }
  }
}

static void gl_pic_test(void)
{
  st_seed(0x676c70);
  gl_setpath("p");
  unsigned char bg_save=current_background;
  current_background=0;
  (void)last_error();
  for (int it=0;it<1200;it++)
  {
    // w, h >= 1 (see glfont: zero-size image data)
    int w= 1+st_range(it%7==0 ? 299 : 23);
    int h= 1+st_range(it%5==0 ? 59 : 13);
    int total=w*h;
    int marker= st_range(12)==0 ? st_range(256) : 0xff;
    if (marker==0xff && st_range(14)==0) marker=0xfe;
    int pm=st_range(6);                        // palette mode
    int esize=0, bpp=st_range(256);
    if (pm==1 || pm==2) esize=768;             // palette read when the caller passes no palette
    else if (pm==3) esize=1+st_range(60);      // skipped with fseek
    else if (pm==4) { bpp=1+st_range(7); esize=(1<<bpp)*3; }
    int preset= pm==2 && st_range(2);          // caller already has a palette: 768 bytes skipped
    if (esize==768) bpp=8;                    // read_clp always reads the palette, so 1<<bpp must be 256
    // coverage: T pixels written, split into nb blocks of random lengths
    int cover= total;
    if (st_range(4)==0) cover= st_range(total+1);
    int nb=1+st_range(6);
    int lens[8], escs[8];
    int remaining=cover;
    for (int b=0;b<nb;b++)
    {
      lens[b]= (b==nb-1) ? remaining : (remaining ? st_range(remaining+1) : 0);
      remaining-=lens[b];
      escs[b]=st_range(256);
    }
    gl_pic_file(w,h,marker,esize,bpp,nb,lens,escs);
    gb_write();
    char t[64];
    palette *pal=NULL;
    palette *pp=NULL;
    if (preset) { pp=new palette(256); for (int i=0;i<256;i++) pp->set(i,st_range(256),st_range(256),st_range(256)); pal=pp; }
    image *im=read_pic(gl_path,pal);
    sprintf(t,"pic.%d",it);
    int T= im ? cover : 0;
    gl_img_decoded(t,im,T);
    st_out("pic.err",last_error());
    sprintf(t,"pic.pal.%d",it);
    gl_pal(t,pal);
    if (im) delete im;
    if (pal && pal!=pp) delete pal;
    if (pp) delete pp;
    // the same file through read_clp (palette read and freed internally)
    image *im2=read_clp(gl_path);
    sprintf(t,"clp.%d",it);
    gl_img_decoded(t,im2,T);
    st_out("clp.err",last_error());
    if (im2) delete im2;
  }
  current_background=bg_save;
  (void)last_error();
  unlink(gl_path);
}
ST_TEST(glread)
{
  gl_font_test();
  gl_pic_test();
}
#endif
