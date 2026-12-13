// game.c (port game): the helpers of game.c that need no level, window manager or game object state:
// remap_area (game.c:664, free function), game::in_area (game.c:1158) and game::request_level_load (game.c:1164).
// Random rectangles are remapped over a fixed 40x30 image and the whole image is checksummed after each
// call; in_area is probed at and around the edges of random boxes; req_name is set and restored.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "game.hpp"
#include "event.hpp"

void remap_area(image *screen, int x1, int y1, int x2, int y2, unsigned char *remap);
extern int last_demo_mx, last_demo_my;
extern char req_name[100];

static unsigned long im_sum(image *im, int w, int h)
{
  unsigned long s=0;
  for (int y=0;y<h;y++)
  {
    unsigned char *sl=im->scan_line(y);
    for (int x=0;x<w;x++) s=s*31+sl[x];
  }
  return s;
}

ST_TEST(game)
{
  // --- remap_area: random rectangles (kept inside the image), a fixed remap table
  const int W=40, H=30;
  image *im=new image(W,H);
  for (int y=0;y<H;y++)
  {
    unsigned char *sl=im->scan_line(y);
    for (int x=0;x<W;x++) sl[x]=(unsigned char)(x*7+y*13);
  }
  unsigned char remap[256];
  for (int i=0;i<256;i++) remap[i]=(unsigned char)((i*37+11)&255);
  st_out("game.remap.init",im_sum(im,W,H));
  for (int k=0;k<48;k++)
  {
    int x1=st_range(W), x2=x1+(int)st_range(W-x1);
    int y1=st_range(H), y2=y1+(int)st_range(H-y1);
    if (k==0) { x1=0; y1=0; x2=W-1; y2=H-1; }
    if (k==1) { x1=x2=W-1; y1=y2=0; }
    remap_area(im,x1,y1,x2,y2,remap);
    st_out("game.remap.box",((unsigned long)x1<<24)^((unsigned long)y1<<16)^((unsigned long)x2<<8)^(unsigned long)y2);
    st_out("game.remap.sum",im_sum(im,W,H));
  }
  delete im;

  // --- game::in_area: last_demo_mx/my against random boxes; probes exactly on the edges too
  game *g=(game *)jmalloc(sizeof(game),"game selftest");
  int s_mx=last_demo_mx, s_my=last_demo_my;
  for (int k=0;k<64;k++)
  {
    int x1=(int)st_range(400)-100, y1=(int)st_range(300)-100;
    int x2=x1+(int)st_range(200), y2=y1+(int)st_range(200);
    int mx,my;
    switch (k%4)
    {
      case 0: mx=x1; my=y1; break;
      case 1: mx=x2; my=y2; break;
      case 2: mx=x2+1; my=y1-1; break;
      default: mx=(int)st_range(400)-100; my=(int)st_range(300)-100; break;
    }
    last_demo_mx=mx; last_demo_my=my;
    event ev;
    st_out("game.in_area.box",((unsigned long)(x1+1000)<<20)^((unsigned long)(y1+1000)<<10)^(unsigned long)(x2-y2));
    st_out("game.in_area.hit",(unsigned long)g->in_area(ev,x1,y1,x2,y2));
  }
  last_demo_mx=s_mx; last_demo_my=s_my;

  // --- game::request_level_load: copies the name into req_name; the original contents are restored
  char saved[100];
  memcpy(saved,req_name,100);
  const char *names[3]={"level01.spe","untitled","x"};
  for (int k=0;k<3;k++)
  {
    g->request_level_load((char *)names[k]);
    unsigned long s=0;
    for (int i=0;i<100 && req_name[i];i++) s=s*131+(unsigned char)req_name[i];
    st_out("game.req.sum",s);
    st_out("game.req.len",(unsigned long)strlen(req_name));
  }
  memcpy(req_name,saved,100);
  jfree(g);
}
