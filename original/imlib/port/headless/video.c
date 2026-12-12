// Headless backend: the screen is an ordinary in-memory image, nothing is
// displayed.  update_dirty() on the screen is the per-frame hook: it hashes
// the framebuffer + palette into the trace and advances the virtual clock.
#include <string.h>
#include <stdlib.h>
#include <stdio.h>
#include "filter.hpp"
#include "globals.hpp"
#include "system.h"
#include "video.hpp"
#include "macs.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "jmalloc.hpp"
#include "headless.h"

unsigned char current_background;
extern unsigned int xres,yres;
extern palette *lastl;
int vmode;
image *screen;
int pixel_scale=1;

uchar hl_palette[256*3];        // last palette handed to palette::load()

int get_vmode()
{ return vmode; }

void image::make_page(short width, short height, unsigned char *page_buffer)
{
  if (special && !special->static_mem)
  {
    width=(width+3)&(0xffffffff-3);       // same word alignment as X11's XImage
    if (!page_buffer)
    {
      page_buffer=(unsigned char *)jmalloc(width*height,"image::data");
      memset(page_buffer,0,width*height);
    }
    w=width;
    data=page_buffer;
  }
  else
  {
    if (!page_buffer)
      data=(unsigned char *)jmalloc(width*height,"image::data");
    else data=page_buffer;
  }
  if (special)
    special->resize(width,height);
}

void image::delete_page()
{
  if (special && !special->static_mem)
    jfree(data);
  else if (!special)
    jfree(data);
}

void set_mode(int mode, int argc, char **argv)
{
  vmode=XWINDOWS_256;
  hl_parse_args(argc,argv);
  xres=320; yres=200;
  for (int i=1;i<argc;i++)
    if (!strcmp(argv[i],"-size") && i+2<argc)
    {
      if (!sscanf(argv[i+1],"%d",&xres)) xres=320;
      if (!sscanf(argv[i+2],"%d",&yres)) yres=200;
      i+=2;
    }
  screen=new image(xres+1,yres+1,NULL,2);
  screen->clear();
  // no update_dirty(screen) here: the first frame is the first real one.
  screen->clear_dirties();
}

void close_graphics()
{
  if (lastl) delete lastl; lastl=NULL;
  delete screen;
}

void update_dirty(image *im, int xoff, int yoff)
{
  CHECK(im->special);
  if (im->special->keep_dirt)
  {
    // consume the dirty list exactly like the real backends
    int count=im->special->dirties.number_nodes();
    dirty_rect *dr=(dirty_rect *)(im->special->dirties.first());
    while (count>0)
    {
      dirty_rect *q=dr;
      dr=(dirty_rect *)(dr->next());
      im->special->dirties.unlink((linked_node *)q);
      delete q;
      count--;
    }
  }
  if (im==screen)
    hl_frame_done();
}

void palette::load()
{
  if (lastl)
    delete lastl;
  lastl=copy();
  for (int i=0;i<ncolors && i<256;i++)
  {
    hl_palette[i*3]=red(i);
    hl_palette[i*3+1]=green(i);
    hl_palette[i*3+2]=blue(i);
  }
  current_background=bg;
}

void palette::load_nice()
{
  current_background=bg;
}
