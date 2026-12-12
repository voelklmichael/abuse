// Headless backend: mouse state is whatever the input script says.
#include "video.hpp"
#include "sprite.hpp"
#include "image.hpp"
#include "filter.hpp"
#include "mouse.hpp"

static unsigned char def_mouse[]=
    { 0,2,0,0,0,0,0,0,
      2,1,2,0,0,0,0,0,
      2,1,1,2,0,0,0,0,
      2,1,1,1,2,0,0,0,
      2,1,1,1,1,2,0,0,
      2,1,1,1,1,1,2,0,
      0,2,1,1,2,2,0,0,
      0,0,2,1,1,2,0,0,
      0,0,2,1,1,2,0,0,
      0,0,0,2,2,0,0,0 };

void JCMouse::set_shape(image *im, int centerx, int centery)
{
  sp->change_visual(im,1);
  cx=-centerx;
  cy=-centery;
}

JCMouse::JCMouse(image *Screen, palette *pal)
{
  image *im;
  int br,dr;
  filter f;
  but=0;
  cx=cy=0;
  here=1;
  sp=NULL;
  lx=ly=lbut=0;
  screen=Screen;
  br=pal->brightest(1);
  dr=pal->darkest(1);
  f.set(1,br);
  f.set(2,dr);
  im=new image(8,10,def_mouse);
  f.apply(im);
  sp=new sprite(Screen,im,100,100);
  mx=Screen->width()/2;
  my=Screen->height()/2;
}

void JCMouse::update(int newx, int newy, int new_but)
{
  if (newx<0) { lx=mx; ly=my; lbut=but; }   // "poll": nothing to query
  else { mx=newx; my=newy; but=new_but; }
}

void JCMouse::set_position(int new_mx, int new_my)
{
  mx=new_mx;
  my=new_my;
}

JCMouse::~JCMouse()
{
  if (sp)
  {
    delete sp->visual;
    delete sp;
  }
}
