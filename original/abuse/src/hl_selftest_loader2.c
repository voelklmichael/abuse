// loader2 (abuse/src/loader2.c): load_script, load_image (both overloads, with and without the
// scale_mult/scale_div resize), use_file/done_file (direct hit and the "art/" fallback), insert_tiles
// and load_tiles on synthetic spec files and lisp string lists. Files live in the current directory
// (tools/selftest.sh runs the binaries in a private temp dir) and are removed again.
// Not covered here: load_data (needs the game's data files and startup; the oracle runs it on every
// case) and the exit() paths of use_file/load_data/load_script.
// insert_tiles on a file with no tile entries is not tested: its C++ warning passes no argument for %s.
#ifdef HEADLESS
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "specs.hpp"
#include "image.hpp"
#include "cache.hpp"
#include "lisp.hpp"
#include "dev.hpp"
#include "jmalloc.hpp"
#include "loader2.hpp"

void use_file(char *filename, bFILE *&fp, spec_directory *&sd);
void done_file(bFILE *&fp, spec_directory *&sd);
void insert_tiles(char *filename);
void load_tiles(Cell *file_list);

#define LD2_IMAGE    4
#define LD2_FORETILE 5
#define LD2_BACKTILE 6

static unsigned char lbuf[70000];

static void put_bytes(const char *fn, const void *p, int n)
{
  FILE *f=fopen(fn,"wb");
  if (!f) return;
  if (n) fwrite(p,1,n,f);
  fclose(f);
}

// ------------------------------------------------------------------ load_script
static void t_load_script()
{
  char name[64];
  for (int k=0;k<30;k++)
  {
    int n=k==0 ? 0 : st_range(3000);            // the first file is empty
    for (int i=0;i<n;i++) lbuf[i]=st_rand()>>24; // includes zero bytes
    sprintf(name,"ld2_script_%d.txt",k);
    put_bytes(name,lbuf,n);
    char *s=load_script(name);
    st_out("ls_null",s==NULL);
    if (s)
    {
      st_out("ls_len",n);
      st_bytes("ls_data",s,n);
      st_out("ls_term",(unsigned char)s[n]);
      jfree(s);
    }
    unlink(name);
  }
  char missing[]="ld2_no_such_file.txt";
  st_out("ls_missing",load_script(missing)==NULL);
}

// ------------------------------------------------------------------ load_image
// image file: pad bytes, then short width, short height, width*height pixel bytes
static void put_image(const char *fn, int w, int h, int pad)
{
  jFILE f((char *)fn,(char *)"wb");
  for (int i=0;i<pad;i++) lbuf[i]=st_rand()>>24;
  if (pad) f.write(lbuf,pad);
  f.write_short(w);
  f.write_short(h);
  for (int y=0;y<h;y++)
  {
    for (int x=0;x<w;x++) lbuf[x]=st_rand()>>24;
    f.write(lbuf,w);
  }
}

static void obs_image(const char *tag, image *im)
{
  short w=im->width(), h=im->height();
  st_out(tag,w);
  st_out(tag,h);
  for (short y=0;y<h;y++) st_bytes("im_row",im->scan_line(y),w);
}

static void t_load_image()
{
  // (1,1) keeps the size; the others go through image::resize (w,h >= 5 so no size becomes 0)
  static const int sm[]={1,3,2,5,1,7,4,1}, sv[]={1,2,3,4,2,3,1,5};
  int old_m=scale_mult, old_d=scale_div;
  char fn[64];
  for (int k=0;k<24;k++)
  {
    scale_mult=sm[k%8];
    scale_div=sv[k%8];
    int w=5+st_range(20), h=5+st_range(12), pad=st_range(40);
    sprintf(fn,"ld2_img_%d.bin",k);
    put_image(fn,w,h,pad);
    if (k%2==0)
    {
      jFILE r(fn,(char *)"rb");
      r.seek(pad,0);
      image *im=load_image(&r);                // load_image(bFILE *)
      obs_image("im_plain",im);
      delete im;
    }
    else
    {
      char nm[]="ld2img";
      jFILE r(fn,(char *)"rb");
      spec_entry *e=new spec_entry(LD2_IMAGE,nm,NULL,0,pad);
      image *im=load_image(e,&r);              // load_image(spec_entry *, bFILE *): seeks to e->offset
      obs_image("im_spec",im);
      delete im;
      delete e;
    }
    unlink(fn);
  }
  scale_mult=old_m;
  scale_div=old_d;
}

// ------------------------------------------------------------------ spec directory files
static void put_dir(const char *fn, int n, char names[][16], const int *types)
{
  spec_directory sd;
  for (int i=0;i<n;i++)
    sd.add_by_hand(new spec_entry((unsigned char)types[i],names[i],NULL,10+i,100+i));
  bFILE *f=open_file((char *)fn,(char *)"wb");
  sd.write(f);
  delete f;
  sd.delete_entries();                        // hand-built: entries and their names are ours
  sd.total=0;
  sd.entries=NULL;
  sd.data=NULL;
}

// ------------------------------------------------------------------ use_file / done_file
static void t_use_file()
{
  char names[3][16]={"alpha","beta","gamma"};
  int types[3]={LD2_IMAGE,LD2_FORETILE,LD2_BACKTILE};
  put_dir("ld2_uf_a.spe",3,names,types);
  bFILE *fp;
  spec_directory *sd;
  use_file((char *)"ld2_uf_a.spe",fp,sd);    // direct hit in the current directory
  st_out("uf_total",sd->total);
  for (int i=0;i<sd->total;i++)
  {
    spec_entry *e=sd->entries[i];
    st_bytes("uf_name",e->name,strlen(e->name));
    st_out("uf_type",e->type);
    st_out("uf_size",e->size);
    st_out("uf_off",e->offset);
  }
  done_file(fp,sd);

  mkdir("art",0777);
  char names2[2][16]={"delta","eps"};
  int types2[2]={LD2_FORETILE,LD2_IMAGE};
  put_dir("art/ld2_uf_b.spe",2,names2,types2);
  use_file((char *)"ld2_uf_b.spe",fp,sd);   // not in the current directory: art/<name> is used
  st_out("uf_art_total",sd->total);
  for (int i=0;i<sd->total;i++) st_bytes("uf_art_name",sd->entries[i]->name,strlen(sd->entries[i]->name));
  done_file(fp,sd);
  unlink("art/ld2_uf_b.spe");
  rmdir("art");
  unlink("ld2_uf_a.spe");
}

// ------------------------------------------------------------------ insert_tiles
static void obs_tiles(const char *tag)
{
  st_out(tag,nforetiles);
  st_out(tag,nbacktiles);
  for (int i=0;i<nforetiles;i++) st_out("fore_id",foretiles[i]);
  for (int i=0;i<nbacktiles;i++) st_out("back_id",backtiles[i]);
}

static void cleanup_tiles()
{
  for (int i=0;i<nforetiles;i++) if (foretiles[i]>=0) cash.unreg(foretiles[i]);
  for (int i=0;i<nbacktiles;i++) if (backtiles[i]>=0) cash.unreg(backtiles[i]);
  if (foretiles) jfree(foretiles);
  if (backtiles) jfree(backtiles);
  foretiles=NULL;
  backtiles=NULL;
  nforetiles=0;
  nbacktiles=0;
}

static void t_insert_tiles()
{
  nforetiles=0; nbacktiles=0; foretiles=NULL; backtiles=NULL;   // as load_data leaves them
  char fn[64], nm[16];
  for (int k=0;k<6;k++)
  {
    int n=1+st_range(5);
    char names[8][16];
    int types[8];
    for (int i=0;i<n;i++)
    {
      sprintf(nm,"t%d_%d",k,i);
      strcpy(names[i],nm);
      types[i]=LD2_IMAGE+st_range(3);          // image entries are ignored by insert_tiles
    }
    types[0]=LD2_FORETILE;                     // at least one tile: the "no tiles" warning has a C++ bug (UB)
    sprintf(fn,"ld2_ins_%d.spe",k);
    put_dir(fn,n,names,types);
    insert_tiles(fn);
    obs_tiles("ins");
    unlink(fn);
  }
  char missing[]="ld2_ins_missing.spe";
  insert_tiles(missing);                       // "could not be read from"
  obs_tiles("ins_end");
  cleanup_tiles();
}

// ------------------------------------------------------------------ load_tiles
static cons_cell *cons_with(Cell *car, Cell *cdr)
{
  cons_cell *c=new_cons_cell();
  c->car=car;
  c->cdr=cdr;
  return c;
}

static void t_load_tiles()
{
  nforetiles=0; nbacktiles=0; foretiles=NULL; backtiles=NULL;
  lisp_init(0x10000,0x40000);
  // four calls accumulate into the same tables: enlargement, redefinition (unreg) and bad names
  for (int round=0;round<4;round++)
  {
    Cell *list=NULL;
    for (int f=0;f<3;f++)
    {
      int n=st_range(7);
      char names[8][16];
      int types[8];
      for (int i=0;i<n;i++)
      {
        if (st_range(8)==0) sprintf(names[i],"bogus%d",st_range(9));
        else if (st_range(10)==0) sprintf(names[i],"%dx",st_range(24));
        else sprintf(names[i],"%d",st_range(24));
        types[i]=LD2_IMAGE+st_range(3);
      }
      char fn[64];
      sprintf(fn,"ld2_tl_%d_%d.spe",round,f);
      put_dir(fn,n,names,types);
      cons_cell *c=new_cons_cell();
      c->car=new_lisp_string(fn);
      c->cdr=list;
      list=(Cell *)c;
    }
    if (round==1) list=(Cell *)cons_with(new_lisp_string((char *)"ld2_tl_missing.spe"),list);  // "Warning : open ... for reading"
    load_tiles(list);
    obs_tiles("tl");
    for (int f=0;f<3;f++)
    {
      char fn[64];
      sprintf(fn,"ld2_tl_%d_%d.spe",round,f);
      unlink(fn);
    }
  }
  cleanup_tiles();
  lisp_uninit();
}

ST_TEST(loader2)
{
  t_load_script();
  t_load_image();
  t_use_file();
  t_insert_tiles();
  t_load_tiles();
}
#endif
