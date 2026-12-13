#ifdef HEADLESS
// smallfnt (abuse/src/smallfnt.c): the data-only table small_font[192*48]. There are no functions; the
// observations are the full-table FNV hash, a position-weighted checksum (catches reordering), the hash of
// each of the 48 rows, the bytes at the edges, and 300 seeded random slices. The test only reads the table.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"

extern unsigned char small_font[192*48];

ST_TEST(smallfnt)
{
  unsigned i, k;
  unsigned long sum=0;
  unsigned n=192*48;
  st_seed(0x5f17);
  st_bytes("smallfnt.all", small_font, n);
  for (i=0;i<n;i++) sum+=(unsigned long)(i+1)*small_font[i];
  st_out("smallfnt.wsum", sum&0xffffffffUL);
  for (i=0;i<48;i++) st_bytes("smallfnt.row", small_font+192*i, 192);
  st_out("smallfnt.first", small_font[0]);
  st_out("smallfnt.last", small_font[n-1]);
  st_out("smallfnt.penult", small_font[n-2]);
  for (k=0;k<300;k++)
  {
    unsigned off=st_range(n);
    unsigned len=1+st_range(n-off);
    st_bytes("smallfnt.slice", small_font+off, len);
    st_out("smallfnt.at", small_font[st_range(n)]);
  }
}
#endif
