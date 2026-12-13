#ifdef HEADLESS
// fnt6x13 (abuse/src/fnt6x13.c): the data-only table fnt6x13[192*104] (the big font, loaded by setup.c
// and loader2.c). There are no functions; the observations are the full-table FNV hash, a position-weighted
// checksum (catches reordering), the hash of each of the 104 rows, the bytes at the edges, and 300 seeded
// random slices. The test only reads the table.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"

extern unsigned char fnt6x13[192*104];

ST_TEST(fnt6x13)
{
  unsigned i, k;
  unsigned long sum=0;
  unsigned n=192*104;
  st_seed(0x6613);
  st_bytes("fnt6x13.all", fnt6x13, n);
  for (i=0;i<n;i++) sum+=(unsigned long)(i+1)*fnt6x13[i];
  st_out("fnt6x13.wsum", sum&0xffffffffUL);
  for (i=0;i<104;i++) st_bytes("fnt6x13.row", fnt6x13+192*i, 192);
  st_out("fnt6x13.first", fnt6x13[0]);
  st_out("fnt6x13.last", fnt6x13[n-1]);
  st_out("fnt6x13.prev_last", fnt6x13[n-2]);
  for (k=0;k<300;k++)
  {
    unsigned off=st_range(n);
    unsigned len=1+st_range(n-off);
    st_bytes("fnt6x13.slice", fnt6x13+off, len);
    st_out("fnt6x13.at", fnt6x13[st_range(n)]);
  }
}
#endif
