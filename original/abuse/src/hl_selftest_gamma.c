#ifdef HEADLESS
// gamma (gamma.c): gamma_correct() with darkest_gray already defined, i.e. the path without the
// interactive menu (the menu needs the event loop and is not testable headlessly). Covers every
// darkest_gray value from below the clamp (1) to above it (128), random, ramp and extreme palettes.
// Observed: the palette handed back through the reference and the palette palette::load() received
// (the headless video.c keeps it in hl_palette).
#include <stdio.h>
#include "hl_selftest.hpp"
#include "palette.hpp"
#include "lisp.hpp"

void gamma_correct(palette *&pal, int force_menu);
void lisp_init(long, long);
void lisp_uninit();
extern palette *old_pal;                 // gamma.c
extern unsigned char hl_palette[256*3];  // headless video.c: last palette handed to palette::load()

static void set_darkest(long v)
{
  int sp=current_space;
  current_space=PERM_SPACE;
  set_symbol_value(make_find_symbol((char *)"darkest_gray"),new_lisp_number(v));
  current_space=sp;
}

static void fill(palette *p, int mode)   // 0 random, 1 ramp (every value in every channel), 2 extremes
{
  for (int i=0;i<256;i++)
  {
    unsigned r,g,b;
    if (mode==1) { r=i; g=(i*7)&255; b=(i*13)&255; }
    else if (mode==2) { r=st_range(2)*255; g=st_range(2)*255; b=st_range(2)*255; }
    else { r=st_range(256); g=st_range(256); b=st_range(256); }
    p->set(i,r,g,b);
  }
}

ST_TEST(gamma_table)
{
  lisp_init(0xf000,0x400000);            // symbols: darkest_gray lives in the lisp symbol table
  palette *p=new palette(256);
  for (long dg=-3;dg<=131;dg++)          // gamma_correct clamps to 1..128
  {
    for (int round=0;round<4;round++)
    {
      // gamma_correct restores old_pal (if set) as its input and deletes the palette it is given
      palette *in=old_pal ? old_pal : p;
      fill(in, round==0 ? 1 : round==1 ? 2 : 0);
      set_darkest(dg);
      gamma_correct(p,0);
      st_out("dg",(unsigned long)dg);
      st_bytes("gamma_pal",p->addr(),768);
      st_bytes("gamma_loaded",hl_palette,768);
    }
  }
  delete p;
  if (old_pal) delete old_pal;
  old_pal=NULL;
  lisp_uninit();
}

#endif
