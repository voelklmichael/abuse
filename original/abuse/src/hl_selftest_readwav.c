#ifdef HEADLESS
// readwav (imlib/readwav.c): write_wav / read_wav on generated files, plus the header readers
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "readwav.hpp"
#include "jmalloc.hpp"

struct wav_chunk { char id[4]; unsigned long size; char type[4]; };
struct wav_tag { char id[4]; unsigned long size; };
struct wav_format { unsigned short fmt_tag,channels; unsigned long samplesps,avg_bytesps; unsigned short align; };
struct pcm_wave { wav_format wf; unsigned short bitsps; };
void read_chunk(wav_chunk &chunk, bFILE *fp);
void read_tag(wav_tag &tag, bFILE *fp);
void read_wav_format(wav_format &fmt, bFILE *fp);
void read_pcm(pcm_wave &pcm, bFILE *fp);

static void put16(unsigned char *&p, unsigned v) { *p++=v; *p++=v>>8; }
static void put32(unsigned char *&p, unsigned long v) { put16(p,v&0xffff); put16(p,(v>>16)&0xffff); }

static int dump_file(const char *tag, const char *fn)
{
  FILE *f=fopen(fn,"rb");
  if (!f) { st_out(tag,0xdead); return -1; }
  static unsigned char buf[70000];
  int n=fread(buf,1,sizeof(buf),f);
  fclose(f);
  st_out(tag,n);
  st_bytes(tag,buf,n);
  return n;
}

static void put_file(const char *fn, unsigned char *b, int n)
{
  FILE *f=fopen(fn,"wb");
  fwrite(b,1,n,f);
  fclose(f);
}

static unsigned long rnd32() { return ((unsigned long)st_rand()); }

ST_TEST(readwav_roundtrip)
{
  st_seed(4242);
  char fn[64];
  strcpy(fn,"st_readwav.wav");
  for (int k=0;k<600;k++)
  {
    long n;
    int m=st_range(8);
    if (m==0) n=1; else if (m==1) n=2; else if (m==2) n=3; else if (m==3) n=4+st_range(4);
    else if (m==4) n=1000+st_range(3000); else n=1+st_range(200);
    unsigned char *d=(unsigned char *)malloc(n);
    for (long i=0;i<n;i++) d[i]=(st_range(5)==0)?(st_range(2)?255:0):st_range(256);
    long rate;
    int r=st_range(6);
    if (r==0) rate=0; else if (r==1) rate=-1; else if (r==2) rate=11025; else if (r==3) rate=22050;
    else if (r==4) rate=0x7fffffff; else rate=(long)rnd32();
    unlink(fn);
    write_wav(fn,rate,n,d);
    st_out("wsize",dump_file("wfile",fn));
    long rr=0x5a5a,rs=0x6b6b;
    unsigned char *back=read_wav(fn,rr,rs);
    st_out("ret",back!=NULL);
    st_out("rate",rr);
    st_out("size",rs);
    if (back) { st_bytes("data",back,rs); jfree(back); }
    free(d);
  }
  unlink(fn);
}

// hand made files: variable fmt chunk size, extra chunk bytes, broken headers
ST_TEST(readwav_craft)
{
  st_seed(99);
  char fn[64];
  strcpy(fn,"st_readwavc.wav");
  for (int k=0;k<1500;k++)
  {
    unsigned char b[1200];
    unsigned char *p=b;
    long n=1+st_range(60);
    long fmtsz;
    int m=st_range(10);
    if (m<4) fmtsz=16; else if (m<7) fmtsz=16+st_range(24); else if (m==7) fmtsz=0; else if (m==8) fmtsz=st_range(16); else fmtsz=16+st_range(2)*2;
    int bad=st_range(12);
    memcpy(p,"RIFF",4); p+=4;
    put32(p,rnd32());
    memcpy(p,bad==1?"WAVX":(bad==2?"wave":"WAVE"),4); p+=4;
    memcpy(p,bad==3?"fmt\0":(bad==4?"FMT ":"fmt "),4); p+=4;
    put32(p,fmtsz);
    put16(p,st_range(3)); put16(p,1); put32(p,rnd32()); put32(p,rnd32()); put16(p,1); put16(p,8);
    if (fmtsz>16) for (long i=16;i<fmtsz;i++) *p++=st_range(256);
    // fmtsz<16 seeks backwards into the fmt body: the next tag is then garbage (bad tag path)
    memcpy(p,bad==5?"dat\0":(bad==6?"DATA":"data"),4); p+=4;
    put32(p,n);
    for (long i=0;i<n;i++) *p++=st_range(256);
    if (st_range(4)==0) { *p++=st_range(256); *p++=st_range(256); }   // trailing junk
    int len=p-b;
    unlink(fn);
    put_file(fn,b,len);
    long rr=0x1234,rs=0x4321;
    unsigned char *back=read_wav(fn,rr,rs);
    st_out("ret",back!=NULL);
    st_out("rate",rr);
    st_out("size",rs);
    if (back) { st_bytes("data",back,rs); jfree(back); }
  }
  unlink(fn);
  long rr=7,rs=8;
  char nf[64]; strcpy(nf,"st_readwav_missing");
  unlink(nf);
  st_out("missing",read_wav(nf,rr,rs)==NULL);
  st_out("rr",rr); st_out("rs",rs);
}

// the low level header readers on random bytes
ST_TEST(readwav_headers)
{
  st_seed(31337);
  char fn[64];
  strcpy(fn,"st_readwavh.bin");
  for (int k=0;k<500;k++)
  {
    unsigned char b[64];
    for (int i=0;i<64;i++) b[i]=st_range(3)?st_range(256):(st_range(2)?255:0);
    unlink(fn);
    put_file(fn,b,64);
    bFILE *fp=open_file(fn,"rb");
    wav_chunk c; wav_tag t; pcm_wave pcm;
    memset(&c,0,sizeof(c)); memset(&t,0,sizeof(t)); memset(&pcm,0,sizeof(pcm));
    read_chunk(c,fp);
    st_bytes("id",c.id,4); st_out("csize",c.size); st_bytes("type",c.type,4);
    read_tag(t,fp);
    st_bytes("tid",t.id,4); st_out("tsize",t.size);
    read_wav_format(pcm.wf,fp);
    st_out("tag",pcm.wf.fmt_tag); st_out("ch",pcm.wf.channels); st_out("sps",pcm.wf.samplesps);
    st_out("avg",pcm.wf.avg_bytesps); st_out("al",pcm.wf.align);
    read_pcm(pcm,fp);
    st_out("tag2",pcm.wf.fmt_tag); st_out("ch2",pcm.wf.channels); st_out("sps2",pcm.wf.samplesps);
    st_out("avg2",pcm.wf.avg_bytesps); st_out("al2",pcm.wf.align); st_out("bits",pcm.bitsps);
    st_out("tell",fp->tell());
    delete fp;
  }
  unlink(fn);
}
#endif
