#ifdef HEADLESS
// sprite, sprite_controller (imlib/sprite.c)
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "video.hpp"
#include "sprite.hpp"

static image *sp_rand_image(int w, int h)
{
  image *im=new image(w,h);
  for (int y=0;y<h;y++)
  {
    unsigned char *s=im->scan_line(y);
    for (int x=0;x<w;x++) s[x]=st_range(5)==0 ? 0 : st_rand();   // some transparent (0) pixels
  }
  return im;
}

static void sp_fill_screen(image *scr)
{
  for (int y=0;y<scr->height();y++)
  {
    unsigned char *s=scr->scan_line(y);
    for (int x=0;x<scr->width();x++) s[x]=1+st_range(255);
  }
}

static void sp_hash(const char *tag, image *scr)
{
  unsigned char *buf=new unsigned char[scr->width()*scr->height()];
  for (int y=0;y<scr->height();y++) memcpy(buf+y*scr->width(),scr->scan_line(y),scr->width());
  st_bytes(tag,buf,scr->width()*scr->height());
  delete [] buf;
}

static void sp_hash_save(const char *tag, sprite *s)
{
  image *sv=s->save;
  st_out(tag,sv->width()*65536+(unsigned short)sv->height());
  for (int y=0;y<sv->height();y++) st_bytes(tag,sv->scan_line(y),sv->width());
}

// the save image is uninitialised (malloc) where the background grab was clipped: normalise it
static void sp_fix(sprite *s)
{
  if (s->x<0 || s->y<0 || s->x+s->save->width()>(int)xres || s->y+s->save->height()>(int)yres) s->save->clear(0);
}

static int sp_coord(int range)
{
  switch (st_range(8))
  {
    case 0 : return 0;
    case 1 : return -(int)st_range(40);
    case 2 : return (int)xres-(int)st_range(4)+1;
    case 3 : return (int)xres;
    case 4 : return (int)yres;
    case 5 : return -(int)st_range(range);
    default : return (int)st_range(range)-10;
  }
}

static void sp_run(int xr, int yr, int rounds)
{
  unsigned ox=xres, oy=yres;
  xres=xr; yres=yr;
  image *scr=new image(xr,yr);
  for (int r=0;r<rounds;r++)
  {
    sp_fill_screen(scr);
    sprite_controller sc;
    sprite *sps[12]; int n=0;
    int cnt=1+st_range(8);
    for (int i=0;i<cnt;i++)
    {
      int w=1+st_range(i%3==0 ? 40 : 12), h=1+st_range(i%3==0 ? 30 : 10);
      image *v=sp_rand_image(w,h);
      int x,y;
      if (i==0) { x=st_range(3)==0 ? xr-1 : xr; y=st_range(2) ? yr : -h; if (st_range(2)) x=-w; }
      else { x=sp_coord(xr+20); y=sp_coord(yr+20); }
      if (i%2==1 && w<=xr && h<=yr) { x=st_range(xr-w+1); y=st_range(yr-h+1); }   // fully inside
      sprite *s=new sprite(scr,v,x,y);
      sp_fix(s);
      sp_hash_save("ctor_save",s);
      sc.add_sprite(s); sps[n++]=s;
    }
    sp_hash("start",scr);
    for (int step=0;step<10;step++)
    {
      int op=st_range(9);
      sprite *s=n ? sps[st_range(n)] : 0;
      switch (op)
      {
        case 0 : sc.put_sprites(); sp_hash("put",scr); break;
        case 1 : sc.remove_sprites(); sp_hash("remove",scr); break;
        case 2 : sc.get_backgrounds(); for (int i=0;i<n;i++) sp_hash_save("getbg",sps[i]); break;
        case 3 : if (s) { s->x=sp_coord(xr+20); s->y=sp_coord(yr+20); s->draw(); sp_hash("draw",scr); } break;
        case 4 : if (s) { s->x=sp_coord(xr+20); s->y=sp_coord(yr+20); s->get_background(); sp_hash_save("getbg1",s);
                          s->restore_background(); sp_hash("restore",scr); } break;
        case 5 : if (s) { int w=1+st_range(st_range(2) ? s->visual->width() : 30), h=1+st_range(st_range(2) ? s->visual->height() : 20);
                          image *nv=sp_rand_image(w,h); int del=st_range(2);
                          image *old=s->visual;
                          if (st_range(2) && w<=xr && h<=yr) { s->x=st_range(xr-w+1); s->y=st_range(yr-h+1); }
                          s->change_visual(nv,del); sp_fix(s);
                          if (!del) delete old;
                          sp_hash_save("chg_save",s); st_out("chg_w",s->visual->width()); } break;
        case 6 : if (s && n>1) { sc.bring_front(s); }
                 sc.put_sprites(); sp_hash("front",scr); break;
        case 7 : if (s && n>1) {
                   int k; for (k=0;sps[k]!=s;k++) ;
                   image *v=s->visual;
                   sc.delete_sprite(s); delete v;
                   for (;k<n-1;k++) sps[k]=sps[k+1];
                   n--;
                   sc.remove_sprites(); sp_hash("del",scr);
                 } break;
        case 8 : for (int i=0;i<n;i++) { sps[i]->x+=(int)st_range(7)-3; sps[i]->y+=(int)st_range(7)-3; }
                 sc.remove_sprites(); sc.get_backgrounds(); sc.put_sprites(); sp_hash("move",scr); break;
      }
    }
    sc.remove_sprites(); sp_hash("end",scr);
    for (int i=0;i<n;i++) { image *v=sps[i]->visual; sc.delete_sprite(sps[i]); delete v; }
    sc.put_sprites(); sp_hash("empty",scr);   // no sprites left: must be a no-op
    sc.remove_sprites(); sc.get_backgrounds();
  }
  delete scr;
  xres=ox; yres=oy;
}

ST_TEST(sprite)
{
  sp_run(64,48,250);
  sp_run(20,15,250);
  sp_run(1,1,50);
  sp_run(320,200,40);
}
#endif
