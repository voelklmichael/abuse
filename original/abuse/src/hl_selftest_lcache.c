#ifdef HEADLESS
// lcache (lcache.c): block_size, write_level, load_block.
// Trees of lisp objects (numbers, characters, strings incl. empty, pointers, symbols, unknown
// types, nested and dotted lists, NULL cars) are written to an in-memory bFILE, hashed, loaded
// back and re-written. Symbol addresses differ between builds, so trees containing symbols only
// have their lengths and identity observed, never their bytes. Also crafted streams for load_block.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "lisp.hpp"
#include "specs.hpp"

long block_size(void *level);
void write_level(bFILE *fp, void *level);
void *load_block(bFILE *fp);

#define LC_CAP 16384

// In-memory, unbuffered bFILE (reads/writes go straight to unbuffered_*; no disk I/O).
class lc_mem_file : public bFILE
{
public:
  unsigned char data[LC_CAP];
  int len, pos;
  lc_mem_file() { len = 0; pos = 0; }
  int allow_read_buffering() { return 0; }
  int allow_write_buffering() { return 0; }
  int open_failure() { return 0; }
  int unbuffered_read(void *buf, size_t count)
  {
    int n = len - pos;
    if (n > (int)count) n = (int)count;
    if (n < 0) n = 0;
    memcpy(buf, data + pos, n);
    pos += n;
    return n;
  }
  int unbuffered_write(void *buf, size_t count)
  {
    if (len + (int)count > LC_CAP) count = LC_CAP - len;
    memcpy(data + len, buf, count);
    len += count;
    return count;
  }
  int unbuffered_tell() { return pos; }
  int unbuffered_seek(long offset, int whence) { pos = offset; return 0; }
  int file_size() { return len; }
};

static long lc_syms[6][4];     // fake symbol objects: only their type word matters
static long lc_unk[2][4];      // unknown type (L_OBJECT_VAR): writes only the type byte
static char lc_str[256];

static void *lc_leaf(int sym)
{
  int k = st_range(8);
  if (k == 0) return new_lisp_number((long)(int)st_rand());
  if (k == 1) return new_lisp_character((unsigned short)st_rand());
  if (k == 2)
  {
    int n = st_range(60), i;
    for (i = 0; i < n; i++) lc_str[i] = 'a' + st_range(26);
    lc_str[n] = 0;
    return new_lisp_string(lc_str);
  }
  if (k == 3) return new_lisp_pointer((void *)lc_str);
  if (k == 4) return sym ? (void *)&lc_syms[st_range(6)][0] : NULL;
  if (k == 5) return (void *)&lc_unk[st_range(2)][0];
  if (k == 6)
  {
    static const long edge[] = {0, 1, -1, 2147483647L, -2147483647L - 1, 256, -256, 65535};
    return new_lisp_number(edge[st_range(8)]);
  }
  return new_lisp_character((unsigned short)(st_range(2) ? 0xffff : 0));
}

static void *lc_gen(int depth, int sym)
{
  int k;
  if (depth <= 0) return lc_leaf(sym);
  k = st_range(10);
  if (k < 4) return lc_leaf(sym);
  if (k == 4) return NULL;
  {
    // list of n elements, optionally dotted (tail is a non-cons, non-NULL object)
    int n = st_range(12), i;
    void *elem[12];
    void *tail = NULL;
    cons_cell *head = NULL, *last = NULL;
    for (i = 0; i < n; i++) elem[i] = (st_range(5) == 0) ? NULL : lc_gen(depth - 1, sym);
    if (n > 0 && st_range(4) == 0)
    {
      do tail = lc_leaf(sym); while (tail == NULL || *(long *)tail == L_CONS_CELL);
    }
    if (n == 0) return tail ? tail : NULL;
    for (i = 0; i < n; i++)
    {
      cons_cell *c = new_cons_cell();
      c->car = elem[i];
      c->cdr = NULL;
      if (!head) head = c; else last->cdr = c;
      last = c;
    }
    if (tail) last->cdr = tail;
    return head;
  }
}

static void lc_craft_bytes(lc_mem_file *f, const unsigned char *b, int n)
{
  memcpy(f->data, b, n);
  f->len = n;
  f->pos = 0;
}

void lisp_uninit();
ST_TEST(lcache)
{
  lisp_init(0xf000, 0x400000);                 // lisp allocator (game.c does this at startup)
  for (int i = 0; i < 6; i++) lc_syms[i][0] = L_SYMBOL;
  for (int i = 0; i < 2; i++) lc_unk[i][0] = 12;     // L_OBJECT_VAR, not handled by write_level/load_block

  for (int iter = 0; iter < 1500; iter++)
  {
    int sym = st_range(3) == 0 ? 0 : 1;     // ~2/3 of trees contain symbols
    int depth = 1 + st_range(4);
    void *obj;
    lc_mem_file w, r, w2;
    void *back;

    if (st_range(16) == 0) obj = NULL;     // explicit NULL root
    else obj = lc_gen(depth, sym);

    st_out("lcache.sym", sym);
    st_out("lcache.block_size", (unsigned long)(unsigned)block_size(obj));
    write_level(&w, obj);
    st_out("lcache.wlen", (unsigned long)(unsigned)w.len);
    if (!sym) st_bytes("lcache.bytes", w.data, w.len);

    lc_craft_bytes(&r, w.data, w.len);
    back = load_block(&r);
    st_out("lcache.rpos", (unsigned long)(unsigned)r.pos);
    if (sym)
    {
      st_out("lcache.same_root", (unsigned long)(back == obj));
    }
    else
    {
      write_level(&w2, back);
      st_out("lcache.rt_len", (unsigned long)(unsigned)w2.len);
      st_out("lcache.rt_same", (unsigned long)(w2.len == w.len && memcmp(w2.data, w.data, w.len) == 0));
      st_bytes("lcache.rt", w2.data, w2.len);
      st_out("lcache.rt_block_size", (unsigned long)(unsigned)block_size(back));
    }
  }

  // crafted streams: symbol word (value observed, it is a constant), pointer/unknown/zero type bytes
  // (load returns NULL after consuming the type byte), empty cons (count 0 -> NULL), and a -1 dotted
  // list: tail number 42, car = cons(count 1) of NULL. Heap pointers are only observed as NULL/non-NULL.
  {
    static const unsigned char s_sym[5] = {3, 0x78, 0x56, 0x34, 0x12};
    static const unsigned char s_ptr[1] = {11};
    static const unsigned char s_bad[1] = {12};
    static const unsigned char s_zero[1] = {0};
    static const unsigned char s_nil[5] = {1, 0, 0, 0, 0};
    static const unsigned char s_dot[20] = {1, 0xff, 0xff, 0xff, 0xff, 2, 0x2a, 0, 0, 0,
                                            1, 1, 0, 0, 0, 1, 0, 0, 0, 0};
    static const unsigned char *cases[6] = {s_sym, s_ptr, s_bad, s_zero, s_nil, s_dot};
    static const int sizes[6] = {5, 1, 1, 1, 5, 20};
    int c;
    for (c = 0; c < 6; c++)
    {
      lc_mem_file r;
      void *back;
      lc_craft_bytes(&r, cases[c], sizes[c]);
      back = load_block(&r);
      st_out("lcache.craft.rpos", (unsigned long)(unsigned)r.pos);
      st_out("lcache.craft.isnull", (unsigned long)(back == NULL));
      if (c == 0) st_out("lcache.craft.sym", (unsigned long)(unsigned)back);
    }
  }
  st_out("lcache.done", 1);
  lisp_uninit();   // free lisp spaces so later groups can lisp_init again
}
#endif
