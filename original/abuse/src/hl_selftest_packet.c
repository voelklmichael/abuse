#ifdef HEADLESS
// packet (imlib/packet.c)
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "packet.hpp"

// make bytes beyond the write offset deterministic (jmalloc/jrealloc memory is uninitialised)
static void st_pk_sync(packet &p)
{
  if (p.wo>=0 && p.wo<p.buf_size) memset(p.buf+p.wo,0x5a,p.buf_size-p.wo);
}

static void st_pk_state(const char *tag, packet &p)
{
  char n[64];
  sprintf(n,"pk_%s",tag);
  printf("%s ro=%ld wo=%ld rend=%ld bs=%ld pre=%d size=%d eop=%d rp=%d\n",n,p.ro,p.wo,p.rend,p.buf_size,p.pre_size,p.size(),p.eop(),p.get_read_position());
  if (p.wo>=p.pre_size && p.wo<=p.buf_size) st_bytes("pk_buf",p.buf+p.pre_size,p.wo-p.pre_size);
}

ST_TEST(packet)
{
  static const int pres[]={0,1,2,3,7,16,100,999,1000,1500};
  for (int round=0;round<400;round++)
  {
    int pre=round<10 ? pres[round] : (round%5==0 ? (int)st_range(3000) : (int)st_range(12));
    packet *pp=new packet(pre), &p=*pp;
    st_pk_sync(p);
    st_pk_state("new",p);
    packet *qq=new packet(st_range(4)), &q=*qq;
    st_pk_sync(q);
    int nops=20+st_range(60);
    for (int op=0;op<nops;op++)
    {
      int k=st_range(14);
      unsigned char tmp[3000];
      switch (k)
      {
        case 0: p.write_byte(st_rand()); break;
        case 1: p.write_short(st_rand()); break;
        case 2: p.write_long(st_rand()); break;
        case 3: case 4:
        {
          int n=(st_range(8)==0) ? (int)st_range(2500) : (int)st_range(40);
          int sz=n; int m=st_range(12);
          if (m==0) sz=0; else if (m==1) sz=-(int)st_range(5);
          for (int i=0;i<n && i<3000;i++) tmp[i]=(st_range(5)==0) ? 0 : st_rand();
          if (sz>3000) sz=3000;
          if (sz>n) sz=n;
          st_out("pk_write",p.write(tmp,sz));
        } break;
        case 5:
        {
          int d=(int)st_range(40)-8;
          if (st_range(10)==0) d=-(int)(p.ro-p.pre_size);
          st_out("pk_adv",p.advance(d));
          if (p.ro<0 || p.ro>p.rend) p.ro=p.pre_size+st_range(p.rend-p.pre_size+1);
        } break;
        case 6: case 7:
        {
          int sz=(int)st_range(60)-5;
          memset(tmp,0xcc,sizeof(tmp));
          int n=p.read(tmp,sz);
          st_out("pk_read",n);
          if (n>0) st_bytes("pk_readbuf",tmp,n);
          st_bytes("pk_readtail",tmp+(n>0?n:0),8);
        } break;
        case 8: case 9:
        {
          char s[120]; memset(s,'#',sizeof(s));
          int len=(int)st_range(50)-3;
          if (len>110) len=110;
          if (p.ro>=0 && p.ro<p.buf_size)
          {
            p.get_string(s,len);
            if (len>=1) printf("pk_str=[%.*s] ro=%ld\n",len,s,p.ro); else printf("pk_str0 ro=%ld\n",p.ro);
            st_bytes("pk_strbuf",s,sizeof(s));
          }
        } break;
        case 10: p.insert_into(q); st_pk_sync(q); st_pk_state("q",q); break;
        case 11:
          if (st_range(6)==0) { p.reset(); st_pk_sync(p); }
          break;
        case 12:
        {
          int m=(int)p.buf_size + (int)st_range(3)*(int)st_range(1500) - (int)st_range(200);
          if (m<0) m=0;
          p.make_bigger(m); st_pk_sync(p);
        } break;
        case 13:
          if (st_range(4)==0) { p.set_read_position(p.pre_size+st_range(p.rend-p.pre_size+1)); }
          break;
      }
      st_pk_sync(p);
      if (op%4==0) st_pk_state("p",p);
    }
    st_pk_state("end",p);
    // read everything back, then a strings pass
    unsigned char all[8000];
    p.set_read_position(p.pre_size);
    int n=p.read(all,sizeof(all));
    st_out("pk_all",n); if (n>0) st_bytes("pk_allbuf",all,n);
    st_out("pk_read_eof",p.read(all,10));
    p.reset(); st_pk_sync(p); st_pk_state("reset",p);
    delete pp; delete qq;
  }
  // string edge cases
  {
    packet p(2); st_pk_sync(p);
    const char *strs[]={"hello","","a","abcdefghijklmnopqrstuvwxyz"};
    for (int i=0;i<4;i++)
    {
      unsigned char z=0;
      p.write((uchar *)strs[i],strlen(strs[i])); p.write(&z,1);
    }
    st_pk_sync(p);
    for (int len=1;len<=8;len++)
    {
      p.set_read_position(2);
      for (int i=0;i<5;i++)
      {
        char s[40]; memset(s,'#',sizeof(s));
        p.get_string(s,len);
        printf("pk_gs len=%d [%s] ro=%ld eop=%d\n",len,s,p.ro,p.eop());
      }
    }
    // no terminator at end of packet: *b read past rend is the 0x5a filler
    p.reset(); st_pk_sync(p);
    p.write((uchar *)"xyz",3); st_pk_sync(p);
    char s[10]; p.get_string(s,10); printf("pk_gsend [%s] ro=%ld\n",s,p.ro);
  }
  // large growth
  {
    packet p(2);
    for (int i=0;i<5000;i++) { p.write_long(i*2654435761u); if (i%7==0) p.write_byte(i); if (i%11==0) p.write_short(i); }
    st_out("pk_big_size",p.size()); st_out("pk_big_bs",p.buf_size);
    st_bytes("pk_big",p.buf+2,p.wo-2);
  }
}
#endif
