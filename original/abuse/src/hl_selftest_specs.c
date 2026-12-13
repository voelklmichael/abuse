#ifdef HEADLESS
// specs (imlib/specs.c): bFILE/jFILE buffering, file I/O, spec_directory, endian helpers, fast-load, prefixes
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <math.h>
#include "hl_selftest.hpp"
#include "specs.hpp"

extern int total_files_open;
extern int search_order;
extern char spec_main_file[100];
extern int (*verify_file_fun)(char *,char *);
void note_open_fd(int fd, char *str);
void note_close_fd(int fd);
void list_open_fds();
void fast_load_start_recording(char *filename);
void fast_load_stop_recording();
void fast_load_start_reloading(char *filename);
void fast_load_stop_reloading();

static char tdir[128];
static void mkpath(char *out, const char *leaf) { sprintf(out,"%s/%s",tdir,leaf); }
static void tdir_init() { sprintf(tdir,"/tmp/abuse_st_specs_%d",(int)getpid()); mkdir(tdir,0777); }
static void rm_all(const char **leaves, int n)
{
  for (int i=0;i<n;i++) { char p[256]; mkpath(p,leaves[i]); unlink(p); }
}

static unsigned hash_acc(unsigned h, const void *p, unsigned n)
{
  const unsigned char *c=(const unsigned char *)p;
  for (unsigned i=0;i<n;i++) { h^=c[i]; h*=16777619u; }
  return h;
}

static void rnd_name(char *n, int maxlen)
{
  int len=1+st_range(maxlen);
  for (int i=0;i<len;i++) n[i]='a'+st_range(26);
  n[len]=0;
}

// ------------------------------------------------------------------ memory backed bFILE
static int no_space_count=0;
static void no_space() { no_space_count++; }

struct mfile : public bFILE
{
  unsigned char *data; int size, pos, chunk, rb, wb, wlimit;
  mfile(int rbuffering, int wbuffering, int chunk_=0) : data(new unsigned char[300000]), size(0), pos(0), chunk(chunk_),
        rb(rbuffering), wb(wbuffering), wlimit(-1) { memset(data,0,300000); }
  void fill(int n) { size=n; for (int i=0;i<n;i++) data[i]=st_rand()>>7; }
  void finish() { flush_writes(); }
  virtual int open_failure() { return 0; }
  virtual int unbuffered_read(void *buf, size_t count)
  {
    int n=size-pos; if (n<0) n=0;
    if ((size_t)n>count) n=count;
    if (chunk && n>chunk) n=chunk;
    memcpy(buf,data+pos,n); pos+=n; return n;
  }
  virtual int unbuffered_write(void *buf, size_t count)
  {
    int n=count;
    if (wlimit>=0) { if (n>wlimit) n=wlimit; wlimit-=n; }
    if (pos+n>=300000) n=0;
    memcpy(data+pos,buf,n); pos+=n; if (pos>size) size=pos;
    return n;
  }
  virtual int unbuffered_tell() { return pos; }
  virtual int unbuffered_seek(long offset, int whence)
  {
    if (whence==SEEK_SET) pos=offset; else if (whence==SEEK_CUR) pos+=offset; else pos=size-offset;
    return pos;
  }
  virtual int file_size() { return size; }
  virtual int allow_read_buffering() { return rb; }
  virtual int allow_write_buffering() { return wb; }
  virtual ~mfile() { flush_writes(); delete [] data; }
};

static double rnd_double()
{
  switch (st_range(8))
  {
    case 0 : return (double)(int)st_rand();
    case 1 : return ((double)(int)st_rand())/65536.0;
    case 2 : return ((double)(int)st_rand())/4294967296.0;
    case 3 : return 0.0;
    case 4 : return -(double)st_range(1000)-0.5;
    case 5 : return ((double)(int)st_rand())*0.37+((double)st_range(1000))/7.0;
    case 6 : return (double)((int)st_rand()>>12)+0.123456789;
    default : return ((double)st_rand())/1e9;
  }
}

// random write operations on any bFILE; observations via st_out
static void write_ops(bFILE *f, int nops, int big)
{
  static unsigned char buf[40000];
  for (int k=0;k<nops;k++)
  {
    int op=st_range(9);
    if (op==0 || op==1)
    {
      int len=st_range(6) ? st_range(300) : (big ? st_range(30000) : st_range(9000));
      if (k%17==0) len=0;
      if (k%23==5) len=8192;
      for (int i=0;i<len;i++) buf[i]=st_rand()>>5;
      st_out("w",f->write(buf,len));
    }
    else if (op==2) f->write_byte(st_rand());
    else if (op==3) f->write_short(st_rand());
    else if (op==4) f->write_long(st_rand());
    else if (op==5) f->write_double(rnd_double());
    else if (op==6) st_out("tell",f->tell());
    else if (op==7) { for (int i=0;i<8191;i++) buf[i]=i; st_out("w8191",f->write(buf,8191)); }
    else { for (int i=0;i<16384;i++) buf[i]=i*3; st_out("w16384",f->write(buf,16384)); }
  }
}

// random read operations; S is the number of bytes in the file, simple=1: item reads allowed
static void read_ops(bFILE *f, int S, int nops, int simple)
{
  static unsigned char buf[40000];
  int sizes[]={1,2,7,100,8192,20000,8191,3};
  for (int k=0;k<nops;k++)
  {
    int op=st_range(10);
    int remain=S-f->tell();
    if (op<=2)
    {
      int len=st_range(4) ? st_range(300) : st_range(20000);
      if (k%19==0) len=0;
      if (k%13==3) len=8192;
      memset(buf,0xcc,len+1);
      int r=f->read(buf,len);
      st_out("r",r);
      if (r>0 && r<=len) st_bytes("rdata",buf,r);
      st_out("rguard",buf[len]);
    }
    else if (op==3) { if (simple && remain>=1) st_out("rb",f->read_byte()); }
    else if (op==4) { if (simple && remain>=2) st_out("rs",f->read_short()); }
    else if (op==5) { if (simple && remain>=4) st_out("rl",f->read_long()); }
    else if (op==6) { if (simple && remain>=8) { double d=f->read_double(); st_bytes("rd",&d,8); } }
    else if (op==7) st_out("tell",f->tell());
    else if (op==8)
    {
      int target=st_range(S+1);
      if (st_range(5)==0) target=0;
      if (st_range(7)==0) target=S;
      int cur=f->tell();
      int w=st_range(3);
      if (w==0) st_out("seek",f->seek(target,SEEK_SET));
      else if (w==1) st_out("seekc",f->seek(target-cur,SEEK_CUR));
      else st_out("seeke",f->seek(S-target,SEEK_END));
      st_out("tell2",f->tell());
    }
    else if (op==9 && st_range(3)==0)
    {
      f->set_read_buffer_size(sizes[st_range(8)]);
      st_out("tell3",f->tell());
    }
  }
}

ST_TEST(specs_mfile)
{
  set_no_space_handler(no_space);
  for (int round=0;round<60;round++)
  {
    int rb=(round%5)!=4, wb=(round%7)!=3;
    // ---- write phase
    mfile *w=new mfile(1,wb);
    if (round%6==2) w->wlimit=st_range(30000);
    if (round%6==5) w->wlimit=8192*2+st_range(20);
    no_space_count=0;
    write_ops(w,40+st_range(80),round%3==0);
    st_out("tellend",w->tell());
    w->finish();
    st_out("size",w->size);
    st_bytes("content",w->data,w->size);
    st_out("nospace",no_space_count);
    delete w;
    st_out("nospace2",no_space_count);
    // ---- read phase
    int sizes[]={0,1,5,8191,8192,8193,16384,20000,30000,100};
    int S=(round<10) ? sizes[round] : st_range(50000);
    int chunk=(round%4==1) ? 1+st_range(200) : ((round%4==3) ? 8192 : 0);
    mfile *r=new mfile(rb,1,chunk);
    r->fill(S);
    read_ops(r,S,150,chunk==0 || chunk==8192 ? (chunk==0) : 0);
    st_out("tellr",r->tell());
    delete r;
  }
  // mixed read+write on the same object (valid: pending writes counted by tell)
  for (int round=0;round<10;round++)
  {
    mfile *m=new mfile(1,1); m->fill(1000+st_range(20000));
    for (int k=0;k<40;k++)
    {
      unsigned char b[500]; for (int i=0;i<500;i++) b[i]=st_rand();
      if (st_range(2)) st_out("mr",m->read(b,st_range(500))); else st_out("mw",m->write(b,st_range(500)));
      st_out("mt",m->tell());
    }
    m->finish(); st_bytes("mdata",m->data,m->size); delete m;
  }
  // handler removal
  set_no_space_handler(NULL);
  { mfile *w=new mfile(1,0); w->wlimit=5; unsigned char b[10]={1,2,3,4,5,6,7,8,9,10}; st_out("nw",w->write(b,10)); st_out("nws",w->size); delete w; }
  { mfile *w=new mfile(1,1); w->wlimit=5; unsigned char b[10]={1,2,3,4,5,6,7,8,9,10}; st_out("bw",w->write(b,10)); w->finish(); st_out("bws",w->size); delete w; }
}

ST_TEST(specs_double)
{
  for (int round=0;round<30;round++)
  {
    mfile *m=new mfile(1,1);
    double vals[64]; int n=64;
    for (int i=0;i<n;i++) vals[i]=rnd_double();
    if (round==0) { vals[0]=0.0; vals[1]=1.0; vals[2]=-1.0; vals[3]=0.5; vals[4]=-0.5; vals[5]=2147483647.0; vals[6]=-2147483648.0;
                    vals[7]=2147483647.999; vals[8]=3e10; vals[9]=-3e10; vals[10]=1e-12; vals[11]=123456.789; vals[12]=-0.999999999; }
    for (int i=0;i<n;i++) m->write_double(vals[i]);
    m->finish();
    st_bytes("dbytes",m->data,m->size);
    m->seek(0,SEEK_SET);
    for (int i=0;i<n;i++) { double d=m->read_double(); st_bytes("dread",&d,8); }
    delete m;
  }
}

// ------------------------------------------------------------------ prefixes
ST_TEST(specs_prefix)
{
  const char *ps[]={"/tmp","/tmp/","a","a\\","dir/sub","x/","\\","/","longer/prefix/with/many/parts/","C:\\dos\\path"};
  st_out("p0",get_filename_prefix()==NULL);
  st_out("s0",get_save_filename_prefix()==NULL);
  for (int k=0;k<60;k++)
  {
    char buf[64]; strcpy(buf,ps[st_range(10)]);
    set_filename_prefix(buf);
    char *g=get_filename_prefix(); st_out("pl",g ? strlen(g) : 9999); if (g) st_bytes("pv",g,strlen(g)+1);
    char buf2[64]; strcpy(buf2,ps[st_range(10)]);
    set_save_filename_prefix(buf2);
    g=get_save_filename_prefix(); st_out("sl",g ? strlen(g) : 9999); if (g) st_bytes("sv",g,strlen(g)+1);
    if (k%9==4) { set_filename_prefix(NULL); st_out("pn",get_filename_prefix()==NULL); }
    if (k%11==5) { set_save_filename_prefix(NULL); st_out("sn",get_save_filename_prefix()==NULL); }
  }
  set_filename_prefix(NULL); set_save_filename_prefix(NULL);
  for (int i=0;i<24;i++) { st_bytes("type",spec_types[i],strlen(spec_types[i])+1); }
}

// ------------------------------------------------------------------ FILE* helpers
ST_TEST(specs_endian)
{
  tdir_init();
  char p[256]; mkpath(p,"endian.bin");
  for (int round=0;round<40;round++)
  {
    FILE *f=fopen(p,"wb");
    unsigned short s[20]; unsigned long l[20]; unsigned char b[20];
    for (int i=0;i<20;i++) { s[i]=st_rand(); l[i]=st_rand(); b[i]=st_rand(); if (round==0) { s[i]=i*0x101; l[i]=0x01020304u*(i+1); } }
    for (int i=0;i<20;i++) { write_short(f,s[i]); write_long(f,l[i]); write_byte(f,b[i]); write_other_short(f,s[i]^0x1234); write_other_long(f,l[i]^0x12345678u); }
    fclose(f);
    st_out("size",[&]{ struct stat sb; stat(p,&sb); return (unsigned long)sb.st_size; }());
    f=fopen(p,"rb");
    for (int i=0;i<20;i++)
    {
      st_out("rs",read_short(f)); st_out("rl",read_long(f)); st_out("rb",read_byte(f));
      st_out("ros",read_other_short(f)); st_out("rol",read_other_long(f));
    }
    fclose(f);
    // raw view: byte orders
    f=fopen(p,"rb"); unsigned char raw[40]; fread(raw,1,40,f); st_bytes("raw",raw,40); fclose(f);
    // other endian read of what the intel writer wrote
    f=fopen(p,"rb"); st_out("o1",read_other_short(f)); st_out("o2",read_other_long(f)); fclose(f);
  }
  unlink(p);
}

// ------------------------------------------------------------------ jFILE on real files
static void obs_jfile(jFILE *f)
{
  st_out("fail",f->open_failure()); st_out("fsize",f->file_size()); st_out("tell",f->tell());
  st_out("ufd",f->get_fd()>=0);
}

ST_TEST(specs_jfile)
{
  tdir_init();
  char p[256]; mkpath(p,"jf.bin"); char q[256]; mkpath(q,"jf2.bin"); char missing[256]; mkpath(missing,"nonexistent.bin");
  st_out("tfo0",total_files_open);
  { jFILE f(missing,"rb"); obs_jfile(&f); st_out("tfo_miss",total_files_open); }
  st_out("tfo_miss2",total_files_open);
  const char *wmodes[]={"wb","w","WB","rw","wr"};
  for (int round=0;round<40;round++)
  {
    // write file
    {
      jFILE f(p,(char *)wmodes[round%5]); obs_jfile(&f); st_out("tfo_w",total_files_open);
      write_ops(&f,30+st_range(60),round%2);
      st_out("tellw",f.tell());
    }
    struct stat sb; stat(p,&sb); st_out("size",sb.st_size);
    FILE *raw=fopen(p,"rb"); static unsigned char rbuf[400000]; int n=fread(rbuf,1,400000,raw); fclose(raw);
    st_bytes("content",rbuf,n);
    // read back, random reads/seeks
    {
      jFILE f(p,round%3==0 ? "r" : "rb"); obs_jfile(&f);
      read_ops(&f,n,120,1);
      st_out("tellr",f.tell());
    }
    // append
    {
      jFILE f(p,round%2 ? "ab" : "a"); obs_jfile(&f);
      write_ops(&f,10+st_range(20),0);
      st_out("tella",f.tell());
    }
    stat(p,&sb); st_out("size2",sb.st_size);
    {
      jFILE f(p,"rb"); obs_jfile(&f);
      read_ops(&f,sb.st_size,60,1);
    }
    // a second file written with a tiny buffer: direct unbuffered calls
    {
      jFILE f(q,"wb");
      unsigned char b[100]; for (int i=0;i<100;i++) b[i]=st_rand();
      st_out("uw",f.unbuffered_write(b,100)); st_out("ut",f.unbuffered_tell());
      st_out("uw2",f.unbuffered_write(b,37)); st_out("ut2",f.unbuffered_tell());
      st_out("us",f.unbuffered_seek(10,SEEK_SET)); st_out("ut3",f.unbuffered_tell());
      st_out("us2",f.unbuffered_seek(5,SEEK_CUR)); st_out("ut4",f.unbuffered_tell());
      st_out("us3",f.unbuffered_seek(-3,SEEK_CUR)); st_out("ut5",f.unbuffered_tell());
      st_out("us4",f.unbuffered_seek(3,7)); st_out("ut6",f.unbuffered_tell());
    }
    {
      jFILE f(q,"rb");
      unsigned char b[200]; memset(b,0x55,200);
      st_out("fs",f.file_size());
      st_out("ur",f.unbuffered_read(b,50)); st_bytes("urb",b,50); st_out("ut",f.unbuffered_tell());
      st_out("us",f.unbuffered_seek(20,SEEK_END)); st_out("ut2",f.unbuffered_tell());
      st_out("ur2",f.unbuffered_read(b,200)); st_bytes("urb2",b,200);
      st_out("us2",f.unbuffered_seek(0,SEEK_SET)); st_out("ur3",f.unbuffered_read(b,200)); st_out("ur4",f.unbuffered_read(b,10));
      st_out("us3",f.unbuffered_seek(-1,SEEK_END)); st_out("ut3",f.unbuffered_tell());
    }
    st_out("tfo_end",total_files_open);
  }
  // prefix handling in open_external
  {
    char name[128]; sprintf(name,"prefixed_%d.bin",(int)getpid());
    char full[256]; mkpath(full,name);
    FILE *fo=fopen(full,"wb"); fputs("hello prefix",fo); fclose(fo);
    char pre[256]; strcpy(pre,tdir);
    set_filename_prefix(pre);
    { jFILE f(name,"rb"); obs_jfile(&f); char b[32]={0}; st_out("pr",f.read(b,20)); st_bytes("prd",b,12); }
    { jFILE f(full,"rb"); obs_jfile(&f); }          // absolute path, prefix ignored
    { jFILE f((char *)"nonexistent_zz","rb"); obs_jfile(&f); }
    set_filename_prefix(NULL);
    { jFILE f(name,"rb"); obs_jfile(&f); }          // relative, no prefix: not found (cwd)
    unlink(full);
  }
  unlink(p); unlink(q);
  st_out("tfo_fin",total_files_open);
}

// ------------------------------------------------------------------ misc: open_file, null_file, fd notes
static int vcount=0; static int vresult=1;
static int my_verify(char *n, char *m) { vcount++; return vresult; }
static int ocount=0; static char *last_name; static char saved_name[256];
static bFILE *my_open(char *n, char *m) { ocount++; strcpy(saved_name,n); return new jFILE(n,m); }

ST_TEST(specs_misc)
{
  tdir_init();
  char p[256]; mkpath(p,"misc.bin");
  { FILE *f=fopen(p,"wb"); for (int i=0;i<300;i++) fputc(i,f); fclose(f); }
  // default open_file
  { bFILE *f=open_file(p,"rb"); st_out("of",f->open_failure()); st_out("ofs",f->file_size()); st_out("oft",f->tell()); st_out("ofr",f->read_byte()); delete f; }
  // verify says no: null_file
  verify_file_fun=my_verify; vresult=0;
  {
    bFILE *f=open_file(p,"rb");
    st_out("nf",f->open_failure()); st_out("nfs",f->file_size()); st_out("nft",f->tell());
    unsigned char b[10]; st_out("nfr",f->read(b,10)); st_out("nfs2",f->seek(5,SEEK_SET)); st_out("nft2",f->tell());
    delete f;
    set_no_space_handler(NULL);
  }
  st_out("vcount",vcount);
  vresult=1;
  { bFILE *f=open_file(p,"rb"); st_out("v1",f->open_failure()); st_out("vs",f->file_size()); delete f; }
  st_out("vcount2",vcount);
  // custom opener
  set_file_opener(my_open);
  { bFILE *f=open_file(p,"rb"); st_out("co",f->open_failure()); st_out("cof",f->file_size()); delete f; st_out("ocount",ocount); }
  vresult=0;
  { bFILE *f=open_file(p,"rb"); st_out("cn",f->open_failure()); delete f; st_out("ocount2",ocount); }
  vresult=1;
  set_file_opener(NULL); verify_file_fun=NULL;
  { bFILE *f=open_file(p,"rb"); st_out("dd",f->file_size()); delete f; }
  // fd bookkeeping
  int t0=total_files_open;
  for (int i=0;i<20;i++) { note_open_fd(i,(char *)"x"); }
  st_out("nof",total_files_open-t0);
  for (int i=0;i<7;i++) note_close_fd(i);
  st_out("ncf",total_files_open-t0);
  list_open_fds();
  for (int i=0;i<13;i++) note_close_fd(i);
  st_out("ncf2",total_files_open-t0);
  unlink(p);
}

// ------------------------------------------------------------------ spec_directory
struct blobspec { int type; char name[32]; unsigned size; };

static void make_entries(spec_entry **es, int n, int dup)
{
  for (int i=0;i<n;i++)
  {
    char name[32]; rnd_name(name,18);
    if (dup && i>0 && st_range(4)==0) strcpy(name,es[st_range(i)]->name);
    unsigned size=st_range(5)==0 ? 0 : st_range(700);
    es[i]=new spec_entry(st_range(24),name,NULL,size,0);
  }
}

static void dir_obs(spec_directory *sd, spec_entry **es, int n)
{
  st_out("total",sd->total);
  unsigned h=2166136261u;
  for (int i=0;i<sd->total;i++)
  {
    spec_entry *e=sd->entries[i];
    h=hash_acc(h,e->name,strlen(e->name)+1); h=hash_acc(h,&e->type,1); h=hash_acc(h,&e->size,4); h=hash_acc(h,&e->offset,4);
  }
  st_out("dirhash",h);
  st_out("dso",sd->data_start_offset()); st_out("deo",sd->data_end_offset());
  for (int t=0;t<26;t++)
  {
    st_out("tt",sd->type_total(t));
    spec_entry *e=sd->find(t); st_out("ft",e ? (e->offset^(e->size<<8)^e->name[0]) : 0xffffu);
    st_out("fnt",sd->find_number(t));
  }
  for (int i=0;i<n+2;i++)
  {
    char name[32]; if (i<n) strcpy(name,es[i]->name); else strcpy(name,"definitely_missing");
    spec_entry *e=sd->find(name); st_out("fn",e ? (e->offset^(e->size<<8)^e->type) : 0xffffu);
    st_out("fnn",sd->find_number(name));
    for (int t=0;t<24;t+=(i%5)+1) { spec_entry *e2=sd->find(name,t); st_out("fnty",e2 ? (e2->offset^(e2->size<<8)) : 0xffffu); }
  }
}

ST_TEST(specs_dir)
{
  tdir_init();
  char p[256]; mkpath(p,"dir.spe");
  for (int round=0;round<40;round++)
  {
    int n=round==0 ? 0 : (round==1 ? 1 : 2+st_range(25));
    spec_entry *es[40];
    make_entries(es,n,round%2);
    spec_directory sd;
    st_out("empty",sd.total); st_out("dso0",sd.data_start_offset()); st_out("deo0",sd.data_end_offset());
    for (int i=0;i<n;i++) sd.add_by_hand(es[i]);
    sd.calc_offsets();
    dir_obs(&sd,es,n);
    if (round<3) sd.print();
    // write via bFILE and via filename
    if (round%2==0)
    {
      jFILE *fp=sd.write(p);
      st_out("wr",fp!=NULL);
      if (fp)
      {
        // data blobs
        for (int i=0;i<n;i++) { unsigned char b[800]; for (unsigned k=0;k<es[i]->size;k++) b[k]=i*7+k; fp->write(b,es[i]->size); }
        st_out("wt",fp->tell());
        delete fp;
      }
    } else {
      jFILE f(p,"wb");
      st_out("wb",sd.write(&f));
      st_out("wbt",f.tell());
    }
    struct stat sb; stat(p,&sb); st_out("fsize",sb.st_size);
    // read back through bFILE
    {
      jFILE f(p,"rb");
      spec_directory sd2(&f);
      dir_obs(&sd2,es,n);
      if (round<3) sd2.print();
      st_out("ft",f.tell());
      // remove entries from the loaded copy's twin (the hand built one) in random order
    }
    // remove from the hand-built directory
    while (sd.total>0 && st_range(8)!=0)
    {
      int k=st_range(sd.total);
      spec_entry *e=sd.entries[k];
      sd.remove(e);
      st_out("rm",sd.total);
      dir_obs(&sd,es,0);
    }
    sd.delete_entries(); sd.total=0; sd.entries=NULL;
  }
  // bad signature / garbage directory
  for (int round=0;round<20;round++)
  {
    { FILE *f=fopen(p,"wb"); for (int i=0;i<(round?round*13:0);i++) fputc(st_rand(),f); fclose(f); }
    jFILE f(p,"rb"); spec_directory sd(&f); st_out("bad",sd.total);
  }
  // unwritable name: write() fails
  {
    spec_directory sd; char bad[300]; sprintf(bad,"%s/nodir/zz.spe",tdir);
    jFILE *fp=sd.write(bad); st_out("badw",fp==NULL);
  }
  unlink(p);
}

// ------------------------------------------------------------------ main file, internal files, fast load (global state; runs last)
static spec_entry *main_es[12]; static int main_n=0;
static unsigned char main_blob(int i, int k) { return (unsigned char)(i*31+k*7+(k>>8)); }

static void build_spe(const char *path, int n)
{
  main_n=n;
  spec_directory sd;
  for (int i=0;i<n;i++)
  {
    char name[32]; sprintf(name,"entry%d",i);
    main_es[i]=new spec_entry(i%24,name,NULL,i==3 ? 0 : (i==0 ? 20000 : 50+st_range(9000)),0);
    sd.add_by_hand(main_es[i]);
  }
  sd.calc_offsets();
  jFILE *fp=sd.write((char *)path);
  for (int i=0;i<n;i++)
  {
    unsigned char b[1000];
    for (unsigned k=0;k<main_es[i]->size;k+=1000)
    {
      unsigned m=main_es[i]->size-k; if (m>1000) m=1000;
      for (unsigned j=0;j<m;j++) b[j]=main_blob(i,k+j);
      fp->write(b,m);
    }
  }
  { unsigned char pad[1000]; memset(pad,0x5a,1000); for (int k=0;k<30;k++) fp->write(pad,1000); }  // keeps refills from hitting the physical EOF
  delete fp;
  sd.total=0; sd.entries=NULL;   // entries intentionally kept (main_es), leaked
}

static unsigned seq_run(int ntimes)   // deterministic open/read/seek sequence on internal + external files
{
  unsigned h=2166136261u;
  char name[32];
  char ext[256]; mkpath(ext,"extern.bin");
  jFILE *fs[4]; int fsz[4];
  for (int i=0;i<4;i++)
  {
    if (i<3) { sprintf(name,"entry%d",i==2 ? 5 : i); fs[i]=new jFILE(name,"rb"); } else fs[i]=new jFILE(ext,"rb");
    fsz[i]=fs[i]->file_size();
    h=hash_acc(h,&fsz[i],4);
  }
  for (int k=0;k<ntimes;k++)
  {
    int i=st_range(4);
    int op=st_range(4);
    unsigned char b[3000];
    if (op<=1)
    {
      int len=st_range(3000); int r=fs[i]->read(b,len); h=hash_acc(h,&r,4); if (r>0) h=hash_acc(h,b,r);
    } else if (op==2)
    {
      int t=st_range((i==3 ? fsz[i]/8 : fsz[i])+1); int r=fs[i]->seek(t,SEEK_SET); h=hash_acc(h,&r,4);
    } else { int r=fs[i]->tell(); h=hash_acc(h,&r,4); unsigned x=fs[i]->read_byte(); (void)x; }
  }
  for (int i=0;i<4;i++) delete fs[i];
  return h;
}

ST_TEST(zspecs_main)
{
  tdir_init();
  char spe[256]; mkpath(spe,"main.spe");
  char ext[256]; mkpath(ext,"extern.bin");
  char rec[256]; mkpath(rec,"fast.rec");
  char dup[256]; mkpath(dup,"entry1");
  { FILE *f=fopen(ext,"wb"); for (int i=0;i<400000;i++) fputc(i*5,f); fclose(f); }
  build_spe(spe,8);
  st_out("tfo0",total_files_open);
  // directory of the main file is read inside set_spec_main_file
  set_spec_main_file(spe,SPEC_SEARCH_OUTSIDE_INSIDE);
  st_out("mainname",strlen(spec_main_file)-strlen(tdir)); st_bytes("mainname",spec_main_file+strlen(tdir),strlen(spec_main_file)-strlen(tdir)+1);
  st_out("so",search_order);
  // open every entry, check size and data
  for (int round=0;round<6;round++)
  for (int i=0;i<main_n;i++)
  {
    char name[32]; sprintf(name,"entry%d",i);
    jFILE f(name,"rb");
    st_out("fail",f.open_failure()); st_out("fsize",f.file_size()); st_out("tell",f.tell()); st_out("fd",f.get_fd()>=0);
    int S=f.file_size();
    unsigned h=2166136261u; int bad=0;
    unsigned char b[1500];
    int total=0;
    while (total<S+10)
    {
      int len=1+st_range(1500); int r=f.read(b,len);
      for (int k=0;k<r;k++) if (b[k]!=main_blob(i,total+k)) bad++;
      h=hash_acc(h,b,r>0?r:0);
      total+=r; if (r<len) break;
    }
    st_out("total",total); st_out("hash",h); st_out("bad",bad);
    read_ops(&f,S,40+round*10,1);
  }
  // several files open concurrently (shared main fd, offset tracking), interleaved
  {
    unsigned h=seq_run(400); st_out("seq0",h);
    h=seq_run(800); st_out("seq1",h);
  }
  // entry not found with INSIDE_ONLY: does not close main fd while name is found... only found names here
  search_order=SPEC_SEARCH_INSIDE_ONLY;
  { jFILE f((char *)"entry1","rb"); st_out("io",f.open_failure()); st_out("iof",f.file_size()); }
  // search order with a same-named external file
  {
    FILE *fo=fopen(dup,"wb"); for (int i=0;i<77;i++) fputc('A'+(i%26),fo); fclose(fo);
    set_filename_prefix(tdir);
    int orders[3]={SPEC_SEARCH_OUTSIDE_INSIDE,SPEC_SEARCH_INSIDE_OUTSIDE,SPEC_SEARCH_INSIDE_ONLY};
    for (int o=0;o<3;o++)
    {
      search_order=orders[o];
      jFILE f((char *)"entry1","rb"); st_out("ord",o); st_out("sz",f.file_size()); st_out("rb0",f.read_byte());
      if (o==0) { jFILE g(dup,"rb"); st_out("szg",g.file_size()); }   // not found inside would close the main fd
    }
    set_filename_prefix(NULL);
    unlink(dup);
  }
  search_order=SPEC_SEARCH_OUTSIDE_INSIDE;
  // writing never goes inside
  { char w[256]; mkpath(w,"mainw.bin"); { jFILE f(w,"wb"); st_out("wfail",f.open_failure()); f.write_long(0x01020304); } jFILE g(w,"rb"); st_out("wsz",g.file_size()); st_out("wr",g.read_long()); unlink(w); }

  // ---- fast load: record then replay, internal and external files
  st_seed(4242);
  fast_load_start_recording(rec);
  unsigned hrec=seq_run(300);
  fast_load_stop_recording();
  st_out("hrec",hrec);
  { jFILE f((char *)"entry2","rb"); unsigned char b[10]; st_out("norec",f.read(b,10)); }
  st_seed(4242);
  fast_load_start_reloading(rec);
  unsigned hrep=seq_run(300);
  st_out("hrep",hrep); st_out("same",hrec==hrep);
  // unbuffered_seek in reload mode (pure arithmetic)
  {
    jFILE f((char *)"entry1","rb");
    st_out("rs0",f.unbuffered_seek(10,SEEK_SET)); st_out("rs1",f.unbuffered_seek(4,SEEK_CUR)); st_out("rs2",f.unbuffered_seek(7,SEEK_END));
    st_out("rs3",f.unbuffered_seek(7,9)); st_out("rt",f.unbuffered_tell());
  }
  fast_load_stop_reloading();
  // unbuffered_seek in normal mode on an internal file
  {
    jFILE f((char *)"entry1","rb");
    st_out("ns0",f.unbuffered_seek(10,SEEK_SET)); st_out("nt0",f.unbuffered_tell());
    st_out("ns1",f.unbuffered_seek(4,SEEK_CUR)); st_out("nt1",f.unbuffered_tell());
    st_out("ns2",f.unbuffered_seek(7,SEEK_END)); st_out("nt2",f.unbuffered_tell());
    st_out("ns3",f.unbuffered_seek(7,9)); st_out("nt3",f.unbuffered_tell());
    unsigned char b[40]; st_out("nr",f.unbuffered_read(b,40)); st_bytes("nrb",b,40);
  }
  { unsigned h=seq_run(300); st_out("after",h); }
  // main file removed: the next set_spec_main_file finds nothing
  st_out("tfo1",total_files_open);
  int mfd; { jFILE f((char *)"entry1","rb"); mfd=f.get_fd(); st_out("mfd_open",fcntl(mfd,F_GETFD)!=-1); }
  // a name that is not inside: open_internal closes the main fd (and forgets nothing)
  {
    jFILE f((char *)"no_such_entry_anywhere","rb"); st_out("nf",f.open_failure()); st_out("nfs",f.file_size());
  }
  st_out("tfo2",total_files_open);
  st_out("mfd_closed",fcntl(mfd,F_GETFD)==-1);
  const char *lv[]={"extern.bin","main.spe","fast.rec"}; rm_all(lv,3);
  rmdir(tdir);
}
#endif
