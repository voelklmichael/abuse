#ifdef HEADLESS
// particle (particle.c): scatter_line / ascatter_line on random images, clips and jrand positions;
// part_frame (ctor from a spec file, fields, draw in both directions); defun_pseq / add_panim /
// tick_panims / draw_panims / delete_panims / free_pframes through the cache.
// Observed: the image pixels after each draw (FNV hash), the part_frame fields and points.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "video.hpp"
#include "specs.hpp"
#include "particle.hpp"
#include "view.hpp"
#include "lisp.hpp"
#include "cache.hpp"
#include "jrand.hpp"

void lisp_init(long, long);
void lisp_uninit();
void scatter_line(int x1, int y1, int x2, int y2, int c, int s);             // particle.c
void ascatter_line(int x1, int y1, int x2, int y2, int c1, int c2, int s);  // particle.c

static void pt_hash(const char *tag, image *im)
{
  int w=im->width(), h=im->height();
  unsigned char *buf=new unsigned char[w*h];
  for (int y=0;y<h;y++) memcpy(buf+y*w,im->scan_line(y),w);
  st_bytes(tag,buf,w*h);
  delete [] buf;
}

static image *pt_image(int w, int h)     // fully defined contents (no uninitialised bytes)
{
  image *im=new image((short)w,(short)h,NULL,1);
  for (int y=0;y<h;y++)
  {
    unsigned char *s=im->scan_line(y);
    for (int x=0;x<w;x++) s[x]=st_rand();
  }
  return im;
}

// clip rectangle inside the image (the drawing code relies on it for memory safety)
static void pt_clip(image *im)
{
  int w=im->width(), h=im->height();
  int x1=st_range(w/3+1), y1=st_range(h/3+1);            // large clips most of the time
  int x2=w-1-st_range(w/3+1), y2=h-1-st_range(h/3+1);
  if (st_range(4)==0) { x1=st_range(w); y1=st_range(h); x2=x1+st_range(w-x1); y2=y1+st_range(h-y1); }
  im->set_clip(x1,y1,x2,y2);
}

static void pt_scatter(void)
{
  image *old=screen;
  for (int round=0;round<120;round++)
  {
    int w=8+st_range(56), h=8+st_range(40);
    image *im=pt_image(w,h);
    pt_clip(im);
    screen=im;
    for (int k=0;k<8;k++)
    {
      int x1=(int)st_range(w+20)-10, y1=(int)st_range(h+20)-10;
      int x2=(int)st_range(w+20)-10, y2=(int)st_range(h+20)-10;
      int c=st_range(256), s=st_range(4) ? st_range(7) : st_range(16);   // jitter is about 2^s
      rand_on=st_range(65536);            // jrand() position, identical in both builds
      if (st_range(2)) scatter_line(x1,y1,x2,y2,c,s);
      else ascatter_line(x1,y1,x2,y2,c,st_range(256),s);
      pt_hash("scat",im);
    }
    delete im;
  }
  screen=old;
}

// spec file fn: nparts particle entries (counts[i] points each) first, then one unrelated entry
static void pt_name(char *out, const char *fn, int i) { sprintf(out,"pt_%s_%d",fn,i); }
static void pt_write(const char *fn, int nparts, int *counts)
{
  spec_entry *es[8];
  int n=0;
  for (int i=0;i<nparts;i++)
  {
    char nm[64]; pt_name(nm,fn,i);
    es[n++]=new spec_entry(SPEC_PARTICLE,nm,NULL,4+5*counts[i],0);
  }
  es[n++]=new spec_entry(5,(char *)"unrelated",NULL,17,0);
  spec_directory sd;
  for (int i=0;i<n;i++) sd.add_by_hand(es[i]);
  sd.calc_offsets();
  jFILE *f=sd.write((char *)fn);
  for (int i=0;i<n;i++)
  {
    if (i<nparts)
    {
      int t=counts[i];
      f->write_long(t);
      int y=-10;
      for (int p=0;p<t;p++)
      {
        y+=st_range(3);                 // draw() requires points sorted by y (non-decreasing)
        f->write_short((unsigned short)((int)st_range(60)-10));
        f->write_short((unsigned short)y);
        f->write_byte(st_range(256));
      }
    }
    else for (int b=0;b<17;b++) f->write_byte(st_range(256));
  }
  delete f;
}

static void pt_frame_obs(const char *tag, part_frame *pf)
{
  st_out("pf_t",(unsigned long)pf->t);
  st_out("pf_x1",(unsigned long)pf->x1);
  st_out("pf_y1",(unsigned long)pf->y1);
  st_out("pf_x2",(unsigned long)pf->x2);
  st_out("pf_y2",(unsigned long)pf->y2);
  unsigned char *buf=new unsigned char[5*(pf->t>0?pf->t:0)+1];
  for (int i=0;i<pf->t;i++)
  {
    buf[5*i]=pf->data[i].x&255; buf[5*i+1]=(pf->data[i].x>>8)&255;
    buf[5*i+2]=pf->data[i].y&255; buf[5*i+3]=(pf->data[i].y>>8)&255;
    buf[5*i+4]=pf->data[i].color;
  }
  st_bytes(tag,buf,5*(pf->t>0?pf->t:0));
  delete [] buf;
}

static const char *pt_files[3]={"pt0.spe","pt1.spe","pt2.spe"};

static void pt_frames(void)
{
  int c0[3]={3,7,1}, c2[5]={0,40,12,5,1};
  pt_write(pt_files[0],3,c0);
  pt_write(pt_files[1],0,c0);           // no particle entries: tframes 0
  pt_write(pt_files[2],5,c2);
  image *old=screen;
  for (int k=0;k<3;k++)
  {
    int np=k==0?3:(k==2?5:0);
    for (int i=0;i<np;i++)
    {
      char nm[64]; pt_name(nm,pt_files[k],i);
      jFILE f((char *)pt_files[k],(char *)"rb");
      spec_directory sd(&f);
      spec_entry *e=sd.find(nm);
      if (!e) { st_out("pf_missing",i); continue; }
      f.seek(e->offset,SEEK_SET);
      part_frame *pf=new part_frame(&f);
      pt_frame_obs("pf_pts",pf);
      image *im=pt_image(64,48);
      pt_clip(im);
      screen=im;
      for (int d=0;d<30;d++)
      {
        int x=(int)st_range(90)-20, y=(int)st_range(70)-20;
        int dir=st_range(3)-1;          // -1, 0, 1: dir>0 selects the first loop
        pf->draw(im,x,y,dir);
        pt_hash("pdraw",im);
      }
      delete pf;
      delete im;
    }
  }
  screen=old;
}

static void *pt_args(const char *sym, const char *fn)
{
  cons_cell *a=new_cons_cell(), *b=new_cons_cell();
  a->car=make_find_symbol((char *)sym);
  a->cdr=b;
  b->car=new_lisp_string((char *)fn);
  b->cdr=NULL;
  return a;
}

static void pt_anims(void)
{
  const char *syms[3]={"pt_seq_a","pt_seq_b","pt_seq_c"};
  for (int k=0;k<3;k++) st_out("defun",defun_pseq(pt_args(syms[k],pt_files[k])));
  image *old=screen;
  image *im=pt_image(64,48);
  im->set_clip(0,0,63,47);
  screen=im;
  view *v=new view(NULL,NULL,0);
  v->cx1=0; v->cy1=0; v->cx2=63; v->cy2=47;   // (resize_view needs the game state)
  v->pan_x=st_range(20);
  v->pan_y=st_range(20);
  for (int step=0;step<12;step++)
  {
    // sequence 1 has no frames (tframes 0): never animated
    int n=(int)st_range(4);
    for (int i=0;i<n;i++)
    {
      int id=st_range(2)?0:2;
      add_panim(id,(long)st_range(120)-20,(long)st_range(80)-20,st_range(2)?1:-1);
    }
    tick_panims();
    draw_panims(v);
    pt_hash("panim",im);
    st_out("panim_step",step);
  }
  delete_panims();
  free_pframes();
  screen=old;
  delete im;
}

ST_TEST(particle)
{
  lisp_init(0xf000,0x400000);               // symbols and strings for def-particle arguments
  pt_scatter();
  pt_frames();
  pt_anims();
  lisp_uninit();
}

#endif
