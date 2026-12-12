#ifdef HEADLESS
// supmorph (super_morph, smorph_player)
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "timage.hpp"
#include "jrand.hpp"
#include "supmorph.hpp"

static unsigned sm_calls, sm_sum;
static void sm_stat(int y) { sm_calls++; sm_sum=sm_sum*31+y+1; }

// random image whose non-zero colours are exactly `colors` (ncol entries); density = percent opaque
static image *sm_hint(int w, int h, const unsigned char *colors, int ncol, int density)
{
  image *im=new image(w,h);
  int *used=new int[ncol];
  for (int i=0;i<ncol;i++) used[i]=0;
  for (int y=0;y<h;y++)
  {
    unsigned char *s=im->scan_line(y);
    for (int x=0;x<w;x++) s[x]=(int)st_range(100)<density ? colors[st_range(ncol)] : 0;
  }
  // guarantee every colour appears at least once, on distinct random positions
  int n=w*h;
  int *pos=new int[n];
  for (int i=0;i<n;i++) pos[i]=i;
  for (int i=0;i<ncol && i<n;i++)
  {
    int j=i+st_range(n-i), t=pos[i]; pos[i]=pos[j]; pos[j]=t;
    im->scan_line(pos[i]/w)[pos[i]%w]=colors[i];
  }
  delete [] pos;
  delete [] used;
  return im;
}

static void sm_colors(unsigned char *colors, int ncol)
{
  int n=0;
  while (n<ncol)
  {
    int c=1+st_range(255), dup=0;
    for (int i=0;i<n;i++) if (colors[i]==c) dup=1;
    if (!dup) colors[n++]=c;
  }
}

static void sm_dump_morph(const char *tag, super_morph *sm)
{
  st_out(tag,sm->t); st_out(tag,sm->w); st_out(tag,sm->h);
  if (sm->t) st_bytes(tag,sm->movers,sm->t*4);
}

static void sm_hash(const char *tag, image *scr)
{
  unsigned char *buf=new unsigned char[scr->width()*scr->height()];
  for (int y=0;y<scr->height();y++) memcpy(buf+y*scr->width(),scr->scan_line(y),scr->width());
  st_bytes(tag,buf,scr->width()*scr->height());
  delete [] buf;
}

static void sm_dirties(image *scr)
{
  int n=0; unsigned h=2166136261u;
  if (scr->special)
    for (linked_node *p=scr->special->dirties.first();p && n<1000;p=p->next(),n++)
    {
      dirty_rect *d=(dirty_rect *)p;
      h=(h^(unsigned short)d->dx1)*16777619u; h=(h^(unsigned short)d->dy1)*16777619u;
      h=(h^(unsigned short)d->dx2)*16777619u; h=(h^(unsigned short)d->dy2)*16777619u;
    }
  st_out("dirty_n",n); st_out("dirty_h",h);
}

static void sm_one(int w1, int h1, int w2, int h2, int ncol, int d1, int d2, int steps, int use_stat, int mode)
{
  unsigned char colors[255];
  sm_colors(colors,ncol);
  image *a=sm_hint(w1,h1,colors,ncol,d1);
  image *b=sm_hint(w2,h2,colors,ncol,d2);
  if (mode==1)   // break the colour sets: image 1 has a colour image 2 lacks -> early return
  {
    for (int y=0;y<h2;y++) for (int x=0;x<w2;x++) if (b->scan_line(y)[x]==colors[0]) b->scan_line(y)[x]=0;
  }
  trans_image *t1=new trans_image(a,"h1"), *t2=new trans_image(b,"h2");
  sm_calls=0; sm_sum=0;
  super_morph *sm=new super_morph(t1,t2,steps,use_stat ? sm_stat : 0);
  st_out("stat_calls",sm_calls); st_out("stat_sum",sm_sum);
  st_out("morph_early",sm->t==0);
  sm_dump_morph("morph",sm);
  if (sm->t==0) { delete sm; delete t1; delete t2; delete a; delete b; return; }

  // ----- player -----
  palette *pal=new palette(256);
  color *pc=(color *)pal->addr();
  for (int i=0;i<256;i++) { pc[i].red=st_rand(); pc[i].green=st_rand(); pc[i].blue=st_rand(); }
  palette *p1=new palette(1);
  color_filter *fil=new color_filter(p1,5,0);
  for (int i=0;i<32*32*32;i++) fil->table()[i]=st_rand();
  image *i1=new image(w1,h1), *i2=new image(w2,h2);
  for (int y=0;y<h1;y++) for (int x=0;x<w1;x++) i1->scan_line(y)[x]=st_rand();
  for (int y=0;y<h2;y++) for (int x=0;x<w2;x++) i2->scan_line(y)[x]=st_rand();

  int frames=2+st_range(st_range(4)==0 ? 25 : 8);
  int dir=st_range(3)-1;
  smorph_player *sp=new smorph_player(sm,pal,i1,i2,frames,dir);
  st_out("pl_w",sp->w); st_out("pl_h",sp->h); st_out("pl_t",sp->t); st_out("pl_fleft",sp->f_left);

  int sw=sm->w+st_range(20)+(st_range(3)==0 ? 0 : 10), sh=sm->h+st_range(20)+(st_range(3)==0 ? 0 : 10);
  image *scr=new image(sw,sh,NULL,2);
  for (int y=0;y<sh;y++) for (int x=0;x<sw;x++) scr->scan_line(y)[x]=st_rand();
  scr->clear_dirties();
  int cx1=0,cy1=0,cx2=sw-1,cy2=sh-1;
  int ox,oy;
  switch (st_range(4))
  {
    case 0 : ox=st_range(sw-sm->w+1); oy=st_range(sh-sm->h+1); break;     // fully inside
    case 1 : ox=0; oy=0; break;
    default : ox=(int)st_range(sw+sm->w)-sm->w; oy=(int)st_range(sh+sm->h)-sm->h; break;  // partly outside
  }
  if (st_range(3)==0)   // user clip rectangle
  {
    cx1=st_range(sw); cy1=st_range(sh); cx2=cx1+st_range(sw); cy2=cy1+st_range(sh);
    if (cx2>=sw) cx2=sw-1; if (cy2>=sh) cy2=sh-1;
    scr->set_clip(cx1,cy1,cx2,cy2);
  }
  int thr;
  switch (st_range(5)) { case 0 : thr=-1; break; case 1 : thr=0; break; case 2 : thr=1<<30; break; case 3 : thr=st_range(200000); break; default : thr=st_range(3000); }
  int n=0, r;
  do
  {
    r=sp->show(scr,ox,oy,fil,pal,thr);
    st_out("show_ret",r); st_out("show_fleft",sp->f_left);
    sm_hash("show_scr",scr); sm_dirties(scr);
    scr->clear_dirties();
    if (st_range(4)==0) for (int y=0;y<sh;y++) memset(scr->scan_line(y),st_range(256),sw);  // like the demo: clear between frames
    n++;
  } while (r && n<frames+3);
  st_out("show_n",n);
  st_out("show_after",sp->show(scr,ox,oy,fil,pal,thr)); sm_hash("show_scr_end",scr);

  delete sp; delete scr; delete i1; delete i2; delete fil; delete p1; delete pal;
  delete sm; delete t1; delete t2; delete a; delete b;
}

ST_TEST(supmorph)
{
  jrand_init();
  unsigned short save[RAND_TABLE_SIZE];
  memcpy(save,rtable,sizeof(save));
  // --- fixed edge cases: single pixel, single colour, one row/column ---
  sm_one(1,1,1,1,1,100,100,3,1,0);
  sm_one(1,1,1,1,1,100,100,0,0,0);
  sm_one(5,1,1,5,1,100,100,4,1,0);
  sm_one(2,2,2,2,1,100,100,2,0,0);
  sm_one(3,3,3,3,2,100,100,2,0,0);
  sm_one(40,30,40,30,4,100,100,3,0,0);
  sm_one(1,1,1,1,1,0,0,2,1,0);      // both empty: t == 0 without early return
  sm_one(8,8,8,8,3,30,30,2,1,1);    // early return
  // --- randomised ---
  for (int it=0;it<1500;it++)
  {
    if (it%25==0) for (int i=0;i<RAND_TABLE_SIZE;i++) rtable[i]=st_rand();
    else if (it%25==1) memcpy(rtable,save,sizeof(save));
    int big=st_range(8)==0;
    int w1=1+st_range(big ? 40 : 10), h1=1+st_range(big ? 30 : 8);
    int w2=1+st_range(big ? 40 : 10), h2=1+st_range(big ? 30 : 8);
    if (st_range(3)==0) { w2=w1; h2=h1; }
    int ncol=1+st_range(st_range(2) ? 3 : 12);
    if (ncol>w1*h1) ncol=w1*h1;
    if (ncol>w2*h2) ncol=w2*h2;
    int d1=st_range(4)==0 ? 100 : 10+st_range(91), d2=st_range(4)==0 ? 100 : 10+st_range(91);
    int steps=st_range(4)==0 ? 0 : 1+st_range(st_range(8)==0 ? 12 : 4);
    int mode=st_range(12)==0;
    st_out("iter",it);
    sm_one(w1,h1,w2,h2,ncol,d1,d2,steps,st_range(2),mode);
  }
  memcpy(rtable,save,sizeof(save));
}
#endif
