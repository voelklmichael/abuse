#ifdef HEADLESS
// palette (imlib/palette.c): everything that does not touch the display
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <sys/wait.h>
#include "hl_selftest.hpp"
#include "palette.hpp"
#include "specs.hpp"
#include "linked.hpp"

// digest of the whole observable state of a palette
static void pstate(const char *tag, palette *p)
{
  int n=p->pal_size();
  st_bytes(tag,p->addr(),n*3);
  unsigned h=2166136261u;
  for (int i=0;i<n;i++) { h^=(p->used(i)!=0); h*=16777619u; }
  char t[64]; sprintf(t,"%s.used",tag);
  st_out(t,h);
}

static void rnd_pal(palette *p, int lim)  // random valid colours and used bits
{
  int n=p->pal_size();
  for (int i=0;i<n;i++)
  {
    int mode=st_range(6);
    unsigned r,g,b;
    if (mode==0) { r=g=b=st_range(lim+1); }
    else if (mode==1) { r=st_range(2)*lim; g=st_range(2)*lim; b=st_range(2)*lim; }
    else { r=st_range(lim+1); g=st_range(lim+1); b=st_range(lim+1); }
    p->set(i,r,g,b);
    if (st_range(2)) p->set_used(i); else p->set_unused(i);
  }
}

ST_TEST(palette_basic)
{
  int sizes[]={256,257,300,512,1000};
  for (unsigned si=0;si<sizeof(sizes)/sizeof(sizes[0]);si++)
  {
    palette *p=new palette(sizes[si]);
    st_out("size",p->pal_size()); st_out("bytes",p->size());
    pstate("ctor",p);
    st_out("bg",p->background(0)); p->set_background(77); st_out("bg2",p->background(5));
    p->defaults(); pstate("defaults",p);
    for (int k=0;k<3000;k++)
    {
      int x=st_range(sizes[si]);
      if (k<4) x=(k&1) ? sizes[si]-1 : 0;
      unsigned char r=st_range(256),g=st_range(256),b=st_range(256);
      int lim=sizes[si]<255 ? sizes[si] : 255;
      if (r>lim) r=lim; if (g>lim) g=lim; if (b>lim) b=lim;
      p->set(x,r,g,b);
      unsigned char r2=9,g2=9,b2=9; p->get(x,r2,g2,b2);
      st_out("get",(r2<<16)|(g2<<8)|b2);
      st_out("getquad",p->getquad(x));
      st_out("rgb",(p->red(x)<<16)|(p->green(x)<<8)|p->blue(x));
      switch (st_range(3))
      { case 0 : p->set_used(x); break;
        case 1 : p->set_unused(x); break;
        default : break; }
      st_out("used",p->used(x));
    }
    pstate("after_set",p);
    p->set_all_used(); pstate("all_used",p);
    p->set_all_unused(); pstate("all_unused",p);
    p->set_all_used();
    for (int k=0;k<sizes[si];k+=3) p->set_unused(k);
    pstate("some_unused",p);
    delete p;
  }
}

ST_TEST(palette_shift)
{
  int amts[]={0,1,-1,2,-2,3,-3,5,-5,7,-7,8,-8,9,-9,15,-15,31,-31,256,-256};
  for (int round=0;round<400;round++)
  {
    palette *p=new palette(256);
    rnd_pal(p,255);
    int a=round<21 ? amts[round] : (int)st_range(15)-7;
    p->shift(a);
    pstate("shift",p);
    st_out("shift_amt",a);
    delete p;
  }
  // set_rgbs / defaults / make_black_white
  palette *p=new palette(256);
  p->set_rgbs(); pstate("set_rgbs",p);
  p->make_black_white(); pstate("mbw256",p);
  delete p;
  int sizes[]={256,257,300,400,512,777,1000,1024};
  for (unsigned i=0;i<sizeof(sizes)/sizeof(sizes[0]);i++)
  {
    palette *q=new palette(sizes[i]);
    rnd_pal(q,255);
    q->make_black_white(); pstate("mbw",q);
    q->defaults(); pstate("def",q);
    delete q;
  }
}

ST_TEST(palette_bw)
{
  // exhaustive grays and full-range channel sweeps through the x87 computation
  palette *p=new palette(256);
  for (int v=0;v<256;v++)
  {
    for (int i=0;i<256;i++) p->set(i,v,v,v);
    p->black_white(); pstate("gray",p);
  }
  for (int v=0;v<=63;v++) for (int w=0;w<=63;w++)
  {
    for (int i=0;i<256;i++) p->set(i,v,w,(v+w)&63);
    p->black_white(); st_bytes("bw63",p->addr(),768);
  }
  // every channel value alone, in each channel
  for (int ch=0;ch<3;ch++)
  {
    for (int v=0;v<256;v++)
    {
      for (int i=0;i<256;i++) p->set(i,0,0,0);
      p->set(0,ch==0?v:0,ch==1?v:0,ch==2?v:0);
      p->set(1,ch==0?v:0,ch==1?v:0,ch==2?v:0);
      p->black_white();
      st_out("bw1",(p->red(0)<<8)|p->red(1));
    }
  }
  // all triples, 3 channels, step through whole cube sparsely and randomly
  for (int k=0;k<20000;k++)
  {
    int base=(k*37)&255;
    for (int j=0;j<256;j++)
    {
      int r=st_range(256),g=st_range(256),b=st_range(256);
      if (k&1) { g=r; b=r; }
      if (k%3==0) { r&=0xf; g&=0xf; b&=0xf; }
      if (k%5==0) { r|=0xf0; g|=0xf0; }
      p->set(j,r,g,b);
    }
    (void)base;
    p->black_white();
    st_bytes("bw_rand",p->addr(),768);
  }
  // exhaustive 256^3 would be 16.7M, check r,g,b where r+g+b structure hits .5 boundaries
  for (int r=0;r<256;r++) for (int g=0;g<256;g+=3)
  {
    for (int b=0;b<256;b+=85) 
    { p->set(b&255,r,g,b); }
    // one batch: set entries 0..255 with b varying
    for (int b=0;b<256;b++) p->set(b,r,g,b);
    p->black_white();
    unsigned h=0;
    for (int b=0;b<256;b++) h=h*31+p->red(b);
    st_out("bw_cube",h);
  }
  // make_black_white over all counts >=256
  for (int n=256;n<=1100;n+=7)
  {
    palette *q=new palette(n);
    q->make_black_white();
    st_bytes("mbw_n",q->addr(),n*3);
    delete q;
  }
  delete p;
}

ST_TEST(palette_find)
{
  palette *p=new palette(256);
  for (int round=0;round<60;round++)
  {
    rnd_pal(p,255);
    if (round%4==1) for (int i=0;i<256;i++) p->set(i,i&0x3f,i&0x3f,i&0x3f);      // many ties
    if (round%4==2) for (int i=0;i<256;i++) p->set(i,7,7,7);                      // all identical
    if (round==3) p->set_all_used();
    if (round==4) p->set_all_unused();
    for (int k=0;k<800;k++)
    {
      unsigned char r=st_range(256),g=st_range(256),b=st_range(256);
      if (k<8) { r=(k&1)?255:0; g=(k&2)?255:0; b=(k&4)?255:0; }
      if (k>=8 && k<300)   // exact hits
      { int i=st_range(256); r=p->red(i); g=p->green(i); b=p->blue(i); }
      st_out("find_color",p->find_color(r,g,b));
      st_out("find_closest",p->find_closest(r,g,b));
      st_out("find_closest_non0",p->find_closest_non0(r,g,b));
    }
    st_out("brightest",p->brightest(0)); st_out("brightest_all",p->brightest(1));
    st_out("brightest_x",p->brightest(5));
    st_out("darkest",p->darkest(0,1)); st_out("darkest_all",p->darkest(1,1));
    st_out("darkest_nb",p->darkest(0,0)); st_out("darkest_all_nb",p->darkest(1,0));
    st_out("darkest_def",p->darkest()); st_out("darkest_def2",p->darkest(1));
    // palettes where the product is zero for many entries / all
    for (int i=0;i<256;i++) { if (st_range(2)) p->set(i,st_range(256),0,st_range(256)); }
    st_out("brightest0",p->brightest(1)); st_out("darkest0",p->darkest(1,1)); st_out("darkest0b",p->darkest(1,0));
    for (int i=0;i<256;i++) p->set(i,0,0,0);
    st_out("brightestz",p->brightest(1)); st_out("darkestz",p->darkest(1,1)); st_out("darkestzb",p->darkest(1,0));
  }
  // larger palette: find_color scans ncolors, closest scan 256 only
  palette *q=new palette(400);
  for (int round=0;round<20;round++)
  {
    rnd_pal(q,255);
    for (int k=0;k<300;k++)
    {
      unsigned char r=st_range(256),g=st_range(256),b=st_range(256);
      if (k&1) { int i=st_range(400); r=q->red(i); g=q->green(i); b=q->blue(i); }
      st_out("find_color400",q->find_color(r,g,b));
      st_out("find_closest400",q->find_closest(r,g,b));
      st_out("find_closest_non0_400",q->find_closest_non0(r,g,b));
    }
    st_out("brightest400",q->brightest(round&1)); st_out("darkest400",q->darkest(round&1,round&2));
  }
  delete q;
  delete p;
}

ST_TEST(palette_add)
{
  palette *p=new palette(256);
  for (int round=0;round<80;round++)
  {
    int lim=(round%3==0) ? 3 : 255;
    rnd_pal(p,lim);
    int nused=st_range(4);
    if (nused==0) p->set_all_used();
    else if (nused==1) p->set_all_unused();
    if (round%10==0) p->defaults();
    for (int k=0;k<400;k++)
    {
      unsigned r=st_range(lim+1),g=st_range(lim+1),b=st_range(lim+1);
      if (st_range(8)==0) { r=st_range(1000); g=st_range(1000); b=st_range(1000); }
      if (st_range(5)==0) { int i=st_range(256); r=p->red(i); g=p->green(i); b=p->blue(i); }
      int co=st_range(3)==0;
      int res=p->add_color(r,g,b,co);
      st_out("add_color",res);
      st_out("add_used",p->used(res));
      if (k%50==0) pstate("add_state",p);
    }
    pstate("add_end",p);
    st_out("add_default_call",p->add_color(1,2,3));
    p->set_all_used();
    for (int k=0;k<50;k++)
      st_out("add_full",p->add_color(st_range(256),st_range(256),st_range(256),st_range(2)));
    pstate("add_full_end",p);
  }
  // nearest-colour threshold (u starts at 10000): distances around it
  for (int d=96;d<=104;d++)
  {
    p->set_all_used();
    for (int i=0;i<256;i++) p->set(i,255,255,255);
    p->set(7,d,0,0); p->set(200,0,d,0);
    st_out("add_thresh",p->add_color(0,0,0));
    st_out("add_thresh_c",p->add_color(0,0,0,1));
    st_out("add_thresh2",p->add_color(0,0,0,0));
  }
  // default argument
  palette *q=new palette(256);
  q->set_all_unused();
  for (int i=0;i<300;i++) st_out("add_seq",q->add_color(i&255,(i*7)&255,(i*13)&255));
  pstate("add_seq_state",q);
  delete q;
  delete p;
}

ST_TEST(palette_copy)
{
  int sizes[]={256,300,512};
  for (unsigned si=0;si<3;si++)
  {
    palette *p=new palette(sizes[si]);
    for (int round=0;round<30;round++)
    {
      rnd_pal(p,255);
      palette *c=p->copy();
      st_out("copy_size",c->pal_size());
      pstate("orig",p); pstate("copy",c);
      c->set(0,1,2,3); c->set_used(0); p->set_unused(0);
      pstate("orig2",p); pstate("copy2",c);
      st_out("copy_find",c->find_closest(10,20,30));
      delete c;
    }
    delete p;
  }
}

static void rmfile(const char *n) { unlink(n); }

ST_TEST(palette_file)
{
  char name[64]; sprintf(name,"/tmp/abuse_st_pal_%d",(int)getpid());
  int sizes[]={256,256,257,300,512,1000};
  for (int round=0;round<24;round++)
  {
    int n=sizes[round%6];
    palette *p=new palette(n);
    rnd_pal(p,255);
    int pre=round&1;  // optional prefix so entry offsets are non-zero
    int wret,sz=p->size();
    {
      jFILE fp(name,"wb");
      for (int k=0;k<pre*13;k++) fp.write_short(0xA5A5);
      wret=p->write(&fp);
      st_out("write_tell",fp.tell());
    }
    st_out("write_ret",wret); st_out("size",sz);
    {
      jFILE fp(name,"rb");
      st_out("file_size",fp.file_size());
      fp.seek(pre*13*2,0);
      palette *q=new palette(&fp);
      st_out("read_n",q->pal_size());
      st_bytes("read_pal",q->addr(),q->pal_size()*3);
      st_out("read_bg",q->background(1));
      unsigned h=0; for (int i=0;i<q->pal_size();i++) h=h*3+(q->used(i)!=0);
      st_out("read_used",h);
      st_out("read_tell",fp.tell());
      delete q;
      spec_entry e(0,(char *)"x",(char *)"y",sz,pre*13*2);
      palette *r=new palette(&e,&fp);
      st_out("spec_n",r->pal_size());
      st_bytes("spec_pal",r->addr(),r->pal_size()*3);
      st_out("spec_find",r->find_closest(9,9,9));
      st_out("spec_tell",fp.tell());
      delete r;
    }
  }
  // file with a palette written by a palette with random contents, round trip equality
  palette *p=new palette(256); rnd_pal(p,255);
  { jFILE fp(name,"wb"); p->write(&fp); }
  { jFILE fp(name,"rb"); palette *q=new palette(&fp);
    st_out("roundtrip",memcmp(p->addr(),q->addr(),768)==0); delete q; }
  delete p;
  rmfile(name);
}

ST_TEST(palette_fade)
{
  for (int round=0;round<600;round++)
  {
    palette *p=new palette(256);
    rnd_pal(p,255);
    int total=1+st_range(64);
    int steps=st_range(total+2);
    int dr=st_range(256),dg=st_range(256),db=st_range(256);
    if (round<8) { dr=(round&1)?255:0; dg=(round&2)?255:0; db=(round&4)?255:0; }
    if (round%7==0) { dr=-(int)st_range(300); }
    if (round%11==0) { steps=total; }
    if (round%13==0) { steps=0; }
    if (round%17==0) { total=st_range(2000)+1; steps=st_range(3000); }
    p->fade_to(total,steps,dr,dg,db);
    pstate("fade",p);
    // repeated fading toward a colour
    if (round%5==0)
      for (int k=0;k<10;k++) { p->fade_to(8,k&7,dr,dg,db); pstate("fade_rep",p); }
    delete p;
  }
  palette *q=new palette(300);
  rnd_pal(q,255);
  q->fade_to(10,3,40,200,100); pstate("fade300",q);
  delete q;
}

static int quant_run(int mx, int count, int mode)
{
  quant_palette *qp=new quant_palette(mx);
  for (int k=0;k<count;k++)
  {
    unsigned char r=st_rand(),g=st_rand(),b=st_rand();
    if (mode==1) { r&=0xc0; g&=0xc0; b&=0xc0; }
    if (mode==2) { r=g=b=(k*5)&255; }
    if (mode==3 && k%3) { r=k&255; g=0; b=0; }
    qp->add_color(r,g,b);
  }
  if (mx>=256)
  {
    palette *p=qp->create_pal();
    st_out("qpal_size",p->pal_size());
    pstate("qpal",p);
    delete p;
  }
  // the quant_palette destructor double-frees nodes in the original: leak it
  return 0;
}

ST_TEST(palette_quant)
{
  // no pruning: fewer distinct colours than max_colors-1
  for (int mode=0;mode<4;mode++)
  {
    st_seed(100+mode);
    quant_run(256,150,mode);
  }
  // pruning paths: the C++ may crash (uninitialised children); run in a child process and
  // compare how it ends and what it printed.
  int maxes[]={3,4,8,16,40,100,256};
  for (unsigned mi=0;mi<sizeof(maxes)/sizeof(maxes[0]);mi++)
    for (int mode=0;mode<4;mode++)
    {
      fflush(stdout);
      pid_t pid=fork();
      if (pid==0)
      {
        st_seed(500+mi*4+mode);
        quant_run(maxes[mi],maxes[mi]<20 ? 60 : 400,mode);
        fflush(stdout); _exit(0);
      }
      int status=0; waitpid(pid,&status,0);
      // only "crashed or not" is compared: signal numbers differ legitimately on UB paths
      printf("quant mx=%d mode=%d clean=%d\n",maxes[mi],mode,WIFEXITED(status) && WEXITSTATUS(status)==0);
    }
}

#endif
