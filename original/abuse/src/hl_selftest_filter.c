#ifdef HEADLESS
// filter (filter, color_filter, color_compare), image24
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "image24.hpp"
#include "specs.hpp"

extern unsigned char current_background;
extern palette *compare_pal;
int color_compare(void *c1, void *c2);

static palette *st_rand_pal(int n, int mode)
{
  palette *p=new palette(n);
  color *c=(color *)p->addr();
  for (int i=0;i<n;i++)
  {
    if (mode==1) { c[i].red=c[i].green=c[i].blue=st_rand()&0xff; }
    else if (mode==2) { int v=st_range(3)*100; c[i].red=v; c[i].green=st_range(2)*255; c[i].blue=v; }
    else { c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand(); }
    if (st_range(8)==0) c[i].red=c[i].green=c[i].blue=0;   // blacks
  }
  return p;
}

static image *st_rand_image(int w, int h, int ncol)
{
  image *im=new image(w,h);
  for (int y=0;y<h;y++)
  {
    unsigned char *s=im->scan_line(y);
    for (int x=0;x<w;x++) s[x]=st_range(ncol);
  }
  return im;
}

static void st_hash_image(const char *name, image *im)
{
  unsigned h=2166136261u;
  for (int y=0;y<im->height();y++)
  {
    unsigned char *s=im->scan_line(y);
    for (int x=0;x<im->width();x++) { h^=s[x]; h*=16777619u; }
  }
  st_out(name,h);
}

static void st_dump_filter(const char *name, filter *f, int n)
{
  unsigned char b[256];
  for (int i=0;i<n;i++) b[i]=f->get_mapping(i);
  st_bytes(name,b,n);
}

ST_TEST(filter_basic)
{
  // filter(int), clear, set, thresholds
  int sizes[]={1,2,17,128,255,256};
  for (unsigned s=0;s<sizeof(sizes)/sizeof(sizes[0]);s++)
  {
    int n=sizes[s];
    filter *f=new filter(n);
    st_dump_filter("fresh",f,n);
    for (int i=0;i<400 && n>0;i++)
    {
      int op=st_range(5);
      if (op==0) f->set(st_range(n),(char)st_rand());
      else if (op==1) f->max_threshold(st_range(n),(char)st_rand());
      else if (op==2) f->min_threshold(st_range(n),(char)st_rand());
      else if (op==3) { f->max_threshold(st_range(n)); f->min_threshold(st_range(n)); }
      else if (i%17==0) f->clear();
      st_dump_filter("state",f,n);
    }
    if (n>0)
    {
      f->set(0,-1); f->set(n-1,127); f->max_threshold(0,5); f->min_threshold(n-1,9);
      st_dump_filter("edges",f,n);
      f->max_threshold(n-1,(char)0x80); st_dump_filter("max_n-1",f,n);
      f->min_threshold(0,(char)0xff); st_dump_filter("min_0",f,n);
      f->clear(); st_dump_filter("cleared",f,n);
    }
    delete f;
  }
}

ST_TEST(filter_apply)
{
  for (int round=0;round<300;round++)
  {
    int n=1+st_range(256);
    int w=1+st_range(40), h=1+st_range(30);
    if (round<3) { w=1; h=1+round; }
    filter *f=new filter(n);
    for (int k=0;k<n;k++) if (st_range(3)) f->set(k,(char)st_rand());
    if (st_range(4)==0) f->max_threshold(st_range(n),(char)st_rand());
    if (st_range(4)==0) f->min_threshold(st_range(n),(char)st_rand());
    image *im=st_rand_image(w,h,n);
    f->apply(im);
    st_hash_image("apply",im);
    // second application on mapped values only if all in range
    int ok=1;
    for (int y=0;y<h && ok;y++) for (int x=0;x<w;x++) if (im->scan_line(y)[x]>=n) { ok=0; break; }
    st_out("apply_ok",ok);
    if (ok) { f->apply(im); st_hash_image("apply2",im); }
    delete im; delete f;
  }
}

ST_TEST(filter_pal)
{
  // filter(palette *from, palette *to): from must be at least as large as to
  for (int round=0;round<150;round++)
  {
    int tn=256, fn=256;   // find_closest always scans 256 entries
    int mode=st_range(3);
    palette *to=st_rand_pal(tn,mode), *from=st_rand_pal(fn,st_range(3));
    if (round%5==0) { // make from share colours with to
      color *a=(color *)from->addr(), *b=(color *)to->addr();
      for (int i=0;i<fn;i++) if (st_range(2)) a[i]=b[st_range(tn)];
    }
    filter *f=new filter(from,to);
    st_dump_filter("palfilter",f,fn);
    image *im=st_rand_image(1+st_range(20),1+st_range(20),fn);
    f->apply(im); st_hash_image("palfilter_apply",im);
    delete im; delete f; delete from; delete to;
  }
  // identical palettes, all-black target
  palette *a=st_rand_pal(256,0); palette *z=new palette(256);
  color *zc=(color *)z->addr(); for (int i=0;i<256;i++) zc[i].red=zc[i].green=zc[i].blue=0;
  filter *f=new filter(a,a); st_dump_filter("same",f,256); delete f;
  f=new filter(a,z); st_dump_filter("toblack",f,256); delete f;
  f=new filter(z,a); st_dump_filter("fromblack",f,256); delete f;
  delete a; delete z;
}

ST_TEST(filter_put_image)
{
  for (int round=0;round<4000;round++)
  {
    int sw=1+st_range(40), sh=1+st_range(40);
    int iw=1+st_range(30), ih=1+st_range(30);
    int n=1+st_range(256);
    filter *f=new filter(n);
    for (int k=0;k<n;k++) f->set(k,(char)st_rand());
    image *scr=st_rand_image(sw,sh,256), *im=st_rand_image(iw,ih,n);
    if (st_range(3))
    {
      short cx1=(short)st_range(sw+4)-2, cy1=(short)st_range(sh+4)-2, cx2=(short)st_range(sw+4)-2, cy2=(short)st_range(sh+4)-2;
      scr->set_clip(cx1,cy1,cx2,cy2);
    }
    short cx1,cy1,cx2,cy2; scr->get_clip(cx1,cy1,cx2,cy2);
    st_out("clip",((cx1&0xff)<<24)|((cy1&0xff)<<16)|((cx2&0xff)<<8)|(cy2&0xff));
    short x,y;
    int mode=st_range(10);
    if (mode==0) { x=-32768+st_range(3); y=st_range(60)-30; }
    else if (mode==1) { x=32767-st_range(3); y=32767-st_range(3); }
    else if (mode==2) { x=st_range(60)-30; y=-32768+st_range(3); }
    else if (mode==3) { x=cx2+st_range(3)-1; y=cy2+st_range(3)-1; }       // right/bottom clip boundary
    else if (mode==4) { x=cx1-iw+st_range(3); y=cy1-ih+st_range(3); }     // left/top boundary
    else { x=st_range(sw+2*iw)-iw; y=st_range(sh+2*ih)-ih; }
    char transparent=st_range(3)==0 ? 0 : (char)st_range(2);
    current_background=st_range(3)==0 ? st_range(256) : st_range(n);
    if (st_range(8)==0) transparent=-1;
    f->put_image(scr,im,x,y,transparent);
    st_hash_image("put_image",scr);
    if (round%50==0) { f->put_image(scr,im,x,y); st_hash_image("put_image_default",scr); }
    delete scr; delete im; delete f;
  }
  current_background=0;
}

ST_TEST(color_filter)
{
  // color_compare
  for (int round=0;round<200;round++)
  {
    palette *p=st_rand_pal(256,st_range(3));
    compare_pal=p;
    for (int k=0;k<50;k++)
    {
      unsigned char a=st_rand(), b=(k%7==0) ? a : (unsigned char)st_rand();
      st_out("color_compare",color_compare(&a,&b));
    }
    delete p;
  }
  compare_pal=NULL;

  char name[64]; sprintf(name,"/tmp/abuse_st_cf_%d",(int)getpid());
  int sizes[]={1,2,5,16,64,256,256,256};
  for (unsigned s=0;s<sizeof(sizes)/sizeof(sizes[0]);s++)
  {
    int n=sizes[s];
    palette *p=st_rand_pal(n,s%3);
    unsigned stat_sum=0; 
    static unsigned stat_acc; stat_acc=0;
    struct L { static void stat(int r) { stat_acc=stat_acc*31+r+1; } };
    color_filter *cf=new color_filter(p,(int)st_range(9),L::stat);
    st_out("stat_calls",stat_acc);
    st_out("cf_total",cf->total_colors());
    st_out("cf_size",cf->size());
    st_bytes("cf_table",cf->get_table(),32*32*32);
    for (int k=0;k<500;k++)
    {
      int r=st_range(32),g=st_range(32),b=st_range(32);
      st_out("lookup",cf->lookup_color(r,g,b));
    }
    color_filter *cf0=new color_filter(p);   // default arguments, no stat fun
    st_bytes("cf_table_default",cf0->table(),32*32*32);
    delete cf0;
    // write / read
    {
      jFILE fw(name,"wb");
      st_out("cf_write",cf->write(&fw));
      fw.write_short(0x1234);   // trailing marker
    }
    {
      jFILE fr(name,"rb");
      st_out("file_size",fr.file_size());
      spec_entry e(0,(char *)"cf",NULL,0,0);
      color_filter *cl=new color_filter(&e,&fr);
      st_out("cl_size",cl->size());
      st_bytes("cl_table",cl->get_table(),32*32*32);
      st_out("cl_tell",fr.tell());
      st_out("marker",fr.read_short());
      delete cl;
    }
    // load at non-zero offset
    {
      FILE *f=fopen(name,"wb");
      unsigned char junk[13]; for (int i=0;i<13;i++) junk[i]=st_rand(); fwrite(junk,1,13,f);
      fputc(32,f); fputc(0,f);
      fwrite(cf->get_table(),1,32*32*32,f); fclose(f);
      jFILE fr(name,"rb");
      spec_entry e(0,(char *)"cf",NULL,0,13);
      color_filter *cl=new color_filter(&e,&fr);
      st_bytes("cl_off_table",cl->get_table(),32*32*32);
      delete cl;
    }
    (void)stat_sum;
    delete cf; delete p;
  }
  unlink(name);
}

ST_TEST(image24)
{
  for (int round=0;round<200;round++)
  {
    int w=1+st_range(24), h=1+st_range(24);
    if (round<4) { w=1+(round&1); h=1+(round>>1); }
    image24 *im=new image24(w,h);
    st_out("w",im->width()); st_out("h",im->height());
    unsigned char r=st_rand(),g=st_rand(),b=st_rand();
    if (round%10==0) { r=g=b=0; im->clear(); } else im->clear(r,g,b);
    unsigned hsh=2166136261u;
    #define HASH() do { hsh=2166136261u; for (int y=0;y<h;y++) { unsigned char *s=im->scan_line(y); for (int k=0;k<w*3;k++) { hsh^=s[k]; hsh*=16777619u; } } st_out("data",hsh); } while (0)
    HASH();
    // add_error with random and edge positions and magnitudes
    for (int k=0;k<300;k++)
    {
      int x=st_range(w+6)-3, y=st_range(h+6)-3;
      if (k%9==0) x=w; if (k%11==0) y=h; if (k%13==0) x=-1; if (k%17==0) y=-1;
      int mag=(k&3)==0 ? 20 : ((k&3)==1 ? 300 : ((k&3)==2 ? 8000 : 100000));
      int re=(int)st_range(2*mag+1)-mag, ge=(int)st_range(2*mag+1)-mag, be=(int)st_range(2*mag+1)-mag;
      int mult=st_range(6)==0 ? (int)st_range(200)-100 : (int[]){1,2,4,8,16,32}[st_range(6)];
      im->add_error(x,y,re,ge,be,mult);
      if (k%20==0) HASH();
    }
    HASH();
    // putpixel/pixel
    for (int k=0;k<20;k++)
    {
      int x=st_range(w), y=st_range(h);
      im->putpixel(x,y,st_rand(),st_rand(),st_rand());
      unsigned char pr,pg,pb; im->pixel(x,y,pr,pg,pb); st_out("pixel",pr<<16|pg<<8|pb);
    }
    // random fill and dither
    for (int y=0;y<h;y++) { unsigned char *s=im->scan_line(y); for (int k=0;k<w*3;k++) s[k]=st_rand(); }
    if (round%7==0) for (int y=0;y<h;y++) { unsigned char *s=im->scan_line(y); for (int k=0;k<w*3;k++) s[k]=(s[k]&1) ? 255 : 0; }
    HASH();
    int pn=256;   // find_closest always scans 256 entries
    palette *pal=st_rand_pal(pn,round%3);
    image24 *im2=im;
    image *d=im2->dither(pal);
    st_out("dw",d->width()); st_out("dh",d->height());
    st_hash_image("dither",d);
    HASH();    // dither mutates the source through error diffusion
    delete d;
    delete pal;
    delete im;
  }
}
#endif
