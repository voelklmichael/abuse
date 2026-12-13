#ifdef HEADLESS
// GIF LZW decoder (imlib/decoder.c): differential test of decode_gif_data, get_byte, init_exp and
// get_next_code. Inputs: (1) valid LZW streams from an own encoder that synchronises the code width
// with the decoder's own slot model (clears, dictionary-full clears, all widths up to 12 bits);
// (2) truncated valid streams (EOF in the main loop); (3) bad code-size bytes and empty streams;
// (4) random byte streams for get_byte and get_next_code, with random decoder state.
// NOT tested through decode_gif_data: random (non-LZW) code streams. They produce codes above the
// current slot (bad codes), which set oc to an out-of-range code; later prefix links then loop and the
// C++ overflows its 4096-byte stack into the decoder globals (crash in the C++ baseline; see report).
// Observed: return values, bad_code_count increments, the decoded image bytes (hashed), and the
// decoder globals. Every global the group touches is saved on entry and restored on exit.
// Images are at least 2 pixels wide: the C++ decoder runs past the last row for width 1 (see report).
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "image.hpp"

// decoder.c (C++ linkage: mangled names come from the declarations)
short init_exp(short size);
short get_next_code();
short int get_byte();
short decode_gif_data(image *im, FILE *fp);
extern int bad_code_count;
extern FILE *ufp;
extern short curr_size, clear, ending, newcodes, top_slot, slot, navail_bytes, nbits_left;
extern unsigned char b1, byte_buff[257], *pbytes;
extern unsigned char stack[4096], suffix[4096];
extern unsigned short prefix[4096];

static struct
{
  int bcc;
  FILE *uf;
  short sc[6];
  short nav, nbl;
  unsigned char b1;
  unsigned char bb[257];
  unsigned char *pb;
  unsigned char st[4096], sf[4096];
  unsigned short pf[4096];
} dec_saved;

static void dec_save(void)
{
  dec_saved.bcc = bad_code_count;
  dec_saved.uf = ufp;
  dec_saved.sc[0] = curr_size; dec_saved.sc[1] = clear; dec_saved.sc[2] = ending;
  dec_saved.sc[3] = newcodes; dec_saved.sc[4] = top_slot; dec_saved.sc[5] = slot;
  dec_saved.nav = navail_bytes; dec_saved.nbl = nbits_left;
  dec_saved.b1 = b1;
  memcpy(dec_saved.bb, byte_buff, sizeof(byte_buff));
  dec_saved.pb = pbytes;
  memcpy(dec_saved.st, stack, sizeof(stack));
  memcpy(dec_saved.sf, suffix, sizeof(suffix));
  memcpy(dec_saved.pf, prefix, sizeof(prefix));
}

static void dec_restore(void)
{
  bad_code_count = dec_saved.bcc;
  ufp = dec_saved.uf;
  curr_size = dec_saved.sc[0]; clear = dec_saved.sc[1]; ending = dec_saved.sc[2];
  newcodes = dec_saved.sc[3]; top_slot = dec_saved.sc[4]; slot = dec_saved.sc[5];
  navail_bytes = dec_saved.nav; nbits_left = dec_saved.nbl;
  b1 = dec_saved.b1;
  memcpy(byte_buff, dec_saved.bb, sizeof(byte_buff));
  pbytes = dec_saved.pb;
  memcpy(stack, dec_saved.st, sizeof(stack));
  memcpy(suffix, dec_saved.sf, sizeof(suffix));
  memcpy(prefix, dec_saved.pf, sizeof(prefix));
}

static unsigned dec_h;
static void dh(unsigned v) { dec_h = (dec_h ^ v) * 16777619u; }
static void dh_reset(void) { dec_h = 2166136261u; }

static unsigned char dec_in[400000];
// A FILE over a copy of p (n bytes). n==0 gives an immediately-empty stream.
static FILE *dec_open(const unsigned char *p, int n)
{
  FILE *f;
  memcpy(dec_in, p, n);
  f = fmemopen(dec_in, n ? n : 1, "rb");
  if (!n) fgetc(f);
  return f;
}

// ---- LZW encoder whose code widths follow the decoder's slot model (decoder.c:261-363) ----
static unsigned char enc_out[400000];
static int enc_n, enc_acc, enc_nacc;
static int E_s, E_clear, E_end, E_newc, E_curr, E_top, E_j;
static unsigned E_gen;
static int ht_key[16384], ht_val[16384];
static unsigned ht_gen[16384];

static void enc_put(int code, int width)
{
  enc_acc |= code << enc_nacc;
  enc_nacc += width;
  while (enc_nacc >= 8)
  {
    enc_out[enc_n++] = enc_acc & 255;
    enc_acc >>= 8;
    enc_nacc -= 8;
  }
}
static int ht_find(int key)
{
  unsigned h = ((unsigned)key * 2654435761u) >> 18;
  while (ht_gen[h] == E_gen)
  {
    if (ht_key[h] == key) return ht_val[h];
    h = (h + 1) & 16383;
  }
  return -1;
}
static void ht_add(int key, int val)
{
  unsigned h = ((unsigned)key * 2654435761u) >> 18;
  while (ht_gen[h] == E_gen) h = (h + 1) & 16383;
  ht_gen[h] = E_gen; ht_key[h] = key; ht_val[h] = val;
}
static void enc_reset(void)
{
  E_gen++;
  E_curr = E_s + 1;
  E_top = 1 << E_curr;
  E_j = 0;
}
static void enc_clear(void)
{
  enc_put(E_clear, E_curr);
  enc_reset();
}
// Emits one code; the decoder adds an entry for every code after the first one following a clear.
static void enc_emit(int code, int pix, int doadd)
{
  enc_put(code, E_curr);
  E_j++;
  if (E_j >= 2)
  {
    int slot_after = E_newc + E_j - 1;
    if (slot_after >= E_top && E_curr < 12) { E_top <<= 1; E_curr++; }
  }
  if (doadd && E_newc + E_j - 1 <= 4095) ht_add(code * 256 + pix, E_newc + E_j - 1);
}
// px[0..n) are pixel values below 1<<s (n may be 0). midclear: per-mille chance of a clear between codes.
static void enc_stream(const unsigned char *px, int n, int s, int midclear)
{
  int i, w, c, f;
  E_s = s; E_clear = 1 << s; E_end = E_clear + 1; E_newc = E_end + 1;
  enc_n = enc_acc = enc_nacc = 0;
  enc_reset();
  enc_clear();
  if (n == 0)
  {
    enc_put(E_end, E_curr);
  }
  else
  {
    w = px[0];
    for (i = 1; i < n; i++)
    {
      c = px[i];
      f = ht_find(w * 256 + c);
      if (f >= 0) { w = f; continue; }
      enc_emit(w, c, 1);
      w = c;
      if (E_newc + E_j > 4094) enc_clear();
      else if (midclear && (int)st_range(1000) < midclear) enc_clear();
    }
    enc_emit(w, -1, 0);
    enc_put(E_end, E_curr);
  }
  if (enc_nacc) { enc_out[enc_n++] = enc_acc & 255; enc_acc = 0; enc_nacc = 0; }
}

// Wraps the code bytes into GIF data sub-blocks; zb: per-100 chance of an inserted 0-length block.
static unsigned char blk_out[500000];
static int build_blocks(int s, const unsigned char *data, int dn, int zb)
{
  int k = 0, p = 0, l;
  blk_out[k++] = (unsigned char)s;
  while (p < dn)
  {
    l = 1 + (int)st_range(255);
    if (l > dn - p) l = dn - p;
    blk_out[k++] = (unsigned char)l;
    memcpy(blk_out + k, data + p, l);
    k += l; p += l;
    if (zb && (int)st_range(100) < zb) blk_out[k++] = 0;
  }
  blk_out[k++] = 0;
  return k;
}

static unsigned char px_buf[40000];


// Decodes one stream into a fresh WxH image; byte_buff is set to a known pattern first (stale reads).
static short dec_run(FILE *f, int W, int H, int *bad_delta)
{
  image *im;
  short r;
  int i, bcc0;
  for (i = 0; i < 257; i++) byte_buff[i] = (unsigned char)(i * 37 + 11);
  im = new image((short)W, (short)H);
  memset(im->scan_line(0), 0x5a, W * H);
  bcc0 = bad_code_count;
  r = decode_gif_data(im, f);
  *bad_delta = bad_code_count - bcc0;
  fclose(f);
  dh_reset();
  dh((unsigned short)r);
  dh((unsigned)*bad_delta);
  dh((unsigned short)curr_size); dh((unsigned short)top_slot); dh((unsigned short)slot);
  dh((unsigned short)navail_bytes); dh((unsigned short)nbits_left);
  st_out("decoder.run", dec_h);
  st_bytes("decoder.image", im->scan_line(0), W * H);
  st_out("decoder.bad", (unsigned long)*bad_delta);
  st_out("decoder.ret", (unsigned short)r);
  delete im;
  return r;
}

ST_TEST(decoder)
{
  int it, k, i, s, n, W, H, alpha, mode, midclear, len, bd, bn;
  unsigned char tmp[1200];

  dec_save();
  ufp = NULL;

  // ---- init_exp: every size, with random previous state ----
  for (it = 0; it < 2000; it++)
  {
    short rr;
    s = (int)st_range(12);
    curr_size = (short)st_range(65536); clear = (short)st_range(65536);
    navail_bytes = (short)st_range(65536); nbits_left = (short)st_range(65536);
    top_slot = (short)st_range(65536); slot = (short)st_range(65536);
    rr = init_exp((short)s);
    dh_reset();
    dh((unsigned short)rr);
    dh((unsigned short)curr_size); dh((unsigned short)top_slot); dh((unsigned short)clear);
    dh((unsigned short)ending); dh((unsigned short)newcodes); dh((unsigned short)slot);
    dh((unsigned short)navail_bytes); dh((unsigned short)nbits_left);
    st_out("decoder.init", dec_h);
  }

  // ---- get_byte: random streams, read past the end ----
  for (it = 0; it < 300; it++)
  {
    FILE *f;
    len = (int)st_range(64);
    for (i = 0; i < len; i++) tmp[i] = (unsigned char)st_rand();
    f = dec_open(tmp, len);
    ufp = f;
    dh_reset();
    for (k = 0; k < len + 3; k++) dh((unsigned short)get_byte());
    fclose(f);
    ufp = NULL;
    st_out("decoder.getbyte", dec_h);
  }

  // ---- get_next_code: random streams and random decoder state ----
  for (it = 0; it < 1500; it++)
  {
    FILE *f;
    s = 2 + (int)st_range(8);
    len = (int)st_range(300);
    for (i = 0; i < len; i++) tmp[i] = (unsigned char)st_rand();
    f = dec_open(tmp, len);
    ufp = f;
    for (i = 0; i < 257; i++) byte_buff[i] = (unsigned char)(i * 73 + it);
    init_exp((short)s);
    if (st_range(2)) curr_size = (short)(1 + st_range(12));
    nbits_left = (short)st_range(8);
    navail_bytes = (short)((int)st_range(8) - 2);
    pbytes = byte_buff;
    dh_reset();
    for (k = 0; k < 60; k++)
    {
      short c = get_next_code();
      dh((unsigned short)c);
      dh((unsigned short)curr_size); dh((unsigned short)nbits_left);
      dh((unsigned short)navail_bytes); dh((unsigned)(pbytes - byte_buff));
    }
    for (i = 0; i < 257; i++) dh(byte_buff[i]);
    fclose(f);
    ufp = NULL;
    st_out("decoder.getnext", dec_h);
  }

  // ---- decode_gif_data: valid LZW streams, clears, dictionary-full resets, all widths ----
  for (it = 0; it < 700; it++)
  {
    if (it % 50 == 49) { W = 2 + (int)st_range(39); H = 100 + (int)st_range(600); }
    else { W = 2 + (int)st_range(39); H = 1 + (int)st_range(30); }
    n = W * H;
    s = 2 + (int)st_range(8);
    alpha = 1 + (int)st_range((1 << s) < 256 ? (1 << s) : 256);
    mode = (int)st_range(4);
    midclear = (int)st_range(3) == 0 ? 0 : (int)st_range(2) ? 3 : 30;
    if (mode == 0)
      for (i = 0; i < n; i++) px_buf[i] = (unsigned char)st_range(alpha);
    else if (mode == 1)
    {
      for (i = 0; i < n;)
      {
        int v = (int)st_range(alpha), rl = 1 + (int)st_range(40);
        for (k = 0; k < rl && i < n; k++) px_buf[i++] = (unsigned char)v;
      }
    }
    else if (mode == 2)
    {
      int per = 1 + (int)st_range(7);
      for (i = 0; i < n; i++) px_buf[i] = (unsigned char)((i % per) % alpha);
    }
    else
      for (i = 0; i < n; i++) px_buf[i] = 0;
    enc_stream(px_buf, n, s, midclear);
    bn = build_blocks(s, enc_out, enc_n, 0);   /* no inserted 0-blocks: the stream stays aligned */
    dec_run(dec_open(blk_out, bn), W, H, &bd);
  }

  // ---- empty and clear-only streams ----
  for (s = 2; s <= 9; s++)
  {
    enc_stream(px_buf, 0, s, 0);
    bn = build_blocks(s, enc_out, enc_n, 0);
    dec_run(dec_open(blk_out, bn), 2, 3, &bd);
    enc_stream(px_buf, 1, s, 0);
    bn = build_blocks(s, enc_out, enc_n, 0);
    dec_run(dec_open(blk_out, bn), 2, 1, &bd);
    enc_stream(px_buf, 1, s, 0);
    bn = build_blocks(s, enc_out, enc_n, 0);
    dec_run(dec_open(blk_out, bn), 5, 4, &bd);
  }

  // ---- truncated valid streams (EOF in the main loop returns 0). Only without clears and from byte 4 on:
  // a read error inside the clear sequence stores -1 into oc and the C++ indexes suffix[] with it.
  for (it = 0; it < 200; it++)
  {
    int cut;
    W = 2 + (int)st_range(39);
    H = 1 + (int)st_range(12);
    n = W * H;
    s = 2 + (int)st_range(8);
    for (i = 0; i < n; i++) px_buf[i] = (unsigned char)st_range(s < 8 ? (1 << s) : 256);
    enc_stream(px_buf, n, s, 0);
    bn = build_blocks(s, enc_out, enc_n, 0);
    cut = bn > 5 ? 4 + (int)st_range((unsigned)(bn - 4)) : bn;
    dec_run(dec_open(blk_out, cut), W, H, &bd);
  }

  // ---- bad code size bytes and streams that end before the size byte ----
  for (it = 0; it < 80; it++)
  {
    int sz = it < 40 ? it : (int)st_range(256);
    if (sz >= 2 && sz <= 9) sz = 10 + (sz & 1);
    blk_out[0] = (unsigned char)sz;
    for (i = 1; i < 300; i++) blk_out[i] = (unsigned char)st_rand();
    dec_run(dec_open(blk_out, 300), 6, 5, &bd);
  }
  dec_run(dec_open(blk_out, 0), 4, 4, &bd);

  // ---- big valid streams: 12-bit codes, dictionary-full clears ----
  for (it = 0; it < 6; it++)
  {
    W = 2 + (int)st_range(39);
    H = 400 + (int)st_range(200);
    n = W * H;
    for (i = 0; i < n; i++) px_buf[i] = (unsigned char)((st_range(5) == 0) ? st_range(256) : (i / 7) & 3);
    enc_stream(px_buf, n, 8, 0);
    bn = build_blocks(8, enc_out, enc_n, 0);
    dec_run(dec_open(blk_out, bn), W, H, &bd);
  }

  dec_restore();
  st_out("decoder.done", 1);
}
#endif
