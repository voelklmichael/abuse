#ifdef HEADLESS
// imlib/loader.c: tell_file_type, tell_color_size, load_any24, load_any. Files are synthesised in a
// private mkdtemp directory under /tmp.
//
// tell_file_type reads its 12 byte sniff with __fread_chk(header, 10, 1, 12, fp) (a 10 byte array):
// glibc's fortify check aborts with "buffer overflow detected" for every file that opens. That is a
// C++ bug, and the Rust port makes the same call, so it aborts the same way: observed in forked
// children below. In this process an interposer (same trick as gifread's fclose) makes an
// over-long read fail instead of overflowing the array (the C++ overflow would smash the
// stack protector), so tell_file_type reports "not supported" for every existing file here.
// Consequence: the magic-number decoding and the load_any dispatch arms are NOT reached by this
// group (review only); tell_color_size, load_any24 and the readers they call are.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <dlfcn.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <sys/resource.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "image24.hpp"
#include "palette.hpp"
#include "loader.hpp"
#include "pcxread.hpp"
#include "xwdread.hpp"
#include "targa.hpp"
#include "jmalloc.hpp"

static int ld_guard;
extern "C" size_t __fread_chk(void *ptr, size_t ptrlen, size_t size, size_t n, FILE *fp)
{
  static size_t (*real_chk)(void *, size_t, size_t, size_t, FILE *);
  static size_t (*real_fread)(void *, size_t, size_t, FILE *);
  if (!real_chk) real_chk=(size_t (*)(void *, size_t, size_t, size_t, FILE *))dlsym(RTLD_NEXT,"__fread_chk");
  if (!ld_guard) return real_chk(ptr,ptrlen,size,n,fp);
  if (size*n>ptrlen) return 0;                     // the C++ would overflow ptr: report a failed read
  if (!real_fread) real_fread=(size_t (*)(void *, size_t, size_t, FILE *))dlsym(RTLD_NEXT,"fread");
  return real_fread(ptr,size,n,fp);
}

static char ld_dir[64];
static char ld_file[160], ld_missing[160];
static unsigned char ld_buf[200000];
static int ld_n;

static void ld_pb(int v) { ld_buf[ld_n++]=(unsigned char)v; }
static void ld_p16(int v) { ld_pb(v&255); ld_pb((v>>8)&255); }
static void ld_p32(unsigned long v) { ld_p16(v&0xffff); ld_p16((v>>16)&0xffff); }
static void ld_rnd(int n) { for (int i=0;i<n;i++) ld_pb(st_range(256)); }
static void ld_put16(unsigned char *p, int v) { p[0]=v&255; p[1]=(v>>8)&255; }
static void ld_put32(unsigned char *p, unsigned long v) { ld_put16(p,v&0xffff); ld_put16(p+2,(v>>16)&0xffff); }

// clear_errors() exits the process while an error is pending, and PCX_file_type sets one for any
// file it cannot read a 128 byte header from. So every file that gets the colour probe is padded
// to 160 bytes (trailing junk is ignored by the readers); only the short-file case is not padded.
static void ld_save(const char *path, int pad)
{
  FILE *f=fopen(path,"wb");
  if (!f) return;
  if (pad) while (ld_n<160) ld_pb(st_range(256));
  if (ld_n) fwrite(ld_buf,1,ld_n,f);
  fclose(f);
}

// BMP (BM header, 54 bytes, 8 bit adds a 256 entry palette), read by bmp_bits / read_bmp / read_bmp24
static void ld_bmp(int bits, int w, int h)
{
  unsigned char b[54];
  memset(b,0,sizeof(b));
  b[0]=st_range(8)==0 ? 'X' : 'B'; b[1]='M';
  ld_put32(b+2,54+w*h*4);
  ld_put32(b+10,54); ld_put32(b+14,40);
  ld_put32(b+18,w); ld_put32(b+22,h);
  ld_put16(b+26,1); ld_put16(b+28,bits);
  ld_n=0;
  for (int i=0;i<54;i++) ld_pb(b[i]);
  int wp=(w+3)&~3, hp=(h+3)&~3;
  if (bits==8) ld_rnd(1024);
  ld_rnd(wp*hp*3+64);
}

// PCX (manufacturer 10, 128 byte header, RLE rows of bytes_per_line == w values per plane)
static void ld_pcx(int planes, int bpp, int w, int h)
{
  unsigned char hd[128];
  memset(hd,0,sizeof(hd));
  hd[0]=10; hd[1]=5; hd[2]=1; hd[3]=bpp;
  ld_put16(hd+4,0); ld_put16(hd+6,0); ld_put16(hd+8,w-1); ld_put16(hd+10,h-1);
  ld_put16(hd+12,72); ld_put16(hd+14,72);
  for (int i=0;i<48;i++) hd[16+i]=st_range(256);
  hd[65]=planes; ld_put16(hd+66,w); ld_put16(hd+68,1);
  ld_n=0;
  for (int i=0;i<128;i++) ld_pb(hd[i]);
  for (int y=0;y<h;y++)
    for (int p=0;p<planes;p++)
    {
      int x=0;
      while (x<w)
      {
        int left=w-x;
        int n=1+st_range(left<63 ? left : 63);
        if (n>1 && st_range(2)==0) { ld_pb(0xc0|n); ld_pb(st_range(256)); }  // run of n identical bytes
        else
          for (int i=0;i<n;i++) ld_pb(st_range(192));                   // literal bytes (< 0xc0)
        x+=n;
      }
    }
  if (planes==1) { ld_pb(12); ld_rnd(768); }
}

static void ld_ppm(int w, int h)
{
  ld_n=0;
  if (st_range(2)) { char t[64]; sprintf(t,"P6\n%d %d\n255\n",w,h); for (char *c=t;*c;c++) ld_pb(*c); }
  else { char t[64]; sprintf(t,"P6 %d %d 255\n",w,h); for (char *c=t;*c;c++) ld_pb(*c); }
  ld_rnd(w*h*3);
}

// 32 bit RLE targa (type 10); packets never cross a row
static void ld_tga(int w, int h)
{
  ld_n=0;
  ld_pb(0); ld_pb(0); ld_pb(10); ld_p16(0); ld_p16(0); ld_pb(0); ld_p16(0); ld_p16(0);
  ld_p16(w); ld_p16(h); ld_pb(32); ld_pb(st_range(256));
  for (int y=0;y<h;y++)
  {
    int x=0;
    while (x<w)
    {
      int n=1+st_range(w-x<8 ? w-x : 8);
      if (st_range(2)) { ld_pb(0x80|(n-1)); ld_rnd(3); ld_pb(st_range(3)==0 ? 0 : 255); }
      else for (int i=0;i<n;i++) { ld_rnd(3); ld_pb(st_range(3)==0 ? 0 : 255); }
      x+=n;
    }
  }
}

// magic bytes first, then random junk (the reader's own checks decide what happens)
static void ld_junk(const char *magic)
{
  ld_n=0;
  for (const char *c=magic; *c; c++) ld_pb(*c);
  ld_rnd(40+st_range(200));
}

static palette *ld_ref()
{
  palette *p=new palette(256);
  for (int i=0;i<256;i++)
  {
    p->set(i,st_range(256),st_range(256),st_range(256));
    if (st_range(4)) p->set_used(i); else p->set_unused(i);
  }
  return p;
}

static void ld_pal(const char *tag, palette *p)
{
  int n=p->pal_size();
  char t[96];
  sprintf(t,"%s.pal.n",tag); st_out(t,n);
  st_bytes(tag,p->addr(),n*3);
  unsigned h=2166136261u;
  for (int i=0;i<n;i++) { h^=(p->used(i)!=0); h*=16777619u; }
  sprintf(t,"%s.pal.used",tag); st_out(t,h);
}

static void ld_img8(const char *tag, image *im)
{
  char t[96];
  if (!im) { sprintf(t,"%s.img8",tag); st_out(t,0xdead); return; }
  sprintf(t,"%s.img8",tag);
  st_out(t,((unsigned long)im->width()<<16)|(unsigned short)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width());
  delete im;
}

static void ld_img24(const char *tag, image24 *im)
{
  char t[96];
  if (!im) { sprintf(t,"%s.img24",tag); st_out(t,0xdead); return; }
  sprintf(t,"%s.img24",tag);
  st_out(t,((unsigned long)im->width()<<16)|(unsigned short)im->height());
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width()*3);
  delete im;
}

// load_any with a given reference palette (NULL: only the no-ref paths)
static void ld_any(const char *tag, palette *ref)
{
  image **images=NULL;
  palette *pal=NULL;
  short total=-7;
  short r=load_any(ld_file,images,pal,total,ref);
  char t[96];
  sprintf(t,"%s.ret",tag); st_out(t,(unsigned short)r);
  sprintf(t,"%s.total",tag); st_out(t,(unsigned short)total);
  sprintf(t,"%s.err",tag); st_out(t,(unsigned short)current_error());
  sprintf(t,"%s.images",tag); st_out(t,images ? 1 : 0);
  if (images)
  {
    for (int i=0;i<total;i++)
    {
      char it[96]; sprintf(it,"%s.im%d",tag,i);
      ld_img8(it,images[i]);
    }
    jfree(images);
  }
  if (pal) { ld_pal(tag,pal); delete pal; }
  else { sprintf(t,"%s.pal",tag); st_out(t,0xbeef); }
}

// full=0 for files that have no 128 byte header (missing, short): only tell_file_type and load_any,
// which never leave an error pending for them.
static void ld_probe(const char *tag, palette *ref, int full)
{
  char t[96];
  sprintf(t,"%s.type",tag); st_out(t,(unsigned long)tell_file_type(ld_file));
  if (full)
  {
    sprintf(t,"%s.bits",tag); st_out(t,(unsigned long)tell_color_size(ld_file));
    sprintf(t,"%s.cerr",tag); st_out(t,(unsigned short)current_error());
    clear_errors();
    char l[96]; sprintf(l,"%s.l24",tag);
    ld_img24(l,load_any24(ld_file));
    sprintf(t,"%s.l24err",tag); st_out(t,(unsigned short)current_error());
    set_error(0);
  }
  char l[96];
  sprintf(l,"%s.noref",tag); ld_any(l,NULL);
  sprintf(l,"%s.ref",tag); ld_any(l,ref);
}

// the C++ aborts in glibc's fortified fread for every file that opens (no interposer)
static void ld_abort(const char *tag, int which)
{
  fflush(stdout);
  pid_t pid=fork();
  if (pid==0)
  {
    struct rlimit no_core={0,0};
    setrlimit(RLIMIT_CORE,&no_core);
    setvbuf(stdout,NULL,_IONBF,0);
    ld_guard=0;
    if (which==0) tell_file_type(ld_file);
    else ld_any(tag,NULL);
    _exit(0);
  }
  int status=0; waitpid(pid,&status,0);
  char t[96]; sprintf(t,"%s.abort",tag);
  if (WIFEXITED(status)) st_out(t,0x100|WEXITSTATUS(status));
  else st_out(t,0x200|WTERMSIG(status));
}

ST_TEST(loader)
{
  st_seed(7151);
  strcpy(ld_dir,"/tmp/st_loader_XXXXXX");
  if (!mkdtemp(ld_dir)) { st_out("loader.mkdtemp",1); return; }
  sprintf(ld_file,"%s/f.dat",ld_dir);
  sprintf(ld_missing,"%s/missing.dat",ld_dir);
  unlink(ld_missing);
  ld_guard=1;

  // missing file: nothing to decode, no error left behind by tell_color_size
  strcpy(ld_file,ld_missing);
  { palette *r=ld_ref(); ld_probe("ld.missing",r,0); delete r; }

  for (int round=0;round<90;round++)
  {
    int kind=st_range(14);
    int w=1+st_range(20), h=1+st_range(20);
    char tag[64]; sprintf(tag,"ld.r%02d.k%02d",round,kind);
    sprintf(ld_file,"%s/f.dat",ld_dir);
    palette *r=ld_ref();
    int full=1;
    switch (kind)
    {
      case 0: ld_bmp(8,w,h); break;
      case 1: ld_bmp(24,w,h); break;
      case 2: ld_bmp(st_range(2) ? 1 : 16,w,h); break;    // not 8 or 24: not supported
      case 3: ld_pcx(1,8,w,h); break;
      case 4: ld_pcx(3,8,w,h); break;
      case 5: ld_pcx(2,8,w,h); break;                      // 2 planes: not a PCX_8 / PCX_24
      case 6: ld_ppm(w,h); break;
      case 7: ld_tga(w,h); break;
      case 8: ld_n=0; { const char *s="not an image file at all\n"; for (const char *c=s;*c;c++) ld_pb(*c); } break;
      case 9: ld_n=0; ld_rnd(st_range(12)); full=0; break;  // shorter than the 12 byte sniff (or empty)
      case 10: ld_junk("JC20"); break;                     // mdl magic, junk body
      case 11: ld_junk("FORM"); break;                     // lbm magic, junk body
      case 12: ld_n=0; ld_rnd(4); ld_pb(0); ld_pb(0); ld_pb(0); ld_pb(7); ld_rnd(40+st_range(200)); break;  // xwd
      default: ld_n=0; ld_rnd(10); ld_pb(8); ld_pb(0xff); ld_rnd(40+st_range(200)); break;                 // pic
    }
    ld_save(ld_file,full);
    ld_probe(tag,r,full);
    delete r;
  }

  // the C++ aborts (glibc fortify) for an existing file, with the real __fread_chk
  ld_n=0; ld_bmp(8,4,4); ld_save(ld_file,1);
  ld_abort("ld.abort.bmp8.tell",0);
  ld_abort("ld.abort.bmp8.load",1);
  ld_n=0; ld_pcx(1,8,3,3); ld_save(ld_file,1);
  ld_abort("ld.abort.pcx8.tell",0);
  ld_n=0; ld_rnd(3); ld_save(ld_file,0);
  ld_abort("ld.abort.short.tell",0);

  unlink(ld_file);
  unlink(ld_missing);
  rmdir(ld_dir);
  ld_guard=0;
}

#endif
