#ifdef HEADLESS
// video (headless screen): image construction through make_page (aligned, external and default buffers,
// descriptors), set_mode with -size parsing, close_graphics, palette::load / load_nice into hl_palette and
// current_background, and update_dirty (dirty list consumption; the screen's frame hook).
// The globals the group touches (screen, xres, yres, vmode, current_background, lastl, hl_palette, hl_frame,
// hl_clock_us) are saved at the start and restored at the end. Images with external buffers are never
// deleted (their destructor would jfree a malloc'd pointer, a C++ bug kept as is). update_dirty is only called
// on images with a descriptor (on an image without one the C++ dereferences NULL).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#define class struct       // image_descriptor fields are private in C++; the test reads them
#include "image.hpp"
#include "palette.hpp"
#include "video.hpp"
#include "headless.h"
#undef class
extern int vmode;                  // video.c (not declared in video.hpp)

extern unsigned char hl_palette[256*3];
extern palette *lastl;

ST_TEST(video)
{
  image *saved_screen=screen;
  unsigned sx=xres, sy=yres;
  int svm=vmode;
  unsigned char sbg=current_background;
  palette *slast=lastl;
  long hf=hl_frame;
  long long hc=hl_clock_us;
  unsigned char spal[256*3];
  memcpy(spal,hl_palette,sizeof(spal));
  lastl=NULL;
  memset(hl_palette,0x55,sizeof(hl_palette));
  st_out("vmode0",get_vmode());

  // ---- A. image construction (make_page) ----
  for (int i=0;i<300;i++)
  {
    short w=(short)(1+st_range(70)), h=(short)(1+st_range(40));
    int k=st_range(3);
    int ext=(st_range(4)==0);
    unsigned char *buf=NULL;
    int aw=k ? ((w+3)&~3) : w;          // make_page aligns the width when there is a descriptor (static_mem 0)
    if (ext)
    {
      buf=(unsigned char *)malloc(aw*h);
      for (int j=0;j<aw*h;j++) buf[j]=(unsigned char)st_rand();
    }
    image *im=new image(w,h,buf,(short)k);
    st_out("w",im->width());
    st_out("h",im->height());
    st_out("has_special",im->special!=NULL);
    if (im->special)
    {
      st_out("clip",(unsigned long)(unsigned short)im->special->clipx1+65536UL*(unsigned short)im->special->clipx2);
      st_out("clipy",(unsigned long)(unsigned short)im->special->clipy1+65536UL*(unsigned short)im->special->clipy2);
      st_out("lh",(unsigned long)(unsigned short)im->special->l+65536UL*(unsigned short)im->special->h);
    }
    if (ext || k>0)                     // defined bytes: external buffer or zero-filled
    {
      for (int y=0;y<im->height();y++) st_bytes("row",im->scan_line(y),im->width());
    }
    if (!ext) delete im;                // default buffers are jmalloc'd: deleting frees them
  }

  // ---- B. set_mode ----
  image *mine=NULL;
  for (int i=0;i<60;i++)
  {
    char *av[6]={(char *)"abuse",NULL,NULL,NULL,NULL,NULL};
    int argc=1;
    int form=st_range(6);
    static char a1[16],a2[16],a3[16];
    if (form==1) { argc=3; av[1]=(char *)"-size"; sprintf(a1,"%d",1+(int)st_range(120)); av[2]=a1; }
    else if (form==2) { argc=4; av[1]=(char *)"-size"; sprintf(a1,"%d",1+(int)st_range(90)); sprintf(a2,"%d",1+(int)st_range(70)); av[2]=a1; av[3]=a2; }
    else if (form==3) { argc=3; av[1]=(char *)"-size"; av[2]=(char *)"abc"; }
    else if (form==4) { argc=5; av[1]=(char *)"-size"; av[2]=(char *)"0"; av[3]=(char *)"0"; av[4]=(char *)"-size"; }
    else if (form==5) { argc=2; av[1]=(char *)"-size"; }
    if (mine) { delete mine; mine=NULL; }
    set_mode(256,argc,av);
    mine=screen;
    st_out("xres",xres);
    st_out("yres",yres);
    st_out("vmode",get_vmode());
    st_out("scr_w",screen->width());
    st_out("scr_h",screen->height());
    st_out("scr_special",screen->special!=NULL);
    st_out("cur_bg",current_background);
    if (form==4) { sprintf(a3,"%d",(int)st_range(5)); }
  }

  // ---- C. close_graphics: deletes the last palette and the screen ----
  {
    palette *p=new palette(3);
    p->set(0,1,2,3); p->set(1,4,5,6); p->set(2,7,8,9);
    lastl=p->copy();
    delete p;
    image *s=new image(5,4);
    screen=s;
    close_graphics();
    st_out("closed_lastl_null",lastl==NULL);
    screen=mine;          // the deleted screen must not be used again
    mine=NULL;
  }

  // ---- D. palette::load and load_nice ----
  for (int i=0;i<200;i++)
  {
    int n=1+(int)st_range(256);
    palette *p=new palette(n);
    for (int j=0;j<n;j++) p->set(j,st_range(256),st_range(256),st_range(256));
    p->set_background((unsigned char)st_range(256));
    p->load();
    st_bytes("hl_palette",hl_palette,sizeof(hl_palette));
    st_out("bg",current_background);
    st_out("lastl_red0",lastl->red(0)+256u*lastl->green(0)+65536u*lastl->blue(0));
    p->set_background((unsigned char)st_range(256));
    p->load_nice();
    st_out("bg_nice",current_background);
    delete p;
  }

  // ---- E. update_dirty: dirty list consumption and the screen's frame hook ----
  for (int i=0;i<200;i++)
  {
    short w=(short)(1+st_range(50)), h=(short)(1+st_range(30));
    int k=1+(int)st_range(2);          // 1: descriptor without dirties, 2: keeps dirties
    image *im=new image(w,h,NULL,(short)k);
    int nd=(int)st_range(6);
    for (int d=0;d<nd;d++)
      im->add_dirty((int)st_range(60)-5,(int)st_range(40)-5,(int)st_range(60),(int)st_range(40));
    st_out("dirty_before",im->special->dirties.number_nodes());
    st_out("keep",im->special->keep_dirt);
    update_dirty(im,0,0);
    st_out("dirty_after",im->special->dirties.number_nodes());
    im->special->clear_dirties();      // the list must be empty before the image is deleted
    delete im;
  }
  // the screen: update_dirty on the screen runs hl_frame_done (frame counter, virtual clock)
  for (int i=0;i<3;i++)
  {
    image *s=new image(8,6,NULL,2);
    image *old=screen;
    screen=s;
    s->add_dirty(1,1,3,3);
    long f0=hl_frame; long long c0=hl_clock_us;
    update_dirty(s,0,0);
    st_out("frame_delta",hl_frame-f0);
    st_out("clock_delta",(unsigned long)(hl_clock_us-c0));
    screen=old;
    s->special->clear_dirties();
    delete s;
  }
  if (mine) { delete mine; mine=NULL; }

  // ---- restore ----
  screen=saved_screen;
  xres=sx; yres=sy;
  vmode=svm;
  current_background=sbg;
  if (lastl && lastl!=slast) { delete lastl; }
  lastl=slast;
  hl_frame=hf;
  hl_clock_us=hc;
  memcpy(hl_palette,spal,sizeof(spal));
}
#endif
