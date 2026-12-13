#ifdef HEADLESS
// tools: tool_picker ctor/dtor/remap/draw_item (+inline total/item_width/item_height)
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "tools.hpp"
#include "fonts.hpp"
#include "filter.hpp"
#include "palette.hpp"

static palette *tl_pal(int n)
{
  palette *p=new palette(n);
  color *c=(color *)p->addr();
  for (int i=0;i<n;i++)
  {
    c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand();
    if (st_range(8)==0) c[i].red=c[i].green=c[i].blue=0;
  }
  return p;
}

static window_manager *tl_wm(JCFont *f)
{
  window_manager *wm=(window_manager *)calloc(1,sizeof(window_manager));
  wm->fnt=f; wm->wframe_fnt=f;
  wm->hi=1+st_range(255); wm->med=1+st_range(255); wm->low=1+st_range(255); wm->bk=st_range(256);
  return wm;
}

static void tl_hash(const char *n, image *s)
{
  st_bytes(n,s->scan_line(0),s->width()*s->height());
}

ST_TEST(tools)
{
  const int SW=200,SH=140;
  image *screen=new image(SW,SH);
  image *lt=new image(8*32-1,13*8-1);
  for (int y=0;y<lt->height();y++)
    for (int x=0;x<lt->width();x++)
      lt->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *font=new JCFont(lt);
  delete lt;

  for (int it=0;it<150;it++)
  {
    window_manager *wm=tl_wm(font);
    int n=(it<5) ? it+1 : 1+st_range(7);
    visual_object **icons=(visual_object **)malloc(sizeof(visual_object *)*n);
    int *ids=(int *)malloc(sizeof(int)*n);
    for (int i=0;i<n;i++)
    {
      ids[i]=(int)st_rand();
      if (st_range(4)==0)
      {
        char buf[20]; int len=1+st_range(6);
        for (int k=0;k<len;k++) buf[k]='A'+st_range(26);
        buf[len]=0;
        icons[i]=new string_visual(buf,st_range(256));
      } else
      {
        int w=1+st_range(it<20 ? 4 : 30),h=1+st_range(it<20 ? 4 : 25);
        image *im=new image(w,h);
        for (int y=0;y<h;y++) for (int x=0;x<w;x++) im->putpixel(x,y,st_range(5)==0 ? 0 : st_range(256));
        icons[i]=new image_visual(im);
      }
    }
    palette *ip=tl_pal(256),*np=tl_pal(256);
    palette *np2=tl_pal(256);
    int rows=1+st_range(5);
    int px=st_range(20),py=st_range(20);

    tool_picker *tp=new tool_picker(px,py,(int)st_range(100),rows,icons,ids,n,ip,np,wm,NULL);
    st_out("total",tp->total());
    st_out("iw",tp->item_width(wm)); st_out("ih",tp->item_height(wm));
    st_out("sx",tp->sx); st_out("t",tp->t);
    int rx,ry,rx2,ry2;
    tp->area(rx,ry,rx2,ry2,wm);
    st_out("area",(rx&0xff)|((ry&0xff)<<8)|((rx2&0xff)<<16)|((unsigned)(ry2&0xff)<<24));

    // draw_item directly, active and inactive, incl. partly off-screen positions
    for (int k=0;k<6;k++)
    {
      screen->clear(st_range(256));
      screen->set_clip(0,0,SW-1,SH-1);
      int x=st_range(SW+20)-10,y=st_range(SH+20)-10;
      tp->draw_item(wm,screen,x,y,st_range(n),k&1);
      tl_hash("draw_item",screen);
    }

    // full draw (draw_first -> scroll_event -> draw_item for visible items)
    screen->clear(st_range(256));
    tp->draw_first(screen,wm);
    tl_hash("draw_first",screen);
    int sx=st_range(n);
    tp->set_x(sx,screen,wm);
    tl_hash("set_x",screen);
    st_out("sel",tp->first_selected()); st_out("get_sel",tp->get_select(sx));

    { color *c=(color *)ip->addr(); for (int i=0;i<256;i++) { c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand(); } }  // caller changes its palette: tp must use its own copy
    // remap with a new palette (and again, with the same palette)
    for (int r=0;r<2;r++)
    {
      screen->clear(st_range(256));
      tp->remap(r==0 ? np2 : np,wm,screen);
      tl_hash("remap",screen);
      tp->draw_item(wm,screen,st_range(SW-40),st_range(SH-40),st_range(n),r);
      tl_hash("remap_item",screen);
    }
    delete tp;     // deletes ip copy, map and the icons (and their string/image owners leak images on purpose)
    delete ip; delete np; delete np2;
    free(icons); free(ids); free(wm);
  }
  delete font; delete screen;
}
#endif
