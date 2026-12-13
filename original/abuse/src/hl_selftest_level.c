#ifdef HEADLESS
// level.c (port level): the level class. A fixture world is fabricated in memory (no game data): fake
// character types with sequences, a fake figure/foretile cache (cash.list filled by hand), a map with
// solid tiles, real game_objects and real views. The real C++ objects.c physics (try_move, mover, tick) and
// the already ported extend/collide/intsect code run on top of it, so the level code is observed through
// positions, lists and file bytes only (never pointers).
//   level_lists : ctor(w,h), add_object(_after), remove/delete_object, to_front/back, find_*, make_not_list,
//                 insert_players, restart, get_random_start, attacker, active lists, remove_light
//   level_geom  : foreground_intersect, vforeground_intersect, boundary_setback, all_boundary_setback,
//                 try_pushback, crush, platform_push, push_characters, wall_push, hurt_radius, send_signal
//   level_tick  : level::tick() with controllers, areas, lighting shutdown, deletion by decide()
//   level_io    : set_size, save()/ctor(spec_directory) round trips, write_*, load_*, helpers
// Not reached here (oracle or review only): draw_objects / draw_areas / interpolate_draw_objects (need a
// screen and window manager), level_loaded_notify music branch, write_cache_prof_info with profiling on.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "hl_selftest.hpp"
#include "lisp.hpp"
#include "lisp_gc.hpp"
#include "clisp.hpp"
#define class struct      // level, cache_list, trans_image, sequence: members are private by default
#include "jwindow.hpp"
#include "event.hpp"
#include "palette.hpp"
#include "filter.hpp"
#include "fonts.hpp"
#include "video.hpp"
#include "dprint.hpp"
#include "objects.hpp"
#include "level.hpp"
#include "view.hpp"
#include "game.hpp"
#include "chars.hpp"
#include "items.hpp"
#include "cache.hpp"
#include "timage.hpp"
#include "loader2.hpp"
#include "light.hpp"
#include "status.hpp"
#include "sbar.hpp"
#include "jrand.hpp"

void calc_bgsize(unsigned short fgw, unsigned short fgh, unsigned short &bgw, unsigned short &bgh);
void get_prof_assoc_filename(char *filename, char *prof_filename);
int locate_var(bFILE *fp, spec_directory *sd, char *str, int size);
extern window_manager *eh;             // game.c
extern palette *pal;                   // loader2.c
extern color_filter *color_table;
extern void *l_max_hp, *l_empty_cache, *l_keep_backup, *l_undefined, *true_symbol;
extern int sshot_fcount;
void *set_symbol_value(void *symbol, void *value);
extern char **object_names;
extern int total_objects;
extern game *the_game;
extern level *current_level;
extern game_object *current_object;
extern view *current_view;
extern view *player_list;

#define LV_NT 6                                  // object types
#define LV_NF 14                                 // figures in the fake cache
#define LV_NTILES 5                              // foreground tiles (0 = BLACK)
#define TL 24                                    // f_wid
#define TH 20                                    // f_hi

static char *lv_names[LV_NT] = { (char *)"PLAYER", (char *)"START", (char *)"BOX", (char *)"PLAT", (char *)"MON", (char *)"FLOAT" };

// cflags: HURT_ALL 1, STOPPABLE 4, CAN_BLOCK 8, HURTABLE 16, PUSHABLE 32, ADD_FRONT 128
static const int lv_cflags[LV_NT] = { 16 | 32 | 128, 0, 8, 8 | 4 | 128, 16 | 32 | 1, 16 };

static character_type *lv_types[LV_NT];
static character_type **lv_save_figures;
static char **lv_save_names;
static int lv_save_total;
static cache_item *lv_save_list;
static long lv_save_total_c, lv_save_last_access;
static int *lv_save_foretiles, lv_save_nfore, lv_save_f_wid, lv_save_f_hi;
static int *lv_save_backtiles, lv_save_nback;
static game *lv_game;
static status_manager *lv_save_stat;
static view *lv_save_player_list;
static level *lv_save_level;
static ushort lv_save_start, lv_save_startpos;
static int lv_save_dev;
static int lv_save_total_weapons;
static void *lv_save_keep_backup, *lv_save_empty_cache;

struct lv_stat : public status_manager
{
  int pushes, pops, updates;
  lv_stat() { pushes = pops = updates = 0; }
  virtual void push(char *name, visual_object *show) { pushes++; }
  virtual void update(int percentage) { updates += percentage; }
  virtual void pop() { pops++; }
};
static lv_stat lv_status;

static boundary *lv_boundary(int tot, unsigned char *pts, int inside_mode)
{
  boundary *b = (boundary *)calloc(1, sizeof(boundary));
  b->tot = tot;
  b->data = (unsigned char *)calloc(2 * tot + 2, 1);
  memcpy(b->data, pts, 2 * tot);
  b->inside = (unsigned char *)calloc(tot + 1, 1);
  for (int i = 0; i < tot; i++)
    b->inside[i] = inside_mode == 0 ? 1 : inside_mode == 1 ? 0 : (st_range(2));
  return b;
}

static trans_image *lv_timage(int w, int h)
{
  trans_image *t = (trans_image *)calloc(1, sizeof(trans_image));
  t->w = w;
  t->h = h;
  return t;
}

// the figure pool: sizes, centres, advance, attack frames and damage boundaries
static void lv_make_figure(figure *f, int w, int h, int mode)
{
  f->forward = lv_timage(w, h);
  f->backward = lv_timage(w, h);
  f->hit_damage = st_range(8);
  f->xcfg = st_range(w);
  f->advance = (mode % 5 == 1) ? 1 : (mode % 5 == 2) ? -1 : 0;
  if (mode % 3 == 0) f->hit = NULL;
  else
  {
    unsigned char hp_[8] = { 0, 0, (unsigned char)(w - 1), 0, (unsigned char)(w - 1), (unsigned char)(h - 1), 0, 0 };
    f->hit = (point_list *)calloc(1, sizeof(point_list));
    f->hit->tot = (mode % 3 == 1) ? 3 : 0;
    f->hit->data = (unsigned char *)calloc(16, 1);
    memcpy(f->hit->data, hp_, 8);
  }
  unsigned char box[10] = { 0, 0, (unsigned char)(w - 1), 0, (unsigned char)(w - 1), (unsigned char)(h - 1),
                            0, (unsigned char)(h - 1), 0, 0 };
  unsigned char tri[8] = { 0, (unsigned char)(h - 1), (unsigned char)(w - 1), 0, (unsigned char)(w / 2), (unsigned char)(h - 1), 0, (unsigned char)(h - 1) };
  if (mode % 4 == 3)
  {
    f->f_damage = lv_boundary(4, tri, 0);
    f->b_damage = lv_boundary(4, tri, 1);
  } else
  {
    f->f_damage = lv_boundary(5, box, 0);
    f->b_damage = lv_boundary(5, box, mode % 2 ? 1 : 0);
  }
}

static void lv_free_boundary(boundary *b)
{
  if (!b) return;
  free(b->data);
  free(b->inside);
  free(b);
}

static foretile *lv_tiles[LV_NTILES];
static figure *lv_figs[LV_NF];
static int lv_up;                                  // fixture installed

// the world: figures, character types (with sequences), foretile boundaries, cache list, globals
static void lv_dprint(char *s) { printf("dprintf: %s", s); }
static void lv_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: the test is malformed\n");
  fflush(stdout);
  buf[0] = 0;
  exit(3);                                   // lbreak must never wait for stdin
}

static void lv_install(void)
{
  setvbuf(stdout, NULL, _IOLBF, 0);          // a crash must not lose the lines before it
  set_dprinter(lv_dprint);
  set_dgetter(lv_dget);
  lisp_init(0xf000, 0x400000);
  lv_save_figures = figures;
  lv_save_names = object_names;
  lv_save_total = total_objects;
  lv_save_list = cash.list;
  lv_save_total_c = cash.total;
  lv_save_last_access = cash.last_access;
  lv_save_foretiles = foretiles;
  lv_save_nfore = nforetiles;
  lv_save_backtiles = backtiles;
  lv_save_nback = nbacktiles;
  lv_save_f_wid = f_wid;
  lv_save_f_hi = f_hi;
  lv_save_stat = stat_man;
  lv_save_player_list = player_list;
  lv_save_level = current_level;
  lv_save_start = current_start_type;
  lv_save_startpos = start_position_type;
  lv_save_dev = dev;
  lv_save_total_weapons = total_weapons;
  total_weapons = 0;

  f_wid = TL;
  f_hi = TH;
  object_names = lv_names;
  total_objects = LV_NT;
  current_start_type = 0;
  start_position_type = 1;
  dev = 0;
  stat_man = &lv_status;
  player_list = NULL;
  lv_save_keep_backup = l_keep_backup;
  lv_save_empty_cache = l_empty_cache;
  l_keep_backup = make_find_symbol("keep_backup");      // left undefined: save() makes no backup
  l_empty_cache = make_find_symbol("empty_cache");
  set_symbol_value(l_empty_cache, new_lisp_number(1));   // skips the cache profile loading (needs the real cache)
  l_max_hp = make_find_symbol("max_hp");
  set_symbol_value(l_max_hp, new_lisp_number(100));
  {
    // symbol_str() would otherwise try to load lisp/english.lsp
    int sp = current_space;
    current_space = PERM_SPACE;
    set_symbol_value(make_find_symbol("too_big"), new_lisp_string((char *)"level too big"));
    set_symbol_value(make_find_symbol("loading"), new_lisp_string((char *)"loading %s"));
    current_space = sp;
  }

  lv_game = (game *)calloc(1, sizeof(game));
  the_game = lv_game;

  // cache: ids 0..LV_NF-1 figures, LV_NF..LV_NF+LV_NTILES-1 foretiles
  int nitems = LV_NF + LV_NTILES;
  cash.list = (cache_item *)calloc(nitems, sizeof(cache_item));
  cash.total = nitems;
  cash.last_access = 1;
  for (int i = 0; i < nitems; i++) { cash.list[i].last_access = 1; cash.list[i].file_number = 0; }

  for (int i = 0; i < LV_NF; i++)
  {
    lv_figs[i] = (figure *)calloc(1, sizeof(figure));
    lv_make_figure(lv_figs[i], 4 + st_range(20), 6 + st_range(18), i);
    cash.list[i].data = lv_figs[i];
  }

  // tiles: 0 BLACK (no points), 1 solid block, 2 floor slab, 3 slope, 4 random polygon
  for (int t = 0; t < LV_NTILES; t++)
  {
    foretile *ft = (foretile *)calloc(1, sizeof(foretile));
    unsigned char pts[12];
    int n = 0;
    if (t == 1)
    {
      unsigned char p[10] = { 0, 0, TL - 1, 0, TL - 1, TH - 1, 0, TH - 1, 0, 0 };
      memcpy(pts, p, 10); n = 5;
    } else if (t == 2)
    {
      unsigned char p[10] = { 0, TH / 2, TL - 1, TH / 2, TL - 1, TH - 1, 0, TH - 1, 0, TH / 2 };
      memcpy(pts, p, 10); n = 5;
    } else if (t == 3)
    {
      unsigned char p[8] = { 0, TH - 1, TL - 1, 0, TL - 1, TH - 1, 0, TH - 1 };
      memcpy(pts, p, 8); n = 4;
    } else if (t == 4)
    {
      n = 6;
      for (int i = 0; i < n - 1; i++) { pts[2 * i] = st_range(TL); pts[2 * i + 1] = st_range(TH); }
      pts[2 * (n - 1)] = pts[0]; pts[2 * (n - 1) + 1] = pts[1];
    }
    ft->points = n ? lv_boundary(n, pts, t == 4 ? 2 : 0) : lv_boundary(0, pts, 0);
    ft->next = 0;
    ft->damage = 0;
    ft->ylevel = 255;
    lv_tiles[t] = ft;
    cash.list[LV_NF + t].data = ft;
  }
  foretiles = (int *)calloc(LV_NTILES + 1, sizeof(int));
  for (int t = 0; t < LV_NTILES; t++) foretiles[t] = LV_NF + t;
  nforetiles = LV_NTILES;
  backtiles = (int *)calloc(4, sizeof(int));
  nbacktiles = 2;

  // character types: states stopped(2) running(10) run_jump(4) run_jump_fall(5) start_run_jump(3)
  // end_run_jump(6) dieing(1) dead(0)
  for (int t = 0; t < LV_NT; t++)
  {
    character_type *c = (character_type *)calloc(1, sizeof(character_type));
    c->ts = MAX_STATE;
    c->tiv = 3;
    c->tv = 3;
    c->seq = (sequence **)calloc(MAX_STATE, sizeof(sequence *));
    c->seq_syms = (void **)calloc(MAX_STATE, sizeof(void *));
    c->vars = (void **)calloc(c->tiv, sizeof(void *));
    c->var_index = (short *)calloc(c->tiv, sizeof(short));
    static const int states[8] = { stopped, running, run_jump, run_jump_fall, start_run_jump, end_run_jump, dieing, dead };
    int nst = (t == 1) ? 1 : 8;                    // START has only a stopped state
    for (int k = 0; k < nst; k++)
    {
      int s = states[k];
      int total = 1 + st_range(3);
      int *ids = (int *)jmalloc(total * sizeof(int), "lv ids");   // ~sequence() jfrees it
      for (int f = 0; f < total; f++) ids[f] = (t * 2 + (k + f) % 2 + k) % LV_NF;
      c->seq[s] = new sequence(ids, total);
      char nm[40];
      sprintf(nm, "state_%d", s);
      c->seq_syms[s] = make_find_symbol(nm);
    }
    char vn[40];
    sprintf(vn, "lv_var_a%d", t);
    c->vars[0] = make_find_symbol(vn);
    c->var_index[0] = 0;
    sprintf(vn, "lv_var_b%d", t);
    c->vars[1] = make_find_symbol(vn);
    c->var_index[1] = 2;
    sprintf(vn, "lv_var_c%d", t);                   // tv = 3: every lvar slot 0..tv-1 has a name (save() relies on it)
    c->vars[2] = make_find_symbol(vn);
    c->var_index[2] = 1;
    c->cflags = lv_cflags[t];
    c->rangex = 40 + 10 * t;
    c->rangey = 30 + 8 * t;
    c->draw_rangex = 80 + 20 * t;
    c->draw_rangey = 70 + 5 * t;
    c->morph_power = (t == 4) ? 5 : 0;          // only read by level::tick() for controlled objects of another type
    // abilities: start_hp start_accel stop_accel jump_xvel jump_yvel run_top jump_top tint push_xrange walk_top
    int ab[TOTAL_ABILITIES] = { 20 + 3 * t, 2 + t, 3, 6 + t, -12 - 2 * t, 5 + t, 6, 0, 3 + 2 * t, 4 };
    for (int a = 0; a < TOTAL_ABILITIES; a++) c->abil[a] = ab[a];
    lv_types[t] = c;
  }
  figures = (character_type **)calloc(LV_NT, sizeof(character_type *));
  for (int t = 0; t < LV_NT; t++) figures[t] = lv_types[t];
  lv_up = 1;
}

#ifdef HL_COVERAGE
extern "C" void __gcov_dump(void);   // the selftest runner leaves through _exit(): flush the counters ourselves
#endif
static void lv_uninstall(void)
{
  for (int t = 0; t < LV_NT; t++)
  {
    character_type *c = lv_types[t];
    for (int s = 0; s < MAX_STATE; s++)
      if (c->seq[s]) delete c->seq[s];
    free(c->seq); free(c->seq_syms); free(c->vars); free(c->var_index);
    free(c);
  }
  free(figures);
  for (int i = 0; i < LV_NF; i++)
  {
    figure *f = lv_figs[i];
    free(f->forward); free(f->backward);
    if (f->hit) { free(f->hit->data); free(f->hit); }
    lv_free_boundary((boundary *)f->f_damage);
    lv_free_boundary((boundary *)f->b_damage);
    free(f);
  }
  for (int t = 0; t < LV_NTILES; t++) { lv_free_boundary(lv_tiles[t]->points); free(lv_tiles[t]); }
  free(foretiles);
  free(backtiles);
  free(cash.list);
  free(lv_game);
  figures = lv_save_figures;
  object_names = lv_save_names;
  total_objects = lv_save_total;
  cash.list = lv_save_list;
  cash.total = lv_save_total_c;
  cash.last_access = lv_save_last_access;
  foretiles = lv_save_foretiles;
  nforetiles = lv_save_nfore;
  backtiles = lv_save_backtiles;
  nbacktiles = lv_save_nback;
  f_wid = lv_save_f_wid;
  f_hi = lv_save_f_hi;
  stat_man = lv_save_stat;
  player_list = lv_save_player_list;
  current_level = lv_save_level;
  current_start_type = lv_save_start;
  start_position_type = lv_save_startpos;
  dev = lv_save_dev;
  total_weapons = lv_save_total_weapons;
  l_keep_backup = lv_save_keep_backup;
  l_empty_cache = lv_save_empty_cache;
  the_game = NULL;
  lisp_uninit();
  lv_up = 0;
#ifdef HL_COVERAGE
  __gcov_dump();
#endif
}

// ------------------------------------------------------------------------------------------------
// objects and observation

#define LV_MAXOBJ 40
static game_object *lv_objs[LV_MAXOBJ];
static int lv_nobj;

static int lv_idx(game_object *o)
{
  if (!o) return -1;
  for (int i = 0; i < lv_nobj; i++) if (lv_objs[i] == o) return i;
  return 99;
}

static game_object *lv_new_object(int type, long x, long y)
{
  game_object *o = new game_object(type, 1);
  o->x = x; o->y = y; o->last_x = x; o->last_y = y;
  o->direction = st_range(2) ? 1 : -1;
  o->state = stopped;
  o->current_frame = 0;
  o->set_hp(5 + st_range(30));
  if (lv_nobj < LV_MAXOBJ) lv_objs[lv_nobj++] = o;
  return o;
}

static void lv_dump_obj(const char *tag, game_object *o)
{
  if (!o) { printf("%s NULL\n", tag); return; }
  printf("%s #%d t=%u x=%ld y=%ld lx=%ld ly=%ld st=%d fr=%d dir=%d act=%d hp=%u fl=%u xv=%ld yv=%ld xa=%ld ya=%ld fx=%u,%u g=%u ai=%u,%u mp=%u,%u\n",
         tag, lv_idx(o), (unsigned)o->otype, (long)o->x, (long)o->y, (long)o->last_x, (long)o->last_y, (int)o->state,
         (int)o->current_frame, (int)o->direction, (int)o->active, (unsigned)o->hp(), (unsigned)o->flags(),
         (long)o->xvel(), (long)o->yvel(), (long)o->xacel(), (long)o->yacel(), (unsigned)o->fx(), (unsigned)o->fy(),
         (unsigned)o->gravity(), (unsigned)o->aistate(), (unsigned)o->aistate_time(), (unsigned)o->mp(), (unsigned)o->fmp());
}

static void lv_dump_list(const char *tag, game_object **l, int total)
{
  printf("%s n=%d:", tag, total);
  for (int i = 0; i < total; i++) printf(" %d", lv_idx(l[i]));
  printf("\n");
}

static void lv_dump_level(const char *tag, level *lev, int full)
{
  printf("%s LEVEL tot=%ld ctick=%lu fg=%ux%u bg=%ux%u name=%s first=%s", tag, (long)lev->total_objs,
         (unsigned long)lev->tick_counter(), lev->fg_width, lev->fg_height, lev->bg_width, lev->bg_height,
         lev->Name ? lev->Name : "(null)", lev->first_name ? lev->first_name : "(null)");
  printf(" order:");
  int n = 0;
  for (game_object *o = lev->first; o && n < 100; o = o->next, n++) printf(" %d", lv_idx(o));
  printf(" last=%d active:", lv_idx(lev->last));
  n = 0;
  for (game_object *o = lev->first_active; o && n < 100; o = o->next_active, n++) printf(" %d", lv_idx(o));
  printf("\n");
  lv_dump_list("  attack", lev->attack_list, lev->attack_total);
  lv_dump_list("  target", lev->target_list, lev->target_total);
  lv_dump_list("  block", lev->block_list, lev->block_total);
  lv_dump_list("  allblk", lev->all_block_list, lev->all_block_total);
  if (full)
    for (game_object *o = lev->first; o; o = o->next) lv_dump_obj("   obj", o);
}

static void lv_forget(void) { lv_nobj = 0; }

// a fresh level: the ctor puts solid tiles (1) on the border; some random tiles inside
static level *lv_make_level(int w, int h, int fill)
{
  level *lev = new level(w, h, (char *)"lvtest");
  current_level = lev;
  for (int i = 0; i < fill; i++)
  {
    int x = 1 + st_range(w - 2), y = 1 + st_range(h - 2);
    lev->put_fg(x, y, 1 + st_range(LV_NTILES - 1));
  }
  return lev;
}

static void lv_free_level(level *lev)
{
  while (player_list)
  {
    view *v = player_list;
    player_list = player_list->next;
    delete v;
  }
  delete lev;
  current_level = NULL;
  lv_forget();
}

// the level dies while the players' views still exist: ~level() -> load_fail() removes their focus objects first
static void lv_free_level_players_first(level *lev)
{
  current_level = lev;
  delete lev;
  while (player_list)
  {
    view *v = player_list;
    player_list = player_list->next;
    delete v;
  }
  current_level = NULL;
  lv_forget();
}

// objects scattered in a level, appended through the real add_object paths
static void lv_populate(level *lev, int n, int w, int h)
{
  for (int i = 0; i < n; i++)
  {
    int type = st_range(LV_NT);
    game_object *o = lv_new_object(type, TL + st_range((w - 2) * TL), TH + st_range((h - 2) * TH));
    if (st_range(3) == 0 && lev->first) lev->add_object_after(o, lv_objs[st_range(lv_nobj - 1)]);
    else lev->add_object(o);
  }
}

// ------------------------------------------------------------------------------------------------
// group 1: lists, searches, players

static void lv_lisp_type_list(void **list, int n, int *types)
{
  void *l = NULL;
  for (int i = n - 1; i >= 0; i--) push_onto_list(new_lisp_number(types[i]), l);
  *list = l;
}

ST_TEST(level_lists)
{
  st_seed(0x1e5a11);
  lv_install();
  for (int round = 0; round < 60; round++)
  {
    lv_forget();
    int w = 8 + st_range(10), h = 6 + st_range(8);
    level *lev = lv_make_level(w, h, 0);
    printf("round %d new level %d %d: fg=%u,%u bg=%u,%u map:", round, w, h, lev->foreground_width(), lev->foreground_height(),
           lev->background_width(), lev->background_height());
    unsigned fnv = 2166136261u;
    for (int i = 0; i < w * h; i++) { fnv ^= lev->map_fg[i]; fnv *= 16777619u; }
    printf(" %08x name=%s first=%d\n", fnv, lev->name(), lev->first_name == NULL);

    int n = 6 + st_range(14);
    lv_populate(lev, n, w, h);
    lv_dump_level("pop", lev, 1);

    // find_* over the whole list
    for (int k = 0; k < 6; k++)
    {
      int t = st_range(LV_NT), skip = st_range(4);
      lv_dump_obj("find_type", lev->find_type(t, skip));
      long x = st_range(w * TL), y = st_range(h * TH);
      lv_dump_obj("find_object", lev->find_object(x, y));
    }

    // active lists: unactivate, add_actives (with pull_actives through links), add_drawables
    for (int k = 0; k < 4; k++)
    {
      // links between objects (pull_actives) and one linked light
      if (lv_nobj > 2)
      {
        int a = st_range(lv_nobj), b = st_range(lv_nobj);
        if (a != b) { lv_objs[a]->add_object(lv_objs[b]); }
        if (st_range(4) == 0) { int c = st_range(lv_nobj); if (c != a) lv_objs[a]->add_object(lv_objs[c]); }
      }
      lev->unactivate_all();
      long x1 = st_range(w * TL), y1 = st_range(h * TH);
      long x2 = x1 + st_range(w * TL), y2 = y1 + st_range(h * TH);
      int t = lev->add_actives(x1, y1, x2, y2);
      printf("add_actives (%ld %ld %ld %ld) = %d\n", x1, y1, x2, y2, t);
      lv_dump_level(" after", lev, 0);
      long dx1 = st_range(w * TL), dy1 = st_range(h * TH);
      int dt = lev->add_drawables(dx1, dy1, dx1 + st_range(w * TL), dy1 + st_range(h * TH));
      printf("add_drawables = %d\n", dt);
      lv_dump_level(" drawn", lev, 0);
      if (st_range(3) == 0)
      {
        lev->clear_active_list();
        int dt2 = lev->add_drawables(0, 0, w * TL, h * TH);
        printf("add_drawables(first pass) = %d\n", dt2);
        lv_dump_level(" firstpass", lev, 0);
      }
    }

    // closest / xclosest / xrange among active objects
    lev->unactivate_all();
    lev->add_actives(0, 0, w * TL, h * TH);
    for (int k = 0; k < 8; k++)
    {
      int t = st_range(LV_NT);
      int x = st_range(w * TL), y = st_range(h * TH);
      game_object *who = lv_nobj && st_range(2) ? lv_objs[st_range(lv_nobj)] : NULL;
      lv_dump_obj("find_closest", lev->find_closest(x, y, t, who));
      lv_dump_obj("find_xclosest", lev->find_xclosest(x, y, t, who));
      lv_dump_obj("find_xrange", lev->find_xrange(x, y, t, 1 + st_range(200)));
      lv_dump_obj("find_self", lev->find_self(who));
    }

    // find_object_in_area / in_angle with a lisp list of types (the Lisp heap is the tmp space; mark/restore)
    {
      void *m = mark_heap(TMP_SPACE);
      for (int k = 0; k < 6; k++)
      {
        int ntypes = 1 + st_range(3), types[3];
        for (int i = 0; i < ntypes; i++) types[i] = st_range(LV_NT);
        void *list = NULL;
        p_ref r1(list);
        lv_lisp_type_list(&list, ntypes, types);
        long x = st_range(w * TL), y = st_range(h * TH);
        game_object *who = lv_nobj && st_range(2) ? lv_objs[st_range(lv_nobj)] : NULL;
        long ax1 = st_range(w * TL / 2), ay1 = st_range(h * TH / 2);
        lv_dump_obj("in_area", lev->find_object_in_area(x, y, ax1, ay1, ax1 + st_range(w * TL), ay1 + st_range(h * TH),
                                                        list, who));
        long a1 = (long)st_range(360) - 180, a2 = (long)st_range(360) - 180;
        lv_dump_obj("in_angle", lev->find_object_in_angle(x, y, a1, a2, list, who));
        lv_dump_obj("in_angle_all", lev->find_object_in_angle(x, y, -400, 400, list, NULL));
      }
      restore_heap(m, TMP_SPACE);
    }

    // object lists: make_not_list against a random subset
    {
      object_node *sub = NULL, *tail = NULL;
      for (int i = 0; i < lv_nobj; i++)
        if (st_range(3) == 0)
        {
          object_node *q = new object_node(lv_objs[i], NULL);
          if (sub) tail->next = q; else sub = q;
          tail = q;
        }
      object_node *nl = lev->make_not_list(sub);
      printf("not_list:");
      for (object_node *q = nl; q; q = q->next) printf(" %d", lv_idx(q->me));
      printf("\n");
      delete_object_list(nl);
      delete_object_list(sub);
      object_node *all = lev->make_not_list(NULL);
      int cnt = 0;
      for (object_node *q = all; q; q = q->next) cnt++;
      printf("not_list(NULL) count=%d\n", cnt);
      delete_object_list(all);
    }

    // to_front / to_back / remove / delete / add_object_after
    for (int k = 0; k < 8 && lv_nobj; k++)
    {
      game_object *o = lv_objs[st_range(lv_nobj)];
      int op = st_range(5);
      if (op == 0) lev->to_front(o);
      else if (op == 1) lev->to_back(o);
      else if (op == 2)
      {
        lev->remove_object(o);
        printf("removed %d\n", lv_idx(o));
        game_object *aft = st_range(2) ? NULL : lv_objs[st_range(lv_nobj)];
        if (aft == o) aft = NULL;          // adding an object after itself would build a cycle (C++ does the same)
        lev->add_object_after(o, aft);
      } else if (op == 3)
      {
        // remove with the KNOWN flag: links to it disappear
        o->set_flags(o->flags() | KNOWN_FLAG);
        for (int i = 0; i < lv_nobj; i++)
          if (lv_objs[i] != o && st_range(3) == 0 && lv_objs[i]->tobjs < 200) lv_objs[i]->add_object(o);
        lev->remove_object(o);
        int still = 0;
        for (int i = 0; i < lv_nobj; i++)
          for (int j = 0; j < lv_objs[i]->tobjs; j++) if (lv_objs[i]->objs[j] == o) still++;
        printf("remove known: links to it left=%d\n", still);
        lev->add_object(o);
      } else lev->remove_object(o), lev->add_object_after(o, NULL), lev->remove_object(o), lev->add_object(o);
      lv_dump_level(" mut", lev, 0);
    }

    // delete some objects through the level (also removes them from the block lists)
    lev->unactivate_all();
    lev->add_actives(0, 0, w * TL, h * TH);
    for (int k = 0; k < 3 && lev->first; k++)
    {
      game_object *o = lev->first;
      if (st_range(2)) o = lev->last;
      int idx = lv_idx(o);
      lev->delete_object(o);
      for (int i = 0; i < lv_nobj; i++) if (lv_objs[i] == o) { lv_objs[i] = lv_objs[lv_nobj - 1]; lv_nobj--; break; }
      printf("deleted %d\n", idx);
      lv_dump_level(" del", lev, 0);
    }
    // removing an object that is not in the level changes nothing
    {
      game_object *stray = lv_new_object(0, 5, 5);
      lev->remove_object(stray);
      lv_dump_level(" stray", lev, 0);
      lv_nobj--;
      delete stray;
    }

    // lights: remove_light of a known light unlinks it from every object
    {
      light_source *ls = add_light_source(1, 10, 10, 2, 8, 0, 0);
      light_source *ls2 = add_light_source(2, 20, 20, 3, 9, 0, 0);
      for (int i = 0; i < lv_nobj; i++)
        if (st_range(2))
        {
          // ls goes last: the C++ loop does not refresh its count after a removal, so a light followed by another
          // one would read past the list and lbreak (preserved bug, avoided here, noted in the report)
          if (st_range(2)) lv_objs[i]->add_light(ls2);
          lv_objs[i]->add_light(ls);
        }
      int linked = 0;
      for (int i = 0; i < lv_nobj; i++) linked += lv_objs[i]->tlights;
      lev->remove_light(ls);
      int left = 0;
      for (int i = 0; i < lv_nobj; i++) left += lv_objs[i]->tlights;
      printf("remove_light linked=%d left=%d known=%d\n", linked, left, ls2->known);
      delete_all_lights();
      for (int i = 0; i < lv_nobj; i++)
        while (lv_objs[i]->tlights) lv_objs[i]->remove_light(lv_objs[i]->lights[0]);
    }

    // players: views with focus objects, then insert_players / restart / attacker / random start
    {
      int np = 1 + st_range(3);
      int nstarts = st_range(4);
      for (int i = 0; i < nstarts; i++)
      {
        game_object *s = lv_new_object(1, TL + st_range((w - 2) * TL), TH + st_range((h - 2) * TH));
        lev->add_object(s);
      }
      view *f = NULL;
      for (int i = 0; i < np; i++)
      {
        game_object *p = lv_new_object(0, 3 + i, 4 + i);
        f = new view(p, f, i);
        p->set_controller(f);
      }
      player_list = f;
      the_game->first_view = player_list;
      lev->insert_players();
      lv_dump_level(" players", lev, 0);
      lv_dump_obj(" main", lev->main_character());
      for (int k = 0; k < 3; k++)
      {
        game_object *who = lv_objs[st_range(lv_nobj)];
        lv_dump_obj(" attacker", lev->attacker(who));
        printf(" is_attacker=%d\n", lev->is_attacker(who));
      }
      if (nstarts)                       // restart() with views left over and no START object derefs NULL (C++ bug)
        lev->restart();
      for (view *v = player_list; v; v = v->next) lv_dump_obj(" restarted", v->focus);
      for (int k = 0; k < 6; k++)
      {
        int dist = st_range(6) == 0 ? 100000 : st_range(300);
        view *ex = st_range(2) ? player_list : NULL;
        game_object *g = lev->get_random_start(dist, ex);
        lv_dump_obj(" random_start", g);
        printf(" rand_on=%u\n", (unsigned)rand_on);
      }
      // make_view_list (the ctor of views goes through the real create())
      view *vl = lev->make_view_list(1 + st_range(3));
      int nv = 0;
      for (view *v = vl; v; v = v->next, nv++)
        printf(" view_list #%d focus=%d num=%d\n", nv, lv_idx(v->focus), v->player_number);
      for (view *v = vl; v;)
      {
        view *nx = v->next;
        if (v->focus) { lev->remove_object(v->focus); v->focus->set_controller(NULL); delete v->focus; }
        delete v;
        v = nx;
      }
    }
    lv_free_level(lev);
    st_out("round", round);
  }
  lv_uninstall();
}

// ------------------------------------------------------------------------------------------------
// group 2: geometry

static void lv_dump_xy(const char *tag, long a, long b)
{
  printf("%s %ld %ld hit=%ld,%ld\n", tag, a, b, last_tile_hit_x, last_tile_hit_y);
}

ST_TEST(level_geom)
{
  st_seed(0x6e0a);
  lv_install();
  for (int round = 0; round < 40; round++)
  {
    lv_forget();
    int w = 8 + st_range(12), h = 6 + st_range(10);
    level *lev = lv_make_level(w, h, w * h / 3);
    printf("geom round %d %dx%d\n", round, w, h);

    // foreground_intersect / vforeground_intersect on random segments (some slightly outside the map)
    for (int k = 0; k < 160; k++)
    {
      long span = st_range(4) == 0 ? 3 * TL : 10 * TL;
      long x1 = (long)st_range(w * TL + 40) - 20, y1 = (long)st_range(h * TH + 40) - 20;
      long x2 = x1 + (long)st_range(2 * span) - span, y2 = y1 + (long)st_range(2 * span) - span;
      if (st_range(6) == 0) x2 = x1;
      if (st_range(6) == 0) y2 = y1;
      if (x1 < 0) x1 = 0;
      if (y1 < 0) y1 = 0;
      if (x2 < -10) x2 = -10;
      if (y2 < -10) y2 = -10;
      last_tile_hit_x = last_tile_hit_y = -7;
      long ox2 = x2, oy2 = y2;
      lev->foreground_intersect(x1, y1, x2, y2);
      printf("fi (%ld,%ld)->(%ld,%ld) = ", x1, y1, ox2, oy2);
      lv_dump_xy("", x2, y2);
      long vy2 = y2 = oy2;
      if (x1 >= 0 && y1 >= 0)
      {
        last_tile_hit_x = last_tile_hit_y = -7;
        lev->vforeground_intersect(x1, y1, vy2);
        printf("vfi (%ld,%ld)->%ld = ", x1, y1, oy2);
        lv_dump_xy("", x1, vy2);
      }
    }
    // an all-clear level region: segment fully inside empty space returns unchanged
    lv_free_level(lev);
    st_out("round", round);
  }

  // setback functions and object interactions
  for (int round = 0; round < 80; round++)
  {
    lv_forget();
    int w = 10 + st_range(8), h = 8 + st_range(6);
    level *lev = lv_make_level(w, h, w * h / 8);
    lv_populate(lev, 10 + st_range(10), w, h);
    for (game_object *o = lev->first; o; o = o->next)
    {
      o->state = st_range(8) == 0 ? dieing : st_range(10) == 0 ? dead : stopped;
      if (st_range(3) == 0) o->state = running;
      o->current_frame = st_range(lv_types[o->otype]->seq[o->state] ? lv_types[o->otype]->seq[o->state]->length() : 1);
      if (!lv_types[o->otype]->seq[o->state]) { o->state = stopped; o->current_frame = 0; }
      if (o->current_frame >= lv_types[o->otype]->seq[o->state]->length()) o->current_frame = 0;
    }
    lev->unactivate_all();
    lev->add_actives(0, 0, w * TL, h * TH);
    lv_dump_level("geom", lev, 1);

    for (int k = 0; k < 30; k++)
    {
      game_object *subject = lv_objs[st_range(lv_nobj)];
      long x1 = subject->x, y1 = subject->y - st_range(10);
      long x2 = x1 + (long)st_range(120) - 60, y2 = y1 + (long)st_range(120) - 60;
      long ax2 = x2, ay2 = y2;
      game_object *a = lev->boundary_setback(subject, x1, y1, ax2, ay2);
      long bx2 = x2, by2 = y2;
      game_object *b = lev->all_boundary_setback(subject, x1, y1, bx2, by2);
      printf("setback #%d (%ld,%ld)->(%ld,%ld): block=%d (%ld,%ld) all=%d (%ld,%ld)\n", lv_idx(subject), x1, y1, x2, y2,
             lv_idx(a), ax2, ay2, lv_idx(b), bx2, by2);
      // try_move uses both lists and the foreground
      long xv = (long)st_range(40) - 20, yv = (long)st_range(40) - 20;
      int checks = 1 + st_range(3);
      game_object *h2 = subject->try_move(subject->x, subject->y, xv, yv, checks);
      printf("try_move #%d checks=%d -> %d v=(%ld,%ld)\n", lv_idx(subject), checks, lv_idx(h2), xv, yv);
    }

    for (int k = 0; k < 12; k++)
    {
      game_object *a = lv_objs[st_range(lv_nobj)], *b = lv_objs[st_range(lv_nobj)];
      if (a != b)
      {
        lev->try_pushback(a, b);
        lv_dump_obj("pushback a", a);
        lv_dump_obj("pushback b", b);
      }
    }
    for (int k = 0; k < 6; k++)
    {
      game_object *by = lv_objs[st_range(lv_nobj)];
      int xa = (int)st_range(9) - 4, ya = (int)st_range(9) - 4;
      int r = lev->crush(by, xa, ya);
      printf("crush by #%d (%d,%d) = %d\n", lv_idx(by), xa, ya, r);
      r = lev->platform_push(by, xa, ya);
      printf("platform_push by #%d (%d,%d) = %d\n", lv_idx(by), xa, ya, r);
      // yamount > 0 reads the never assigned tvy (stack garbage in C++): not comparable, review-only
      int pya = ya > 0 ? -ya : ya;
      r = lev->push_characters(by, xa, pya);
      printf("push_characters by #%d (%d,%d) = %d\n", lv_idx(by), xa, pya, r);
      lev->wall_push();
      lev->send_signal(st_range(3));
    }
    lv_dump_level("geom after", lev, 1);

    // hurt_radius
    for (int k = 0; k < 8; k++)
    {
      long x = st_range(w * TL), y = st_range(h * TH), r = (long)st_range(130) - 5, m = (long)st_range(40) - 5;
      game_object *from = lv_objs[st_range(lv_nobj)], *ex = st_range(2) ? lv_objs[st_range(lv_nobj)] : NULL;
      lev->hurt_radius(x, y, r, m, from, ex, st_range(12));
      printf("hurt_radius (%ld,%ld,%ld,%ld)\n", x, y, r, m);
      lv_dump_level(" hurt", lev, 1);
    }
    lv_free_level(lev);
    st_out("round", round);
  }
  lv_uninstall();
}

// ------------------------------------------------------------------------------------------------
// group 3: tick

ST_TEST(level_tick)
{
  st_seed(0x71c4);
  lv_install();
  sshot_fcount = -1;
  for (int round = 0; round < 30; round++)
  {
    lv_forget();
    int w = 12 + st_range(10), h = 8 + st_range(6);
    level *lev = lv_make_level(w, h, w * h / 10);
    lv_populate(lev, 6 + st_range(8), w, h);
    // controllers: player objects with views in a few areas
    int nv = st_range(3);
    view *f = NULL;
    for (int i = 0; i < nv; i++)
    {
      game_object *p = lv_new_object(st_range(3) == 0 ? 4 : 0, TL * (2 + i), TH * 3);
      p->set_mp(200);
      lev->add_object(p);
      f = new view(p, f, i);
      f->ambient = 20 + st_range(30);
      p->set_controller(f);
    }
    player_list = f;
    the_game->first_view = f;
    int na = st_range(3);
    for (int i = 0; i < na; i++)
    {
      area_controller *a = new area_controller(st_range(w * TL / 2), st_range(h * TH / 2), 30 + st_range(w * TL),
                                               30 + st_range(h * TH), lev->area_list);
      a->ambient = st_range(3) ? (long)st_range(60) : -1;
      a->view_xoff = st_range(3) ? (long)st_range(50) : -1;
      a->view_yoff = st_range(3) ? (long)st_range(50) : -1;
      a->active = st_range(2);
      lev->area_list = a;
    }
    shutdown_lighting = st_range(3) ? 0 : 3;
    shutdown_lighting_value = st_range(64);
    massive_frame_panic = st_range(4) == 0 ? 40 : 0;
    // some objects given velocities / flags / hp so they fall, collide and die
    for (game_object *o = lev->first; o; o = o->next)
    {
      if (st_range(3) == 0) o->set_xvel((long)st_range(9) - 4);
      if (st_range(3) == 0) o->set_gravity(1);
      if (st_range(5) == 0) o->set_hp(0);
      if (st_range(6) == 0) o->set_flags(o->flags() | FLAG_JUST_HIT | FLAG_JUST_BLOCKED | FLOATING_FLAG);
    }
    printf("tick round %d %dx%d nv=%d na=%d\n", round, w, h, nv, na);
    for (int step = 0; step < 40; step++)
    {
      for (view *v = player_list; v; v = v->next)
      {
        v->x_suggestion = (int)st_range(3) - 1;
        v->y_suggestion = (int)st_range(3) - 1;
        v->b1_suggestion = st_range(2);
        v->b2_suggestion = st_range(3) == 0;
        v->b3_suggestion = st_range(5) == 0;
      }
      if (step % 7 == 0) massive_frame_panic = st_range(5) == 0 ? 40 : (st_range(2) ? 1 : 0);
      lev->unactivate_all();
      lev->add_actives(0, 0, w * TL, h * TH);
      int ret = lev->tick();
      if (step % 5 == 0 || step == 39)
      {
        printf("step %d ret=%d lights=%d,%d panic=%d\n", step, ret, (int)shutdown_lighting, (int)shutdown_lighting_value,
               massive_frame_panic);
        lv_dump_level(" tick", lev, 1);
        for (view *v = player_list; v; v = v->next)
          printf("  view #%d ambient=%d pan=%ld,%ld\n", v->player_number, (int)v->ambient, (long)v->pan_x, (long)v->pan_y);
      }
    }
    lv_free_level(lev);
    st_out("round", round);
  }
  massive_frame_panic = 0;
  shutdown_lighting = shutdown_lighting_value = 0;
  lv_uninstall();
}

// ------------------------------------------------------------------------------------------------
// group 4: size, files, helpers

// the spec directory is parsed (entries printed) and only the data after it is hashed: the C++ directory writer
// emits uninitialised bytes (address-like) in the directory itself, which differ from run to run
static void lv_file_dump(const char *tag, const char *name, long tail = 0)
{
  long start = 0;
  bFILE *bf = open_file((char *)name, (char *)"rb");
  if (!bf->open_failure())
  {
    spec_directory sd(bf);
    start = sd.data_start_offset();
    printf("%s: directory %d entries, data at %ld:", tag, sd.total, start);
    for (int i = 0; i < sd.total; i++)
      printf(" %s/%d/%lu/%lu", sd.entries[i]->name, (int)sd.entries[i]->type, sd.entries[i]->size, sd.entries[i]->offset);
    printf("\n");
  }
  delete bf;
  FILE *f = fopen(name, "rb");
  if (!f) { printf("%s: no file\n", tag); return; }
  fseek(f, 0, SEEK_END);
  long size = ftell(f);
  fseek(f, 0, SEEK_SET);
  unsigned h = 2166136261u, ht = 2166136261u;
  for (long i = 0; i < size; i++)
  {
    int c = fgetc(f);
    if (i < start) continue;
    if (i < size - tail) { h ^= (unsigned)c; h *= 16777619u; }
    else { ht ^= (unsigned)c; ht *= 16777619u; }
  }
  fclose(f);
  if (tail) printf("%s: file %s size=%ld body=%08x tail(%ld)=%08x\n", tag, name, size, h, tail, ht);
  else printf("%s: file %s size=%ld body=%08x\n", tag, name, size, h);
}

static void lv_dump_vars(const char *tag, game_object *o)
{
  printf("%s #%d lvars:", tag, lv_idx(o));
  for (int i = 0; i < figures[o->otype]->tv; i++) printf(" %ld", (long)o->lvars[i]);
  printf("\n");
}


// everything observable about a level: map hashes, options, areas, objects with lvars and links, lights, views
static void lv_dump_world(const char *tag, level *lev)
{
  unsigned fnv = 2166136261u, bnv = 2166136261u;
  for (int i = 0; i < lev->fg_width * lev->fg_height; i++) { fnv ^= lev->map_fg[i]; fnv *= 16777619u; }
  for (int i = 0; i < lev->bg_width * lev->bg_height; i++) { bnv ^= lev->map_bg[i]; bnv *= 16777619u; }
  printf("%s map %08x %08x scroll %ld/%ld %ld/%ld\n", tag, fnv, bnv, (long)bg_xmul, (long)bg_xdiv,
         (long)bg_ymul, (long)bg_ydiv);
  int na = 0;
  for (area_controller *a = lev->area_list; a && na < 50; a = a->next, na++)
    printf("%s area %ld %ld %ld %ld act=%ld amb=%ld off=%ld,%ld spd=%ld,%ld,%ld\n", tag, (long)a->x, (long)a->y, (long)a->w,
           (long)a->h, (long)a->active, (long)a->ambient, (long)a->view_xoff, (long)a->view_yoff, (long)a->ambient_speed,
           (long)a->view_xoff_speed, (long)a->view_yoff_speed);
  lv_dump_level(tag, lev, 1);
  for (game_object *o = lev->first; o; o = o->next)
  {
    lv_dump_vars(" vars", o);
    printf("  links %d:", o->tobjs);
    for (int j = 0; j < o->tobjs; j++) printf(" %d", lv_idx(o->objs[j]));
    printf("  lights %d:", o->tlights);
    for (int j = 0; j < o->tlights; j++) printf(" (%ld,%ld,%ld,%ld)", (long)o->lights[j]->type, (long)o->lights[j]->x,
                                                 (long)o->lights[j]->inner_radius, (long)o->lights[j]->outer_radius);
    printf("\n");
  }
  int nl = 0;
  for (light_source *l = first_light_source; l && nl < 50; l = l->next, nl++)
    printf("%s light %ld %ld %ld in=%ld out=%ld sh=%ld,%ld known=%d\n", tag, (long)l->type, (long)l->x, (long)l->y,
           (long)l->inner_radius, (long)l->outer_radius, (long)l->xshift, (long)l->yshift, (int)l->known);
  for (view *v = player_list; v; v = v->next)
  {
    printf("%s view num=%d focus=%d name=%s cw=%d weapons:", tag, v->player_number, lv_idx(v->focus), v->name, (int)v->current_weapon);
    for (int i = 0; i < total_weapons; i++) printf(" %ld/%ld", (long)v->weapons[i], (long)v->last_weapons[i]);
    printf(" suggest %d,%d,%d\n", (int)v->suggest.send_weapon_change, v->suggest.send_weapon_change ? (int)v->suggest.new_weapon : -1,
           (int)v->suggest.send_view);          // new_weapon is uninitialised until a change is suggested
  }
}

static void lv_register_all(level *lev)
{
  lv_forget();
  for (game_object *o = lev->first; o && lv_nobj < LV_MAXOBJ; o = o->next) lv_objs[lv_nobj++] = o;
}

static void lv_set_players(int np)
{
  // (views get their weapon arrays from total_weapons at construction)
  view *f = NULL;
  for (int i = 0; i < np; i++)
  {
    game_object *p = lv_new_object(0, 40 + 30 * i, 50 + 10 * i);
    f = new view(p, f, i);
    p->set_controller(f);
    sprintf(f->name, "player%d", i);
    f->god = 0;
    f->current_weapon = st_range(3);
    for (int k = 0; k < total_weapons; k++) { f->weapons[k] = -1; f->last_weapons[k] = -1; }
  }
  player_list = f;
  the_game->first_view = player_list;
}


// ---- file patching helpers (the C++ loader is exercised with damaged or older files) ----
static long lv_entry_offset(const char *fn, const char *name)
{
  long r = -1;
  bFILE *bf = open_file((char *)fn, (char *)"rb");
  if (!bf->open_failure())
  {
    spec_directory sd(bf);
    spec_entry *e = sd.find((char *)name);
    if (e) r = e->offset;
  }
  delete bf;
  return r;
}

static void lv_patch_bytes(const char *fn, long off, const void *b, int n)
{
  FILE *f = fopen(fn, "r+b");
  if (!f) return;
  fseek(f, off, SEEK_SET);
  fwrite(b, 1, n, f);
  fclose(f);
}

static long lv_peek_long(const char *fn, long off)
{
  FILE *f = fopen(fn, "rb");
  if (!f) return 0;
  fseek(f, off, SEEK_SET);
  unsigned char b[4] = { 0, 0, 0, 0 };
  if (fread(b, 1, 4, f) != 4) { fclose(f); return 0; }
  fclose(f);
  return (long)(b[0] | (b[1] << 8) | (b[2] << 16) | ((unsigned)b[3] << 24));
}

// the directory is at the start of the file: turn the first letter of one entry name into an X
static void lv_rename_entry(const char *fn, const char *name)
{
  FILE *f = fopen(fn, "r+b");
  if (!f) return;
  static unsigned char buf[6000];
  size_t n = fread(buf, 1, sizeof(buf), f);
  size_t len = strlen(name);
  for (size_t i = 0; i + len <= n; i++)
    if (!memcmp(buf + i, name, len))
    {
      fseek(f, (long)i, SEEK_SET);
      fputc('X', f);
      break;
    }
  fclose(f);
}

static char lv_perm_store[LV_NT][16];
static char *lv_perm_names[LV_NT];

// the saved names are a rotation of the current ones with one unknown type: the loader must remap and drop
static void lv_make_perm_names(void)
{
  int rot = 1 + st_range(LV_NT - 1);
  int unk = st_range(LV_NT);
  for (int i = 0; i < LV_NT; i++)
  {
    if (i == unk) strcpy(lv_perm_store[i], "ZZ_UNKNOWN");
    else strcpy(lv_perm_store[i], lv_names[(i + rot) % LV_NT]);
    lv_perm_names[i] = lv_perm_store[i];
  }
}

static void lv_print_text_file(const char *tag, const char *fn)
{
  FILE *f = fopen(fn, "rb");
  if (!f) { printf("%s: no file\n", tag); return; }
  char line[200];
  int n = 0;
  while (fgets(line, sizeof(line), f) && n < 60) { printf("%s| %s", tag, line); n++; }
  fclose(f);
}

static void lv_io_round(int round, int mode, int variant)
{
  lv_forget();
  total_weapons = (variant & 8) ? 3 : 0;
  int w = 10 + st_range(10), h = 8 + st_range(8);
  level *lev = lv_make_level(w, h, w * h / 4);
  for (int i = 0; i < w * h / 4; i++)
    lev->put_fg(st_range(w), st_range(h), st_range(2) ? st_range(LV_NTILES) | (st_range(3) == 0 ? 0x8000 : 0) : 0);
  for (int i = 0; i < lev->bg_width * lev->bg_height / 3; i++) lev->put_bg(st_range(lev->bg_width), st_range(lev->bg_height), st_range(3));
  bg_xmul = 1 + st_range(4); bg_xdiv = 1 + st_range(9); bg_ymul = 1 + st_range(4); bg_ydiv = 1 + st_range(9);
  lev->ctick = st_range(100000);
  int nareas = st_range(4);
  for (int i = 0; i < nareas; i++)
  {
    area_controller *a = new area_controller(st_range(300), st_range(300), 1 + st_range(200), 1 + st_range(200), lev->area_list);
    a->active = st_range(2); a->ambient = (long)st_range(100) - 1; a->view_xoff = (long)st_range(50) - 1;
    a->view_yoff = (long)st_range(50) - 1; a->ambient_speed = 1 + st_range(5); a->view_xoff_speed = 1 + st_range(5);
    a->view_yoff_speed = 1 + st_range(5);
    lev->area_list = a;
  }
  lv_populate(lev, 6 + st_range(12), w, h);
  lv_set_players(1 + st_range(3));
  for (view *v = player_list; v; v = v->next)
  {
    lev->add_object(v->focus);
    // the view ctor leaves some of the saved view variables uninitialised (they would be written to the file)
    for (int i = 0; i < total_view_vars(); i++) v->set_view_var_value(i, st_range(60));
    v->current_weapon = st_range(3);
    for (int i = 0; i < total_weapons; i++) { v->weapons[i] = (long)st_range(6) - 1; v->last_weapons[i] = v->weapons[i]; }
  }
  lv_register_all(lev);
  for (int i = 0; i < lv_nobj; i++)                // states without a sequence in the type they are remapped to, frames past the end
  {
    game_object *o = lv_objs[i];
    if (o->otype != 1 && st_range(2)) o->state = st_range(2) ? running : run_jump;
    if (st_range(3) == 0) o->current_frame = st_range(6);
  }
  if (variant & 1)                                 // objects at negative positions are deleted by the loader
    for (int i = 0; i < lv_nobj; i++)
      if (lv_objs[i]->otype != 0 && st_range(3) == 0) { lv_objs[i]->x = -3 - st_range(20); }
  for (int i = 0; i < lv_nobj; i++)
  {
    game_object *o = lv_objs[i];
    for (int j = 0; j < figures[o->otype]->tv; j++) o->lvars[j] = (long)st_range(2000) - 1000;
  }
  // links: object to object, light to object
  for (int k = 0; k < 8 && lv_nobj > 2; k++)
  {
    int a = st_range(lv_nobj), b = st_range(lv_nobj);
    if (a != b) lv_objs[a]->add_object(lv_objs[b]);
  }
  int nlights = st_range(4);
  for (int k = 0; k < nlights; k++)
  {
    light_source *ls = add_light_source(1 + st_range(3), st_range(400), st_range(300), 1 + st_range(5), 6 + st_range(20),
                                         st_range(5), st_range(5));
    int nl = st_range(3);
    for (int j = 0; j < nl; j++) lv_objs[st_range(lv_nobj)]->add_light(ls);
  }
  lv_dump_world("before", lev);

  char fn[40];
  sprintf(fn, "lvio_%d_%d.lvl", mode, round);
  if (mode)    // a level loaded from a file always has a first_name; without one save(f,1) writes 2 bytes the directory does not count (C++ bug)
  {
    lev->first_name = (char *)jmalloc(strlen("lvorigin.lvl") + 1, "level first name");
    strcpy(lev->first_name, "lvorigin.lvl");
  }
  if (variant & 1) { lv_make_perm_names(); object_names = lv_perm_names; }
  if ((variant & 16) && mode == 0)                 // keep_backup: the second save copies the first file to levsave.bak
  {
    lev->save(fn, 0);
    set_symbol_value(l_keep_backup, new_lisp_number(1));
  }
  int sr = lev->save(fn, mode);
  if ((variant & 16) && mode == 0)
  {
    set_symbol_value(l_keep_backup, NULL);
    lv_file_dump(" backup", "levsave.bak");
    unlink("levsave.bak");
  }
  if (variant & 1) object_names = lv_names;
  printf("save mode=%d variant=%d -> %d first_name=%s\n", mode, variant, sr, lev->first_name ? lev->first_name : "(null)");
  lv_file_dump(" saved", fn, mode ? 4 + 160 * (100 + eh->font()->height() * 2) : 0);
  lv_dump_world("after_save", lev);
  if (variant & 2)                                 // damaged: dangling links and options that are not longs
  {
    long off = lv_entry_offset(fn, "object_links");
    if (off >= 0 && lv_peek_long(fn, off + 1) > 0) { long bad = 100000; lv_patch_bytes(fn, off + 5, &bad, 4); }
    off = lv_entry_offset(fn, "light_links");
    if (off >= 0 && lv_peek_long(fn, off + 1) > 0) { long bad = 100000; lv_patch_bytes(fn, off + 5, &bad, 4); }
    if (st_range(2)) { lv_rename_entry(fn, "targetable"); printf("renamed targetable\n"); }
    if (st_range(4) == 0) { lv_rename_entry(fn, "describe_names"); printf("renamed describe_names\n"); }
    unsigned char zero = 0;
    off = lv_entry_offset(fn, "bg_scroll_rate");
    if (off >= 0 && st_range(2)) lv_patch_bytes(fn, off, &zero, 1);
    off = lv_entry_offset(fn, "tick_counter");
    if (off >= 0 && st_range(2)) lv_patch_bytes(fn, off, &zero, 1);
    off = lv_entry_offset(fn, "area_list.v1");
    if (off >= 0 && st_range(2)) lv_patch_bytes(fn, off, &zero, 1);
  }
  if ((variant & 4) && mode == 1)                  // entries missing in a savegame: the loader falls back to defaults
  {
    const char *names[4] = { "random_start", "weapon_array", "player_names", get_view_var_name(0) };
    for (int i = 0; i < 4; i++)
      if (st_range(2)) { lv_rename_entry(fn, names[i]); printf("renamed %s\n", names[i]); }
    if (st_range(3) == 0) { lv_rename_entry(fn, "player_info"); printf("renamed player_info\n"); }
  }

  // throw the world away and load it back
  delete_all_lights();
  if (variant & 64) lv_free_level_players_first(lev); else lv_free_level(lev);
  lv_forget();
  lv_set_players(1 + st_range(2));
  bFILE *fp = open_file(fn, "rb");
  printf("open %s -> %d\n", fn, fp->open_failure());
  if (!fp->open_failure())
  {
    spec_directory sd(fp);
    level *nl = new level(&sd, fp, (char *)"lvloaded");
    current_level = nl;
    lv_register_all(nl);
    lv_dump_world("loaded", nl);
    delete fp;
    delete_all_lights();
    if (variant & 64) lv_free_level_players_first(nl); else lv_free_level(nl);
  } else delete fp;
  lv_forget();
  total_weapons = 0;
  if (!getenv("LV_KEEP")) unlink(fn);
}

// a window manager with a small font and a screen: save(file,1) writes a thumb nail through eh->font() and screen
static JCFont *lv_font(void)
{
  int tl = 6 + st_range(4), th = 8 + st_range(4);
  image *letters = new image((short)(tl * 32 - 1), (short)(th * 8 - 1));
  for (int y = 0; y < letters->height(); y++)
    for (int x = 0; x < letters->width(); x++)
      letters->putpixel((short)x, (short)y, st_range(3) == 0 ? 0 : 1 + st_range(255));
  JCFont *f = new JCFont(letters);
  delete letters;
  return f;
}

ST_TEST(level_io)
{
  st_seed(0x10a7);
  lv_install();
  // helper functions
  {
    const char *names[] = { "levels/level01.spe", "noext", "a.b.c", "dir.x/file", "", ".hidden" };
    for (int i = 0; i < 6; i++)
    {
      char out[100];
      memset(out, 'Z', sizeof(out));
      get_prof_assoc_filename((char *)names[i], out);
      printf("prof_assoc '%s' -> '%s'\n", names[i], out);
    }
    unsigned short bw = 0, bh = 0;
    for (int i = 0; i < 40; i++)
    {
      unsigned short fw = st_range(2) ? st_range(65536) : st_range(100), fh = st_range(100);
      calc_bgsize(fw, fh, bw, bh);
      printf("calc_bgsize %u %u -> %u %u\n", fw, fh, bw, bh);
    }
  }

  for (int round = 0; round < 24; round++)
  {
    lv_forget();
    int w = 10 + st_range(10), h = 8 + st_range(8);
    level *lev = lv_make_level(w, h, w * h / 4);
    for (int i = 0; i < w * h / 4; i++) lev->put_fg(st_range(w), st_range(h), st_range(2) ? st_range(LV_NTILES) | (st_range(2) ? 0x4000 : 0) | (st_range(2) ? 0x8000 : 0) : 0);
    for (int i = 0; i < lev->bg_width * lev->bg_height / 3; i++) lev->put_bg(st_range(lev->bg_width), st_range(lev->bg_height), st_range(2));

    // set_size: shrink and grow, content copied (the C++ drops the high bits through get_fg())
    for (int k = 0; k < 3; k++)
    {
      int nw = 4 + st_range(14), nh = 4 + st_range(12);
      if (st_range(5) == 0) { nw = 500; nh = 500; }             // too big: only a help message
      lev->set_size(nw, nh);
      unsigned fnv = 2166136261u, bnv = 2166136261u;
      for (int i = 0; i < lev->fg_width * lev->fg_height; i++) { fnv ^= lev->map_fg[i]; fnv *= 16777619u; }
      for (int i = 0; i < lev->bg_width * lev->bg_height; i++) { bnv ^= lev->map_bg[i]; bnv *= 16777619u; }
      printf("set_size %dx%d -> fg %ux%u bg %ux%u hash %08x %08x\n", nw, nh, lev->fg_width, lev->fg_height,
             lev->bg_width, lev->bg_height, fnv, bnv);
    }
    lv_free_level(lev);
  }
  {
    palette *p = new palette(256);
    for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
    color_filter *cf = new color_filter(p);
    palette *old_pal = pal;
    color_filter *old_ct = color_table;
    pal = p;
    color_table = cf;
    JCFont *font = lv_font();
    image *scr = new image((short)(60 + st_range(300)), (short)(40 + st_range(200)));
    for (int y = 0; y < scr->height(); y++)
      for (int x = 0; x < scr->width(); x++) scr->putpixel((short)x, (short)y, st_range(256));
    window_manager *wm = new window_manager(scr, p, 1 + st_range(255), 1 + st_range(255), 1 + st_range(255), font);
    window_manager *old_eh = eh;
    image *old_screen = screen;
    eh = wm;
    screen = scr;
    for (int round = 0; round < 10; round++) lv_io_round(round, round & 1, 0);
    eh = old_eh;
    screen = old_screen;
    pal = old_pal;
    color_table = old_ct;                  // wm, font, screen, palette and filter are leaked on purpose (test only)
  }
  lv_uninstall();
}

// ---- hand made level files: missing maps, the old object format, damaged entries ----
struct lv_blob { char name[80]; int type; int n; unsigned char d[3000]; };
static lv_blob lv_blobs[96];
static int lv_nblobs;

static lv_blob *lv_bnew(const char *name, int type)
{
  lv_blob *b = &lv_blobs[lv_nblobs++];
  strcpy(b->name, name);
  b->type = type;
  b->n = 0;
  return b;
}
static void lv_bb(lv_blob *b, int v) { b->d[b->n++] = (unsigned char)v; }
static void lv_bs(lv_blob *b, int v) { lv_bb(b, v & 0xff); lv_bb(b, (v >> 8) & 0xff); }
static void lv_bl(lv_blob *b, long v) { lv_bs(b, (int)(v & 0xffff)); lv_bs(b, (int)((v >> 16) & 0xffff)); }
static void lv_bname(lv_blob *b, const char *name) { lv_bb(b, (int)strlen(name) + 1); for (const char *p = name; ; p++) { lv_bb(b, *p); if (!*p) break; } }

static void lv_bwrite(const char *fn)
{
  spec_directory sd;
  for (int i = 0; i < lv_nblobs; i++) sd.add_by_hand(new spec_entry(lv_blobs[i].type, lv_blobs[i].name, NULL, lv_blobs[i].n, 0));
  sd.calc_offsets();
  bFILE *f = sd.write((char *)fn);
  for (int i = 0; i < lv_nblobs; i++) f->write(lv_blobs[i].d, lv_blobs[i].n);
  delete f;
  sd.delete_entries();
  sd.total = 0;                          // delete_entries() leaves total set: the dtor would free the entries again
  lv_nblobs = 0;
}

extern char *state_names[];

static void lv_handmade(int kind, int round)
{
  char fn[40];
  sprintf(fn, "lvhand_%d_%d.lvl", kind, round);
  int w = 6 + st_range(8), h = 5 + st_range(6);
  lv_bnew("Copyright 1995 Crack dot Com, All Rights reserved", SPEC_DATA_ARRAY);
  if (st_range(2))
  {
    lv_blob *b = lv_bnew("first name", SPEC_DATA_ARRAY);
    lv_bname(b, "levels/lvfirst.spe");
  }
  if (kind != 2)           // foreground map; some ids do not exist (>= nforetiles) and some have the seen bit
  {
    lv_blob *b = lv_bnew("fgmap", SPEC_GRUE_FGMAP);
    lv_bl(b, w); lv_bl(b, h);
    for (int i = 0; i < w * h; i++) lv_bs(b, st_range(8) | (st_range(3) == 0 ? 0x8000 : 0));
  }
  if (kind != 1)           // background map; ids >= nbacktiles are cleared
  {
    int bw = w / 8 + 8, bh = h / 8 + 8;
    lv_blob *b = lv_bnew("bgmap", SPEC_GRUE_BGMAP);
    lv_bl(b, bw); lv_bl(b, bh);
    for (int i = 0; i < bw * bh; i++) lv_bs(b, st_range(4));
  }
  if (kind == 3)           // the old object format: no "object_descripitions" entry
  {
    int rot = st_range(LV_NT);
    int ot = LV_NT + 1;
    lv_blob *b = lv_bnew("objects", SPEC_DATA_ARRAY);
    lv_bs(b, ot);
    for (int i = 0; i < ot; i++) lv_bname(b, i < LV_NT ? lv_names[(i + rot) % LV_NT] : "ZZ_OLD");
    int sts[5] = { stopped, running, run_jump, dieing, -1 };
    lv_bs(b, 5);
    for (int i = 0; i < 5; i++) lv_bname(b, sts[i] < 0 ? "no_such_state" : state_names[sts[i]]);
    int n = 6 + st_range(8);
    lv_bl(b, n);
    lv_blob *bt = lv_bnew("type", SPEC_DATA_ARRAY);
    lv_bb(bt, RC_S);
    for (int i = 0; i < n; i++) lv_bs(bt, st_range(8) == 0 ? ot - 1 : st_range(LV_NT));
    lv_blob *bs = lv_bnew("state", SPEC_DATA_ARRAY);
    lv_bb(bs, RC_S);
    for (int i = 0; i < n; i++) lv_bs(bs, st_range(5));
    for (int j = 0; j < TOTAL_OBJECT_VARS; j++)
      if (st_range(2))
      {
        lv_blob *bv = lv_bnew(object_descriptions[j].name, SPEC_DATA_ARRAY);
        int t = object_descriptions[j].type;
        lv_bb(bv, t);
        for (int i = 0; i < n; i++)
        {
          int v = st_range(3);
          if (!strcmp(object_descriptions[j].name, "x")) v = TL + st_range(TL * 6);
          if (!strcmp(object_descriptions[j].name, "y")) v = TH + st_range(TH * 4);
          if (!strcmp(object_descriptions[j].name, "cur_frame")) v = st_range(6);       // past the sequence end: reset to 0
          if (t == RC_C) lv_bb(bv, v); else if (t == RC_S) lv_bs(bv, v); else lv_bl(bv, v);
        }
      }
  }
  lv_bwrite(fn);
  lv_forget();
  lv_set_players(1 + st_range(2));
  bFILE *fp = open_file(fn, "rb");
  if (!fp->open_failure())
  {
    spec_directory sd(fp);
    level *nl = new level(&sd, fp, (char *)"lvhand");
    current_level = nl;
    lv_register_all(nl);
    printf("handmade kind=%d round=%d\n", kind, round);
    lv_dump_world("hand", nl);
    if (kind == 3)
    {
      for (int j = 0; j < TOTAL_OBJECT_VARS; j++)
        printf(" locate_var %s: %d %d %d\n", object_descriptions[j].name, locate_var(fp, &sd, object_descriptions[j].name, 1),
               locate_var(fp, &sd, object_descriptions[j].name, 2), locate_var(fp, &sd, object_descriptions[j].name, 4));
      printf(" locate_var none: %d\n", locate_var(fp, &sd, (char *)"no_such_entry", 4));
    }
    delete fp;
    delete_all_lights();
    lv_free_level(nl);
  } else delete fp;
  lv_forget();
  unlink(fn);
}

ST_TEST(level_files)
{
  st_seed(0xf11e5);
  lv_install();
  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(101), st_range(101), st_range(101));
  color_filter *cf = new color_filter(p);
  palette *old_pal = pal;
  color_filter *old_ct = color_table;
  pal = p;
  color_table = cf;
  JCFont *font = lv_font();
  image *scr = new image((short)(60 + st_range(300)), (short)(40 + st_range(200)));
  for (int y = 0; y < scr->height(); y++)
    for (int x = 0; x < scr->width(); x++) scr->putpixel((short)x, (short)y, st_range(256));
  window_manager *wm = new window_manager(scr, p, 1 + st_range(255), 1 + st_range(255), 1 + st_range(255), font);
  window_manager *old_eh = eh;
  image *old_screen = screen;
  eh = wm;
  screen = scr;

  // round trips with damaged files, permuted names, negative positions, weapons, backups, defaults
  for (int round = 0; round < 40; round++)
  {
    int variant = round < 7 ? (round == 5 ? 64 : (1 << round)) : st_range(128) & ~32;   // bit 32 is unused
    int mode = (variant & 4) ? 1 : (variant & 16) ? 0 : st_range(2);
    lv_io_round(round, mode, variant);
  }

  // hand made files
  for (int round = 0; round < 12; round++) lv_handmade(round % 4 == 0 ? 0 : round % 4, round);

  // level_loaded_notify, write_object_info, add_actives on top of an active list
  for (int round = 0; round < 6; round++)
  {
    lv_forget();
    int w = 8 + st_range(8), h = 6 + st_range(6);
    level *lev = lv_make_level(w, h, 4);
    lv_populate(lev, 8 + st_range(8), w, h);
    for (int i = 0; i < lv_nobj; i++) { lv_objs[i]->set_xvel((long)st_range(100) - 50); lv_objs[i]->set_yvel((long)st_range(100) - 50); }
    lev->first_name = (char *)jmalloc(40, "level first name");
    strcpy(lev->first_name, round & 1 ? "levels/levelzz.spe" : "plain.lvl");
    lev->level_loaded_notify();
    jfree(lev->first_name);
    lev->first_name = NULL;
    lev->level_loaded_notify();                       // uses the level name
    lev->write_object_info((char *)"lvobj.txt");
    lv_print_text_file("object_info", "lvobj.txt");
    unlink("lvobj.txt");
    lev->write_object_info((char *)"no_such_dir/lvobj.txt");
    {
      // find_xclosest: equal x distance, the nearer y wins
      game_object *a = lv_new_object(2, 100, 50), *b = lv_new_object(2, 100, 20), *c = lv_new_object(2, 100, 90);
      lev->add_object(a); lev->add_object(b); lev->add_object(c);
      lev->unactivate_all();
      lev->add_actives(0, 0, w * TL, h * TH);
      lv_dump_obj("xclosest tie", lev->find_xclosest(100, 30, 2, NULL));
      lv_dump_obj("xclosest tie2", lev->find_xclosest(100, 70, 2, NULL));
    }
    lev->unactivate_all();
    int t1 = lev->add_actives(0, 0, w * TL / 2, h * TH);
    int t2 = lev->add_actives(w * TL / 3, 0, w * TL, h * TH);
    printf("add_actives twice = %d %d\n", t1, t2);
    lv_dump_level(" twice", lev, 0);
    lv_free_level(lev);
  }

  eh = old_eh;
  screen = old_screen;
  pal = old_pal;
  color_table = old_ct;
  lv_uninstall();
}
#endif
