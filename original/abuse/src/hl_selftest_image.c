#ifdef HEADLESS
// image, image_descriptor, dirty rectangles (imlib/image.c): every drawing method on random images / clip rects.
// Test images live in a guarded buffer (random lead/trail rows, hashed with the image) so that out-of-image
// writes done by the original code are compared too, and no test input ever touches foreign memory.
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#define private public
#define class struct
#include "image.hpp"
#include "palette.hpp"
#include "specs.hpp"
#undef class
#undef private
#include "jmalloc.hpp"
#include "macs.hpp"

extern unsigned char current_background;
extern palette *lastl;
extern short swpfile_num;
void image_cleanup(int ret, void *arg);

static void rmfile(const char *n) { unlink(n); }
static int rr(int lo, int hi) { return lo+(int)st_range(hi-lo+1); }

// coordinate biased towards the interesting places around [0,n)
static int coord(int n, int ext)
{
  switch (st_range(8))
  {
    case 0 : return 0;
    case 1 : return n-1;
    case 2 : return n;
    case 3 : return -1;
    case 4 : return 1;
    default : return rr(-ext,n+ext);
  }
}

#define LEAD 8
#define TR 6
struct TI
{
  image *im; unsigned char *buf; unsigned char *base; int total, W, H, kind;
};
// kind 0: no descriptor, 1: descriptor (clip), 2: descriptor + dirty rects  (all in a guarded buffer)
//      3: image(W,H,NULL,1), 4: image(W,H,NULL,2) (word aligned width), 5: plain image(W,H) (the last three with trailing rows)
static TI *ti_new(int W, int H, int kind)
{
  TI *t=new TI; t->W=W; t->H=H; t->kind=kind; t->buf=NULL;
  if (kind<=2)
  {
    t->buf=new unsigned char[(LEAD+H+LEAD)*W];
    t->im=new image(W,H,t->buf+LEAD*W,0);
    if (kind==0) { delete t->im->special; t->im->special=NULL; }
    if (kind==2) t->im->special->keep_dirt=1;
    t->base=t->buf; t->total=(LEAD+H+LEAD)*W;
  }
  else
  {
    t->im=new image(W,H+TR,NULL,kind==3 ? 1 : kind==4 ? 2 : 0);
    t->im->h=H;
    if (t->im->special) t->im->special->resize(t->im->w,H);
    t->base=t->im->data; t->total=t->im->w*(H+TR);
  }
  return t;
}
static void ti_free(TI *t)
{
  if (t->kind<=2) { if (!t->im->special) t->im->special=new image_descriptor(1,1,0,1); }
  delete t->im;
  delete [] t->buf;
  delete t;
}
// mode 0: random bytes, 1: 4 colours, 2: mostly 0
static void ti_fill(TI *t, int mode)
{
  for (int i=0;i<t->total;i++)
  {
    unsigned r=st_rand();
    t->base[i]= mode==0 ? r&255 : mode==1 ? (r>>8)&3 : ((r>>8)%7==0 ? (r&255) : 0);
  }
}
static void dump_dirt(const char *tag, image_descriptor *d)
{
  int n=d->dirties.number_nodes();
  unsigned h=2166136261u, g=h;
  dirty_rect *p=(dirty_rect *)d->dirties.first();
  for (int i=0;i<n && p;i++)
  {
    unsigned v[4]={(unsigned short)p->dx1,(unsigned short)p->dy1,(unsigned short)p->dx2,(unsigned short)p->dy2};
    for (int k=0;k<4;k++) { h^=v[k]; h*=16777619u; }
    p=(dirty_rect *)p->next();
  }
  if (n && d->dirties.first())
  {
    p=(dirty_rect *)d->dirties.first()->last();
    for (int i=0;i<n && p;i++)
    {
      unsigned v[4]={(unsigned short)p->dx1,(unsigned short)p->dy1,(unsigned short)p->dx2,(unsigned short)p->dy2};
      for (int k=0;k<4;k++) { g^=v[k]; g*=16777619u; }
      p=(dirty_rect *)p->last();
    }
  }
  printf("%s.dirt: n=%d h=%08x g=%08x\n",tag,n,h,g);
}
static void dump_desc(const char *tag, image_descriptor *d)
{
  printf("%s.desc: l=%d h=%d clip=%d,%d,%d,%d keep=%d static=%d\n",tag,d->l,d->h,d->clipx1,d->clipy1,d->clipx2,d->clipy2,d->keep_dirt,d->static_mem);
  dump_dirt(tag,d);
}
static void obs(const char *tag, TI *t)
{
  st_bytes(tag,t->base,t->total);
  if (t->im->special) dump_desc(tag,t->im->special);
}
static void obs_img(const char *tag, image *im)
{
  st_out(tag,((unsigned)(unsigned short)im->w<<16)|(unsigned short)im->h);
  for (int y=0;y<im->h;y++) st_bytes(tag,im->scan_line(y),im->w);
}
static void rnd_clip(TI *t)
{
  if (!t->im->special) return;
  switch (st_range(5))
  {
    case 0 : break;
    case 1 : t->im->set_clip(0,0,t->im->w-1,t->im->h-1); break;
    default :
    {
      int x1=rr(-3,t->W), y1=rr(-3,t->H);
      t->im->set_clip(x1,y1,x1+rr(-2,t->W),y1+rr(-2,t->H));
    }
  }
}
static void rnd_bg() { current_background= st_range(2) ? st_range(4) : st_range(256); }
static palette *rnd_pal()
{
  palette *p=new palette(256);
  for (int i=0;i<256;i++)
  {
    int m=st_range(4);
    p->set(i, m==0 ? 0 : st_range(256), m==1 ? 0 : st_range(256), m==2 ? 0 : st_range(256));
  }
  return p;
}
static void make_file(const char *name, int pre, int W, int H, unsigned char *data)
{
  jFILE fp(name,"wb");
  for (int k=0;k<pre;k++) fp.write_short(0xA5A5);
  fp.write_short(W); fp.write_short(H);
  fp.write(data,W*H);
}

// ------------------------------------------------------------------------------------------------
ST_TEST(image_state)
{
  // error state
  clear_errors();
  for (int i=0;i<12;i++)
  {
    set_error(i==5 ? 0 : i); st_out("cur",(unsigned short)current_error());
    st_out("cur2",(unsigned short)current_error());
    st_out("last",(unsigned short)last_error()); st_out("last2",(unsigned short)last_error());
    clear_errors();
  }
  image_init(); st_out("init",(unsigned short)current_error());
  image_cleanup(0,NULL); image_uninit();
  for (int i=0;i<8;i++) { printf("msg%d: %s\n",i,imerr_messages[i]); }
  for (int i=0;i<30;i++) make_block(rr(1,5000));
  st_out("swp",(unsigned short)swpfile_num);

  // constructors, image_list
  int base=image_list.number_nodes();
  for (int r=0;r<300;r++)
  {
    int W=rr(1,45), H=rr(1,25), cd=rr(0,2);
    image *im=new image(W,H,NULL,cd);
    st_out("ctor.list",image_list.number_nodes()-base); st_out("ctor.last",image_list.last()==im);
    st_out("ctor.dim",((unsigned)(unsigned short)im->w<<16)|(unsigned short)im->h);
    st_out("ctor.wh",((unsigned)(unsigned short)im->width()<<16)|(unsigned short)im->height());
    st_out("ctor.sp",im->special!=NULL);
    if (im->special)
    {
      dump_desc("ctor",im->special);
      st_bytes("ctor.zero",im->data,im->w*im->h);   // make_page clears it
    }
    else
    {
      for (int i=0;i<W*H;i++) im->data[i]=st_rand();
      obs_img("ctor.plain",im);
    }
    if (r%3==0) { delete im; st_out("ctor.list2",image_list.number_nodes()-base); }
    else if (r%3==1)
    {
      unsigned char *page=new unsigned char[W*H];
      for (int i=0;i<W*H;i++) page[i]=st_rand();
      image *ex=new image(W,H,page,cd);
      st_out("ctor.ex",ex->special!=NULL);
      dump_desc("ctor.ex",ex->special);
      st_out("ctor.exw",ex->w);
      obs_img("ctor.ex",ex);
      delete ex;                   // must not free the static page
      st_bytes("ctor.page",page,W*H);
      delete [] page;
      delete im;
    }
    else { delete im; }
  }
  st_out("ctor.final",image_list.number_nodes()-base);

  // file constructors
  char name[64]; sprintf(name,"/tmp/abuse_st_img_%d",(int)getpid());
  for (int r=0;r<40;r++)
  {
    int W=rr(1,30), H=rr(1,20), pre=r&1;
    unsigned char *d=new unsigned char[W*H];
    for (int i=0;i<W*H;i++) d[i]=st_rand();
    make_file(name,pre*7,W,H,d);
    jFILE fp(name,"rb");
    fp.seek(pre*14,0);
    image *a=new image(&fp);
    obs_img("file",a); st_out("file.tell",fp.tell());
    spec_entry e(0,(char *)"x",(char *)"y",W*H+4,pre*14);
    image *b=new image(&e,&fp);
    obs_img("spec",b); st_out("spec.tell",fp.tell());
    st_out("file.sp",(a->special!=NULL)+2*(b->special!=NULL));
    delete a; delete b; delete [] d;
  }
  rmfile(name);

  // pixel / putpixel / total_pixels / clear / copy / make_color / flips
  for (int r=0;r<400;r++)
  {
    int kind=rr(0,5), W=rr(2,40), H=rr(2,28);
    TI *t=ti_new(W,H,kind);
    image *im=t->im;
    ti_fill(t,rr(0,2)); rnd_clip(t); rnd_bg();
    int w=im->w;
    for (int k=0;k<20;k++)
    {
      int x=rr(0,W-1), y=rr(0,H-1);
      st_out("pixel",im->pixel(x,y));
      im->putpixel(x,y,st_rand());
      st_out("pixel2",im->pixel(x,y));
    }
    obs("putpixel",t);
    st_out("total0",im->total_pixels());
    st_out("total_bg",im->total_pixels(current_background));
    st_out("total_r",im->total_pixels(st_range(256)));
    int c=rr(0,3)==0 ? -1 : rr(-1,300);
    im->clear(c); obs("clear",t);
    ti_fill(t,2);
    im->clear(); obs("clear_default",t);
    image *cp=im->copy();
    obs_img("copy",cp);
    st_out("copy.sp",cp->special!=NULL);
    delete cp;
    ti_fill(t,rr(0,1));
    im->make_color(st_range(256)); obs("make_color",t);
    ti_fill(t,rr(0,2)); im->flip_x(); obs("flip_x",t);
    ti_fill(t,rr(0,2)); im->flip_y(); obs("flip_y",t);
    st_out("w",w);
    ti_free(t);
  }

  // clip functions
  for (int r=0;r<400;r++)
  {
    int kind=rr(1,5), W=rr(1,40), H=rr(1,30);
    TI *t=ti_new(W,H,kind);
    image *im=t->im;
    for (int k=0;k<6;k++)
    {
      short a,b,c,d;
      im->get_clip(a,b,c,d); printf("getclip: %d %d %d %d\n",a,b,c,d);
      int op=st_range(3);
      int x1=rr(-5,W+5), y1=rr(-5,H+5), x2=rr(-5,W+5), y2=rr(-5,H+5);
      if (kind==5 && !im->special) { ti_free(t); t=ti_new(W,H,3); im=t->im; }   // set_clip would make a freeing descriptor
      if (op==0) im->set_clip(x1,y1,x2,y2);
      else if (op==1) im->in_clip(x1,y1,x2,y2);
      else { im->special->set_clip(x1,y1,x2,y2); }
      im->get_clip(a,b,c,d); printf("getclip2: %d %d %d %d\n",a,b,c,d);
      st_out("clip.sp",im->special!=NULL);
      dump_desc("clip",im->special);
    }
    ti_free(t);
  }
  // image without descriptor: get_clip, set_clip creating one (page is owned by the image)
  for (int r=0;r<60;r++)
  {
    int W=rr(1,30), H=rr(1,30);
    image *im=new image(W,H);
    short a,b,c,d; im->get_clip(a,b,c,d); printf("noclip: %d %d %d %d\n",a,b,c,d);
    if (r%2) im->set_clip(rr(-3,W),rr(-3,H),rr(-3,W+3),rr(-3,H+3));
    else im->in_clip(rr(-3,W),rr(-3,H),rr(-3,W+3),rr(-3,H+3));
    dump_desc("noclip",im->special);
    im->dirt_on(); im->add_dirty(1,1,W,H); dump_desc("noclip.on",im->special);
    im->dirt_off(); im->add_dirty(0,0,W,H); im->delete_dirty(0,0,2,2); dump_desc("noclip.off",im->special);
    im->dirt_on(); im->delete_dirty(0,0,1,1); im->clear_dirties(); dump_desc("noclip.cl",im->special);
    delete im;
  }

  // resize / change_size
  for (int r=0;r<300;r++)
  {
    int kind=rr(3,5), W=rr(1,40), H=rr(1,30);
    TI *t=ti_new(W,H,kind);
    image *im=t->im;
    ti_fill(t,rr(0,1));
    int nw=rr(1,60), nh=rr(1,45);
    if (r%7==0) { nw=W; nh=H; }
    if (r%11==0) { nw=rr(1,W); nh=rr(1,H); }
    im->resize(nw,nh);
    obs_img("resize",im);
    if (im->special) dump_desc("resize",im->special);
    int nw2=rr(1,30), nh2=rr(1,30);
    unsigned char *page=NULL;
    if (r&1)
    {
      int aw=(nw2+3)&~3;
      page=(unsigned char *)jmalloc(aw*nh2+4,"st page");
      for (int i=0;i<aw*nh2+4;i++) page[i]=st_rand();
    }
    im->change_size(nw2,nh2,page);
    st_out("chg",((unsigned)(unsigned short)im->w<<16)|(unsigned short)im->h);
    if (im->special) { dump_desc("chg",im->special); if (!page) st_bytes("chg.zero",im->data,im->w*im->h); }
    else if (page) { }
    else { /* uninitialised page, skip */ }
    if (page && !im->special) st_bytes("chg.page",im->data,nw2*nh2);
    ti_free(t);
  }
}

// ------------------------------------------------------------------------------------------------
static void rnd_rect(int L, int Hh, int &x1, int &y1, int &x2, int &y2)
{
  x1=coord(L,4); y1=coord(Hh,4);
  x2=x1+rr(-2,L/2+2); y2=y1+rr(-2,Hh/2+2);
  if (st_range(6)==0) { x2=rr(-4,L+4); y2=rr(-4,Hh+4); }
}

ST_TEST(image_dirty)
{
  for (int round=0;round<150;round++)
  {
    int L=rr(1,80), Hh=rr(1,60);
    image_descriptor *d=new image_descriptor(L,Hh,round%5!=0,0);
    dump_desc("d.new",d);
    int ops=rr(5,60);
    for (int k=0;k<ops;k++)
    {
      int x1,y1,x2,y2; rnd_rect(L,Hh,x1,y1,x2,y2);
      switch (st_range(12))
      {
        case 0 : case 1 : case 2 : case 3 : case 4 : d->add_dirty(x1,y1,x2,y2); break;
        case 5 : case 6 : case 7 : case 8 : d->delete_dirty(x1,y1,x2,y2); break;
        case 9 : d->reduce_dirties(); break;
        case 10 : if (st_range(4)==0) d->clear_dirties(); break;
        case 11 : d->set_clip(x1,y1,x2,y2); break;
      }
      dump_desc("d.op",d);
    }
    d->resize(L+3,Hh+2); dump_desc("d.resize",d);
    d->clear_dirties(); dump_desc("d.clear",d);
    delete d;
  }
  // many disjoint rectangles: MAX_DIRTY overflow reduces to a single rectangle
  for (int round=0;round<4;round++)
  {
    image_descriptor *d=new image_descriptor(400,300,1,0);
    int step=round<2 ? 2 : 3;
    for (int j=0;j<70;j++)
      for (int i=0;i<30;i++)
      {
        if (st_range(8)) d->add_dirty(i*step*3,j*step,i*step*3+st_range(2),j*step+st_range(2));
        if (st_range(40)==0) d->delete_dirty(st_range(100),st_range(100),st_range(200),st_range(200));
        if ((i+j)%11==0) dump_desc("d.many",d);
      }
    dump_desc("d.many.end",d);
    delete d;
  }
  // nested: new rectangle encloses several old ones
  for (int round=0;round<100;round++)
  {
    image_descriptor *d=new image_descriptor(60,60,1,0);
    for (int k=0;k<rr(3,12);k++) { int x=rr(0,55), y=rr(0,55); d->add_dirty(x,y,x+rr(0,4),y+rr(0,4)); }
    dump_desc("e.pre",d);
    d->add_dirty(rr(0,20),rr(0,20),rr(30,70),rr(30,70)); dump_desc("e.enclose",d);
    d->delete_dirty(rr(0,40),rr(0,40),rr(10,60),rr(10,60)); dump_desc("e.del",d);
    delete d;
  }
}

// ------------------------------------------------------------------------------------------------
// blits
ST_TEST(image_blit)
{
  for (int round=0;round<1500;round++)
  {
    int skind=rr(0,4);
    int SW=rr(6,40), SH=rr(2,26);
    int srckind= st_range(2) ? 0 : (st_range(2) ? 3 : 5);
    int PW=rr(2,30), PH=rr(1,22);
    TI *scr=ti_new(SW,SH,skind), *src=ti_new(PW,PH,srckind);
    ti_fill(scr,rr(0,1)); ti_fill(src,rr(0,2)); rnd_clip(scr); rnd_bg();
    image *s=scr->im, *p=src->im;
    int nops=rr(1,5);
    for (int k=0;k<nops;k++)
    {
      int x=coord(SW,PW+3), y=coord(SH,PH+3);
      char tr=st_range(2) ? st_range(2) : (char)st_range(256);
      switch (st_range(6))
      {
        case 0 : p->put_image(s,x,y,tr); obs("put_image",scr); break;
        case 1 : case 2 :
        {
          int x1=rr(-3,PW+2), y1=rr(-3,PH+2);
          int x2=x1+rr(0,PW+3), y2=y1+rr(0,PH+3);
          p->put_part(s,x,y,x1,y1,x2,y2,tr); obs("put_part",scr);
          break;
        }
        case 3 :
        {
          int x1=rr(-3,PW+2), y1=rr(-3,PH+2);
          int x2=x1+rr(0,PW+3), y2=y1+rr(0,PH+3);
          if (!s->special) { x=rr(0,SW+1); y=rr(0,SH+1); }   // the original writes before the buffer otherwise
          p->put_part_xrev(s,x,y,x1,y1,x2,y2,tr); obs("put_part_xrev",scr);
          break;
        }
        case 4 :
        {
          int MW=rr(6,20), MH=rr(1,12);
          TI *mk=ti_new(MW,MH,0); ti_fill(mk,2);
          int x1=rr(0,PW+2), y1=rr(0,PH+2);
          int x2=x1+rr(0,PW+3), y2=y1+rr(0,PH+3);
          int mx=rr(0,MW-1), my=rr(0,MH-1);
          if (!s->special) { x=rr(-3,SW+1); y=rr(-3,SH+1); }
          p->put_part_masked(s,mk->im,x,y,mx,my,x1,y1,x2,y2); obs("put_part_masked",scr);
          st_bytes("mask",mk->base,mk->total);
          ti_free(mk);
          break;
        }
        case 5 :
        {
          int x1=coord(SW,4), y1=coord(SH,4);
          int x2=x1+rr(0,SW+2), y2=y1+rr(0,SH+2);
          if (!s->special && y1<0) { y1=0; if (y2<y1) y2=y1; }   // the original does not clamp y1 there
          p->fill_image(s,x1,y1,x2,y2,st_range(3)!=0); obs("fill_image",scr);
          break;
        }
      }
    }
    st_bytes("src",src->base,src->total);
    ti_free(scr); ti_free(src);
  }
}

// ------------------------------------------------------------------------------------------------
// primitives
ST_TEST(image_prim)
{
  for (int round=0;round<1500;round++)
  {
    int kind=rr(0,5), W=rr(3,40), H=rr(3,28);
    TI *t=ti_new(W,H,kind);
    image *im=t->im;
    ti_fill(t,rr(0,1)); rnd_clip(t); rnd_bg();
    int nops=rr(2,8);
    for (int k=0;k<nops;k++)
    {
      int x1=coord(W,6), y1=coord(H,6), x2=coord(W,6), y2=coord(H,6);
      if (st_range(12)==0) { x1=rr(-32000,32000); y2=rr(-32000,32000); }
      if (st_range(12)==0) { x2=rr(-32000,32000); y1=rr(-32000,32000); }
      int col=st_range(256);
      switch (st_range(10))
      {
        case 0 : im->bar(x1,y1,x2,y2,col); obs("bar",t); break;
        case 1 : im->xor_bar(x1,y1,x2,y2,col); obs("xor_bar",t); break;
        case 2 : case 3 : case 4 : im->line(x1,y1,x2,y2,col); obs("line",t); break;
        case 5 : im->rectangle(x1,y1,x2,y2,col); obs("rectangle",t); break;
        case 6 : im->wiget_bar(x1,y1,x2,y2,col,st_range(256),st_range(256)); obs("wiget_bar",t); break;
        case 7 :
        {
          int sx1=rr(0,W-2), sy1=rr(0,H-2);
          int sx2=rr(sx1+1,W-1), sy2=rr(sy1+1,H-1);
          int ex1=sx1, ey1=sy1, ex2=sx2, ey2=sy2;
          if (im->special)
          {
            ex1=sx1>im->special->clipx1 ? sx1 : im->special->clipx1;
            ey1=sy1>im->special->clipy1 ? sy1 : im->special->clipy1;
            ex2=sx2<im->special->clipx2 ? sx2 : im->special->clipx2;
            ey2=sy2<im->special->clipy2 ? sy2 : im->special->clipy2;
          }
          if (ex2<=ex1 || ey2<=ey1) break;
          int xd=rr(-(ex2-ex1),ex2-ex1), yd=rr(-(ey2-ey1),ey2-ey1);
          if (st_range(5)==0) xd=0;
          if (st_range(5)==0) yd=0;
          im->scroll(sx1,sy1,sx2,sy2,xd,yd); obs("scroll",t);
          break;
        }
        case 8 :
        {
          int x=rr(0,W-1), y=rr(0,H-1);
          if (st_range(3)==0) ti_fill(t,1);
          im->flood_fill(x,y,st_range(5)); obs("flood_fill",t);
          break;
        }
        case 9 :
        {
          static const int nums[]={0,1,-1,7,42,-42,123456,-1234567,12345678,99999999,-99999999,123456789,2147483647,-2147483647-1};
          int num= st_range(3) ? (int)nums[st_range(14)] : (int)st_rand()%rr(1,1000000);
          im->burn_led(coord(W,6),coord(H,6),num,col,rr(1,3)); obs("burn_led",t);
          break;
        }
      }
    }
    ti_free(t);
  }
  // line: many random segments against a fixed clip box, including very long ones
  for (int round=0;round<200;round++)
  {
    int W=rr(3,40), H=rr(3,28);
    TI *t=ti_new(W,H,round%2 ? 1 : 3);
    ti_fill(t,0); rnd_clip(t);
    for (int k=0;k<40;k++)
    {
      int r=st_range(4);
      int ext= r==0 ? 3 : r==1 ? 40 : r==2 ? 1000 : 30000;
      t->im->line(rr(-ext,W+ext),rr(-ext,H+ext),rr(-ext,W+ext),rr(-ext,H+ext),st_range(256));
    }
    obs("lines",t);
    ti_free(t);
  }
}

// ------------------------------------------------------------------------------------------------
// palette dependent / pixel processing
ST_TEST(image_pix)
{
  palette *saved=lastl;
  for (int round=0;round<500;round++)
  {
    int kind=rr(0,5), W=rr(1,40), H=rr(1,28);
    TI *t=ti_new(W,H,kind);
    image *im=t->im;
    ti_fill(t,rr(0,2)); rnd_clip(t); rnd_bg();
    palette *pal=rnd_pal();
    st_out("bright",im->brightest_color(pal));
    st_out("dark0",im->darkest_color(pal));
    st_out("dark1",im->darkest_color(pal,1));
    st_out("dark2",im->darkest_color(pal,rr(0,5)));
    // a palette with black entries and equal products
    for (int i=0;i<256;i++) if (st_range(3)==0) pal->set(i,0,255,255);
    st_out("bright2",im->brightest_color(pal));
    st_out("dark3",im->darkest_color(pal,1));
    st_out("dark4",im->darkest_color(pal,0));
    // copy_part_dithered, with and without a "last loaded" palette
    for (int k=0;k<4;k++)
    {
      int x1=rr(-3,W), y1=rr(-3,H), x2=x1+rr(0,W+2), y2=y1+rr(0,H+2);
      lastl= (k&1) ? pal : NULL;
      image *c=im->copy_part_dithered(x1,y1,x2,y2);
      st_out("cpd.null",c==NULL);
      if (c) { obs_img("cpd",c); delete c; }
    }
    lastl=saved;
    // dither
    im->dither(pal); obs("dither",t);
    ti_fill(t,rr(0,2));
    int sm=rr(0,4);
    image *sg=im->create_smooth(sm);
    st_out("smooth.null",sg==NULL);
    if (sg) { obs_img("smooth",sg); delete sg; }
    delete pal;
    // unpack_scanline
    ti_fill(t,0);
    for (int k=0;k<4;k++)
    {
      im->unpack_scanline(rr(0,H-1),rr(1,4)); obs("unpack",t);
    }
    ti_free(t);
  }
  lastl=saved;
}
#endif
