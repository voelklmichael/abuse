#ifdef HEADLESS
// REVIEW ONLY (review/clisp): observations for the argument evaluation order of clisp.c case 5/6
// (find_closest / find_xclosest). g++ -m32 evaluates the call arguments right to left, so
// current_object->x/y are read AFTER eval(CAR(args)); the Lisp form below moves current_object
// with set_x inside that eval. Output: which object the builtin returned.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // game_object, level: members private by default
#include "hl_selftest.hpp"
#include "objects.hpp"
#include "level.hpp"
#include "lisp.hpp"
#include "clisp.hpp"

void set_dprinter(void (*stat_fun)(char *));
void set_dgetter(void (*stat_fun)(char *, int));
extern game_object *current_object;
extern level *current_level;

static void rv_print(char *s) { printf("%s", s); }

static void rv_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: a review_clisp program is malformed\n");
  fflush(stdout);
  buf[0] = 0;
  exit(3);
}

static game_object *rv_A, *rv_B;

static void rv_run(const char *src, const char *tag)
{
  char buf[512];
  strncpy(buf, src, sizeof(buf) - 1);
  buf[sizeof(buf) - 1] = 0;
  char *s = buf;
  void *prog = compile(s);
  void *r = eval(prog);
  void *p = (r == NULL) ? NULL : lpointer_value(r);
  const char *who = (p == NULL) ? "NULL" : (p == (void *)rv_A) ? "A" : (p == (void *)rv_B) ? "B" : "other";
  printf("%s x_after=%ld found=%s\n", tag, (long)current_object->x, who);
}

// A (type 1) at x=500 is nearest once current_object->x is 500; B (type 1) at x=100 is nearest at the old x.
ST_TEST(review_clisp_order)
{
  lisp_init(0x8000, 0x10000);
  set_dprinter(rv_print);
  set_dgetter(rv_dget);
  printf("== review_clisp_order\n");
  game_object *me = (game_object *)calloc(1, sizeof(game_object));
  game_object *a = (game_object *)calloc(1, sizeof(game_object));
  game_object *b = (game_object *)calloc(1, sizeof(game_object));
  rv_A = a;
  rv_B = b;
  me->otype = 0;
  me->x = 100;
  me->y = 200;
  a->otype = 1;
  a->x = 500;
  a->y = 200;
  b->otype = 1;
  b->x = 100;
  b->y = 200;
  level *lev = (level *)calloc(1, sizeof(level));
  lev->first_active = a;
  a->next_active = b;
  b->next_active = NULL;
  game_object *saved_obj = current_object;
  level *saved_lev = current_level;
  current_object = me;
  current_level = lev;

  me->x = 100;
  rv_run("(find_closest 1)", "F1 control find_closest");
  me->x = 100;
  rv_run("(find_closest (if (set_x 500) 1 2))", "F2 find_closest moving arg");
  me->x = 100;
  rv_run("(find_xclosest 1)", "F3 control find_xclosest");
  me->x = 100;
  rv_run("(find_xclosest (if (set_x 500) 1 2))", "F4 find_xclosest moving arg");

  current_object = saved_obj;
  current_level = saved_lev;
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}
#endif
