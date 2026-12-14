// imlib/globals.c (port globals): the two unsigned globals xres and yres. Their initial values (BSS, 0) are printed
// before anything writes them, then several values are stored and read back and the originals restored.
#include <stdio.h>
#include "hl_selftest.hpp"

extern unsigned xres, yres;

ST_TEST(globals)
{
  unsigned s_x=xres, s_y=yres;
  st_out("globals.init.x",xres); st_out("globals.init.y",yres);
  st_out("globals.sizeof",sizeof(xres)+sizeof(yres));
  for (int k=0;k<32;k++)
  {
    unsigned x=(unsigned)st_range(0x7fffffff)*2u+(unsigned)st_range(2);
    unsigned y=(unsigned)st_range(0x7fffffff)*2u+(unsigned)st_range(2);
    if (k==0) { x=0xffffffffu; y=0x80000000u; }
    xres=x; yres=y;
    st_out("globals.x",xres); st_out("globals.y",yres);
    st_out("globals.wrap",xres/2-20);
  }
  xres=s_x; yres=s_y;
}
