#ifdef HEADLESS
// ant.c (port ant): ant_congestion() and ant_dodge(). Fixtures: calloc'd game_objects linked through
// next_active, and a calloc'd level whose first_active is the head of that list (current_level is restored).
// jrand() is driven through rtable/rand_on with odd values only, so ant_dodge never takes its 50% branch
// (set_state / can_see / ant_ai need real figures and level data and are covered by the oracle).
// Observed: ant_congestion for random lists and for a full sweep of offsets around the 30/20 thresholds
// (the C++ compares o->x with d->y for the y test: preserved), and ant_dodge's return value and lvars.
// Not reached here: can_see, ant_ai, show_stats (review-only, plus the oracle for ant_ai).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // level, game_object: members private by default
#include "hl_selftest.hpp"
#include "objects.hpp"
#include "level.hpp"

extern level *current_level;   // level.c
extern unsigned short rtable[1024];   // jrand.hpp (inline jrand() reads these)
extern unsigned short rand_on;
int ant_congestion(game_object *o);
int ant_dodge(game_object *o);

#define ST_NOBJ 12

static void ant_congestion_round(int round, game_object *objs, int n)
{
  unsigned long acc = 0;
  for (int i = 0; i < n; i++)
  {
    int r = ant_congestion(&objs[i]);
    acc = acc * 3 + (unsigned long)r;
    printf("cong %d %d\n", round * 100 + i, r);
  }
  st_out("cong_list", acc);
}

ST_TEST(ant)
{
  level *old_level = current_level;
  unsigned short saved_rtable[1024];
  unsigned short saved_rand_on = rand_on;
  memcpy(saved_rtable, rtable, sizeof(saved_rtable));

  // ---- ant_congestion: random lists of up to ST_NOBJ objects in a small area, several object types ----
  for (int round = 0; round < 300; round++)
  {
    st_seed(9100 + round);
    int n = 1 + st_range(ST_NOBJ);
    game_object *objs = (game_object *)calloc(n, sizeof(game_object));
    level *lv = (level *)calloc(1, sizeof(level));
    long span = (round % 2) ? 160 : 40;
    for (int i = 0; i < n; i++)
    {
      objs[i].otype = st_range(3);
      objs[i].x = (long)st_range(span) - span / 2;
      objs[i].y = (long)st_range(span) - span / 2;
      objs[i].next_active = (i + 1 < n) ? &objs[i + 1] : NULL;
    }
    lv->first_active = (round % 5 == 4) ? NULL : objs;   // some levels have no active objects
    current_level = lv;
    ant_congestion_round(round, objs, n);
    free(lv);
    free(objs);
  }

  // ---- ant_congestion: sweep the other object's offset around the x<30 / y<20 thresholds ----
  {
    game_object *probe = (game_object *)calloc(2, sizeof(game_object));
    level *lv = (level *)calloc(1, sizeof(level));
    probe[0].otype = 1;
    probe[0].x = 0;
    probe[0].y = 0;
    probe[1].otype = 1;
    probe[1].next_active = NULL;
    lv->first_active = &probe[0];
    current_level = lv;
    unsigned long acc = 0;
    for (long dx = -33; dx <= 33; dx++)
      for (long dy = -23; dy <= 23; dy++)
      {
        probe[0].next_active = &probe[1];
        probe[1].x = dx;
        probe[1].y = dy;
        probe[1].otype = (dx & 1) ? 1 : 2;     // half the candidates are of another type
        int r = ant_congestion(&probe[0]);
        acc = acc * 3 + (unsigned long)r;
      }
    st_out("cong_sweep", acc);
    free(lv);
    free(probe);
  }

  // ---- ant_dodge: jrand() always odd, so the 50% branch (set_state etc.) is never entered ----
  for (int round = 0; round < 300; round++)
  {
    st_seed(9500 + round);
    for (int k = 0; k < 1024; k++) rtable[k] = (unsigned short)(st_range(65536) | 1);
    rand_on = (unsigned short)st_range(1024);

    game_object *o = (game_object *)calloc(1, sizeof(game_object));
    long vars[3];
    memset(vars, 0, sizeof(vars));
    o->lvars = vars;
    vars[0] = st_range(3);        // ANT_need_to_dodge: 0, 1 or 2 (only 1 triggers)
    vars[1] = st_range(5);
    vars[2] = st_range(2);
    int r = ant_dodge(o);
    free(o);
    printf("dodge %d %ld %ld %ld %d\n", r, vars[0], vars[1], vars[2], (int)rand_on);
  }

  memcpy(rtable, saved_rtable, sizeof(saved_rtable));
  rand_on = saved_rand_on;
  current_level = old_level;
  st_out("ant_done", 1);
}
#endif
