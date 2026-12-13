#ifdef HEADLESS
// objects.c (port objects): game_object and the simple_object var table, driven through the real C++ API.
// Fixture: fake character_types (sequences, figures, trans_images registered as cache items, so cash.fig()
// and cash.ctint() return them), a calloc'd level with random foreground tiles (fake foretiles with
// boundaries, the loader2 globals f_wid/foretiles/nforetiles), block lists, calloc'd views, and lisp
// user functions (ai/mover/draw/damage/...) that mutate object variables of current_object, so the
// current_object bookkeeping and the order of the lisp calls are observable.
// Groups:
//   objects_vars  : set_var/get_var for all 28 vars, var_name/var_type/total_vars, RC_type_size, *_by_name
//   objects_life  : create/ctor/dtor/copy/change_type/change_aitype/defaults/reduced_state/size/add_hp/add_power/
//                   can_morph_into/morph_into/reload_notify, the object_node list helpers
//   objects_phys  : tick/float_tick/bmove/mover/move/try_move/next_picture/next_sequence/frame_advance/decide
//   objects_draw  : picture_space/draw_above/draw*/drawer/map_draw into a clipped screen; the cache access
//                   counters of the fake cache items are observed after every call (order of fig()/ctint())
//   objects_dmg   : do_damage (lisp and builtin), damage_fun, do_flinch, can_hurt, facing_attacker, push_range
// Not reached: the profiling branches (profiling() needs the profile window), lbreak paths.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "lisp_gc.hpp"      // templates (grow_stack) must be seen before class is redefined
#include "lisp.hpp"
#include "clisp.hpp"
#include "jrand.hpp"
#include "linked.hpp"
#define class struct   // members private by default: fixtures poke at level/cache internals
#include "objects.hpp"
#include "level.hpp"
#include "game.hpp"
#include "cache.hpp"
#include "chars.hpp"
#include "items.hpp"
#include "timage.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "view.hpp"
#include "light.hpp"
#include "profile.hpp"

extern level *current_level;
long object_list_length(object_node *list);
extern image *screen;
extern palette *pal;
extern color_filter *color_table;
extern void *true_symbol;
void set_dprinter(void (*stat_fun)(char *));
void set_dgetter(void (*stat_fun)(char *, int));
extern void *l_object, *l_tile;

#define OB_NT 3          // fake character types
#define OB_MAXIDS 600
#define OB_MAXTI 400
#define OB_NFT 7         // fake foreground tiles 1..OB_NFT
#define OB_TILE 16

#ifdef HL_COVERAGE
extern "C" void __gcov_dump(void);   // hl_selftest.c ends with _exit(0): flush the counters for coverage builds
#define OB_COV_FLUSH() __gcov_dump()
#else
#define OB_COV_FLUSH()
#endif

static void ob_dprint(char *s) { printf("dprint: %s", s); }
static void ob_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: a test program is malformed\n");
  fflush(stdout);
  buf[0] = 0;
  exit(3);
}

// ---------------------------------------------------------------- fixture state
static character_type *ob_types[OB_NT];
static character_type **ob_figs_arr;
static int ob_ids[OB_MAXIDS], ob_nids;
static trans_image *ob_tis[OB_MAXTI];
static int ob_nti;
static figure *ob_fgs[OB_MAXIDS];
static int ob_nfg;
static char_tint *ob_tints[8];
static int ob_tint_ids[8];
static sequence *ob_seqs[OB_NT * 12];
static int ob_nseq;
static boundary *ob_bounds[OB_MAXIDS];
static int ob_nb;
static foretile *ob_fts[OB_NFT + 1];
static int ob_ft_ids[OB_NFT + 1];
static int ob_ftmap[OB_NFT + 2];
static void *ob_dyn[256];       // lisp symbols of the fixture functions, by OFUN
static int ob_world_up;

// saved globals
static character_type **sv_figures;
static level *sv_level;
static game *sv_game;
static image *sv_screen;
static palette *sv_pal;
static color_filter *sv_ct;
static long sv_vx, sv_vy;
static int *sv_foretiles;
static int sv_nfore, sv_fwid, sv_fhi;
static game_object *sv_cur;
static view *sv_curview;
static unsigned short sv_rtable[1024], sv_rand_on;
static void *sv_lhp, *sv_lpow, *sv_lobj, *sv_ltile;
static cache_item *sv_clist;
static long sv_ctotal, sv_clast_reg, sv_clast_access;

static int ob_reg(void *data)
{
  int id = (int)cash.alloc_id();
  cash.list[id].data = data;
  cash.list[id].last_access = 1;
  cash.list[id].file_number = 0;
  cash.list[id].type = 0;
  cash.list[id].offset = 0;
  ob_ids[ob_nids++] = id;
  return id;
}

static boundary *ob_bound(int tot, const unsigned char *pts, const unsigned char *ins)
{
  boundary *b = (boundary *)calloc(1, sizeof(boundary));
  b->tot = tot;
  if (tot)
  {
    b->data = (unsigned char *)jmalloc(2 * tot, "ob data");
    b->inside = (unsigned char *)jmalloc(tot, "ob inside");
    memcpy(b->data, pts, 2 * tot);
    memcpy(b->inside, ins, tot);
  }
  ob_bounds[ob_nb++] = b;
  return b;
}

static trans_image *ob_timg(int w, int h)
{
  image *im = new image(w, h);
  int mode = st_range(4);
  for (int y = 0; y < h; y++)
  {
    unsigned char *s = im->scan_line(y);
    for (int x = 0; x < w; x++)
      s[x] = mode == 0 ? 1 + st_range(255) : (st_range(3) == 0 ? 0 : 1 + st_range(255));
  }
  trans_image *t = new trans_image(im, (char *)"ob");
  delete im;
  ob_tis[ob_nti++] = t;
  return t;
}

static int ob_figure(void)
{
  int w = 2 + st_range(12), h = 2 + st_range(16);
  figure *f = (figure *)calloc(1, sizeof(figure));
  f->forward = ob_timg(w, h);
  f->backward = ob_timg(w, h);
  f->xcfg = st_range(5) == 0 ? (unsigned char)st_rand() : st_range(w + 1);   // xcfg is a uchar: values >127 must not go negative
  f->advance = st_range(3) == 0 ? (int)st_range(7) - 3 : 0;
  unsigned char pts[10] = {0, 0, (unsigned char)(w - 1), 0, (unsigned char)(w - 1), (unsigned char)(h - 1), 0, (unsigned char)(h - 1), 0, 0};
  unsigned char in1[5], in2[5];
  for (int i = 0; i < 5; i++) { in1[i] = st_range(2); in2[i] = st_range(2); }
  f->f_damage = ob_bound(5, pts, in1);
  f->b_damage = ob_bound(5, pts, in2);
  ob_fgs[ob_nfg++] = f;
  return ob_reg(f);
}

static sequence *ob_sequence(void)
{
  int n = 1 + st_range(5);
  int *ids = (int *)jmalloc(4 * n, "ob seq ids");
  for (int i = 0; i < n; i++) ids[i] = ob_figure();
  sequence *s = new sequence(ids, n);
  ob_seqs[ob_nseq++] = s;
  return s;
}

static void ob_lisp(const char *src)
{
  char buf[2048];
  strncpy(buf, src, sizeof(buf) - 1);
  buf[sizeof(buf) - 1] = 0;
  char *s = buf;
  while (!end_of_program(s))
  {
    void *prog = compile(s);
    eval(prog);
  }
}

extern int current_space;
static void ob_build_lisp(void)
{
  int old_space = current_space;
  current_space = PERM_SPACE;
  static const char *names[3] = {"ov_a", "ov_b", "ov_c"};
  for (int i = 0; i < 3; i++)
    add_c_object(make_find_symbol((char *)names[i]), i);
  ob_lisp("(defun f_ai () (setq ov_a (+ ov_a 1)) (if (eq (- ov_b (* (/ ov_b 2) 2)) 0) t nil))");
  ob_lisp("(defun f_mover (cx cy b) (setq ov_c (+ ov_c cx cy b)) (+ (* cx 3) cy b))");
  ob_lisp("(defun f_draw () (setq ov_a (+ ov_a 100)) t)");
  ob_lisp("(defun f_mapdraw () (setq ov_b (+ ov_b 1000)) t)");
  ob_lisp("(defun f_dmg (a f hx hy px py) (setq ov_a (+ ov_a a hx hy px py)) (setq ov_b (+ ov_b 1)) 0)");
  ob_lisp("(defun f_next () (setq ov_c (+ ov_c 7)) t)");
  ob_lisp("(defun f_ctor () (setq ov_a 7) (setq ov_b (+ ov_b 1)) t)");
  ob_lisp("(defun f_reload () (setq ov_c (+ ov_c 5)) t)");
  ob_lisp("(defun f_change () (setq ov_b (+ ov_b 3)) t)");
  ob_lisp("(defun f_ai2 () (setq ov_c (+ ov_c 1)) (if (eq (- ov_b (* (/ ov_b 2) 2)) 0) t nil))");
  l_max_hp = make_find_symbol((char *)"max_hp");
  set_symbol_number(l_max_hp, 60);
  l_max_power = make_find_symbol((char *)"max_pw");
  set_symbol_number(l_max_power, 40);
  l_object = make_find_symbol((char *)"ob_object");
  l_tile = make_find_symbol((char *)"ob_tile");
  const char *fn[11] = {"f_ai", "f_mover", "f_draw", "f_mapdraw", "f_dmg", "f_next", NULL, "f_ctor", "f_reload", NULL, "f_change"};
  for (int i = 0; i < 11; i++) ob_dyn[i] = fn[i] ? make_find_symbol((char *)fn[i]) : NULL;
  ob_dyn[11] = make_find_symbol((char *)"f_ai2");
  current_space = old_space;
}

static void ob_make_types(int world)
{
  static const int have[OB_NT][11] = {
    {1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1},   // dead dieing stopped start_run_jump run_jump run_jump_fall end_run_jump flinch_up flinch_down morph_pose running
    {1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1},
    {0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0}};
  static const char *vn[3] = {"ov_a", "ov_b", "ov_c"};
  for (int t = 0; t < OB_NT; t++)
  {
    character_type *c = (character_type *)calloc(1, sizeof(character_type));
    c->ts = 11;
    c->seq = (sequence **)calloc(11, sizeof(sequence *));
    c->seq_syms = (void **)calloc(11, sizeof(void *));
    for (int s = 0; s < 11; s++)
      if (have[t][s] && !(world % 3 == 2 && t == 0 && (s == 3 || s == 8 || s == 1))) c->seq[s] = ob_sequence();
    if (t < 2)
    {
      c->tiv = 3;
      c->tv = 4 + (t == 1);
      c->vars = (void **)calloc(3, sizeof(void *));
      c->var_index = (short *)calloc(3, sizeof(short));
      for (int i = 0; i < 3; i++)
      {
        c->vars[i] = make_find_symbol((char *)vn[i]);
        c->var_index[i] = (t == 0) ? i : (2 - i);
      }
      for (int f = 0; f < TOTAL_OFUNS; f++)
        c->fun_table[f] = (st_range(5) == 0 && f != 0) ? NULL : ob_dyn[f];
      if (t == 0 && world % 2 == 1) c->fun_table[OFUN_NEXT_STATE] = NULL;   // next_sequence's builtin state machine
      if (t == 1) c->fun_table[OFUN_AI] = ob_dyn[11];   // ai variant that changes ov_c (= the aistate of an aliased object)
    }
    c->abil[start_hp] = 1 + st_range(80);
    c->abil[start_accel] = 1 + st_range(6);
    c->abil[stop_accel] = 1 + st_range(4);
    c->abil[jump_xvel] = 2 + st_range(10);
    c->abil[jump_yvel] = -(int)(4 + st_range(12));
    c->abil[run_top_speed] = 2 + st_range(12);
    c->abil[jump_top_speed] = 2 + st_range(12);
    c->abil[tint_color] = 0;
    c->abil[push_xrange] = st_range(20);
    c->abil[walk_top_speed] = 1 + st_range(8);
    c->morph_power = st_range(30);
    c->cflags = 0;
    if (st_range(4)) c->set_cflag(CFLAG_HURTABLE, 1);
    if (st_range(4) == 0) c->set_cflag(CFLAG_STOPPABLE, 1);
    if (st_range(5) == 0) c->set_cflag(CFLAG_HURT_ALL, 1);
    ob_types[t] = c;
  }
  ob_figs_arr = (character_type **)calloc(OB_NT, sizeof(character_type *));
  for (int t = 0; t < OB_NT; t++) ob_figs_arr[t] = ob_types[t];
  figures = ob_figs_arr;
}

static void ob_make_tiles(void)
{
  // tile 1,2: floor line (two inside values); 3,4: wall; 5: slope; 6: random polyline; 7: ceiling
  static const unsigned char floor_p[4] = {0, 8, 15, 8};
  static const unsigned char wall_p[4] = {8, 0, 8, 15};
  static const unsigned char slope_p[4] = {0, 15, 15, 0};
  static const unsigned char ceil_p[4] = {0, 2, 15, 2};
  static const unsigned char one[1] = {1}, zero[1] = {0};
  const unsigned char *P[OB_NFT + 1] = {NULL, floor_p, floor_p, wall_p, wall_p, slope_p, NULL, ceil_p};
  const unsigned char *I[OB_NFT + 1] = {NULL, one, zero, one, zero, one, NULL, one};
  for (int t = 1; t <= OB_NFT; t++)
  {
    boundary *b;
    if (t == 6)
    {
      unsigned char p[8], in[4];
      for (int i = 0; i < 8; i++) p[i] = st_range(16);
      for (int i = 0; i < 4; i++) in[i] = st_range(2);
      b = ob_bound(4, p, in);
    }
    else b = ob_bound(2, P[t], I[t]);
    foretile *f = (foretile *)calloc(1, sizeof(foretile));
    f->points = b;
    ob_fts[t] = f;
    ob_ft_ids[t] = ob_reg(f);
    ob_ftmap[t] = ob_ft_ids[t];
  }
  ob_ftmap[0] = ob_ft_ids[1];       // tile 0 (BLACK) maps to some tile, but is never intersected
  for (int i = 0; i < 8; i++)
  {
    char_tint *ct = (char_tint *)calloc(1, sizeof(char_tint));
    for (int k = 0; k < 256; k++) ct->data[k] = st_rand();
    ob_tints[i] = ct;
    ob_tint_ids[i] = ob_reg(ct);
  }
}

static level *ob_level(int w, int h)
{
  level *lv = (level *)calloc(1, sizeof(level));
  lv->fg_width = w;
  lv->fg_height = h;
  lv->map_fg = (unsigned short *)calloc(w * h, sizeof(unsigned short));
  int style = st_range(3);
  for (int y = 0; y < h; y++)
    for (int x = 0; x < w; x++)
    {
      int v = 0;
      if (y == h - 1) v = 1 + st_range(2);                       // floor row
      else if (style == 0 && st_range(6) == 0) v = 1 + st_range(OB_NFT);
      else if (style == 1 && (x == 0 || x == w - 1)) v = 3 + st_range(2);   // side walls
      else if (style == 2 && st_range(9) == 0) v = 1 + st_range(OB_NFT);
      lv->map_fg[y * w + x] = v;
    }
  return lv;
}

static void ob_free_level(level *lv)
{
  if (lv)
  {
    free(lv->map_fg);
    free(lv->block_list);
    free(lv->all_block_list);
    free(lv);
  }
}

static void ob_world_begin(int world)
{
  // save
  sv_figures = figures; sv_level = current_level; sv_game = the_game; sv_screen = screen; sv_pal = pal;
  sv_ct = color_table; sv_vx = current_vxadd; sv_vy = current_vyadd;
  sv_foretiles = foretiles; sv_nfore = nforetiles; sv_fwid = f_wid; sv_fhi = f_hi;
  sv_cur = current_object; sv_curview = current_view;
  memcpy(sv_rtable, rtable, sizeof(rtable));
  sv_rand_on = rand_on;
  sv_lhp = l_max_hp; sv_lpow = l_max_power; sv_lobj = l_object; sv_ltile = l_tile;
  sv_clist = cash.list; sv_ctotal = cash.total; sv_clast_reg = cash.last_registered; sv_clast_access = cash.last_access;
  (void)world;
  ob_nids = ob_nti = ob_nfg = ob_nseq = ob_nb = 0;
  ob_world_up = 1;
}

static void ob_world_end(void)
{
  for (int i = 0; i < ob_nids; i++)
  {
    int id = ob_ids[i];
    cash.list[id].data = NULL;
    cash.list[id].last_access = -1;
    cash.list[id].file_number = -1;
  }
  for (int i = 0; i < ob_nfg; i++) free(ob_fgs[i]);
  for (int i = 0; i < ob_nti; i++) delete ob_tis[i];
  for (int i = 0; i < ob_nseq; i++) delete ob_seqs[i];
  for (int i = 0; i < ob_nb; i++)
  {
    if (ob_bounds[i]->tot) { jfree(ob_bounds[i]->data); jfree(ob_bounds[i]->inside); }
    free(ob_bounds[i]);
  }
  for (int t = 1; t <= OB_NFT; t++) free(ob_fts[t]);
  for (int i = 0; i < 8; i++) free(ob_tints[i]);
  for (int t = 0; t < OB_NT; t++)
  {
    if (ob_types[t])
    {
      free(ob_types[t]->seq); free(ob_types[t]->seq_syms); free(ob_types[t]->vars); free(ob_types[t]->var_index);
      free(ob_types[t]);
      ob_types[t] = NULL;
    }
  }
  free(ob_figs_arr);
  ob_figs_arr = NULL;
  figures = sv_figures; current_level = sv_level; the_game = sv_game; screen = sv_screen; pal = sv_pal;
  color_table = sv_ct; current_vxadd = sv_vx; current_vyadd = sv_vy;
  foretiles = sv_foretiles; nforetiles = sv_nfore; f_wid = sv_fwid; f_hi = sv_fhi;
  current_object = sv_cur; current_view = sv_curview;
  memcpy(rtable, sv_rtable, sizeof(rtable));
  rand_on = sv_rand_on;
  l_max_hp = sv_lhp; l_max_power = sv_lpow; l_object = sv_lobj; l_tile = sv_ltile;
  cash.last_registered = sv_clast_reg;
  cash.last_access = sv_clast_access;
  ob_world_up = 0;
}

// the game: only the loader2 globals and a calloc'd game object are read by the objects.c paths
static game *ob_the_game;

static void ob_setup_world(int world)
{
  ob_world_begin(world);
  lisp_init(0x20000, 0x40000);
  set_dprinter(ob_dprint);
  set_dgetter(ob_dget);
  ob_build_lisp();
  ob_make_types(world);
  ob_make_tiles();
  f_wid = OB_TILE; f_hi = OB_TILE;
  foretiles = ob_ftmap;
  nforetiles = OB_NFT + 1;
  ob_the_game = (game *)calloc(1, sizeof(game));
  the_game = ob_the_game;
  for (int i = 0; i < 1024; i++) rtable[i] = (unsigned short)st_rand();
  rand_on = (unsigned short)st_range(1024);
}

static void ob_teardown_world(void)
{
  free(ob_the_game);
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
  ob_world_end();
}

// ---------------------------------------------------------------- observation
static void ob_snap(const char *tag, game_object *o)
{
  long a[80];
  int n = 0;
  for (int i = 0; i < TOTAL_OBJECT_VARS; i++) a[n++] = o->get_var(i);
  a[n++] = o->last_x; a[n++] = o->last_y; a[n++] = o->otype; a[n++] = (long)o->state;
  a[n++] = o->tobjs; a[n++] = o->tlights;
  if (o->otype < OB_NT)
  {
    int tv = figures[o->otype]->tv;
    if (tv > 3) tv = 3;      // the extra variable of the types is never used by the fixtures
    for (int i = 0; i < tv; i++) a[n++] = o->lvars[i];
  }
  a[n++] = o->mc ? 1 : 0;
  st_bytes(tag, a, n * sizeof(long));
}

static void ob_cache_state(const char *tag)
{
  long a[OB_MAXIDS + 2];
  int n = 0;
  for (int i = 0; i < ob_nids; i++) a[n++] = cash.list[ob_ids[i]].last_access - sv_clast_access;
  a[n++] = cash.last_access - sv_clast_access;
  st_bytes(tag, a, n * sizeof(long));
}

static void ob_print_obj(const char *tag, game_object *o)
{
  printf("%s x=%ld y=%ld xv=%ld yv=%ld xa=%ld ya=%ld st=%d fr=%d dir=%d hp=%u g=%d fl=%d\n", tag, (long)o->x, (long)o->y,
         (long)o->xvel(), (long)o->yvel(), (long)o->xacel(), (long)o->yacel(), (int)o->state, (int)o->current_frame,
         (int)o->direction, (unsigned)o->hp(), o->gravity(), (int)o->flags());
}

// the list float_tick returns: (ret 'tile lx ly) or (ret 'object obj); numbers are decoded, symbols/pointers tagged
static long ob_ftick_code(void *f)
{
  if (f == NULL) return 0;
  if (f == true_symbol) return 1;
  long code = 2;
  int k = 0;
  for (void *p = f; p && k < 6; p = ((cons_cell *)p)->cdr, k++)
  {
    void *a = ((cons_cell *)p)->car;
    long v = item_type(a) == L_NUMBER ? lnumber_value(a) : (a == l_object ? -1 : a == l_tile ? -2 : -3);
    code = code * 131 + v;
  }
  return code;
}

static game_object *ob_new(int type, long x, long y)
{
  game_object *o = create(type, x, y, st_range(4) == 0, st_range(3) == 0 ? (int)st_range(5) : 0);
  return o;
}

// ================================================================= vars
ST_TEST(objects_vars)
{
  st_seed(0x0b1ec701);
  ob_setup_world(0);
  printf("total_vars %d RC %d %d %d %d %d\n", simple_object().total_vars(), RC_type_size(0), RC_type_size(1), RC_type_size(2),
         RC_type_size(3), RC_type_size(-1));
  {
    simple_object so;
    for (int i = 0; i < TOTAL_OBJECT_VARS; i++)
      printf("var %d %s %d\n", i, so.var_name(i), so.var_type(i));
  }
  current_level = ob_level(8, 6);
  for (int round = 0; round < 400; round++)
  {
    game_object *o = (game_object *)calloc(1, sizeof(game_object));
    int type = st_range(2);
    o->otype = type;
    o->lvars = (long *)calloc(8, sizeof(long));
    for (int k = 0; k < 60; k++)
    {
      int idx = st_range(TOTAL_OBJECT_VARS + 2) - (st_range(8) == 0 ? 0 : 0);
      unsigned long v;
      switch (st_range(6))
      {
        case 0: v = 0; break;
        case 1: v = 0xffffffff; break;
        case 2: v = 0x80000000; break;
        case 3: v = st_range(300); break;
        case 4: v = (unsigned long)(-(long)st_range(300)); break;
        default: v = st_rand();
      }
      o->set_var(idx, v);
      long g = o->get_var(idx);
      st_out("getvar", (unsigned long)g);
      if (k % 7 == 0) ob_snap("vars_snap", o);
    }
    // by name
    static const char *nm[] = {"fade_dir", "frame_dir", "direction", "gravity_on", "fade_count", "fade_max", "active", "flags",
                               "aitype", "xvel", "fxvel", "yvel", "fyvel", "xacel", "fxacel", "yacel", "fyacel", "x", "fx", "y",
                               "fy", "hp", "mp", "fmp", "cur_frame", "aistate", "aistate_time", "targetable", "ov_a", "ov_b", "ov_c",
                               "nosuch", "", "xvelx", "hp2"};
    for (int k = 0; k < 20; k++)
    {
      char name[32];
      strcpy(name, nm[st_range(sizeof(nm) / sizeof(nm[0]))]);
      long val = (long)st_rand();
      int r = o->set_var_by_name(name, val);
      int err = -7;
      long g = o->get_var_by_name(name, err);
      st_out("byname", ((unsigned long)r << 24) ^ ((unsigned long)(err & 255) << 16) ^ (unsigned long)g);
    }
    ob_snap("vars_end", o);
    free(o->lvars);
    free(o);
  }
  ob_free_level(current_level);
  ob_teardown_world();
  OB_COV_FLUSH();   // objects_vars sorts last among the objects_* groups
}

// ================================================================= list helpers + life
static void ob_light_free(light_source *l) { free(l); }

ST_TEST(objects_life)
{
  st_seed(0x0b1ec702);
  for (int world = 0; world < 6; world++)
  {
    ob_setup_world(world);
    current_level = ob_level(10, 7);
    view *v1 = (view *)calloc(1, sizeof(view));
    // ---- lists
    for (int round = 0; round < 25; round++)
    {
      int n = st_range(8);
      game_object *objs[8];
      object_node *list = NULL;
      for (int i = 0; i < n; i++)
      {
        objs[i] = (game_object *)calloc(1, sizeof(game_object));
        list = new object_node(objs[i], list);
      }
      st_out("list_len", object_list_length(list));
      for (int i = 0; i <= n + 1; i++)
      {
        game_object *g = number_to_object_in_list(i, list);
        int back = g ? object_to_number_in_list(g, list) : -1;
        st_out("num_to_obj", ((unsigned long)(g != NULL) << 8) ^ (unsigned long)(back & 255));
      }
      game_object *foreign = (game_object *)calloc(1, sizeof(game_object));
      st_out("foreign", object_to_number_in_list(foreign, list) + 100);
      free(foreign);
      st_out("null_list", object_to_number_in_list(objs[0 % (n ? n : 1)], NULL) + 50 + object_list_length(NULL));
      delete_object_list(list);
      for (int i = 0; i < n; i++) free(objs[i]);
    }
    // ---- creation, copy, type change
    for (int round = 0; round < 60; round++)
    {
      int type = st_range(OB_NT);
      game_object *o = ob_new(type, (long)st_range(160) - 20, (long)st_range(100));
      ob_snap("create", o);
      st_out("size", o->size() + base_size());
      st_out("reduced", o->reduced_state());
      for (int k = 0; k < 12; k++)
      {
        switch (st_range(14))
        {
          case 0: o->add_power((int)st_range(60) - 30); break;
          case 1: o->add_hp((int)st_range(120) - 60); break;
          case 2: o->set_controller(st_range(2) ? v1 : NULL); v1->god = st_range(2); break;
          case 3: st_out("canmorph", o->can_morph_into(st_range(OB_NT))); break;
          case 4: o->set_state((character_state)st_range(12), st_range(3) == 0 ? -1 : 1); break;
          case 5: o->reload_notify(); break;
          case 6: o->change_aitype(st_range(300)); break;
          case 7: o->change_type(st_range(OB_NT)); break;
          case 8: o->defaults(); break;
          case 9: o->set_var(st_range(TOTAL_OBJECT_VARS), st_rand()); break;
          case 10:
          {
            game_object *c = o->copy();
            ob_snap("copy", c);
            st_out("copy_same", c->tobjs + 16 * c->tlights);
            delete c;
          } break;
          case 11:
          {
            game_object *o2 = (game_object *)calloc(1, sizeof(game_object));
            o->add_object(o2);
            light_source *l = (light_source *)calloc(1, sizeof(light_source));
            o->add_light(l);
            game_object *c = o->copy();
            st_out("copy_lists", c->tobjs + 16 * c->tlights + 256 * (c->objs[0] == o2) + 512 * (c->lights[0] == l));
            delete c;
            o->remove_object(o2);
            o->remove_light(l);
            ob_light_free(l);
            free(o2);
          } break;
          case 12:
            if (o->mc == NULL && o->otype < OB_NT)
            {
              int oldt = o->otype;
              o->morph_into(st_range(OB_NT), NULL, st_range(3) ? -1 : 5, st_range(4));
              st_out("morph_into", ((unsigned long)o->otype << 8) ^ (unsigned long)o->state ^ ((unsigned long)(o->mc != NULL) << 16));
              morph_char *mc = o->mc;
              o->set_morph_status(NULL);
              delete mc;
              o->otype = oldt;   // morph_into keeps the old lvars: keep the object consistent for the lisp functions
            }
            break;
          default: o->set_xvel((long)st_rand() % 40); break;
        }
        ob_snap("life", o);
      }
      o->set_controller(NULL);
      delete o;
    }
    // objects of the "no type" (otype 0xffff): no lvars, change_type returns early, change_aitype skips the lisp call
    for (int round = 0; round < 6; round++)
    {
      game_object *o = new game_object(0xffff, 1);
      st_out("none_type", o->otype + 65536 * (o->lvars == NULL));
      o->change_aitype(st_range(200));
      o->change_type(st_range(OB_NT));
      st_out("none_type2", o->otype + 65536 * (o->lvars == NULL) + 131072 * o->aitype());
      delete o;
      game_object *o2 = ob_new(st_range(OB_NT), 5, 5);
      o2->state = (character_state)(figures[o2->otype]->ts + st_range(3));   // not a state of the type: reduced_state falls through
      st_out("reduced_none", o2->reduced_state());
      o2->state = stopped;
      delete o2;
    }
    free(v1);
    ob_free_level(current_level);
    ob_teardown_world();
  }
}

// ================================================================= physics
static void ob_fill_blocks(level *lv, game_object **objs, int n)
{
  lv->block_list = (game_object **)calloc(n + 1, sizeof(game_object *));
  lv->all_block_list = (game_object **)calloc(n + 1, sizeof(game_object *));
  lv->block_total = lv->all_block_total = 0;
  for (int i = 0; i < n; i++)
  {
    if (st_range(3) == 0) lv->block_list[lv->block_total++] = objs[i];
    if (st_range(2) == 0) lv->all_block_list[lv->all_block_total++] = objs[i];
  }
  lv->first_active = n ? objs[0] : NULL;
}

ST_TEST(objects_phys)
{
  st_seed(0x0b1ec703);
  for (int world = 0; world < 14; world++)
  {
    ob_setup_world(world);
    int w = 12, h = 8;
    current_level = ob_level(w, h);
    int n = 4 + st_range(5);
    game_object *objs[9];
    game_object *alias = NULL;
    for (int i = 0; i < n; i++)
    {
      objs[i] = ob_new(i < 2 ? 0 : (int)st_range(OB_NT), (long)st_range(w * OB_TILE - 20) + 8, (long)st_range(h * OB_TILE - 30));
      if (st_range(3) == 0) objs[i]->set_flags(st_rand());
      if (!alias && i == n - 1)
      {
        // an object of type 1 whose lvars alias its own Aistate/Hp/Mp/Fmp fields: the ai variant f_ai2 then
        // changes the aistate, which decide() notices (lvars is cleared again before the object is deleted)
        alias = objs[i];
        alias->change_type(1);
        jfree(alias->lvars);
        alias->lvars = (long *)&alias->Aistate;
      }
      if (st_range(3) == 0) objs[i]->set_gravity(1);
      if (st_range(6) == 0) objs[i]->set_floating(1);
      if (st_range(3) == 0) objs[i]->set_xvel((long)st_range(21) - 10);
      if (st_range(3) == 0) objs[i]->set_yvel((long)st_range(21) - 10);
      if (st_range(4) == 0) objs[i]->set_xacel((long)st_range(5) - 2);
      if (st_range(4) == 0) objs[i]->set_yacel((long)st_range(5) - 2);
      if (st_range(3) == 0) objs[i]->set_fxvel(st_rand());
      if (st_range(3) == 0) objs[i]->set_fyvel(st_rand());
      if (st_range(3) == 0) objs[i]->set_fxacel(st_rand());
      if (st_range(3) == 0) objs[i]->set_fyacel(st_rand());
      if (st_range(3) == 0) objs[i]->set_fx(st_rand());
      if (st_range(3) == 0) objs[i]->set_fy(st_rand());
    }
    ob_fill_blocks(current_level, objs, n);
    for (int step = 0; step < 320; step++)
    {
      game_object *o = objs[st_range(n)];
      int op = st_range(24);
      char tag[24];
      sprintf(tag, "phys%d", op);
      long r = 0;
      switch (op)
      {
        case 0: case 1: r = o->tick(); break;
        case 2: r = ob_ftick_code(o->float_tick()); break;
        case 3: { int wh = -5; game_object *e = st_range(2) ? objs[st_range(n)] : NULL; game_object *hit = o->bmove(wh, e);
                  r = (hit != NULL) * 16 + wh; } break;
        case 4: r = o->mover((int)st_range(3) - 1, (int)st_range(3) - 1, st_range(2)); break;
        case 5: r = o->move((int)st_range(3) - 1, (int)st_range(3) - 1, st_range(2)); break;
        case 6: r = o->next_picture(); break;
        case 7: o->next_sequence(); break;
        case 8: o->frame_advance(); break;
        case 9:
        {
          long xv = (long)st_range(31) - 15, yv = (long)st_range(31) - 15;
          long ox = xv, oy = yv;
          game_object *hit = o->try_move(o->x, o->y, xv, yv, st_range(4));
          r = (hit != NULL) * 4096 + (xv - ox) * 64 + (yv - oy);
        } break;
        case 10: o->set_state((character_state)st_range(12), st_range(5) == 0 ? -1 : 1); break;
        case 11: r = o->decide(); break;
        case 12: o->set_xvel((long)st_range(21) - 10); o->set_xacel((long)st_range(3) - 1); o->set_gravity(st_range(2)); break;
        case 13: o->x = (long)st_range(w * OB_TILE) - 10; o->y = (long)st_range(h * OB_TILE) - 10; o->set_gravity(st_range(2)); break;
        case 14: o->set_hp(st_range(3) == 0 ? 0 : o->hp()); r = o->alive(); break;
        case 15: o->set_state((character_state)(st_range(2) ? 3 : 7 + st_range(2))); break;
        case 16: o->set_xvel((long)st_range(9) - 4); o->direction = st_range(2) ? 1 : -1; o->set_state(running); break;
        case 17:
          o->set_state(start_run_jump); o->set_xvel((long)st_range(3) - 1); o->next_sequence(); break;
        case 18:
          o->set_state(st_range(2) ? flinch_up : flinch_down); o->set_gravity(st_range(2)); o->next_sequence(); break;
        case 19:
          o->set_gravity(0); o->set_xvel(-1 - (long)st_range(3)); o->set_state(stopped); r = o->mover(0, 0, 0); break;
        case 20:
          o->set_gravity(0); o->set_xvel(0); o->set_state(running); r = o->mover(0, 0, 0); break;
        case 21:
          o->set_state(run_jump); o->set_yvel(1 + (long)st_range(4)); r = o->mover((int)st_range(3) - 1, 0, 0); break;
        case 22:
          o->x = (long)st_range(w * OB_TILE - 20) + 8; o->y = (h - 1) * OB_TILE + 7 + st_range(3); o->set_gravity(0); o->stop();
          if (st_range(2)) o->set_xvel((long)st_range(9) - 4);
          break;
        case 23:
          o->direction = st_range(2) ? 1 : -1; o->set_state(run_jump); o->set_xvel((long)st_range(3) - 1); o->set_gravity(1);
          r = o->mover(st_range(3) == 0 ? 0 : (int)st_range(3) - 1, -1 + (int)st_range(2), 0); break;
        default: o->stop(); break;
      }
      st_out(tag, (unsigned long)r);
      ob_snap("phys_o", o);
      ob_cache_state("phys_cache");        // number and order of the cash.fig()/foret() touches
      if (world < 1 && step < 25) ob_print_obj("ph", o);
      // keep objects inside a sane region so the tile arithmetic stays in range
      if (o->x < -60 || o->x > w * OB_TILE + 60 || o->y < -60 || o->y > h * OB_TILE + 60)
      {
        o->x = (long)st_range(w * OB_TILE - 20) + 8;
        o->y = (long)st_range(h * OB_TILE - 30);
        o->stop();
      }
    }
    if (alias) alias->lvars = NULL;
    for (int i = 0; i < n; i++) delete objs[i];
    ob_free_level(current_level);
    ob_teardown_world();
  }
}

// ================================================================= draw
ST_TEST(objects_draw)
{
  st_seed(0x0b1ec704);
  for (int world = 0; world < 12; world++)
  {
    ob_setup_world(world);
    current_level = ob_level(12, 8);
    // screen, palette, filter
    palette *pl = new palette(256);
    color *c = (color *)pl->addr();
    for (int i = 0; i < 256; i++)
    {
      if (st_range(8) == 0) c[i].red = c[i].green = c[i].blue = 0;
      else { c[i].red = st_rand(); c[i].green = st_rand(); c[i].blue = st_rand(); }
    }
    color_filter *cf = new color_filter(pl);
    int sw = 60 + st_range(60), sh = 40 + st_range(40);
    image *scr = new image(sw, sh + 3, NULL, 2);
    scr->set_clip(st_range(10), st_range(8), sw - 1 - st_range(10), sh - 1 - st_range(8));
    scr->clear_dirties();
    screen = scr;
    pal = pl;
    color_table = cf;
    view *v = (view *)calloc(1, sizeof(view));
    v->cx1 = st_range(8); v->cy1 = st_range(8); v->cx2 = sw - 1 - st_range(8); v->cy2 = sh - 1 - st_range(8);
    v->pan_x = st_range(30); v->pan_y = st_range(30);
    int n = 4;
    game_object *objs[4];
    for (int i = 0; i < n; i++)
      objs[i] = ob_new(st_range(OB_NT), (long)st_range(sw + 20) + 10, (long)st_range(sh + 20) + 12);
    for (int round = 0; round < 200; round++)
    {
      game_object *o = objs[st_range(n)];
      current_vxadd = (long)st_range(40) - 10;
      current_vyadd = (long)st_range(40) - 10;
      o->direction = st_range(2) ? 1 : -1;
      if (st_range(3) == 0) o->direction = 0;
      o->set_state((character_state)st_range(12));
      o->current_frame = st_range(figures[o->otype]->seq[2]->length());
      if (!figures[o->otype]->has_sequence(o->state)) o->state = stopped;
      if (o->current_frame >= o->total_frames()) o->current_frame = 0;
      o->set_fade_count(st_range(3) ? st_range(9) : 0);
      o->set_fade_max(1 + st_range(12));
      int op = st_range(11);
      unsigned char base[1];
      (void)base;
      for (int y = 0; y < sh + 3; y++)
        for (int x = 0; x < sw; x++) scr->scan_line(y)[x] = (x * 7 + y * 13 + world) & 255;
      scr->clear_dirties();
      long x1 = -1, y1 = -1, x2 = -1, y2 = -1;
      current_view = v;
      switch (op)
      {
        case 0: o->picture_space(x1, y1, x2, y2); st_out("pspace", (x1 * 31 + y1) ^ (x2 * 7919 + y2)); break;
        case 1: o->draw_above(v); break;
        case 2: o->draw_trans(st_range(12) - 2, 1 + st_range(12)); break;
        case 3: o->draw_tint(ob_tint_ids[st_range(8)]); break;
        case 4: o->draw_double_tint(ob_tint_ids[st_range(8)], ob_tint_ids[st_range(8)]); break;
        case 5: o->draw_predator(); break;
        case 6: o->drawer(); break;
        case 7: o->draw(); break;
        case 8: o->map_draw(); break;
        case 9:
          if (o->mc == NULL && o->otype < OB_NT)
          {
            int oldt = o->otype;
            o->morph_into(st_range(OB_NT), NULL, 3, 0);
            morph_char *mc = o->mc;
            o->drawer();
            st_out("morph_draw", o->mc == NULL);
            if (o->mc == NULL) delete mc;
            else { o->set_morph_status(NULL); delete mc; }
            o->otype = oldt;
          }
          break;
        default: o->draw_double_tint(ob_tint_ids[0], ob_tint_ids[1]); break;
      }
      st_out("draw_op", op);
      for (int y = 0; y < sh + 3; y++) st_bytes("draw_scr", scr->scan_line(y), sw);
      st_out("dirties", scr->special->dirties.number_nodes());
      ob_cache_state("draw_cache");
      ob_snap("draw_obj", o);
      if (o->otype < OB_NT)
      {
        long a[4] = {o->x_center(), 0, 0, 0};
        st_bytes("xc", a, sizeof(a));
      }
    }
    for (int i = 0; i < n; i++) delete objs[i];
    free(v);
    screen = sv_screen;
    delete scr;
    delete cf;
    delete pl;
    ob_free_level(current_level);
    ob_teardown_world();
  }
}

// ================================================================= damage
ST_TEST(objects_dmg)
{
  st_seed(0x0b1ec705);
  for (int world = 0; world < 10; world++)
  {
    ob_setup_world(world);
    current_level = ob_level(12, 8);
    view *vs[3];
    for (int i = 0; i < 3; i++) { vs[i] = (view *)calloc(1, sizeof(view)); vs[i]->god = st_range(3) == 0; }
    int n = 5;
    game_object *objs[5];
    for (int i = 0; i < n; i++)
    {
      objs[i] = ob_new(st_range(OB_NT), (long)st_range(150), (long)st_range(100));
      if (st_range(2)) objs[i]->set_controller(vs[st_range(3)]);
      if (st_range(3) == 0) objs[i]->set_gravity(1);
      if (st_range(2)) objs[i]->set_hp(1 + st_range(80));
    }
    // weapon / owner relationships: objs[k] may hold objs[j] as its first object
    for (int i = 0; i < n; i++)
      if (st_range(3) == 0) { int j = st_range(n); objs[i]->add_object(objs[j]); }
    for (int round = 0; round < 250; round++)
    {
      game_object *o = objs[st_range(n)], *from = objs[st_range(n)];
      int op = st_range(8);
      long r = 0;
      switch (op)
      {
        case 0: case 1:
          o->do_damage((int)st_range(50) - 5, from, (long)st_range(100) - 20, (long)st_range(100) - 20, (long)st_range(20) - 10,
                       (long)st_range(20) - 10);
          break;
        case 2:
          o->damage_fun((int)st_range(50) - 5, from, 1, 2, (long)st_range(20) - 10, (long)st_range(20) - 10);
          break;
        case 3: r = o->can_hurt(from); break;
        case 4: o->do_flinch(from); break;
        case 5: r = o->facing_attacker((int)st_range(100) - 10); break;
        case 6: r = o->push_range(); o->note_attack(from); break;
        default:
          o->set_hp(st_range(3) == 0 ? 0 : 1 + st_range(60));
          if (st_range(2)) o->set_state(st_range(2) ? dead : stopped);
          o->set_controller(st_range(3) ? vs[st_range(3)] : NULL);
          break;
      }
      st_out("dmg_op", ((unsigned long)op << 16) ^ (unsigned long)r);
      ob_snap("dmg_o", o);
      for (int i = 0; i < 3; i++) st_out("kills", vs[i]->kills + 1000 * vs[i]->god);
      st_out("rand_on", rand_on);
      st_out("cur", current_object == sv_cur);
      if (round % 8 == 7)
        for (int i = 0; i < n; i++)
        {
          objs[i]->set_hp(1 + st_range(60));
          objs[i]->set_state(stopped);
          if (st_range(2)) objs[i]->set_gravity(0);
        }
    }
    for (int i = 0; i < n; i++) { objs[i]->set_controller(NULL); delete objs[i]; }
    for (int i = 0; i < 3; i++) free(vs[i]);
    ob_free_level(current_level);
    ob_teardown_world();
  }
}

// ================================================================= profiling branches
// profiling() is `prof_list!=NULL`: install a prof_list by hand (profile_init needs the profile window) so the
// time_marker / profile_add_time branches around the lisp calls run. The times themselves are not printed (they
// depend on the clock): only that every accumulated entry is a sane non-negative number.
struct prof_info { unsigned short otype; float total_time; };
extern prof_info *prof_list;

ST_TEST(objects_prof)
{
  st_seed(0x0b1ec706);
  ob_setup_world(1);
  current_level = ob_level(12, 8);
  prof_info *saved = prof_list;
  prof_list = (prof_info *)jmalloc(sizeof(prof_info) * OB_NT, "ob prof");
  for (int i = 0; i < OB_NT; i++) { prof_list[i].otype = i; prof_list[i].total_time = 0; }
  st_out("profiling", profiling());
  view *v = (view *)calloc(1, sizeof(view));
  image *scr = new image(120, 90, NULL, 2);     // drawer() paints into the global screen
  screen = scr;
  current_view = v;
  for (int round = 0; round < 80; round++)
  {
    int type = st_range(2);
    game_object *o = ob_new(type, 40 + st_range(100), 40 + st_range(40));    // constructor fun runs under the profiler
    o->set_hp(30);
    for (int k = 0; k < 6; k++)
    {
      switch (st_range(8))
      {
        case 0: st_out("dec", o->decide()); break;
        case 1: st_out("mov", o->move((int)st_range(3) - 1, 0, 0)); break;
        case 2: o->do_damage(3, o, 1, 2, 3, 4); break;
        case 3: o->draw(); break;
        case 4: o->map_draw(); break;
        case 5: o->change_aitype(st_range(9)); break;
        case 6: o->change_type(type); break;
        default: o->set_state(stopped); o->set_hp(30); break;
      }
      ob_snap("prof_o", o);
    }
    delete o;
  }
  int sane = 1;
  for (int i = 0; i < OB_NT; i++) if (!(prof_list[i].total_time >= 0 && prof_list[i].total_time < 3600)) sane = 0;
  st_out("prof_sane", sane);
  jfree(prof_list);
  prof_list = saved;
  screen = sv_screen;
  delete scr;
  free(v);
  ob_free_level(current_level);
  ob_teardown_world();
}

// ================================================================= collisions with other objects and slopes
// objects of the blocking lists placed next to each other (float_tick/try_move/bmove return hit objects, boundary
// setbacks against the figures' damage boundaries) and slopes/walls on the ground row (tick's climb logic).
ST_TEST(objects_coll)
{
  st_seed(0x0b1ec707);
  for (int world = 0; world < 8; world++)
  {
    ob_setup_world(world * 2);
    int w = 12, h = 6;
    current_level = ob_level(w, h);
    // ground row: floor everywhere, with slope (5) / wall (3,4) / ceiling (7) / random (6) tiles on the row above
    for (int x = 0; x < w; x++)
    {
      current_level->map_fg[(h - 1) * w + x] = 1 + (world & 1);
      int r = st_range(5);
      current_level->map_fg[(h - 2) * w + x] = r == 0 ? 5 : r == 1 ? 3 + st_range(2) : r == 2 ? 6 : r == 3 ? 7 : 0;
    }
    int n = 6;
    game_object *objs[6];
    for (int i = 0; i < n; i++)
      objs[i] = ob_new(i % 2 ? 0 : (int)st_range(OB_NT), 20 + (long)st_range(w * OB_TILE - 40), (h - 1) * OB_TILE + 7);
    ob_fill_blocks(current_level, objs, n);
    for (int i = 0; i < n; i++)    // everything blocks, so the boundary code is reached often
    {
      current_level->block_list[i] = objs[i];
      current_level->all_block_list[i] = objs[i];
    }
    current_level->block_total = current_level->all_block_total = n;
    for (int step = 0; step < 300; step++)
    {
      game_object *o = objs[st_range(n)];
      game_object *b = objs[st_range(n)];
      if (st_range(2) && o != b)          // put o close to b, moving towards it
      {
        o->x = b->x + (long)st_range(61) - 30;
        o->y = b->y + (long)st_range(21) - 10;
        o->set_xvel(o->x < b->x ? 1 + (long)st_range(8) : -1 - (long)st_range(8));
        o->set_yvel((long)st_range(7) - 3);
        o->set_gravity(st_range(2));
        o->set_fxvel(st_rand());
        o->set_fyvel(st_rand());
      }
      if (st_range(4) == 0) { o->set_gravity(0); o->y = (h - 1) * OB_TILE + 7 + st_range(2); o->set_yvel(0); o->set_xvel((long)st_range(9) - 4); }
      long r = 0;
      switch (st_range(6))
      {
        case 0: r = ob_ftick_code(o->float_tick()); break;
        case 1: r = o->tick(); break;
        case 2: { int wh = -1; game_object *hit = o->bmove(wh, st_range(2) ? b : NULL); r = (hit != NULL) * 16 + wh; } break;
        case 3: r = o->mover((int)st_range(3) - 1, st_range(5) == 0 ? -1 : 0, 0); break;
        case 4: { long xv = (long)st_range(41) - 20, yv = (long)st_range(21) - 10;
                  game_object *hit = o->try_move(o->x, o->y, xv, yv, 1 + st_range(3)); r = (hit != NULL) * 4096 + xv * 64 + yv; } break;
        default: r = o->move((int)st_range(3) - 1, 0, 0); break;
      }
      st_out("coll", (unsigned long)r);
      ob_snap("coll_o", o);
      ob_cache_state("coll_cache");
      st_out("lt", (last_tile_hit_x << 8) ^ last_tile_hit_y);
      if (o->x < -40 || o->x > w * OB_TILE + 40 || o->y < -40 || o->y > h * OB_TILE + 40)
      {
        o->x = 20 + (long)st_range(w * OB_TILE - 40);
        o->y = (h - 1) * OB_TILE + 7;
        o->stop();
      }
    }
    for (int i = 0; i < n; i++) delete objs[i];
    ob_free_level(current_level);
    ob_teardown_world();
  }
}
#endif
