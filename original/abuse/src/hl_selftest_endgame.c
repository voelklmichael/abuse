#ifdef HEADLESS
// endgame (endgame.c): the two pure helpers of the ending sequence, make_mask_lines and scan_map, through
// their C++ names. Not driven: show_end2, share_end and show_end (they spin on wall-clock time and wait for
// the event queue, so a selftest cannot run them deterministically).
// Fixtures: random mask images whose every row has at least one nonzero pixel (make_mask_lines scans for the
// first nonzero pixel of a row, so an all-zero row is not a valid input); random palette-index images im1/im2
// 320 wide (the offsets stay below twice the width); a random 32^3 color table; a random 64 KiB light table (the
// game's table is 16 KiB but scan_map's index reaches 40 KiB, so the test must not read past its buffer); random
// paddr entries; a screen with a dirty-rectangle descriptor, prefilled with random pixels.
// Observed: each mask_line (x, size, remap and light contents, FNV hash), the screen after scan_map (FNV hash),
// and the dirty rectangles add_dirty leaves on the screen. Plus an exhaustive sweep of make_mask_lines over
// run lengths 1..40 and map widths 8..256 (step 8): the remap is x87-vs-SSE sensitive (sqrt, then truncation).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "image.hpp"
#include "linked.hpp"
#define class struct      // color_filter: its color_table member is private
#include "filter.hpp"
#undef class

extern color_filter *color_table;      // loader2.hpp
extern unsigned char *white_light;     // light.hpp
void *jmalloc(long size, char *name);  // jmalloc.hpp
void jfree(void *p);

struct mask_line     // endgame.c:24
{
  int x,size;
  unsigned short *remap;
  unsigned char *light;
};
mask_line *make_mask_lines(image *mask, int map_width);
void scan_map(image *screen, int sx, int sy, image *im1, image *im2, int fade256, long *paddr, mask_line *p,
	      int mask_height, int xoff, int coff);

#define EG_SW 320
#define EG_SH 200
#define EG_IH 16

static void eg_free(mask_line *p, int h)
{
  for (int y=0;y<h;y++) { jfree(p[y].remap); jfree(p[y].light); }
  jfree(p);
}

static void eg_mask_obs(const char *tag, mask_line *p, int h)
{
  for (int y=0;y<h;y++)
  {
    st_out("eg.mask.x",(unsigned long)p[y].x);
    st_out("eg.mask.size",(unsigned long)p[y].size);
    st_bytes(tag,p[y].remap,p[y].size*2);
    st_bytes(tag,p[y].light,p[y].size);
  }
}

ST_TEST(endgame)
{
  // the color table and the light table are the test's own; the C++ globals are restored at the end
  color_filter *old_ct=color_table;
  unsigned char *old_wl=white_light;
  unsigned char *ct=(unsigned char *)malloc(32*32*32);
  for (int i=0;i<32*32*32;i++) ct[i]=st_range(256);
  color_filter *cf=(color_filter *)calloc(1,sizeof(color_filter));
  cf->color_table=ct;
  color_table=cf;
  unsigned char *wl=(unsigned char *)malloc(65536);
  for (int i=0;i<65536;i++) wl[i]=st_range(256);
  white_light=wl;

  // exhaustive: one all-nonzero row of length s, map widths 8..256 (the sqrt/truncation edge cases)
  for (int s=1;s<=40;s++)
    for (int mw=8;mw<=256;mw+=8)
    {
      image *m=new image((short)s,(short)1);
      for (int x=0;x<s;x++) m->putpixel((short)x,0,(char)(1+x%255));
      mask_line *p=make_mask_lines(m,mw);
      eg_mask_obs("eg.sweep",p,1);
      eg_free(p,1);
      delete m;
    }

  // seeded random rounds: masks of 1..12 rows, random screen offsets, fades, xoff/coff
  for (int round=0;round<200;round++)
  {
    int mw=8+st_range(248);
    int mh=1+st_range(12);
    int mwid=2+st_range(60);
    image *mask=new image((short)mwid,(short)mh);
    for (int y=0;y<mh;y++)
    {
      int keep=st_range(mwid);     // one nonzero pixel per row at least
      for (int x=0;x<mwid;x++)
        mask->scan_line(y)[x]=(x==keep || st_range(3)==0) ? (unsigned char)(1+st_range(255)) : 0;
    }
    mask_line *p=make_mask_lines(mask,mw);
    eg_mask_obs("eg.mask.remap",p,mh);

    image *im1=new image((short)320,(short)EG_IH);
    image *im2=new image((short)320,(short)EG_IH);
    for (int y=0;y<EG_IH;y++)
      for (int x=0;x<320;x++)
      {
        im1->scan_line(y)[x]=(unsigned char)st_range(256);
        im2->scan_line(y)[x]=(unsigned char)st_range(256);
      }
    long paddr[256];
    for (int i=0;i<256;i++)
      paddr[i]=((long)st_range(256)<<16)|((long)st_range(256)<<8)|(long)st_range(256);

    image *scr=new image((short)EG_SW,(short)EG_SH,NULL,2);   // descriptor 2: keeps dirty rectangles
    for (int y=0;y<EG_SH;y++)
      for (int x=0;x<EG_SW;x++)
        scr->scan_line(y)[x]=(unsigned char)st_range(256);

    int sx=st_range(40), sy=st_range(EG_SH-mh);
    int fade=st_range(257), xoff=st_range(320), coff=st_range(320);
    scan_map(scr,sx,sy,im1,im2,fade,paddr,p,mh,xoff,coff);
    st_bytes("eg.screen",scr->scan_line(0),EG_SW*EG_SH);

    linked_node *n=scr->special->dirties.first();
    st_out("eg.dirty.n",(unsigned long)scr->special->dirties.number_nodes());
    for (int k=0;n && k<64;k++,n=n->next())
    {
      dirty_rect *d=(dirty_rect *)n;
      st_out("eg.dirty.x1",(unsigned long)d->dx1);
      st_out("eg.dirty.y1",(unsigned long)d->dy1);
      st_out("eg.dirty.x2",(unsigned long)d->dx2);
      st_out("eg.dirty.y2",(unsigned long)d->dy2);
    }

    eg_free(p,mh);
    delete scr; delete im1; delete im2; delete mask;
  }

  color_table=old_ct;
  white_light=old_wl;
  free(ct);
  free(cf);
  free(wl);
}
#endif
