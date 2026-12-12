#ifdef HEADLESS
// fonts: texture_font, JCFont
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "image.hpp"
#include "timage.hpp"
#include "fonts.hpp"

static image *st_rand_img(int w,int h,int density)
{
  image *im=new image(w,h);
  for (int y=0;y<h;y++)
  {
    unsigned char *s=im->scan_line(y);
    for (int x=0;x<w;x++) s[x]=(int)st_range(100)<density ? 1+st_range(255) : 0;
  }
  return im;
}

static void st_hash_img(const char *name,image *im)
{
  static unsigned char buf[400*400];
  int n=0;
  for (int y=0;y<im->height();y++) { memcpy(buf+n,im->scan_line(y),im->width()); n+=im->width(); }
  st_bytes(name,buf,n);
}

static void st_fill(image *im,int c)
{
  for (int y=0;y<im->height();y++) memset(im->scan_line(y),c,im->width());
}

static short st_coord(int lim)
{
  switch (st_range(8))
  {
    case 0 : return -(int)st_range(lim+20);
    case 1 : return lim-(int)st_range(10);
    case 2 : return lim+st_range(30);
    case 3 : return (int)st_range(3)-1;
    default : return st_range(lim);
  }
}

// clips are kept non-empty and ordered (an inverted clip makes trans_image::put_image write wild in C++ too)
static void st_rand_clip(image *scr,int sw,int sh)
{
  short x1=st_coord(sw),y1=st_coord(sh),x2=st_coord(sw),y2=st_coord(sh);
  if (x1>x2) { short t=x1; x1=x2; x2=t; }
  if (y1>y2) { short t=y1; y1=y2; y2=t; }
  if (x2<0) x2=0; if (y2<0) y2=0; if (x1>sw-1) x1=sw-1; if (y1>sh-1) y1=sh-1;   // clip must stay non-empty after clamping
  scr->set_clip(x1,y1,x2,y2);
}

static void st_string(char *buf,int n,int neg)
{
  int len=st_range(n);
  for (int i=0;i<len;i++)
  {
    int c=st_range(neg ? 256 : 128);
    if (!c) c=1+st_range(127);
    buf[i]=c;
  }
  buf[len]=0;
}

ST_TEST(fonts_texture)
{
  for (int round=0;round<60;round++)
  {
    int tl=1+st_range(9),th=1+st_range(9);
    int w=32*tl-1-(round%5==4 ? st_range(tl) : 0),h=8*th-1-(round%7==6 ? st_range(th) : 0);
    if (round%11==10) { w=31+st_range(10); h=7+st_range(10); }   // tiny/odd sizes: tl or th may be 1 or 0
    image *letters=st_rand_img(w,h,60);
    image *pat=NULL;
    int mode=round%3;     // 0: no pattern, 1/2: masked with a pattern
    if (mode) pat=st_rand_img(tl+st_range(4),th+st_range(4),mode==1 ? 70 : 30);
    texture_font *f=new texture_font(letters,pat);
    st_out("tf_w",f->width()); st_out("tf_h",f->height()); st_out("tf_l",f->length());
    st_out("tf_img",f->font_image()==letters); st_out("tf_pat",f->font_patter()==pat);
    int sw=20+st_range(120),sh=20+st_range(80);
    image *scr=new image(sw,sh,NULL,1);
    for (int k=0;k<40;k++)
    {
      if (k==0) st_fill(scr,st_range(256));
      if (st_range(4)==0) st_rand_clip(scr,sw,sh);
      if (st_range(10)==0) scr->set_clip(0,0,sw-1,sh-1);
      int x=st_coord(sw),y=st_coord(sh);
      int ch=st_range(256);
      // negative chars would read outside the letters image (uninitialised heap): ASCII only
      char c=(char)ch;
      if ((int)c<0) c=(char)(ch&0x7f);
      f->put_char(scr,x,y,c);
      st_hash_img("tf_put_char",scr);
      if (k%4==0)
      {
        char buf[40]; st_string(buf,12,0);
        f->put_string(scr,x-st_range(20),y,buf);
        st_hash_img("tf_put_string",scr);
      }
    }
    f->put_string(scr,3,3,(char*)"");
    st_hash_img("tf_empty",scr);
    delete scr;
    delete f;     // deletes letters and pattern
  }
}

ST_TEST(fonts_jc)
{
  for (int round=0;round<50;round++)
  {
    int tl=1+st_range(8),th=1+st_range(10);
    int w=32*tl-1,h=8*th-1;
    if (round%6==5) { w=32*tl-1-st_range(tl); h=8*th-1-st_range(th); }
    image *letters=st_rand_img(w,h,round%4==3 ? 100 : (round%4==2 ? 10 : 50));
    JCFont *f=new JCFont(letters);
    st_out("jc_w",f->width()); st_out("jc_h",f->height()); st_out("jc_l",f->length());
    int sw=20+st_range(120),sh=20+st_range(80);
    image *scr=new image(sw,sh,NULL,1);
    for (int k=0;k<60;k++)
    {
      if (k%20==0) st_fill(scr,st_range(256));
      if (st_range(4)==0) st_rand_clip(scr,sw,sh);
      if (st_range(10)==0) scr->set_clip(0,0,sw-1,sh-1);
      int x=st_coord(sw),y=st_coord(sh);
      int color;
      switch (st_range(5)) { case 0 : color=-1; break; case 1 : color=0; break; case 2 : color=255; break;
                             case 3 : color=-1-(int)st_range(1000); break; default : color=st_range(256); }
      char c=(char)(1+st_range(127));   // chars >=0x80 index let[] negatively (UB in C++): ASCII only
      if (k%9==0) c=32;
      f->put_char(scr,x,y,c,color);
      st_hash_img("jc_put_char",scr);
      if (k%3==0)
      {
        char buf[40]; st_string(buf,14,0);
        f->put_string(scr,x-st_range(30),y,buf,color);
        st_hash_img("jc_put_string",scr);
        f->put_string(scr,x,y,buf);
        st_hash_img("jc_put_string_default",scr);
      }
      if (k%7==0) { f->put_char(scr,x,y,c); st_hash_img("jc_put_char_default",scr); }
    }
    delete scr;
    delete f;
    delete letters;
  }
}
#endif
