#ifdef HEADLESS
// mouse (headless JCMouse): constructor (filter, palette brightest/darkest, the default cursor image and its
// sprite), update, set_position, set_shape, the derived accessors, and the cursor image bytes after construction.
// Reached with `#define class struct` (the members are private in C++; the test reads the cursor image).
// Notes: a JCMouse is never deleted: its destructor frees the static cursor table (C++ bug, preserved), and
// set_shape on a freshly constructed mouse would do the same, so the test first replaces the visual with a heap
// image (sprite::change_visual without delete) and only then calls set_shape.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#define class struct
#include "image.hpp"
#include "palette.hpp"
#include "sprite.hpp"
#include "mouse.hpp"
#undef class

namespace {
void observe(JCMouse *m, const char *tag)
{
  st_out(tag,m->x()+1000*m->y()+1000000UL*m->button());
  st_out("last",m->lastx()+1000*m->lasty()+1000000UL*m->last_button());
  st_out("draw",m->drawx()+1000*m->drawy());
  st_out("exsist",m->exsist());
  sprite *sp=m->mouse_sprite();
  st_out("sp_xy",sp->x+1000*sp->y);
  image *v=sp->visual;
  st_out("vis_wh",(unsigned long)v->w+65536UL*(unsigned long)v->h);
  st_bytes("vis_bytes",v->data,v->w*v->h);
}
}

ST_TEST(mouse)
{
  for (int round=0;round<150;round++)
  {
    int ncol=1+st_range(256);
    palette *pal=new palette(ncol);
    for (int i=0;i<ncol;i++)
      pal->set(i,st_range(256),st_range(256),st_range(256));
    int w=1+st_range(320), h=1+st_range(200);
    image *screen=new image((short)w,(short)h);
    screen->clear((short)st_range(256));
    JCMouse *m=new JCMouse(screen,pal);
    observe(m,"ctor");
    int heap_visual=0;
    for (int k=0;k<60;k++)
    {
      int op=st_range(7);
      if (op==0) { m->update(); observe(m,"poll"); }
      else if (op==1)
      {
        int nx=(int)st_range(700)-100, ny=(int)st_range(500)-100, nb=(int)st_range(8);
        m->update(nx,ny,nb);
        st_out("upd",m->x()+1000*m->y()+1000000UL*m->button());
      }
      else if (op==2)
      {
        m->set_position((int)st_range(2000)-1000,(int)st_range(2000)-1000);
        st_out("setpos",m->x()+1000*m->y());
      }
      else if (op==3 && !heap_visual)
      {
        // replace the cursor image by a heap image (the static one must not be freed)
        image *im=new image((short)(1+st_range(30)),(short)(1+st_range(30)));
        im->clear((short)st_range(256));
        m->mouse_sprite()->change_visual(im,0);
        heap_visual=1;
        observe(m,"change_visual");
      }
      else if (op==4 && heap_visual)
      {
        image *im=new image((short)(1+st_range(30)),(short)(1+st_range(30)));
        im->clear((short)st_range(256));
        int cx=(int)st_range(200)-100, cy=(int)st_range(200)-100;
        m->set_shape(im,cx,cy);
        st_out("shape_draw",m->drawx()+1000*m->drawy());
        observe(m,"set_shape");
      }
      else if (op==5) { st_out("lastxy",m->lastx()+1000*m->lasty()); }
      else { observe(m,"obs"); }
    }
    // the mouse is kept (its destructor is a C++ bug, see above); the screen and palette are freed
    delete screen;
    delete pal;
  }
  // fixed case: ctor on a 1-colour palette and a 1x1 screen
  {
    palette *pal=new palette(1);
    pal->set(0,0,0,0);
    image *screen=new image(1,1);
    screen->clear(0);
    JCMouse *m=new JCMouse(screen,pal);
    observe(m,"tiny");
  }
}
#endif
