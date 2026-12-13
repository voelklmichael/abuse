#ifdef HEADLESS
// cache (cache.c): crc_manager (local object), and cache_list bookkeeping on a private cache object
// (stack object, its own list): reg/reg_object-free registration of synthetic spec directories and one
// synthetic RIFF file, alloc_id growth, unreg/unmalloc of every type kind, note_need/loaded, the
// last_access stamping (touch/normalize, including the wrap that triggers normalize), search over a
// sorted id array, compare/offset_compare, the profile counters and prof_write, locate (local and global
// open), show_accessed, free_oldest and empty.
// Not driven here (needs real game data or a level): backt/foret/fig/img/part/sfx/ctint/lblock loads of
// the file objects (the oracle loads them from data/), load_cache_prof_info and preload_cache (need a
// level), reg_lisp_block and the lisp block load (need a lisp program), alloc_id with profiling on (calls
// the_game->show_help), create_lcache (runs in the constructor of the global cash only), and the stat_man
// branches (stat_man is pinned to NULL here).
// Isolation: stat_man is saved and restored; the private cache_list is emptied at the end; reg() appends
// file names to the global crc_man (it cannot be restored without dangling its files array), so the
// group only depends on names it creates itself.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "status.hpp"
#define class struct        // cache_list, crc_manager and crced_file: private members
#define private public
#define protected public
#include "cache.hpp"
#include "specs.hpp"
#undef private
#undef protected
#undef class

void lisp_init(long, long);
void lisp_uninit();
void *eval(void *prog);
void *compile(char *&s);

#define CS_FILES 3
#define CS_ENTRIES 16
#define CS_MAXID 400
static char cs_spec[CS_FILES][64];
static char cs_wav[64];
static char cs_name[CS_FILES][CS_ENTRIES][32];
static int cs_type[CS_FILES][CS_ENTRIES];
static unsigned char cs_buf[1 << 14];
static cache_list *cs_c;
static int cs_sarray_n;
static int *cs_sarray;

static const int cs_types[] = { SPEC_BACKTILE, SPEC_FORETILE, SPEC_IMAGE, SPEC_PALETTE, SPEC_PARTICLE,
                                SPEC_EXTERNAL_LCACHE, SPEC_CHARACTER };
#define CS_NTYPES ((int)(sizeof(cs_types) / sizeof(cs_types[0])))

static void cs_file_hash(const char *tag, const char *fn)
{
  FILE *f = fopen(fn, "rb");
  if (!f) { st_out(tag, 0xfeedface); return; }
  int n = fread(cs_buf, 1, sizeof(cs_buf), f);
  fclose(f);
  st_out(tag, n);
  st_bytes(tag, cs_buf, n);
}

static int cs_round;

static void cs_make_spec(int fi)
{
  spec_directory sd;
  sprintf(cs_spec[fi], "cache_st_s%d_r%d.spe", fi, cs_round);   // a new name per round: sd_cache is keyed by name
  for (int e = 0; e < CS_ENTRIES; e++)
  {
    cs_type[fi][e] = cs_types[st_range(CS_NTYPES)];
    sprintf(cs_name[fi][e], "f%de%02d", fi, e);
    sd.add_by_hand(new spec_entry(cs_type[fi][e], cs_name[fi][e], NULL, 100 + st_range(5000), st_range(2) ? 16 + st_range(12) : 16 + st_range(60000)));   // small offsets collide across files
  }
  bFILE *f = open_file(cs_spec[fi], (char *)"wb");
  sd.write(f);
  delete f;
  sd.total = 0;   // hand-built directory: entries are leaked on purpose (the dtor would jfree them)
}

static void cs_make_wav(void)
{
  FILE *f = fopen(cs_wav, "wb");
  fwrite("RIFF", 1, 4, f);
  for (int i = 0; i < 60; i++) { unsigned char c = (unsigned char)st_rand(); fwrite(&c, 1, 1, f); }
  fclose(f);
}

static void cs_obs_item(const char *tag, cache_list &c, int id)
{
  st_out(tag, id);
  st_out(tag, c.list[id].file_number);
  st_out(tag, c.list[id].offset);
  st_out(tag, c.list[id].type);
  st_out(tag, c.list[id].last_access);
}

static int cs_cmp_offset(const void *a, const void *b)
{
  return cs_c->offset_compare(*(const int *)a, *(const int *)b);
}

static void cs_crc_part(void)
{
  // write_crc_file asks symbol_str("calc_crc"): without the lisp symbol it would load game data
  lisp_init(0xf000L, 0x30000L);
  char prog[] = "(setq calc_crc \"calc_crc\")\n";
  char *cs = prog;
  eval(compile(cs));
  // crc_manager on a local object: get/set, write_crc_file over real and missing files, load it back
  crc_manager m;
  char names[6][64];
  for (int i = 0; i < 5; i++)
  {
    sprintf(names[i], "cache_st_c%d.bin", i);
    FILE *f = fopen(names[i], "wb");
    int n = i == 0 ? 0 : st_range(2000);
    for (int k = 0; k < n; k++) { unsigned char c = (unsigned char)st_rand(); fwrite(&c, 1, 1, f); }
    fclose(f);
  }
  sprintf(names[5], "cache_st_nofile.bin");
  for (int i = 0; i < 6; i++) st_out("crc_fnum", m.get_filenumber(names[i]));
  st_out("crc_fnum_dup", m.get_filenumber(names[2]));
  st_out("crc_total", m.total_filenames());
  for (int i = 0; i < 6; i++)
  {
    int failed = 9;
    ulong c = m.get_crc(i, failed);
    st_out("crc_get0", failed);
    st_out("crc_get0v", c);
  }
  m.set_crc(2, 0x1234abcdUL);
  int failed = 9;
  st_out("crc_set", m.get_crc(2, failed));
  st_out("crc_set_failed", failed);
  st_out("crc_name", (unsigned long)strcmp(m.get_filename(3), names[3]));
  st_out("crc_write", m.write_crc_file((char *)"unused"));
  lisp_uninit();   // free the lisp spaces so later groups can lisp_init again
  cs_file_hash("crc_file", "#net_crc");
  unlink("#net_crc");

  crc_manager m2;
  char missing[] = "cache_st_none.crc";
  st_out("crc_load_missing", m2.load_crc_file(missing));
  bFILE *w = open_file((char *)"cache_st_list.crc", (char *)"wb");
  w->write_short(3);
  w->write_long(0xdeadbeefUL); w->write_byte(strlen(names[0]) + 1); w->write(names[0], strlen(names[0]) + 1);
  w->write_long(0x0badf00dUL); w->write_byte(strlen(names[1]) + 1); w->write(names[1], strlen(names[1]) + 1);
  w->write_long(7); w->write_byte(strlen("cache_st_zz.bin") + 1); w->write((void *)"cache_st_zz.bin", strlen("cache_st_zz.bin") + 1);
  delete w;
  st_out("crc_load", m2.load_crc_file((char *)"cache_st_list.crc"));
  st_out("crc_load_total", m2.total_filenames());
  for (int i = 0; i < m2.total_filenames(); i++)
  {
    int f2 = 9;
    st_out("crc_load_get", m2.get_crc(i, f2));
    st_out("crc_load_failed", f2);
  }
  m2.clean_up();
  st_out("crc_clean_total", m2.total_filenames());
  m.clean_up();
  st_out("crc_clean_total2", m.total_filenames());
  unlink("cache_st_list.crc");
  for (int i = 0; i < 5; i++) unlink(names[i]);
}

static void cs_list_part(void)
{
  cache_list c;      // constructor: create_lcache (the lisp cache file in ABUSE_TMP_PATH)
  cs_c = &c;
  st_out("cl_total0", c.total);
  for (int fi = 0; fi < CS_FILES; fi++) cs_make_spec(fi);
  cs_make_wav();

  // registration: random entries of the synthetic directories, with exact and any type, duplicates
  int ids[CS_MAXID];
  int nids = 0;
  for (int k = 0; k < 60; k++)
  {
    int fi = st_range(CS_FILES), e = st_range(CS_ENTRIES);
    int t = st_range(3) ? cs_type[fi][e] : -1;
    int rm = st_range(4) == 0;
    int id = c.reg(cs_spec[fi], cs_name[fi][e], t, rm);
    ids[nids++] = id;
    cs_obs_item("cl_reg", c, id);
  }
  // a sound effect: the file must start with RIFF, no spec directory is read
  for (int k = 0; k < 2; k++)
  {
    int id = c.reg(cs_wav, (char *)"snd", SPEC_EXTERN_SFX, k);
    ids[nids++] = id;
    cs_obs_item("cl_reg_sfx", c, id);
  }
  st_out("cl_total", c.total);
  st_out("cl_last_reg", c.last_registered);

  // the id allocator: reuse of freed ids, growth in steps of 20
  for (int k = 0; k < 6; k++)
  {
    int u = ids[st_range(nids)];
    if (c.list[u].file_number != 0) { c.unreg(u); st_out("cl_unreg", u); }
    st_out("cl_alloc", c.alloc_id());
  }
  // unreg of an item whose file number is 0 is an error message; of an unknown type it is printed too
  c.list[ids[0]].file_number = 0;
  c.unreg(ids[0]);
  c.list[ids[0]].file_number = 1;
  c.list[ids[0]].type = 99;
  c.list[ids[0]].data = NULL;
  c.unreg(ids[0]);
  cs_obs_item("cl_unreg_unknown", c, ids[0]);

  // loaded / note_need: items that are not loaded are marked, loaded ones are not touched
  for (int k = 0; k < 10; k++)
  {
    int id = ids[st_range(nids)];
    if (c.list[id].file_number < 0) continue;
    st_out("cl_loaded0", c.loaded(id));
    c.note_need(id);
    st_out("cl_need", c.list[id].last_access);
    st_out("cl_loaded1", c.loaded(id));
  }

  // cached items: backt/foret/fig/img/part/sfx/ctint/lblock return the (NULL) data and stamp the access
  c.last_access = 1000;
  for (int k = 0; k < 12; k++)
  {
    int id = ids[st_range(nids)];
    if (c.list[id].file_number < 0) continue;
    c.list[id].last_access = st_range(50);
    c.list[id].data = NULL;
    void *p = NULL;
    switch (st_range(8))
    {
      case 0: p = c.backt(id); break;
      case 1: p = c.foret(id); break;
      case 2: p = c.fig(id); break;
      case 3: p = c.img(id); break;
      case 4: p = c.part(id); break;
      case 5: p = c.sfx(id); break;
      case 6: p = c.ctint(id); break;
      default: p = c.lblock(id); break;
    }
    st_out("cl_cached_ptr", p == NULL);
    st_out("cl_cached_access", c.list[id].last_access);
    st_out("cl_cached_next", c.last_access);
  }

  // last_access wrap: touch stamps 0x7ffffffe.. and normalize shifts everything by 16 bits
  c.last_access = 0x7ffffffdL;
  for (int k = 0; k < 6; k++)
  {
    int id = ids[st_range(nids)];
    if (c.list[id].file_number < 0) continue;
    c.list[id].last_access = (int)st_range(0x7fffffff);
    c.list[id].data = NULL;
    c.backt(id);
    st_out("cl_wrap_access", c.list[id].last_access);
    st_out("cl_wrap_next", c.last_access);
  }
  for (int k = 0; k < 40; k++)
  {
    int id = ids[st_range(nids)];
    if (c.list[id].file_number < 0) continue;
    c.list[id].last_access = (int)st_range(3000000) - 1000000;
  }
  c.normalize();
  st_out("cl_normalize", c.last_access);
  for (int id = 0; id < c.total; id++) st_out("cl_norm_access", c.list[id].last_access);

  // search: sort the ids by offset_compare and probe with present and absent (file, offset) pairs
  cs_sarray_n = c.total;
  cs_sarray = (int *)jmalloc(sizeof(int) * c.total, "cache_st sarray");
  for (int i = 0; i < c.total; i++) cs_sarray[i] = i;
  qsort(cs_sarray, c.total, sizeof(int), cs_cmp_offset);
  for (int k = 0; k < 30; k++)
  {
    int id = ids[st_range(nids)];
    unsigned short fnum = (unsigned short)c.list[id].file_number;
    long off = st_range(3) ? c.list[id].offset : (long)st_range(70000);
    if (st_range(2)) fnum = (unsigned short)(fnum ^ 1);   // same offset, other file: the file_number branch
    int r = c.search(cs_sarray, fnum, off);
    st_out("cl_search", r == -1 ? 0xffffffffUL : (unsigned long)r);
  }
  for (int a = 0; a < c.total && a < 30; a++)
    for (int b = 0; b < c.total && b < 30; b++)
      st_out("cl_offcmp", c.offset_compare(a, b) + 2);
  jfree(cs_sarray);

  // profile counters: init, poll windows, compare, size and the written profile
  c.prof_init();
  for (int id = 0; id < c.total; id++) c.prof_data[id] = (int)st_range(4);
  for (int k = 0; k < 40; k++)
  {
    int a = st_range(c.total), b = st_range(c.total);
    st_out("cl_compare", c.compare(a, b) + 2);
  }
  c.prof_poll_start();
  for (int id = 0; id < c.total; id++) if (st_range(2)) c.list[id].last_access = c.last_access - (int)st_range(3);
  c.prof_poll_end();
  unsigned long psum = 0;
  for (int id = 0; id < c.total; id++) psum += c.prof_data[id] * (id + 1);
  st_out("cl_prof_sum", psum);
  st_out("cl_prof_size", c.prof_size());
  // prof_write is not driven on a private cache: its qsort comparator (c_sorter) reads the global cash, whose
  // prof_data is NULL here, so the C++ code crashes too (preserved, see report)
  c.prof_uninit();
  c.prof_uninit();
  c.prof_write(NULL);   // "Cache profiling was not initialized" (returns before the sort)

  // locate: items of the spec files, once with a private handle (local_only) and once through open_file
  for (int k = 0; k < 6; k++)
  {
    int id = ids[st_range(nids)];
    if (c.list[id].file_number < 0 || c.list[id].type == SPEC_EXTERN_SFX) continue;
    if (strncmp(crc_man.get_filename(c.list[id].file_number), "cache_st_s", 10) != 0) continue;
    c.locate(&c.list[id], k & 1);
    st_out("cl_locate_used", c.used);
    st_out("cl_locate_file", c.last_file);
    st_out("cl_locate_off", c.fp->tell());
    st_out("cl_locate_seek", c.last_offset);
  }

  // free_oldest frees the least recently used item that has data
  for (int id = 0; id < c.total; id++) if (c.list[id].file_number >= 0 && c.list[id].type != 99) c.list[id].data = NULL;
  int lc = -1;
  c.last_access = 1000000;   // every stamped item is older than the clock
  for (int k = 0; k < 4; k++)
  {
    int id = ids[st_range(nids)];
    if (c.list[id].file_number < 0 || c.list[id].type == 99 || c.list[id].type == SPEC_EXTERN_SFX) continue;
    c.list[id].type = SPEC_EXTERNAL_LCACHE;
    c.list[id].data = jmalloc(16, "cache_st payload");
    c.list[id].last_access = 10 + k;
    lc = id;
  }
  if (lc >= 0)
  {
    c.ful = 0;
    c.free_oldest();
    st_out("cl_free_ful", c.ful);
    st_out("cl_free_left", c.list[lc].data == NULL);
    st_out("cl_free_access", c.list[lc].last_access);
    for (int id = 0; id < c.total; id++) if (c.list[id].data) c.list[id].type = SPEC_EXTERNAL_LCACHE;
    }
  st_out("cl_full", c.full());
  st_out("cl_inuse", c.in_use());

  c.empty();
  st_out("cl_empty_total", c.total);
  st_out("cl_empty_list", c.list == NULL);
  st_out("cl_empty_access", c.last_access);
  st_out("cl_empty_fp", c.fp == NULL);
  st_out("cl_alloc_after", c.alloc_id());
  c.empty();
  for (int fi = 0; fi < CS_FILES; fi++) unlink(cs_spec[fi]);
  unlink(cs_wav);
}

ST_TEST(cache)
{
  setvbuf(stdout, NULL, _IONBF, 0);   // unbuffered: the output survives a crash
  status_manager *saved_stat = stat_man;
  stat_man = NULL;   // no status display: the stat_man branches are not part of this group
  sprintf(cs_wav, "cache_st_w.wav");
  for (int round = 0; round < 3; round++)
  {
    cs_round = round;
    cs_crc_part();
    cs_list_part();
  }
  stat_man = saved_stat;
}
#endif
