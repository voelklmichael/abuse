#ifdef HEADLESS
// Moving DeLight files (imlib/mdlread.c): write_mdl, mdl_total_images and read_mdl.
// Round trips of random images and palettes (the written file is hashed byte for byte), the same
// files read back with random start/end indices, truncated files, corrupted headers and garbage files,
// missing files and an unwritable path.  Pixels are hashed only after a complete read; the palette only
// when the palette block was read completely (a short read leaves the constructor's defaults or
// uninitialised bytes behind).  Corrupted and truncated files never hash pixels: short image rows are
// never written by read_mdl.  Each image and palette is deleted and the index array is jfree'd, so the
// group leaves no objects in image_list.  Every header-check branch is NO_CHECK-free: no CHECK can exit.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "mdlread.hpp"
#include "jmalloc.hpp"

#define MDL_FN   "hl_mdl_st_tmp.mdl"
#define MDL_BAD  "hl_mdl_st_bad.mdl"
#define MDL_NONE "hl_mdl_st_no_such.mdl"
#define MDL_HDR  786              // 7 signature bytes + 768 palette + 11 reserved: first image record

static unsigned char mdl_file[1200000];   // the file being read or hashed (up to ~400 KB in the random rounds)
static unsigned char mdl_bytes[1200000];  // corrupted copies
static unsigned char mdl_pix[70000];      // pixels of one image
static unsigned char mdl_pal[768];
static int mdl_nrec, mdl_rs[8], mdl_rw[8], mdl_rh[8];  // record starts and sizes of the file being written

static long mdl_load(const char *fn, unsigned char *buf, long cap)
{
  FILE *f=fopen(fn,"rb");
  long n;
  if (!f) return -1;
  n=(long)fread(buf,1,(size_t)cap,f);
  fclose(f);
  return n;
}

static void mdl_save(const char *fn, const unsigned char *buf, long n)
{
  FILE *f=fopen(fn,"wb");
  if (!f) return;
  fwrite(buf,1,(size_t)n,f);
  fclose(f);
}

// clear_errors() exits the program while an error is pending (image.c), so the errors are taken with last_error()
static unsigned long mdl_err() { return (unsigned long)(unsigned short)last_error(); }

static image *mdl_make_image(int w, int h)
{
  image *im=new image((short)w,(short)h);
  for (int y=0;y<h;y++)
  {
    unsigned char *row=im->scan_line((short)y);
    for (int x=0;x<w;x++) row[x]=(unsigned char)st_rand();
  }
  return im;
}

static palette *mdl_make_pal()
{
  palette *p=new palette(256);
  for (int i=0;i<256;i++)
    p->set(i,(unsigned char)st_rand(),(unsigned char)st_rand(),(unsigned char)st_rand());
  return p;
}

// total count of mdl_total_images on fn
static void mdl_total_case(const char *tag, const char *fn)
{
  char lab[80];
  short t=mdl_total_images((char *)fn);
  sprintf(lab,"%s.total",tag); st_out(lab,(unsigned long)(unsigned short)t);
  sprintf(lab,"%s.err",tag);   st_out(lab,mdl_err());
}

// read_mdl(fn, pal, startn, endn): hashes what the caller can see; pixels only if hash_pix, the palette if hash_pal
static void mdl_read_case(const char *tag, const char *fn, int startn, int endn, int hash_pix, int hash_pal)
{
  char lab[80];
  palette *p=NULL;
  short total=-1;
  image **im;
  int i;
  sprintf(lab,"%s.args",tag);
  st_out(lab,((unsigned long)(unsigned short)startn<<16)|(unsigned short)endn);
  im=read_mdl((char *)fn,p,(short)startn,(short)endn,total);
  sprintf(lab,"%s.total",tag); st_out(lab,(unsigned long)(unsigned short)total);
  sprintf(lab,"%s.err",tag);   st_out(lab,mdl_err());
  sprintf(lab,"%s.im_null",tag); st_out(lab,im==NULL);
  sprintf(lab,"%s.pal_null",tag); st_out(lab,p==NULL);
  if (im && total>0)
  {
    for (i=0;i<total;i++)
    {
      image *x=im[i];
      sprintf(lab,"%s.wh",tag);
      st_out(lab,((unsigned long)(unsigned short)x->width()<<16)|(unsigned short)x->height());
      if (hash_pix)
      {
        int w=x->width(), h=x->height(), y, k=0;
        for (y=0;y<h;y++)
        {
          unsigned char *row=x->scan_line((short)y);
          for (int c=0;c<w;c++) mdl_pix[k++]=row[c];
        }
        sprintf(lab,"%s.pix",tag);
        st_bytes(lab,mdl_pix,(unsigned)k);
      }
    }
  }
  if (p && hash_pal)
  {
    for (i=0;i<256;i++)
    {
      mdl_pal[3*i]=(unsigned char)p->red(i);
      mdl_pal[3*i+1]=(unsigned char)p->green(i);
      mdl_pal[3*i+2]=(unsigned char)p->blue(i);
    }
    sprintf(lab,"%s.pal",tag);
    st_bytes(lab,mdl_pal,768);
  }
  if (im)
  {
    for (i=0;i<total;i++) delete im[i];
    jfree(im);
  }
  if (p) delete p;
}

// write_mdl on the given images; the file is then hashed and its record layout recorded
static void mdl_write_case(const char *tag, int nimg, image **ims, palette *p, int firstpage, int ipp)
{
  char lab[80];
  long n;
  write_mdl(ims,(short)nimg,p,(char *)MDL_FN,(short)firstpage,(short)ipp);
  sprintf(lab,"%s.err",tag); st_out(lab,mdl_err());
  n=mdl_load(MDL_FN,mdl_file,sizeof(mdl_file));
  sprintf(lab,"%s.len",tag); st_out(lab,(unsigned long)n);
  sprintf(lab,"%s.file",tag); st_bytes(lab,mdl_file,(unsigned)n);
  // record starts: the first image record follows the header; each record is 29+w*h bytes
  mdl_nrec=nimg;
  {
    int pos=MDL_HDR;
    for (int k=0;k<nimg && k<8;k++)
    {
      mdl_rs[k]=pos; mdl_rw[k]=ims[k]->width(); mdl_rh[k]=ims[k]->height();
      pos+=29+mdl_rw[k]*mdl_rh[k];
    }
  }
}

// a truncation point L is safe if no record header starts at or just before it: short reads of
// the 23-byte header or of the size/width/height words leave C++ stack garbage behind (xy[] in read_mdl
// and mdl_total_images), and short image rows leave uninitialised pixels
static int mdl_safe_cut(int L, int nrec)
{
  for (int k=0;k<nrec && k<8;k++)
    if (L>=mdl_rs[k] && L<=mdl_rs[k]+28) return 0;
  return 1;
}

static void mdl_put(const unsigned char *src, long n, const char *fn) { mdl_save(fn,src,n); }

ST_TEST(mdlread)
{
  char lab[80];
  long n;

  st_seed(0x6d646c);
  last_error();   // no error may be pending: clear_errors() would exit

  // missing file, unwritable path, garbage header
  mdl_total_case("mdl.none", MDL_NONE);
  mdl_read_case("mdl.none.read", MDL_NONE, 1, 1, 0, 0);
  {
    image *one=mdl_make_image(3,2);
    palette *p=mdl_make_pal();
    image *ims[1];
    ims[0]=one;
    write_mdl(ims,1,p,(char *)"hl_mdl_no_such_dir/x.mdl",0,1);
    st_out("mdl.unwritable.err",mdl_err());
    delete one;
    delete p;
  }
  n=0;
  mdl_bytes[0]='X'; mdl_bytes[1]='C'; n=2;
  mdl_put(mdl_bytes,n,MDL_BAD);
  mdl_total_case("mdl.short_sig", MDL_BAD);
  mdl_read_case("mdl.short_sig.read", MDL_BAD, 1, 1, 0, 0);
  mdl_bytes[0]='J'; mdl_bytes[1]='C'; mdl_bytes[2]=0; mdl_bytes[3]=0; mdl_bytes[4]=0x12; n=5;
  mdl_put(mdl_bytes,n,MDL_BAD);
  mdl_total_case("mdl.badmode", MDL_BAD);
  mdl_read_case("mdl.badmode.read", MDL_BAD, 1, 1, 0, 0);
  mdl_put(mdl_bytes,1,MDL_BAD);
  mdl_total_case("mdl.one_byte", MDL_BAD);

  for (int r=0;r<48;r++)
  {
    int nimg=(int)st_range(6);
    image **ims=new image*[nimg>0?nimg:1];
    palette *p=mdl_make_pal();
    int firstpage=(int)st_range(7)-3;
    int ipp=1+(int)st_range(4);
    int big=(st_range(12)==0);
    for (int i=0;i<nimg;i++)
    {
      int w=1+(int)st_range(120), h=1+(int)st_range(120);
      if (big && i==0) { w=255; h=255; }
      if (st_range(15)==0) { w=1+(int)st_range(4); h=1+(int)st_range(3); }
      ims[i]=mdl_make_image(w,h);
    }
    sprintf(lab,"mdl.round%d",r);
    mdl_write_case(lab,nimg,ims,p,firstpage,ipp);
    // a random read window, and the whole file
    {
      int s=1+(int)st_range(nimg>0?nimg:1);
      int e=s+(int)st_range(nimg-s+2);
      sprintf(lab,"mdl.r%d.all",r);
      mdl_total_case(lab,MDL_FN);
      sprintf(lab,"mdl.r%d.full",r);
      mdl_read_case(lab,MDL_FN,1,nimg>0?nimg:1,1,1);
      sprintf(lab,"mdl.r%d.win",r);
      mdl_read_case(lab,MDL_FN,s,e,1,1);
      sprintf(lab,"mdl.r%d.past",r);
      mdl_read_case(lab,MDL_FN,nimg+1+(int)st_range(2),nimg+3,0,0);
    }
    // the same file truncated at random points (only safe cut points)
    if (n=mdl_load(MDL_FN,mdl_file,sizeof(mdl_file)))
    {
      for (int t=0;t<3;t++)
      {
        int L=(int)st_range((unsigned)n+1);
        if (!mdl_safe_cut(L,nimg)) continue;
        mdl_put(mdl_file,L,MDL_BAD);
        sprintf(lab,"mdl.r%d.cut%d",r,t);
        mdl_total_case(lab,MDL_BAD);
        sprintf(lab,"mdl.r%d.cut%d.read",r,t);
        mdl_read_case(lab,MDL_BAD,1+(int)st_range(nimg>0?nimg:1),nimg+1,0,L>=775);
      }
    }
    // the file cut inside the 25-byte header of the last record: the size word is then short, and read_mdl
    // (no skipping, so no stack garbage) takes its "j" read-error branch
    if (nimg>0 && (n=mdl_load(MDL_FN,mdl_file,sizeof(mdl_file))))
    {
      for (int t=0;t<2;t++)
      {
        mdl_put(mdl_file,mdl_rs[nimg-1]+23+t,MDL_BAD);
        sprintf(lab,"mdl.r%d.jcut%d.read",r,t);
        mdl_read_case(lab,MDL_BAD,1,nimg,0,1);
      }
    }
    // corrupted signature/BIOS bytes and palette bytes (both read and total), and the size word of the
    // last record (total only: a wrong size in the middle sends read_mdl to random header words, which
    // allocates garbage image sizes and crashes the C++ build too)
    if ((n=mdl_load(MDL_FN,mdl_file,sizeof(mdl_file))) && nimg>0)
    {
      for (int t=0;t<3;t++)
      {
        long pos;
        int which=(int)st_range(3);
        memcpy(mdl_bytes,mdl_file,(size_t)n);
        if (which==0) pos=(long)st_range(7);
        else if (which==1) pos=7+(long)st_range(768);
        else pos=mdl_rs[nimg-1]+23+(long)st_range(2);
        mdl_bytes[pos]=(unsigned char)st_rand();
        mdl_put(mdl_bytes,n,MDL_BAD);
        sprintf(lab,"mdl.r%d.bad%d",r,t);
        mdl_total_case(lab,MDL_BAD);
        if (which<2)
        {
          sprintf(lab,"mdl.r%d.bad%d.read",r,t);
          mdl_read_case(lab,MDL_BAD,1+(int)st_range(nimg),nimg,0,1);
        }
      }
    }
    for (int i=0;i<nimg;i++) delete ims[i];
    delete[] ims;
    delete p;
  }

  // read_mdl boundary indices on one fixed file: start 0 (CHECK is compiled out, so it wraps and
  // skips to EOF), start after end, end before start, large end, single image
  {
    image *ims[4];
    palette *p=mdl_make_pal();
    for (int i=0;i<4;i++) ims[i]=mdl_make_image(5+i*7,4+i*3);
    mdl_write_case("mdl.fixed",4,ims,p,0,2);
    mdl_read_case("mdl.fixed.s0",MDL_FN,0,4,0,1);
    mdl_read_case("mdl.fixed.s0b",MDL_FN,0,0,0,1);
    mdl_read_case("mdl.fixed.s3e2",MDL_FN,3,2,0,1);
    mdl_read_case("mdl.fixed.s2e2",MDL_FN,2,2,1,1);
    mdl_read_case("mdl.fixed.s1e1",MDL_FN,1,1,1,1);
    mdl_read_case("mdl.fixed.s4e4",MDL_FN,4,4,1,1);
    mdl_read_case("mdl.fixed.s2e9",MDL_FN,2,9,1,1);
    mdl_read_case("mdl.fixed.s5e6",MDL_FN,5,6,0,1);
    mdl_read_case("mdl.fixed.s4e2",MDL_FN,4,2,0,1);
    mdl_read_case("mdl.fixed.s4e3",MDL_FN,4,3,1,1);
    mdl_read_case("mdl.fixed.s1e0",MDL_FN,1,0,0,1);
    for (int i=0;i<4;i++) delete ims[i];
    delete p;
  }

  remove(MDL_FN);
  remove(MDL_BAD);
  last_error();
}
#endif
