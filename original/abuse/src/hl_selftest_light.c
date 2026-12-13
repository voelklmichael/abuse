#ifdef HEADLESS
// light (light.c): light_source (ctor/calc_range, copy, add/delete/number lists), light_patch lists
// (make_patch_list, add_light/insert_light with the MAX_LP limit, find_patch, copy), remap_line_asm2,
// calc_tint, calc_light_table (no file / cached file / stale crc, with and without a writable
// light.tbl), add_light_spec / write_lights / read_lights (group "light"); light_screen and
// double_light_screen on random images, clips, light sets and settings (group "light_screen").
// Observed: every field of every light/patch, the pixels of the destination image(s) after each call
// (FNV hash), min_light_level, the tables produced by calc_light_table, the written files.
// Not exercised: dev_cont != NULL (dev_controll::notify_deleted_light), light_detail HIGH_DETAIL
// (C++ walks off the patch list there) and uninitialised light_detail values.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/types.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "video.hpp"
#include "specs.hpp"
#include "status.hpp"
#include "jmalloc.hpp"
#include "light.hpp"
#define private public
#define protected public
#define class struct
#include "dev.hpp"
#undef class
#undef private
#undef protected

#ifdef HL_COVERAGE
extern "C" void __gcov_dump(void);
#endif
extern ushort min_light_level;
extern char disable_autolight;
extern uchar bright_tint[256];
extern int (*verify_file_fun)(char *,char *);
void set_file_opener(bFILE *(*open_fun)(char *, char *));
light_patch *make_patch_list(int width, int height, long screenx, long screeny);
void add_light(light_patch *&first, long x1, long y1, long x2, long y2, light_source *who);
void insert_light(light_patch *&first, light_patch *l);
void reduce_patches(light_patch *f);
int count_lights();
void calc_tint(uchar *tint, int rs, int gs, int bs, int ra, int ga, int ba, palette *pal);
void remap_line_asm2(uchar *addr, uchar *light_lookup, uchar *remap_line, int count);

// ---------------------------------------------------------------- observation helpers
static unsigned lt_h;
static void lt_reset() { lt_h=2166136261u; }
static void lt_add(unsigned v) { for (int i=0;i<4;i++) { lt_h^=(v>>(8*i))&0xff; lt_h*=16777619u; } }
static void lt_bytes(const void *p, unsigned n)
{ const unsigned char *c=(const unsigned char *)p; for (unsigned i=0;i<n;i++) { lt_h^=c[i]; lt_h*=16777619u; } }

static int lt_rr(int lo, int hi) { return lo+(int)st_range((unsigned)(hi-lo+1)); }

static void lt_obs_source(light_source *s)
{
  lt_add(s->type); lt_add(s->x); lt_add(s->xshift); lt_add(s->y); lt_add(s->yshift);
  lt_add(s->outer_radius); lt_add(s->mul_div); lt_add(s->inner_radius);
  if (s->type>=0 && s->type<=9)             // calc_range leaves x1..y2 uninitialised for other types
  { lt_add(s->x1); lt_add(s->y1); lt_add(s->x2); lt_add(s->y2); }
  lt_add((unsigned char)s->known);
}

static void lt_obs_list()
{
  lt_add(count_lights());
  int n=0;
  for (light_source *s=first_light_source;s;s=s->next)
  {
    n++;
    lt_obs_source(s);
    lt_add(light_to_number(s));
    lt_add(number_to_light(n)==s);
  }
  lt_add(n);
  lt_add(light_to_number(NULL));
  lt_add(number_to_light(0)==NULL);
  lt_add(number_to_light(n+1)==NULL);
  lt_add(number_to_light(n+5)==NULL);
}

static void lt_obs_patches(light_patch *first)
{
  int n=0;
  for (light_patch *p=first;p;p=p->next)
  {
    n++;
    lt_add(p->total); lt_add(p->x1); lt_add(p->y1); lt_add(p->x2); lt_add(p->y2);
    for (int i=0;i<p->total;i++) lt_add(light_to_number(p->lights[i]));
  }
  lt_add(n);
}

// a random light; `sane` keeps outer>inner and small shifts (needed by the renderer)
static light_source *lt_add_random_light(int sane, int cx0, int cx1, int cy0, int cy1)
{
  int type=st_range(10);
  if (!sane && st_range(6)==0) type=(char)(st_range(256));          // negative / out of range types
  int x=lt_rr(cx0,cx1), y=lt_rr(cy0,cy1);
  int inner, outer, xs, ys;
  if (sane)
  {
    inner=lt_rr(0,60); outer=inner+lt_rr(1,300);
    xs=lt_rr(0,4); ys=lt_rr(0,4);
    if (type==9)
    {
      inner=lt_rr(0,63); outer=inner+1+st_range(10);
      xs=lt_rr(1,80); ys=lt_rr(1,60);                 // width / height of the solid rectangle
    }
  } else {
    inner=lt_rr(-50,300); outer=lt_rr(-50,600);
    if (st_range(8)==0) { inner=(int)st_rand(); outer=(int)st_rand(); }
    xs=lt_rr(0,6); ys=lt_rr(0,6);
    if (st_range(6)==0) { xs=lt_rr(0,70); ys=lt_rr(-5,70); }   // shift counts above 31 are masked by x86
    if (st_range(10)==0) { x=(int)st_rand(); y=(int)st_rand(); }
    if ((unsigned)outer==(unsigned)inner) outer++;
    if ((int)((unsigned)outer-(unsigned)inner)==0) outer++;     // division by zero is not an input
  }
  return add_light_source((char)type,x,y,inner,outer,xs,ys);
}

// ---------------------------------------------------------------- light sources
static void lt_sources()
{
  for (int round=0;round<250;round++)
  {
    delete_all_lights();
    int n=st_range(14);
    for (int i=0;i<n;i++) lt_add_random_light(0,-3000,3000,-3000,3000);
    lt_reset();
    lt_obs_list();
    if (n>0)
    {
      // copy: inserts a duplicate after the chosen light
      light_source *c=number_to_light(1+st_range(n));
      light_source *d=c->copy();
      lt_add(d==c->next); lt_obs_source(d);
      lt_obs_list();
      // delete one (first, last or random)
      int tot=count_lights();
      int which=st_range(3)==0 ? 1 : (st_range(2) ? tot : 1+st_range(tot));
      delete_light(number_to_light(which));
      lt_obs_list();
    }
    // a stack-built list entry is not in the list
    {
      light_source lone('\3',1,2,3,10,1,1,NULL);
      lt_obs_source(&lone);
      lt_add(light_to_number(&lone));
    }
    delete_all_lights();
    lt_add(count_lights()); lt_add(first_light_source==NULL);
    st_out("lt_src",lt_h);
  }
  // dev_cont != NULL: delete_light / delete_all_lights notify the editor (a zeroed dev_controll only compares pointers)
  {
    dev_controll *saved=dev_cont;
    dev_controll *fake=(dev_controll *)calloc(1,sizeof(dev_controll));
    dev_cont=fake;
    delete_all_lights();
    for (int i=0;i<6;i++) lt_add_random_light(0,-100,100,-100,100);
    fake->selected_light=number_to_light(3);
    fake->edit_light=number_to_light(2);
    lt_reset();
    delete_light(number_to_light(2));
    lt_add(fake->edit_light==NULL); lt_add(fake->selected_light!=NULL);
    delete_light(number_to_light(2));            // was light 3: clears selected_light
    lt_add(fake->edit_light==NULL); lt_add(fake->selected_light==NULL);
    fake->selected_light=number_to_light(1);
    delete_all_lights();
    lt_add(fake->selected_light==NULL); lt_add(count_lights());
    st_out("lt_dev",lt_h);
    dev_cont=saved;
    free(fake);
  }
  // constructor / calc_range for every type, odd char values and shifts
  lt_reset();
  for (int type=-130;type<=300;type++)
    for (int k=0;k<3;k++)
    {
      int x=lt_rr(-500,500), y=lt_rr(-500,500), inner=lt_rr(0,100), outer=inner+lt_rr(1,400);
      int xs=lt_rr(0,9), ys=lt_rr(0,9);
      if (k==2) { xs=lt_rr(0,80); ys=lt_rr(-3,80); }
      light_source *s=new light_source((char)type,x,y,inner,outer,xs,ys,NULL);
      lt_obs_source(s);
      s->calc_range();
      lt_obs_source(s);
      delete s;
    }
  st_out("lt_ctor",lt_h);
  // mul_div edge values (outer-inner = +-1, large, negative)
  lt_reset();
  int diffs[]={1,-1,2,-2,3,7,64,65535,65536,65537,100000,-100000,0x7fffffff,-0x7fffffff,(int)0x80000000};
  for (unsigned i=0;i<sizeof(diffs)/sizeof(diffs[0]);i++)
  {
    light_source s('\0',5,6,100,(int)((unsigned)100+(unsigned)diffs[i]),2,3,NULL);
    lt_obs_source(&s);
  }
  st_out("lt_muldiv",lt_h);
}

// ---------------------------------------------------------------- patch lists
static void lt_patches()
{
  for (int round=0;round<500;round++)
  {
    delete_all_lights();
    int w=lt_rr(1,70), h=lt_rr(1,50);
    int n=st_range(round%7==0 ? 14 : 9);
    long sx=lt_rr(-100,100), sy=lt_rr(-100,100);
    for (int i=0;i<n;i++)
    {
      light_source *s=lt_add_random_light(1,sx-20,sx+w+20,sy-20,sy+h+20);
      if (st_range(4)==0) { s->type=st_range(10); s->calc_range(); }
    }
    light_patch *first=make_patch_list(w,h,sx,sy);
    lt_reset();
    lt_add(w); lt_add(h);
    lt_obs_patches(first);
    for (int k=0;k<40;k++)
    {
      int px=lt_rr(-2,w+2), py=lt_rr(-2,h+2);
      light_patch *f=find_patch(px,py,first);
      lt_add(f!=NULL);
      if (f) { lt_add(f->x1); lt_add(f->y1); lt_add(f->x2); lt_add(f->y2); lt_add(f->total); }
    }
    // coverage: every cell of the area belongs to a patch whose sorted position is by y1
    for (light_patch *p=first;p && p->next;p=p->next) lt_add(p->y1<=p->next->y1);
    // light_patch::copy
    {
      light_patch *c=first->copy(NULL);
      lt_add(c->total); lt_add(c->x1); lt_add(c->y2);
      for (int i=0;i<c->total;i++) lt_add(light_to_number(c->lights[i]));
      lt_add(c->next==NULL);
      light_patch *c2=first->copy(first);
      lt_add(c2->next==first);
      c2->next=NULL;
      delete c; delete c2;
    }
    delete_patch_list(first);
    st_out("lt_mpl",lt_h);
  }

  // add_light directly: arbitrary rectangles (inside, covering, partially overlapping, outside a base patch)
  for (int round=0;round<400;round++)
  {
    delete_all_lights();
    int w=lt_rr(1,40), h=lt_rr(1,30);
    light_patch *first=new light_patch(0,0,w-1,h-1,NULL);
    int n=lt_rr(1,16);
    light_source *src[16];
    for (int i=0;i<n;i++) src[i]=add_light_source(0,i,i,0,10,0,0);
    for (int i=0;i<n;i++)
    {
      int x1=lt_rr(-5,w+4), y1=lt_rr(-5,h+4);
      int x2=x1+lt_rr(0,w), y2=y1+lt_rr(0,h);
      if (st_range(3)==0) { x1=lt_rr(0,w-1); x2=x1+lt_rr(0,w-1-x1); y1=lt_rr(0,h-1); y2=y1+lt_rr(0,h-1-y1); }
      if (st_range(5)==0) { x1=0; y1=0; x2=w-1; y2=h-1; }          // whole area: hits MAX_LP quickly
      if (st_range(5)==0) { x1=lt_rr(0,3); y1=lt_rr(0,3); x2=x1+lt_rr(0,3); y2=y1+lt_rr(0,3); }
      add_light(first,x1,y1,x2,y2,src[i]);
    }
    lt_reset();
    lt_obs_patches(first);
    // insert_light: sorted insertion of fresh patches
    for (int k=0;k<6;k++)
    {
      light_patch *l=new light_patch(lt_rr(0,5),lt_rr(-3,h+3),lt_rr(5,9),lt_rr(5,20),NULL);
      insert_light(first,l);
    }
    lt_obs_patches(first);
    delete_patch_list(first);
    st_out("lt_add",lt_h);
    delete_all_lights();
  }
  // insert_light into an empty list
  {
    light_patch *e=NULL;
    light_patch *l=new light_patch(1,2,3,4,NULL);
    insert_light(e,l);
    st_out("lt_ins0",e==l);
    delete_patch_list(e);
  }
}

// ---------------------------------------------------------------- remap_line_asm2
static void lt_remap()
{
  static unsigned char table[64*256];
  for (int round=0;round<200;round++)
  {
    for (int i=0;i<64*256;i++) table[i]=st_rand();
    int count=st_range(30);
    unsigned char *line=(unsigned char *)jmalloc(count*8+1,"lt line");
    unsigned char *rem=(unsigned char *)jmalloc(count+1,"lt rem");
    for (int i=0;i<count*8+1;i++) line[i]=st_rand();
    for (int i=0;i<count+1;i++) rem[i]=st_range(64);
    remap_line_asm2(line,table,rem,count);
    lt_reset(); lt_bytes(line,count*8+1);
    st_out("lt_remap",lt_h);
    jfree(line); jfree(rem);
  }
}

// ---------------------------------------------------------------- tints and the light table
class lt_stat : public status_manager
{
  public :
  unsigned h; int pushes,updates,pops;
  lt_stat() { h=2166136261u; pushes=updates=pops=0; }
  void mix(unsigned v) { for (int i=0;i<4;i++) { h^=(v>>(8*i))&0xff; h*=16777619u; } }
  virtual void push(char *name, visual_object *show) { pushes++; for (char *c=name;*c;c++) mix(*c); mix(show!=NULL); }
  virtual void update(int percentage) { updates++; mix(percentage); }
  virtual void pop() { pops++; }
};

static char lt_dir[128];
static int lt_mode;                                  // 0: everything fails, 1: read only, 2: read + write
static int lt_verify(char *n, char *m)
{
  if (strcmp(n,"light.tbl")) return 0;
  if (lt_mode==0) return 0;
  if (lt_mode==1) return m[0]=='r';
  return 1;
}
static bFILE *lt_open(char *n, char *m)
{
  char p[256]; sprintf(p,"%s/%s",lt_dir,n);
  return new jFILE(p,m);
}

static palette *lt_pal(int mode)
{
  palette *p=new palette(256);
  color *c=(color *)p->addr();
  for (int i=0;i<256;i++)
  {
    if (mode==1) { c[i].red=c[i].green=c[i].blue=i; }
    else if (mode==2) { int v=st_range(3)*100; c[i].red=v; c[i].green=st_range(2)*255; c[i].blue=v; }
    else if (mode==3) { c[i].red=st_range(2)*255; c[i].green=255-i; c[i].blue=i; }
    else { c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand(); }
    if (st_range(10)==0) c[i].red=c[i].green=c[i].blue=0;
  }
  return p;
}

static void lt_obs_tables(const char *tag)
{
  lt_reset(); lt_bytes(white_light,256*64); st_out(tag,lt_h);
  for (int i=0;i<TTINTS;i++) { lt_reset(); lt_bytes(tints[i],256); st_out("lt_tint",lt_h); }
  lt_reset(); lt_bytes(bright_tint,256); st_out("lt_bright",lt_h);
}

static void lt_free_tables()
{
  jfree(white_light_initial);
  for (int i=0;i<TTINTS;i++) jfree(tints[i]);
}

static void lt_file_hash(const char *tag, const char *path)
{
  struct stat sb;
  if (stat(path,&sb)) { st_out(tag,0xdead); return; }
  unsigned char *b=(unsigned char *)malloc(sb.st_size+1);
  FILE *f=fopen(path,"rb"); size_t n=f ? fread(b,1,sb.st_size,f) : 0; if (f) fclose(f);
  st_out(tag,(unsigned long)n); st_bytes(tag,b,n);
  free(b);
}

static void lt_tables()
{
  sprintf(lt_dir,"/tmp/abuse_st_light_%d",(int)getpid());
  mkdir(lt_dir,0777);
  char fn[256]; sprintf(fn,"%s/light.tbl",lt_dir);

  // calc_tint on random palettes and start/delta values (also out of range, negative)
  for (int round=0;round<30;round++)
  {
    palette *pal=lt_pal(round%5);
    uchar tint[256]; memset(tint,0xa5,256);
    int rs=lt_rr(-20,300), gs=lt_rr(-20,300), bs=lt_rr(-20,300);
    int ra=lt_rr(-3,3), ga=lt_rr(-3,3), ba=lt_rr(-3,3);
    if (round<8) { ra=ga=ba=0; if (round&1) ra=1; if (round&2) ga=1; if (round&4) ba=1; rs=gs=bs=0; }
    calc_tint(tint,rs,gs,bs,ra,ga,ba,pal);
    lt_reset(); lt_bytes(tint,256); st_out("lt_calc_tint",lt_h);
    delete pal;
  }

  // calc_light_table
  status_manager *save_stat=stat_man;
  unsigned char *save_wl=white_light, *save_wli=white_light_initial;
  uchar *save_tints[TTINTS]; memcpy(save_tints,tints,sizeof(tints));
  uchar save_bright[256]; memcpy(save_bright,bright_tint,256);
  int (*save_verify)(char *,char *)=verify_file_fun;
  verify_file_fun=lt_verify;
  set_file_opener(lt_open);
  for (int round=0;round<14;round++)
  {
    lt_stat ls; stat_man=&ls;
    palette *pal=lt_pal(round%5);
    unsigned short crc=calc_crc((unsigned char *)pal->addr(),768);
    int kind=round%7;
    unlink(fn);
    // kinds: 0 no file at all & no writes; 1 stale crc, writes refused; 2 cached file with the right crc;
    //        3 stale crc, writable file (use-after-free write of bright_tint into the old fp, as in C++);
    //        4 no file, writable; 5 cached, right crc, short file; 6 stale crc, writes refused
    if (kind==2 || kind==5 || kind==1 || kind==3 || kind==6)
    {
      jFILE f(fn,(char *)"wb");
      f.write_short(kind==1 || kind==3 || kind==6 ? crc^0x1234 : crc);
      int len=256*64+TTINTS*256+256;
      if (kind==5) len-=100;
      for (int i=0;i<len;i++) f.write_byte((unsigned char)(st_rand()>>3));
    }
    lt_mode = kind==0 || kind==1 || kind==6 ? 0 : (kind==2 || kind==5) ? 1 : 2;
    if (kind==1 || kind==6) lt_mode=1;                  // reads work (stale crc), writes refused
    calc_light_table(pal);
    lt_obs_tables("lt_wl");
    st_out("lt_stat",ls.h); st_out("lt_pushes",ls.pushes); st_out("lt_updates",ls.updates); st_out("lt_pops",ls.pops);
    lt_file_hash("lt_file",fn);
    lt_free_tables();
    delete pal;
    stat_man=save_stat;
  }
  unlink(fn);
  rmdir(lt_dir);
  verify_file_fun=save_verify;
  set_file_opener(NULL);
  white_light=save_wl; white_light_initial=save_wli;
  memcpy(tints,save_tints,sizeof(tints));
  memcpy(bright_tint,save_bright,256);
}

// ---------------------------------------------------------------- lights in level files
static void lt_io()
{
  sprintf(lt_dir,"/tmp/abuse_st_light_io_%d",(int)getpid());
  mkdir(lt_dir,0777);
  char fn[256]; sprintf(fn,"%s/lights.bin",lt_dir);
  ushort save_min=min_light_level;
  for (int round=0;round<80;round++)
  {
    delete_all_lights();
    int n=round==0 ? 0 : st_range(12);
    for (int i=0;i<n;i++) lt_add_random_light(0,-3000,3000,-3000,3000);
    min_light_level=st_range(65);
    lt_reset();
    lt_obs_list();
    spec_directory sd;
    add_light_spec(&sd,(char *)"level");
    spec_entry *se=sd.find((char *)"lights");
    lt_add(se!=NULL);
    if (se) { lt_add(se->type); lt_add(se->size); lt_add(se->offset); lt_bytes(se->name,strlen(se->name)+1); }
    lt_add(sd.total);
    {
      jFILE f(fn,(char *)"wb");
      write_lights(&f);
      lt_add(f.tell());
    }
    st_out("lt_io_w",lt_h);
    lt_file_hash("lt_io_file",fn);
    // read back (into an existing different list: read_lights deletes it first)
    delete_all_lights();
    lt_add_random_light(0,-10,10,-10,10);
    min_light_level=77;
    {
      jFILE f(fn,(char *)"rb");
      read_lights(&sd,&f,(char *)"level");
      lt_reset();
      lt_obs_list();
      lt_add(min_light_level);
      lt_add(f.tell());
    }
    st_out("lt_io_r",lt_h);
    // a directory without the entry: read_lights only clears the list
    spec_directory empty;
    {
      jFILE f(fn,(char *)"rb");
      read_lights(&empty,&f,(char *)"level");
      lt_reset(); lt_obs_list(); lt_add(min_light_level);
    }
    st_out("lt_io_e",lt_h);
  }
  unlink(fn);
  rmdir(lt_dir);
  delete_all_lights();
  min_light_level=save_min;
}

ST_TEST(light)
{
  light_source *saved_first=first_light_source;     // nothing else owns lights in a selftest run
  first_light_source=NULL;
  lt_sources();
  lt_patches();
  lt_remap();
  lt_tables();
  lt_io();
  delete_all_lights();
  first_light_source=saved_first;
}

// ---------------------------------------------------------------- rendering
static unsigned char lt_lookup[64*256];

static void lt_hash_image(const char *tag, image *im)
{
  int w=im->width(), h=im->height();
  lt_reset();
  for (int y=0;y<h;y++) lt_bytes(im->scan_line(y),w);
  st_out(tag,lt_h);
}

static void lt_fill(image *im)
{
  int w=im->width(), h=im->height();
  for (int y=0;y<h;y++) { unsigned char *s=im->scan_line(y); for (int x=0;x<w;x++) s[x]=st_rand(); }
}

static void lt_settings()
{
  static const int details[]={MEDIUM_DETAIL,MEDIUM_DETAIL,LOW_DETAIL,POOR_DETAIL};
  light_detail=details[st_range(4)];
  ambient_ramp=st_range(3)==0 ? lt_rr(-30,30) : 0;
  shutdown_lighting=st_range(4)==0;
  shutdown_lighting_value=lt_rr(0,70);
  disable_autolight=st_range(3)==0;
}

static unsigned lt_ambient()
{
  switch (st_range(6))
  {
    case 0 : return 63;
    case 1 : return 64+st_range(40);
    case 2 : return 0;
    default : return st_range(63);
  }
}

static void lt_make_lights(int sx, int sy, int w, int h)
{
  delete_all_lights();
  int n=st_range(12);
  for (int i=0;i<n;i++)
  {
    switch (st_range(4))                           // some lights hug the right / left edge, where the edge patches start
    {
      case 0 : lt_add_random_light(1,sx+w-9,sx+w+9,sy-30,sy+h+30); break;
      case 1 : lt_add_random_light(1,sx-9,sx+9,sy-30,sy+h+30); break;
      default : lt_add_random_light(1,sx-30,sx+w+30,sy-30,sy+h+30);
    }
  }
}

ST_TEST(light_screen)
{
  for (int i=0;i<64*256;i++) lt_lookup[i]=st_rand();
  image *save_screen=screen;
  light_source *saved_first=first_light_source;
  first_light_source=NULL;
  short save_ramp=ambient_ramp, save_sv=shutdown_lighting_value, save_sl=shutdown_lighting;
  char save_dis=disable_autolight;
  int save_detail=light_detail;
  ushort save_min=min_light_level;

  // light_screen: draws on the global `screen`, clip taken from the `sc` argument
  for (int round=0;round<260;round++)
  {
    int w=lt_rr(8,90), h=lt_rr(1,40);
    image *scr=new image((short)w,(short)h,NULL,1);
    lt_fill(scr);
    image *sc=scr;
    if (st_range(2)) { sc=new image((short)w,(short)h,NULL,1); lt_fill(sc); }
    int x1=0,y1=0,x2=w-1,y2=h-1;
    if (st_range(2))
    {
      x1=st_range(w); y1=st_range(h); x2=x1+st_range(w-x1); y2=y1+st_range(h-y1);
      if (x2-x1+1<8) { x1=0; x2=w-1; }
    }
    sc->set_clip(x1,y1,x2,y2);
    short cx1,cy1,cx2,cy2; sc->get_clip(cx1,cy1,cx2,cy2);
    long sx=lt_rr(-300,300), sy=lt_rr(-300,300);
    lt_make_lights(sx,sy,cx2-cx1+1,cy2-cy1+1);
    lt_settings();
    screen=scr;
    unsigned amb=lt_ambient();
    light_screen(sc,sx,sy,lt_lookup,(ushort)amb);
    lt_hash_image("ls_screen",scr);
    if (sc!=scr) { lt_hash_image("ls_sc",sc); delete sc; }
    st_out("ls_min",min_light_level);
    delete scr;
    delete_all_lights();
  }

  // double_light_screen: sc -> out (twice the size), including the "lights off" doubling and size rejection
  for (int round=0;round<260;round++)
  {
    int w=lt_rr(8,60), h=lt_rr(1,30);
    image *sc=new image((short)w,(short)h,NULL,1);
    lt_fill(sc);
    int x1=0,y1=0,x2=w-1,y2=h-1;
    if (st_range(2))
    {
      x1=st_range(w); y1=st_range(h); x2=x1+st_range(w-x1); y2=y1+st_range(h-y1);
      if (x2-x1+1<8) { x1=0; x2=w-1; }
    }
    sc->set_clip(x1,y1,x2,y2);
    short cx1,cy1,cx2,cy2; sc->get_clip(cx1,cy1,cx2,cy2);
    long ox=lt_rr(0,5), oy=lt_rr(0,5);
    int ow=w*2+ox+2*cx1+2, oh=h*2+oy+2*cy1+2;       // room for the unclipped "lights off" copy as well
    if (st_range(8)==0)                              // too small (width, height or both): early return
    {
      int k=st_range(3);
      if (k!=1) ow-=lt_rr(1,w);
      if (k!=0) oh-=2*cy1+3+st_range(h);
    }
    image *out=new image((short)ow,(short)oh,NULL,1);
    lt_fill(out);
    long sx=lt_rr(-300,300), sy=lt_rr(-300,300);
    lt_make_lights(sx,sy,cx2-cx1+1,cy2-cy1+1);
    lt_settings();
    unsigned amb=lt_ambient();
    screen=out;                                     // not used by double_light_screen
    double_light_screen(sc,sx,sy,lt_lookup,(ushort)amb,out,ox,oy);
    lt_hash_image("dls_out",out);
    lt_hash_image("dls_sc",sc);
    st_out("dls_min",min_light_level);
    delete sc; delete out;
    delete_all_lights();
  }

  screen=save_screen;
  first_light_source=saved_first;
  ambient_ramp=save_ramp; shutdown_lighting_value=save_sv; shutdown_lighting=save_sl;
  disable_autolight=save_dis; light_detail=save_detail; min_light_level=save_min;
#ifdef HL_COVERAGE
  __gcov_dump();                  // the selftest driver leaves through _exit(): write the counters here
#endif
}
#endif
