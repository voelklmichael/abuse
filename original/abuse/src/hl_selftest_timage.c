#ifdef HEADLESS
// trans_image (imlib/timage.c)
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "timage.hpp"

// random image made of alternating transparent / opaque runs (so skip and run bytes get all sorts of values)
static image *ti_rand_image(int w, int h)
{
  image *im=new image(w,h);
  int mode=st_range(6);
  for (int y=0;y<h;y++)
  {
    unsigned char *s=im->scan_line(y);
    int x=0;
    int op=st_range(2);
    if (mode==0) { for (;x<w;x++) s[x]=0; }                        // fully transparent
    else if (mode==1) { for (;x<w;x++) s[x]=1+st_range(255); }     // fully opaque
    else if (mode==2) { for (;x<w;x++) s[x]=st_range(3)==0 ? 0 : 1+st_range(255); }
    else
    {
      while (x<w)
      {
        int run=1+st_range(mode==3 ? 3 : (mode==4 ? 12 : 40));
        for (int i=0;i<run && x<w;i++,x++) s[x]=op ? 1+st_range(255) : 0;
        op=!op;
      }
    }
  }
  return im;
}

static void ti_hash_img(const char *tag, image *im)
{
  for (int y=0;y<im->height();y++) st_bytes(tag,im->scan_line(y),im->width());
}

static void ti_dirties(const char *tag, image *scr)
{
  if (!scr->special) { st_out(tag,0xffff); return; }
  int n=scr->special->dirties.number_nodes();
  st_out(tag,n);
  dirty_rect *p=(dirty_rect *)scr->special->dirties.first();
  for (int i=0;i<n;i++,p=(dirty_rect *)p->next())
    st_out(tag,(((unsigned)(unsigned short)p->dx1)<<16)^((unsigned short)p->dy1)^(((unsigned)(unsigned short)p->dx2)*7919u)^(((unsigned)(unsigned short)p->dy2)<<8));
  scr->special->clear_dirties();
}

static void ti_obs(const char *tag, trans_image *t)
{
  st_out(tag,t->width()*65536+(unsigned short)t->height());
  int sz=t->size();
  st_out(tag,sz);
  st_bytes(tag,t->t_data(),sz-8);
}

ST_TEST(timage_build)
{
  for (int round=0;round<500;round++)
  {
    int w,h;
    switch (round%10)
    {
      case 0 : w=1; h=1+st_range(8); break;
      case 1 : w=255; h=1+st_range(4); break;
      case 2 : w=250+st_range(6); h=1+st_range(3); break;
      case 3 : w=1+st_range(3); h=1+st_range(30); break;
      default : w=1+st_range(60); h=1+st_range(25); break;
    }
    image *im=ti_rand_image(w,h);
    trans_image *t=new trans_image(im,(char *)"test");
    ti_obs("tb",t);
    image *back=t->make_image();
    st_out("tb_mi",back->width()*65536+(unsigned short)back->height());
    ti_hash_img("tb_mi",back);
    // the round trip must reproduce the source image
    int same=1;
    for (int y=0;y<h;y++) if (memcmp(im->scan_line(y),back->scan_line(y),w)) same=0;
    st_out("tb_same",same);
    delete back;
    int c=round%3==0 ? 0 : (round%3==1 ? 255 : (int)st_range(256));
    t->make_color(c);
    ti_obs("tb_mc",t);
    back=t->make_image();
    ti_hash_img("tb_mc",back);
    delete back;
    delete t;
    delete im;
  }
}

static short ti_coord(int lim, int w)
{
  switch (st_range(9))
  {
    case 0 : return -(int)st_range(w+3);
    case 1 : return lim-(int)st_range(w+3);
    case 2 : return lim+st_range(8);
    case 3 : return -w-(int)st_range(3);
    case 4 : return -(int)st_range(2);
    default : return (int)st_range(lim+4)-(int)st_range(w+1);
  }
}

static void ti_fill(image *scr, unsigned char *base, int sw, int sh)
{
  memcpy(scr->scan_line(0),base,sw*sh);
}

static palette *ti_rand_pal()
{
  palette *p=new palette(256);
  color *c=(color *)p->addr();
  for (int i=0;i<256;i++)
  {
    if (st_range(8)==0) c[i].red=c[i].green=c[i].blue=0;
    else { c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand(); }
  }
  return p;
}

ST_TEST(timage_put)
{
  palette *pals[3]; color_filter *cfs[3];
  for (int i=0;i<3;i++) { pals[i]=ti_rand_pal(); cfs[i]=new color_filter(pals[i]); }
  for (int round=0;round<1500;round++)
  {
    int sw=1+st_range(round%4==0 ? 80 : 30), sh=1+st_range(round%4==0 ? 50 : 20);
    int tw=1+st_range(round%5==0 ? 60 : 24), th=1+st_range(round%6==0 ? 40 : 16);
    if (round%17==0) { tw=1; }
    int desc=round%5!=4;            // 1 in 5 screens has no image_descriptor (no clip, no dirties)
    int sh2=sh+3;                   // slack rows: put_predator reads two lines below the clip
    image *scr=desc ? new image(sw,sh2,NULL,2) : new image(sw,sh2);
    if (desc)
    {
      short x1=ti_coord(sw,3),y1=ti_coord(sh,3),x2=ti_coord(sw,3),y2=ti_coord(sh,3);
      if (st_range(3)==0) { x1=0; x2=sw-1; }
      if (st_range(3)==0) { y1=0; y2=sh-1; }
      if (x1>x2) { short t=x1; x1=x2; x2=t; }
      if (y1>y2) { short t=y1; y1=y2; y2=t; }
      if (x2<0) x2=0;
      if (y2<0) y2=0;
      if (x1>sw-1) x1=sw-1;
      if (y1>sh-1) y1=sh-1;
      if (y2>sh-1) y2=sh-1;
      scr->set_clip(x1,y1,x2,y2);
      scr->clear_dirties();
    }
    unsigned char *base=new unsigned char[sw*sh2];
    for (int i=0;i<sw*sh2;i++) base[i]=st_range(6)==0 ? 0 : st_rand();
    image *im=ti_rand_image(tw,th);
    trans_image *t=new trans_image(im,(char *)"p");
    unsigned char remap[256],remap2[256],tint[256];
    for (int i=0;i<256;i++) { remap[i]=st_rand(); remap2[i]=st_rand(); tint[i]=st_rand(); }
    int pi=round%3;
    palette *pal=pals[pi]; color_filter *cf=cfs[pi];
    image *blend=new image(sw+10,sh2+10);
    for (int y=0;y<blend->height();y++) for (int x=0;x<blend->width();x++) blend->scan_line(y)[x]=st_rand();
    for (int rep=0;rep<12;rep++)
    {
      int x=ti_coord(sw,tw), y=ti_coord(sh,th);
      int op=st_range(11);
      ti_fill(scr,base,sw,sh2);
      switch (op)
      {
        case 0 : t->put_image(scr,x,y); break;
        case 1 :
          if (tw>sw || th>sh2) { op=-1; break; }
          x=st_range(sw-tw+1); y=st_range(sh2-th+1);          // the fill writes the whole footprint: keep it inside
          t->put_image_filled(scr,x,y,st_range(2) ? st_rand() : 0); break;
        case 2 : t->put_remaped(scr,x,y,remap); break;
        case 3 : t->put_double_remaped(scr,x,y,remap,remap2); break;
        case 4 : if (!desc) { op=-1; break; } t->put_predator(scr,x,y); break;
        case 5 : t->put_color(scr,x,y,st_range(2) ? st_rand()&255 : 0); break;
        case 6 : { int total=1+st_range(16); t->put_fade(scr,x,y,(int)st_range(total*2+1)-(int)st_range(3),total,cf,pal); } break;
        case 7 : { int total=1+st_range(16); t->put_fade_tint(scr,x,y,(int)st_range(total+1),total,tint,cf,pal); } break;
        case 8 : t->put_blend16(scr,blend,x,y,-(int)st_range(11),-(int)st_range(11),(int)st_range(24)-3,cf,pal); break;
        case 9 :
        {
          int line=st_range(th);
          int yy=st_range(3)==0 ? y : (int)st_range(sh+2)-line-1;
          t->put_scan_line(scr,x,yy,line);
        } break;
        case 10 :
          if (tw>sw || th>sh2) { op=-1; break; }
          x=st_range(sw-tw+1); y=st_range(sh2-th+1);
          t->put_image_offseted(scr,scr->scan_line(y)+x); break;
      }
      if (op>=0)
      {
        st_out("tp_op",op);
        st_bytes("tp_scr",scr->scan_line(0),sw*sh2);
        ti_dirties("tp_dirt",scr);
      }
    }
    delete blend;
    delete t;
    delete im;
    delete [] base;
    delete scr;
  }
}

// transparent runs sticking out to the edges and clips that cut every run position
ST_TEST(timage_edges)
{
  for (int round=0;round<200;round++)
  {
    int tw=1+st_range(12), th=1+st_range(5);
    image *im=ti_rand_image(tw,th);
    trans_image *t=new trans_image(im,(char *)"e");
    int sw=tw+6, sh=th+6;
    image *scr=new image(sw,sh,NULL,2);
    for (int c=0;c<sw;c++)
    {
      int cx1=c, cx2=c+st_range(tw+2); if (cx2>sw-1) cx2=sw-1;
      scr->set_clip(cx1,2,cx2,sh-3);
      scr->clear_dirties();
      for (int op=0;op<6;op++)
      {
        for (int y=0;y<sh;y++) memset(scr->scan_line(y),7,sw);
        int x=c-st_range(tw+1)+st_range(3), y=(int)st_range(7)-2;
        unsigned char remap[256]; for (int i=0;i<256;i++) remap[i]=255-i;
        switch (op)
        {
          case 0 : t->put_image(scr,x,y); break;
          case 1 : t->put_remaped(scr,x,y,remap); break;
          case 2 : t->put_double_remaped(scr,x,y,remap,remap); break;
          case 3 : t->put_color(scr,x,y,200); break;
          case 4 : t->put_scan_line(scr,x,2+st_range(sh-4),st_range(th)); break;
          case 5 : t->put_predator(scr,x,y); break;
        }
        ti_hash_img("te",scr);
        ti_dirties("te_d",scr);
      }
    }
    delete t; delete im; delete scr;
  }
}
#endif
