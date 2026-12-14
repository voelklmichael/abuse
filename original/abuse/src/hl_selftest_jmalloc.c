// Differential test of imlib/jmalloc.c (port: abuse-rs/src/ports/jmalloc.rs).
// Private part: class block_manager methods on malloc'd arenas (no global state touched).
// Global part: the real jmalloc/jfree/jrealloc/mem_report/... with bmanage[0] swapped for a private 1 MB arena
// (bmanage, bmanage_total, alloc_space and jmalloc_max_size are saved and restored). Sizes and live bytes are
// bounded so the arena never runs out (free_up_memory() would exit the process).
// Observed: return values, node/list state through the public API, byte contents (pattern checked), checksums,
// and the report text (hex addresses masked). Never printed: pointers, uninitialised bytes. Not used: jmalloc(0)
// after init (leaves a small block; the test would then depend on the uninitialised inspect() bit), inspect()
// on managers with small blocks, jmalloc_init's exit(0) path, the bad-pointer NULL-deref of pointer_size (guarded).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include "hl_selftest.hpp"
#include "jmalloc.hpp"

// mirror of imlib/jmalloc.c (the class is defined there only; same names so the ODR matches)
struct memory_node { long size; memory_node *next; };
struct small_block { unsigned long size; unsigned long alloc_list; small_block *next; };
class block_manager
{
  public :
  long block_size;
  small_block *sblocks[128];
  small_block *cblocks[128];
  void *addr;
  memory_node *sfirst,*slast,*cfirst;
  unsigned char block_type;
  void init(void *block, long Block_size, unsigned char type);
  void *static_alloc(long size, char *name);
  void *cache_alloc(long size, char *name);
  void static_free(void *ptr);
  void cache_free(void *ptr);
  long available();
  long allocated();
  long pointer_size(void *ptr);
  void report(FILE *fp);
  void inspect();
  int valid_static_ptr(void *ptr);
  int valid_cache_ptr(void *ptr);
};
extern block_manager bmanage[5];
extern int bmanage_total;
extern void *jmalloc(long size, char *what_for);   // (from jmalloc.hpp)
void *operator new(size_t size);
void operator delete(void *ptr);
long small_ptr_size(void *ptr);
int valid_ptr(void *ptr);
void inspect_memory();
void dmem_report();
void jmem_cleanup(int ret, void *arg);
void small_static_allocation_summary(int &total, int *&static_list, int *&cache_list);
extern int jmalloc_max_size;
extern int jmalloc_min_low_size;
extern char *not_enough_total_memory_message;
extern char *not_enough_low_memory_message;

#define JMT_BIG 128

static unsigned long jmt_chk;
static void jmt_mix(unsigned long v) { jmt_chk = jmt_chk*1000003UL + v + 7UL; }

// mask the hexadecimal addresses printed by %p, then hash the text
static char jmt_masked[1<<17];
static void jmt_text_hash(const char *name, const char *buf, size_t n)
{
  size_t m=0;
  for (size_t i=0;i<n && m+2<sizeof jmt_masked;)
  {
    if (buf[i]=='0' && i+1<n && buf[i+1]=='x')
    {
      jmt_masked[m++]='P'; i+=2;
      while (i<n && isxdigit((unsigned char)buf[i])) i++;
    }
    else jmt_masked[m++]=buf[i++];
  }
  st_bytes(name, jmt_masked, m);
}

static void jmt_report_manager(const char *name, block_manager *m)
{
  char *mbuf=NULL; size_t mlen=0;
  FILE *f=open_memstream(&mbuf,&mlen);
  m->report(f);
  fclose(f);
  jmt_text_hash(name, mbuf, mlen);
  free(mbuf);
}

// request sizes: multiples of 4 in 4..600 (the private part calls the manager directly, so 0 and
// non-multiples are not used: a zero-size small block is never freed by C++ (bad pointer) and leaks)
static long jmt_size4(void) { return 4L*(1+(long)st_range(150)); }

static void jmt_fill(unsigned char *p, long n, unsigned seed)
{
  for (long i=0;i<n;i++) p[i]=(unsigned char)(seed + (unsigned)i*13u);
}
static long jmt_mismatch(const unsigned char *p, long n, unsigned seed)
{
  long bad=0;
  for (long i=0;i<n;i++) if (p[i]!=(unsigned char)(seed + (unsigned)i*13u)) bad++;
  return bad;
}

// `big` = the rounded size takes the big-block path (the list node sits in front of the data)
static int jmt_big(long rounded) { return rounded >= JMT_BIG; }

// pointer_size() of a big block takes the memory_node branch only when the word before the block (its
// memory_node::next) is above the block. Otherwise it reads a small_block at that word: NULL crashes, and
// a node below the block gives a garbage size (jrealloc then copies that many bytes and crashes). The cache
// list is NOT address ordered (cache_alloc appends a node that can sit below the previous one), so this
// happens in ordinary cache use: a preserved C++ bug. The test does not call pointer_size/jrealloc on such
// blocks (it still calls them on every other block).
static int jmt_node_has_next(void *p)
{
  memory_node *next = ((memory_node *)((char *)p - sizeof(memory_node)))->next;
  return next != NULL && (char *)next > (char *)p;
}

// ---------------------------------------------------------------- private managers
static void jmt_private(void)
{
  unsigned long nnull=0, nops=0;
  for (int it=0; it<60; it++)
  {
    size_t arena_size = (size_t)4096 << st_range(6);     // 4 KB .. 128 KB
    char *arena = (char *)malloc(arena_size);
    memset(arena, 0, arena_size);
    block_manager m;
    m.init(arena, (long)arena_size, 0);
    struct { void *p; int kind; long sz; unsigned seed; } live[48];
    int nlive=0;
    jmt_chk = 0;
    for (int op=0; op<300; op++)
    {
      unsigned r = st_range(12);
      nops++;
      if (r < 5 || nlive==0)                              // allocate
      {
        if (nlive>=48) continue;
        long sz = jmt_size4();
        int kind = (int)st_range(2);
        void *p = kind==0 ? m.static_alloc(sz, (char *)"priv") : m.cache_alloc(sz, (char *)"priv");
        if (!p) { nnull++; jmt_mix(0x100); continue; }
        unsigned seed = st_range(256);
        jmt_fill((unsigned char *)p, sz, seed);
        live[nlive].p = p; live[nlive].kind = kind; live[nlive].sz = sz; live[nlive].seed = seed; nlive++;
        jmt_mix((unsigned long)sz * 3 + kind);
      }
      else if (r < 8)                                     // free a random live block
      {
        int k = (int)st_range(nlive);
        void *p = live[k].p;
        long sz = live[k].sz;
        if (live[k].kind==0) m.static_free(p); else m.cache_free(p);
        live[k] = live[--nlive];
        jmt_mix(0x200 + (unsigned long)sz);
      }
      else if (r < 9)                                     // pointer_size / valid_* on a live block
      {
        int k = (int)st_range(nlive);
        void *p = live[k].p;
        long rounded = (live[k].sz + 3) & ~3L;
        if (!jmt_big(rounded) || jmt_node_has_next(p))
          jmt_mix((unsigned long)(long)m.pointer_size(p));
        jmt_mix((unsigned long)m.valid_static_ptr(p));
        jmt_mix((unsigned long)m.valid_cache_ptr(p));
        jmt_mix((unsigned long)jmt_mismatch((unsigned char *)p, live[k].sz, live[k].seed));
      }
      else                                                // availability
      {
        jmt_mix((unsigned long)(long)m.available());
        jmt_mix((unsigned long)(long)m.allocated());
      }
    }
    // verify contents of everything still allocated, then free it all
    long bad = 0;
    for (int k=0;k<nlive;k++) bad += jmt_mismatch((unsigned char *)live[k].p, live[k].sz, live[k].seed);
    jmt_mix((unsigned long)bad);
    if (it & 1) jmt_report_manager("jmt.priv.report.live", &m);
    while (nlive > 0)
    {
      nlive--;
      if (live[nlive].kind==0) m.static_free(live[nlive].p); else m.cache_free(live[nlive].p);
    }
    jmt_mix((unsigned long)(long)m.available());
    jmt_mix((unsigned long)(long)m.allocated());
    // no small blocks remain after everything is freed (sizes are never 0), so inspect() reads no bit
    m.inspect();
    jmt_report_manager("jmt.priv.report.empty", &m);
    st_out("jmt.priv.iter_chk", jmt_chk);
    free(arena);
  }
  st_out("jmt.priv.null_results", nnull);
  st_out("jmt.priv.ops", nops);
}

// ---------------------------------------------------------------- global part
struct jmt_saved
{
  block_manager bm[5];
  int total;
  int space;
  int max_size;
};
static void jmt_save(jmt_saved *s)
{
  memcpy(s->bm, bmanage, sizeof bmanage);
  s->total = bmanage_total;
  s->space = alloc_space;
  s->max_size = jmalloc_max_size;
}
static void jmt_restore(const jmt_saved *s)
{
  memcpy(bmanage, s->bm, sizeof bmanage);
  bmanage_total = s->total;
  alloc_space = s->space;
  jmalloc_max_size = s->max_size;
}

#define JMT_GLIVE 40
#define JMT_GARENA (1<<20)

static void jmt_global(void)
{
  jmt_saved sv;
  jmt_save(&sv);
  char *arena = (char *)malloc(JMT_GARENA);
  memset(arena, 0, JMT_GARENA);
  bmanage[0].init(arena, JMT_GARENA, 0);
  bmanage_total = 1;
  alloc_space = 0;

  void *live[JMT_GLIVE];
  long lsz[JMT_GLIVE];
  unsigned lseed[JMT_GLIVE];
  int nl = 0;
  long livebytes = 0;
  unsigned long nspace_changes = 0, nbad = 0, nreallocs = 0, nallocs = 0;
  jmt_chk = 0;

  for (int op=0; op<900; op++)
  {
    unsigned r = st_range(12);
    if (r < 4 || nl == 0)                                  // jmalloc
    {
      if (nl >= JMT_GLIVE) continue;
      long sz = 1 + (long)st_range(512);
      if (livebytes + sz > 16384) continue;
      alloc_space = st_range(3)==0 ? 1 : 0;               // one in three goes to the cache heap
      void *p = jmalloc(sz, (char *)"global");
      alloc_space = 0;
      nallocs++;
      if (!p) { jmt_mix(0x300); continue; }
      unsigned seed = st_range(256);
      jmt_fill((unsigned char *)p, sz, seed);
      live[nl] = p; lsz[nl] = sz; lseed[nl] = seed; nl++;
      livebytes += sz;
      jmt_mix((unsigned long)sz);
    }
    else if (r < 6)                                        // jfree
    {
      int k = (int)st_range(nl);
      jfree(live[k]);
      livebytes -= lsz[k];
      live[k] = live[--nl];
      lsz[k] = lsz[nl];
      lseed[k] = lseed[nl];
      jmt_mix(0x400);
    }
    else if (r < 9)                                        // jrealloc
    {
      int k = (int)st_range(nl);
      long ns = 1 + (long)st_range(512);
      long rounded = (lsz[k] + 3) & ~3L;
      if (jmt_big(rounded) && !jmt_node_has_next(live[k])) continue;   // C++ dereferences NULL here
      if (livebytes - lsz[k] + ns > 16384) continue;
      long old = lsz[k];
      void *np = jrealloc(live[k], ns, (char *)"global");
      nreallocs++;
      jmt_mix((unsigned long)alloc_space);                 // C++: left at CACHE after a cache-heap realloc
      alloc_space = 0;
      if (!np) { jmt_mix(0x500); continue; }
      long keep = old < ns ? old : ns;
      long bad = jmt_mismatch((unsigned char *)np, keep, lseed[k]);
      nbad += bad;
      jmt_mix((unsigned long)bad);
      livebytes += ns - old;
      live[k] = np; lsz[k] = ns;
      // refill so that the next check sees the same pattern
      jmt_fill((unsigned char *)np, ns, lseed[k]);
      jmt_mix((unsigned long)ns);
    }
    else if (r < 10)                                       // jrealloc(NULL,n) / jrealloc(p,0)
    {
      if (st_range(2)==0)
      {
        void *p = jrealloc(NULL, 33, (char *)"null");
        jmt_mix(p != NULL);
        if (p) jfree(p);
      }
      else
      {
        // jrealloc(p,0) frees p and returns NULL
        if (nl >= JMT_GLIVE) continue;
        long sz = 1 + (long)st_range(300);
        if (livebytes + sz > 16384) continue;
        void *p = jmalloc(sz, (char *)"zero");
        if (!p) continue;
        jmt_fill((unsigned char *)p, sz, 5);
        void *z = jrealloc(p, 0, (char *)"zero");
        jmt_mix(z == NULL);
      }
    }
    else if (r < 11)                                       // pointer queries on live blocks
    {
      int k = (int)st_range(nl);
      jmt_mix((unsigned long)valid_ptr(live[k]));
      long rounded = (lsz[k] + 3) & ~3L;
      if (!jmt_big(rounded))
        jmt_mix((unsigned long)small_ptr_size(live[k]));
      if (!jmt_big(rounded) || jmt_node_has_next(live[k]))
        jmt_mix((unsigned long)(long)bmanage[0].pointer_size(live[k]));
    }
    else                                                   // accounting
    {
      jmt_mix((unsigned long)(long)j_available());
      jmt_mix((unsigned long)(long)j_allocated());
      jmt_mix((unsigned long)(long)bmanage[0].available());
    }
    if (alloc_space != 0) nspace_changes++;
    alloc_space = 0;
  }

  // small_static_allocation_summary over the blocks still alive
  {
    void *s1 = jmalloc(8, (char *)"sum a");
    void *s2 = jmalloc(40, (char *)"sum b");
    void *s3 = jmalloc(40, (char *)"sum c");
    int total = 0;
    int *slist = NULL, *clist = NULL;
    small_static_allocation_summary(total, slist, clist);
    st_out("jmt.sum.total", (unsigned long)total);
    for (int i=0;i<total;i++) jmt_mix((unsigned long)(long)slist[i] * 31 + (unsigned long)(long)clist[i]);
    jfree(slist);
    jfree(clist);
    jfree(s1); jfree(s2); jfree(s3);
  }

  // mem_report / dmem_report write their own files in the working directory: read them back, mask addresses
  mem_report("jmt_selftest.mem");
  {
    FILE *f = fopen("jmt_selftest.mem", "rb");
    static char text[1<<17];
    size_t n = f ? fread(text, 1, sizeof text, f) : 0;
    if (f) fclose(f);
    jmt_text_hash("jmt.global.mem_report", text, n);
    remove("jmt_selftest.mem");
  }
  dmem_report();
  {
    FILE *f = fopen("debug.mem", "rb");
    static char text[1<<17];
    size_t n = f ? fread(text, 1, sizeof text, f) : 0;
    if (f) fclose(f);
    jmt_text_hash("jmt.global.dmem_report", text, n);
    remove("debug.mem");
  }

  // the real jfree/valid_ptr path on pointers outside the arena
  {
    void *outside = malloc(40);
    jmt_mix((unsigned long)valid_ptr(outside));
    jmt_mix((unsigned long)(jrealloc(outside, 10, (char *)"outside") == NULL));  // bad pointer, returns NULL
    jfree(outside);                                        // not in any block: free()
  }

  // operator new / delete go through jmalloc
  {
    void *q = ::operator new(100);
    jmt_mix(q != NULL);
    ::operator delete(q);
  }

  // free the rest, then the inspect path on a manager without small blocks (the list only)
  for (int k=0;k<nl;k++) jfree(live[k]);
  inspect_memory();
  st_out("jmt.global.avail", (unsigned long)(long)j_available());
  st_out("jmt.global.alloc", (unsigned long)(long)j_allocated());
  st_out("jmt.global.space_changes", nspace_changes);
  st_out("jmt.global.allocs", nallocs);
  st_out("jmt.global.reallocs", nreallocs);
  st_out("jmt.global.bad_bytes", nbad);
  st_out("jmt.global.chk", jmt_chk);

  free(arena);
  jmt_restore(&sv);
}

// jmalloc_init / jmalloc_uninit / the pre-init (malloc) path, on a state with no managers
static void jmt_init_paths(void)
{
  jmt_saved sv;
  jmt_save(&sv);
  bmanage_total = 0;
  alloc_space = 0;

  // before init: plain malloc/realloc/free
  void *p = jmalloc(40, (char *)"pre");
  jmt_mix(p != NULL);
  p = jrealloc(p, 80, (char *)"pre");
  jmt_mix(p != NULL);
  jfree(p);
  void *z = jmalloc(0, (char *)"zero");              // malloc(0): a valid pointer in glibc
  jmt_mix(z != NULL);
  jfree(z);
  jfree(NULL);
  jmt_mix(jrealloc(NULL, 12, (char *)"nul") != NULL);

  jmalloc_max_size = 0x40000;                          // 256 KB, known value
  jmalloc_init(1000);
  st_out("jmt.init.total", (unsigned long)bmanage_total);
  st_out("jmt.init.block_size", (unsigned long)(long)bmanage[0].block_size);
  st_out("jmt.init.block_type", (unsigned long)bmanage[0].block_type);
  jmalloc_init(5);                                     // "called twice": nothing changes
  st_out("jmt.init.total_again", (unsigned long)bmanage_total);
  void *a = jmalloc(64, (char *)"after init");
  void *b = jmalloc(200, (char *)"after init");
  memset(a, 1, 64); memset(b, 2, 200);
  st_out("jmt.init.avail", (unsigned long)(long)j_available());
  jfree(a); jfree(b);
  st_out("jmt.init.avail_after_free", (unsigned long)(long)j_available());
  jmem_cleanup(0, NULL);                               // == jmalloc_uninit(): frees the block
  st_out("jmt.init.total_after_uninit", (unsigned long)bmanage_total);

  // message constants, byte for byte
  jmt_text_hash("jmt.msg.total", not_enough_total_memory_message, strlen(not_enough_total_memory_message));
  jmt_text_hash("jmt.msg.low", not_enough_low_memory_message, strlen(not_enough_low_memory_message));
  st_out("jmt.const.max", (unsigned long)(long)sv.max_size);
  st_out("jmt.const.min_low", (unsigned long)(long)jmalloc_min_low_size);

  jmt_restore(&sv);
}

ST_TEST(jmalloc)
{
  jmt_chk = 0;
  st_out("jmt.start.total", (unsigned long)bmanage_total);
  st_out("jmt.start.space", (unsigned long)(long)alloc_space);
  jmt_private();
  jmt_global();
  jmt_init_paths();
  st_out("jmt.end.total", (unsigned long)bmanage_total);
  st_out("jmt.end.space", (unsigned long)(long)alloc_space);
  st_out("jmt.end.max", (unsigned long)(long)jmalloc_max_size);
}
