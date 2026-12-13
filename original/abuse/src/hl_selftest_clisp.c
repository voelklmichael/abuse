#ifdef HEADLESS
// clisp.c (port clisp): differential tests of the Lisp <-> game glue.
//   clisp_init : the symbols and values that clisp_init registers (difficulty, the state/ability/cflag
//                names, the *_state constants), and get_lprop_number on defined/undefined symbols
//   clisp_fns  : registered builtins that need no game world (counters, flags, rand_on, string
//                builtins convert_slashes/seq, set_game_name, edit_mode, joy/mouse stats)
//   clisp_obj  : object builtins (x, y, velocities, accelerations, fade, targetable, aistate timer...)
//                on a calloc'd game_object, reached through (with_object ...) and as current_object
// Output is captured through set_dprinter (dprintf), so the same text is compared in both builds.
// Lisp errors (lbreak) must never happen here: the dgets hook exits(3) with a marker, and every
// program is well typed. Builtins that need a view, level, figure table, font, screen or file are
// not exercised here (review-only, see the report). No pointer value is printed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // game_object, light_source: members private by default
#include "hl_selftest.hpp"
#include "objects.hpp"
#include "lisp.hpp"

void set_dprinter(void (*stat_fun)(char *));
void set_dgetter(void (*stat_fun)(char *, int));
long get_lprop_number(void *symbol, int def);
extern game_object *current_object;
extern char game_name[50];
extern int light_detail, morph_detail;
extern unsigned short rand_on;   // rand.hpp: unsigned short
extern short ambient_ramp;
extern unsigned char chatting_enabled;

static void ct_print(char *s) { printf("%s", s); }

// lbreak asks dgets for input (lisp.c:112-116); with no handler the test would loop on EOF.
static void ct_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: a clisp test program is malformed\n");
  fflush(stdout);
  buf[0] = 0;
  exit(3);
}

// One line per form: "<tag>.<k> <printed value>". Programs are copied so the source stays intact.
static void ct_form(const char *src, int idx)
{
  char buf[4096];
  strncpy(buf, src, sizeof(buf) - 1);
  buf[sizeof(buf) - 1] = 0;
  char *s = buf;
  int k = 0;
  while (!end_of_program(s))
  {
    void *prog = compile(s);
    void *r = eval(prog);
    printf("F%d.%d ", idx, k++);
    lprint(r);
    printf("\n");
  }
}

// ---------------- clisp_init ----------------

ST_TEST(clisp_init)
{
  lisp_init(0x8000, 0x10000);
  set_dprinter(ct_print);
  set_dgetter(ct_dget);
  printf("== clisp_init\n");
  // clisp_init sets difficulty to the symbol hard (clisp.c:124) and the numeric constants below
  ct_form("difficulty max_hp max_power run_state pause_state menu_state scene_state", 1);
  ct_form("(+ dead running) (+ max_hp max_power) (+ run_state (* 2 pause_state))", 2);
  ct_form("(+ dieing stopped start_run_jump run_jump run_jump_fall end_run_jump)", 3);
  ct_form("(+ hurt_all is_weapon stoppable) (+ unactive_shield need_cache_in)", 8);
  ct_form("(+ flinch_up flinch_down morph_pose)", 4);
  ct_form("(+ start_hp start_accel stop_accel jump_xvel jump_yvel run_top_speed)", 5);
  ct_form("(+ jump_top_speed tint_color push_xrange walk_top_speed)", 6);
  // get_lprop_number: a defined number symbol, a defined non-number, an undefined symbol
  void *n1 = make_find_symbol("clisp_probe_num");
  set_symbol_number(n1, 77);
  void *n2 = make_find_symbol("clisp_probe_word");
  set_symbol_value(n2, make_find_symbol("hard"));
  void *n3 = make_find_symbol("clisp_probe_undefined");
  printf("lprop num=%ld word=%ld undef=%ld\n",
         (long)get_lprop_number(n1, -5), (long)get_lprop_number(n2, -5), (long)get_lprop_number(n3, -5));
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------------- clisp_fns: builtins without a game world ----------------

ST_TEST(clisp_fns)
{
  lisp_init(0x8000, 0x10000);
  set_dprinter(ct_print);
  set_dgetter(ct_dget);
  printf("== clisp_fns\n");
  ct_form("(major_version) (minor_version) (argc) (edit_mode) (total_players)", 1);
  ct_form("(game_tick) (local_players)", 2);
  ct_form("(local_players) (total_players)", 3);
  ct_form("(light_detail) (set_light_detail 2) (light_detail)", 4);
  ct_form("(morph_detail) (set_morph_detail 3) (morph_detail)", 5);
  ct_form("(rand_on) (set_rand_on 5) (rand_on) (shift_rand_table 7) (rand_on)", 6);
  ct_form("(random 100) (random 100) (random 7) (random 1000)", 7);
  ct_form("(ambient_ramp 5) (ambient_ramp -2) (get_key_code \"a\") (get_key_code \"nosuchkey\")", 8);
  ct_form("(convert_slashes \"a/b/c\" \"x\") (convert_slashes \"//\" \"-\") (convert_slashes \"plain\" \"x\")", 9);
  ct_form("(seq \"f\" 1 3) (seq \"g\" 3 1) (seq \"h\" 2 2)", 10);
  ct_form("(mouse_stat) (set_game_name \"probe\")", 11);
  ct_form("(chat_print \"x\") (enable_chatting) (demo_break_enable) (am_a_client)", 12);
  ct_form("(time_for_next_level) (reset_kills)", 13);
  printf("game_name=[%s] chatting=%d light=%d morph=%d rand_on=%d ambient_ramp=%d\n",
         game_name, (int)chatting_enabled, light_detail, morph_detail, (int)rand_on, (int)ambient_ramp);
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------------- clisp_obj: object builtins on a synthetic game_object ----------------

ST_TEST(clisp_obj)
{
  lisp_init(0x8000, 0x10000);
  set_dprinter(ct_print);
  set_dgetter(ct_dget);
  printf("== clisp_obj\n");
  game_object *o = (game_object *)calloc(1, sizeof(game_object));
  o->x = 100;
  o->y = 200;
  o->direction = 1;
  o->state = 2;
  o->Hp = 50;
  o->Aistate = 3;
  game_object *saved = current_object;
  set_symbol_value(make_find_symbol("clisp_probe_obj"), new_lisp_pointer(o));
  current_object = o;
  ct_form("(x) (y) (set_x 40) (x) (set_y 55) (y)", 1);
  ct_form("(xvel) (set_xvel 7) (xvel) (yvel) (set_yvel -4) (yvel)", 2);
  ct_form("(xacel) (set_xacel 2) (xacel) (set_yacel 3) (yacel)", 3);
  ct_form("(fx) (set_fx 9) (fx) (fxvel) (set_fxvel 5) (fxvel) (fyvel) (set_fyvel 6) (fyvel)", 4);
  ct_form("(fxacel) (set_fxacel 1) (fxacel) (fyacel) (set_fyacel 2) (fyacel)", 5);
  ct_form("(direction) (set_direction -1) (direction) (facing) (state) (otype)", 6);
  ct_form("(state_time) (set_aistate 4) (state_time) (hp) (set_gravity 1) (gravity)", 7);
  ct_form("(fade_count) (set_fade_count 3) (fade_count) (fade_dir) (set_fade_dir -1) (fade_dir)", 8);
  ct_form("(targetable) (set_targetable t) (targetable) (set_targetable nil) (targetable)", 9);
  ct_form("(total_objects) (total_lights) (morphing) (edit_mode) (isa_player)", 10);
  ct_form("(with_object clisp_probe_obj (x) (set_x 11) (x) (y))", 11);
  ct_form("(with_object clisp_probe_obj (set_direction 1) (facing) (set_xvel -2) (xvel))", 12);
  printf("obj x=%ld y=%ld xvel=%ld yvel=%ld dir=%d state=%d hp=%d aistate=%d\n",
         (long)o->x, (long)o->y, (long)o->Xvel, (long)o->Yvel, (int)o->direction, (int)o->state,
         (int)o->Hp, (int)o->Aistate);
  current_object = saved;
  free(o);
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}
#endif
