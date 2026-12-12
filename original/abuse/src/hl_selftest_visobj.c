#ifdef HEADLESS
// visobj: image_visual::draw (+inline width/height), string_visual ctor/width/height/draw
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "visobj.hpp"
#include "fonts.hpp"
#include "filter.hpp"

static window_manager *vo_make_wm(JCFont *f)
{
  // window_manager cannot be constructed headlessly without a full event handler; only fnt is used
  window_manager *wm=(window_manager *)calloc(1,sizeof(window_manager));
  wm->fnt=f; wm->wframe_fnt=f;
  return wm;
}

static JCFont *vo_make_font(int tl, int th)
{
  image *letters=new image(tl*32-1,th*8-1);
  for (int y=0;y<letters->height();y++)
    for (int x=0;x<letters->width();x++)
      letters->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *f=new JCFont(letters);
  delete letters;
  return f;
}

static void vo_fill(image *im)
{
  for (int y=0;y<im->height();y++)
    for (int x=0;x<im->width();x++)
      im->putpixel(x,y,st_range(5)==0 ? 0 : st_range(256));
}

static void vo_hash(const char *n, image *s)
{
  st_bytes(n,s->scan_line(0),s->width()*s->height());
}

ST_TEST(visobj)
{
  const int SW=160,SH=100;
  image *screen=new image(SW,SH);
  filter *flt=new filter(256);
  for (int c=0;c<256;c++) flt->set(c,(char)st_range(256));

  // image_visual
  for (int i=0;i<400;i++)
  {
    int w=1+st_range(i<20 ? 3 : 40),h=1+st_range(i<20 ? 3 : 30);
    image *im=new image(w,h);
    vo_fill(im);
    image_visual iv(im);
    int x,y;
    switch (i%4)
    {
      case 0 : x=st_range(SW+40)-20; y=st_range(SH+40)-20; break;
      case 1 : x=st_range(SW-w+1); y=st_range(SH-h+1); break;
      case 2 : x=(int)(st_range(2) ? -w : SW)+(int)st_range(3)-1; y=st_range(SH+2*h)-h; break;
      default : x=st_range(SW+2*w)-w; y=(int)(st_range(2) ? -h : SH)+(int)st_range(3)-1; break;
    }
    screen->clear(st_range(256));
    if (i%7==0) screen->set_clip(st_range(40),st_range(30),SW-1-st_range(40),SH-1-st_range(30));
    else screen->set_clip(0,0,SW-1,SH-1);
    filter *f=(i&1) ? flt : NULL;
    iv.draw(screen,x,y,NULL,f);
    st_out("iv_w",iv.width(NULL)); st_out("iv_h",iv.height(NULL));
    vo_hash("iv_screen",screen);
    delete im;
  }
  screen->set_clip(0,0,SW-1,SH-1);

  // string_visual
  int fsizes[4][2]={{6,8},{8,13},{1,1},{3,2}};
  for (int fi=0;fi<4;fi++)
  {
    JCFont *font=vo_make_font(fsizes[fi][0],fsizes[fi][1]);
    window_manager *wm=vo_make_wm(font);
    st_out("font_w",font->width()); st_out("font_h",font->height());
    for (int i=0;i<500;i++)
    {
      char buf[80];
      int len=i<8 ? i%4 : st_range(40);
      for (int k=0;k<len;k++)
      {
        int r=st_range(8);
        buf[k]= r==0 ? '\n' : (char)(1+st_range(127));
        if (buf[k]=='\n' && r!=0) buf[k]='A';
      }
      if (i==1) { buf[0]='\n'; }
      if (i==2) { buf[0]='\n'; buf[1]='\n'; len=2; }
      if (i==3 && len>1) { buf[len-1]='\n'; }
      buf[len]=0;
      int color=(i%5==0) ? (int)st_range(256) : (int)st_range(256);
      string_visual sv(buf,color);
      int order=st_range(3);
      if (order==0) { st_out("sv_h",sv.height(wm)); st_out("sv_w",sv.width(wm)); }
      else if (order==1) { st_out("sv_w",sv.width(wm)); st_out("sv_h",sv.height(wm)); }
      st_out("sv_w2",sv.width(wm)); st_out("sv_h2",sv.height(wm));
      int x=st_range(SW+40)-20,y=st_range(SH+40)-20;
      if (i%9==0) { x=st_range(3)-1; y=st_range(3)-1; }
      screen->clear(st_range(256));
      if (i%6==0) screen->set_clip(st_range(40),st_range(30),SW-1-st_range(40),SH-1-st_range(30));
      else screen->set_clip(0,0,SW-1,SH-1);
      sv.draw(screen,x,y,wm,(i&1) ? flt : NULL);   // draw before width() computed (order==2) and after
      vo_hash("sv_screen",screen);
      string_visual sv2(buf,color);
      sv2.draw(screen,x,y,wm,NULL);
      st_out("sv2_h_first",sv2.height(wm)); st_out("sv2_w",sv2.width(wm));
    }
    free(wm);
    delete font;
  }
  delete flt; delete screen;
}
#endif
