#ifdef HEADLESS
// jrand, crc, keys, intsect, trig tables, points
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "jrand.hpp"
#include "crc.hpp"
#include "keys.hpp"
#include "intsect.hpp"
#include "points.hpp"
#include "specs.hpp"
#include "lisp.hpp"
#include "dev.hpp"

ST_TEST(jrand)
{
  jrand_init();
  st_bytes("rtable",rtable,sizeof(rtable));
  st_out("rand_on",rand_on);
  for (int i=0;i<3000;i++) st_out("jrand",jrand());
  setenv("ABUSE_SEED","77",1); jrand_init(); st_out("rand_on77",rand_on); st_bytes("rtable77",rtable,sizeof(rtable));
  setenv("ABUSE_SEED","-5",1); jrand_init(); st_out("rand_on-5",rand_on);
  setenv("ABUSE_SEED","123456789",1); jrand_init(); st_out("rand_on_big",rand_on);
  unsetenv("ABUSE_SEED"); jrand_init();
}

ST_TEST(crc)
{
  static unsigned char buf[5000];
  for (int i=0;i<1500;i++)
  {
    int len=st_range(5000);
    for (int k=0;k<len;k++) buf[k]=st_rand();
    st_out("calc_crc",calc_crc(buf,len));
  }
  st_out("calc_crc0",calc_crc(buf,0));
  char name[64]; sprintf(name,"/tmp/abuse_st_crc_%d",(int)getpid());
  for (int round=0;round<12;round++)
  {
    int len=round==0 ? 0 : (round==1 ? 4096 : (round==2 ? 4097 : st_range(20000)));
    FILE *f=fopen(name,"wb");
    for (int k=0;k<len;k++) fputc(st_rand()&0xff,f);
    fclose(f);
    jFILE fp(name,"rb");
    st_out("crc_file",crc_file(&fp));
    st_out("crc_file_tell",fp.tell());
    if (len>10) { fp.seek(7,0); st_out("crc_file2",crc_file(&fp)); st_out("crc_file2_tell",fp.tell()); }
  }
  unlink(name);
}

ST_TEST(keys)
{
  char b[64];
  for (int k=-3;k<=300;k++)
  {
    memset(b,'#',sizeof(b)); key_name(k,b);
    st_bytes("key_name",b,sizeof(b));
    char s[200]; sprintf(s,"%d=%.30s",k,b); printf("%s\n",s);
  }
}

ST_TEST(intsect)
{
  for (int i=0;i<20000;i++)
  {
    long range=(i&3)==0 ? 30 : ((i&3)==1 ? 1000 : ((i&3)==2 ? 100000 : 0x7fffffff));
    #define R() ((long)st_rand()%(2*range+1)-range)
    long x1=R(),y1=R(),x2=R(),y2=R(),xp1=R(),yp1=R(),xp2=R(),yp2=R(),inside=st_range(2) ? R() : 0;
    if (i%5==0) { xp2=xp1; }          // vertical wall
    if (i%7==0) { yp2=yp1; }          // horizontal wall
    if (i%11==0) { x2=x1; y2=y1; }    // zero-length move
    int r=setback_intersect(x1,y1,x2,y2,xp1,yp1,xp2,yp2,inside);
    st_out("intsect_r",r); st_out("intsect_x",x2); st_out("intsect_y",y2);
  }
}

ST_TEST(trig)
{
  st_bytes("sin_table",sin_table,sizeof(sin_table));
  st_bytes("atan_table",atan_table,sizeof(atan_table));
}

ST_TEST(points)
{
  char name[64]; sprintf(name,"/tmp/abuse_st_pts_%d",(int)getpid());
  int old_m=scale_mult,old_d=scale_div;
  static const int sm[]={1,1,3,5,2,7,255}, sd[]={1,2,2,4,3,5,1};
  for (int round=0;round<200;round++)
  {
    scale_mult=sm[round%7]; scale_div=sd[round%7];
    int n=round==0 ? 0 : st_range(60);
    unsigned char d[512];
    for (int k=0;k<2*n;k++) d[k]=st_rand();
    point_list *pl=new point_list(n,d);
    st_out("pl_tot",pl->tot);
    if (n) st_bytes("pl_data",pl->data,2*n);
    point_list *cp=pl->copy();
    st_out("pl_copy_tot",cp->tot); if (n) st_bytes("pl_copy",cp->data,2*n);
    { jFILE w(name,"wb"); pl->save(&w); }
    { jFILE r(name,"rb"); point_list *rd=new point_list(&r); st_out("pl_read_tot",rd->tot); if (rd->tot) st_bytes("pl_read",rd->data,2*rd->tot); delete rd; }
    { jFILE r(name,"rb"); st_out("pl_filesize",r.file_size()); }
    delete cp; delete pl;
  }
  scale_mult=old_m; scale_div=old_d;
  unlink(name);
}
#endif
