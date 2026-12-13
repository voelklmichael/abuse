#ifdef HEADLESS
// specache (specache.c): spec_directory_cache get/load/save/clear on synthetic spec directory files
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "specs.hpp"
#include "specache.hpp"
// the cache's private total size: after fn_root and fn_list (two i386 pointers, offset 8; layout checked in types/specache.rs)
// spec_directory_cache() does not initialise fn_list (C++ bug, see report): caches here are zeroed like the
// zero-initialised global sd_cache
#define SC_ZERO(c) memset((void*)&(c),0,sizeof(c))
#define SC_SIZE(c) (*(long*)((char*)&(c)+2*sizeof(void*)))

#define SC_NF 8
static char sc_fn[SC_NF][300];
static char sc_sav[2][300];
static char sc_buf[1<<17];

static void sc_name(char *s, int len)            // random lowercase name of len chars
{
  for (int k=0;k<len;k++) s[k]='a'+st_range(26);
  s[len]=0;
}

// writes a random spec directory (0..11 entries, names of 1..lname chars) to an open bFILE
static void sc_write_dir(bFILE *f, int lname)
{
  spec_directory sd;
  int n=st_range(12);
  for (int i=0;i<n;i++)
  {
    char name[300];
    sc_name(name,1+st_range(lname));
    sd.add_by_hand(new spec_entry(st_range(24),name,NULL,st_range(100000),st_range(100000)));
  }
  sd.write(f);
  sd.total=0;   // hand-built directories have data==NULL: skip the dtor's jfree calls (test-only leak)
}

static void sc_make_file(const char *fn, int lname)
{
  bFILE *f=open_file((char*)fn,(char*)"wb");
  sc_write_dir(f,lname);
  delete f;
}

static void sc_obs(const char *tag, spec_directory *sd)
{
  if (!sd) { st_out(tag,0xdeadbeef); return; }
  st_out(tag,sd->total);
  st_out(tag,sd->size);
  for (int i=0;i<sd->total;i++)
  {
    spec_entry *e=sd->entries[i];
    st_out(tag,e->type);
    st_out(tag,e->size);
    st_out(tag,e->offset);
    st_bytes(tag,e->name,strlen(e->name)+1);
  }
}

static void sc_file(const char *tag, const char *fn)
{
  FILE *f=fopen(fn,"rb");
  if (!f) { st_out(tag,0xfeedface); return; }
  int n=fread(sc_buf,1,sizeof(sc_buf),f);
  fclose(f);
  st_out(tag,n);
  st_bytes(tag,sc_buf,n);
}

ST_TEST(specache)
{
  // 1) random operation sequences on a private cache: get (with and without fp), save, load, size
  for (int it=0; it<300; it++)
  {
    int nf=1+st_range(SC_NF);
    for (int i=0;i<nf;i++)
    {
      sprintf(sc_fn[i],"/tmp/hl_sc_%d_%d.spe",it,i);   // no pid: the names are saved into output-compared streams
      sc_make_file(sc_fn[i], st_range(2) ? 12 : 18);  // entry names must stay short: the directory reader uses fixed buffers
    }
    sprintf(sc_sav[0],"/tmp/hl_sc_%d_s0.sav",it);
    sprintf(sc_sav[1],"/tmp/hl_sc_%d_s1.sav",it);

    spec_directory_cache c; SC_ZERO(c);
    for (int op=0; op<40; op++)
    {
      int r=st_range(12);
      int k=st_range(nf+2);                         // k==nf: missing file, k==nf+1: missing 150-char name
      char miss[300];
      memset(miss,'x',150); strcpy(miss+150,".spe");  // < 200: jFILE::open_external buffer
      const char *name = k<nf ? sc_fn[k] : (k==nf ? "/nonexistent_dir_hl/q.spe" : miss);
      if (r<5)
      {
        st_out("g",k);
        sc_obs("get",c.get_spec_directory((char*)name));
      }
      else if (r<7 && k<nf)
      {
        bFILE *f=open_file((char*)name,(char*)"rb");
        sc_obs("getfp",c.get_spec_directory((char*)name,f));
        delete f;
      }
      else if (r==7)
        st_out("size",SC_SIZE(c));
      else if (r==8)
      {
        bFILE *f=open_file(sc_sav[op&1],(char*)"wb");
        c.save(f);
        delete f;
        sc_file("save",sc_sav[op&1]);
      }
      else if (r==9)
      {
        // save, then load the stream into a fresh cache and re-save it
        bFILE *f=open_file(sc_sav[1],(char*)"wb");
        c.save(f);
        delete f;
        spec_directory_cache c2; SC_ZERO(c2);
        bFILE *g=open_file(sc_sav[1],(char*)"rb");
        c2.load(g);
        delete g;
        st_out("lsize",SC_SIZE(c2));
        for (int j=0;j<nf;j++)
          sc_obs("lget",c2.get_spec_directory(sc_fn[j]));
        bFILE *h=open_file(sc_sav[0],(char*)"wb");
        c2.save(h);
        delete h;
        sc_file("lsave",sc_sav[0]);
      }
      else
        st_out("nop",k);
    }
    // clear is the last thing done with this cache (save after clear would walk freed nodes)
    c.clear();
    st_out("clsize",SC_SIZE(c));
    sc_obs("clget",c.get_spec_directory(sc_fn[0]));
    st_out("clsize2",SC_SIZE(c));
    for (int i=0;i<nf;i++) unlink(sc_fn[i]);
    unlink(sc_sav[0]); unlink(sc_sav[1]);
  }

  // 2) hand-crafted streams for load: negative/zero counts, names of 1..254 chars, unknown names afterwards
  char craft[300];
  sprintf(craft,"/tmp/hl_sc_%d_craft.sav",(int)getpid());
  char cn[6][300];
  for (int it=0; it<200; it++)
  {
    int mode=st_range(4);
    int n=st_range(6);
    bFILE *f=open_file(craft,(char*)"wb");
    f->write_short(mode==0 ? 0xffff : n);            // mode 0: tfn=-1 (no entries read)
    for (int i=0;i<n;i++)
    {
      int L=3+st_range(252);                         // 3..254 chars + NUL = 4..255 bytes
      sc_name(cn[i],L);
      cn[i][0]='0'+i; cn[i][1]='_';                   // keep names unique
      unsigned char lb=(unsigned char)(L+1);
      f->write(&lb,1);
      f->write(cn[i],L+1);
      sc_write_dir(f,18);
    }
    delete f;
    spec_directory_cache c3; SC_ZERO(c3);
    bFILE *g=open_file(craft,(char*)"rb");
    c3.load(g);
    delete g;
    st_out("cl",SC_SIZE(c3));
    for (int i=0;i<(mode==0 ? 0 : n);i++)            // mode 0 loads nothing: lookups would open 254-char names
      sc_obs("cget",c3.get_spec_directory(cn[i]));
    sc_obs("cmiss",c3.get_spec_directory((char*)"/nonexistent_dir_hl/z.spe"));
    bFILE *h=open_file(sc_sav[0],(char*)"wb");
    c3.save(h);
    delete h;
    sc_file("csave",sc_sav[0]);
    st_out("csize",SC_SIZE(c3));
    c3.clear();
    st_out("cclr",SC_SIZE(c3));
  }
  unlink(craft);
  unlink(sc_sav[0]);

  // 3) the global sd_cache
  sc_make_file(sc_fn[0],12);
  sc_obs("gget",sd_cache.get_spec_directory(sc_fn[0]));
  st_out("gsize",SC_SIZE(sd_cache));
  sc_obs("gget2",sd_cache.get_spec_directory(sc_fn[0]));
  sd_cache.clear();
  st_out("gclr",SC_SIZE(sd_cache));
  unlink(sc_fn[0]);
}
#endif
