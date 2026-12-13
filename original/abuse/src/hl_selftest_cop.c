#ifdef HEADLESS
// cop.c: the lisp-callable weapon and AI functions. Only paths that need no level geometry, no figure
// sequences and no input are driven here: objects are zeroed game_objects with fake lvars, views are zeroed
// views, the level is a zeroed level (its tick counter is the only field read). Not covered here, so
// review-only (see the port's notes): player_move / climb_* / do_special_power (they call mover and
// next_picture, which need sequences), top_ai's aim branch (needs figures), score_draw / show_kills (need
// the window manager and wait 4 s), player_draw with a drawn sprite, sgun_ai's flight branch (bmove needs a
// tile map), and the fire branch with a bot (needs the level's foreground).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "lisp.hpp"
#include "clisp.hpp"
#include "compiled.hpp"
#include "chars.hpp"
#include "objects.hpp"
#include "level.hpp"
#include "view.hpp"
#include "palette.hpp"
#include "loader2.hpp"
#include "keys.hpp"

extern unsigned char hl_palette[256 * 3];   // imlib/port/headless/video.c: last palette loaded

// cop.c entry points (the same symbols in the C++ and the Rust build)
void *top_ai();
void *laser_ufun(void *args);
void *top_ufun(void *args);
void *plaser_ufun(void *args);
void *lsaber_ufun(void *args);
void *player_rocket_ufun(void *args);
void *cop_mover(int xm, int ym, int but);
void *ladder_ai();
void *player_draw(int just_fired_var, int num);
void *top_draw();
void *bottom_draw();
void *sgun_ai();
void *mover_ai();
void *respawn_ai();
int player_fire_weapon(game_object *o, int type, game_object *target, int angle, signed char *fire_off);
extern signed char small_fire_off[24 * 2];
extern signed char large_fire_off[24 * 2];

// lvars indices (cop.c enums)
#define CP_POINT_ANGLE 0
#define CP_FIRE_DELAY1 1
#define CP_SPECIAL_POWER 4
#define CP_SGB_LIFETIME 6

static void cp_ob(const char *tag, long v) { st_out(tag, (unsigned long)(unsigned)v); }

static game_object *cp_obj(void)
{
  game_object *o = (game_object *)calloc(1, sizeof(game_object));
  o->lvars = (long *)calloc(32, sizeof(long));
  return o;
}

static view *cp_view(void) { return (view *)calloc(1, sizeof(view)); }

// --- weapons: laser / top / plasma / saber / rocket (no bot, so no level is touched by the fire itself)
ST_TEST(cop_fire)
{
  st_seed(0xc0f1);
  lisp_init(0xf000, 0x400000);
  void *saved_obj = current_object, *saved_lev = current_level;
  game_object *me = cp_obj();
  level *lev = (level *)calloc(1, sizeof(level));
  current_object = me;
  current_level = lev;
  st_bytes("cop_small_fire_off", small_fire_off, sizeof(small_fire_off));
  st_bytes("cop_large_fire_off", large_fire_off, sizeof(large_fire_off));
  // ammo_type() compares otype with three globals; give them distinct values for this group only
  long sv_gren = S_GRENADE_TOP, sv_fire = S_FIREBOMB_TOP, sv_dfris = S_DFRIS_TOP;
  S_GRENADE_TOP = 1000;
  S_FIREBOMB_TOP = 1001;
  S_DFRIS_TOP = 1002;
  static const int tops[4] = { 1000, 1001, 1002, 7 };

  for (int round = 0; round < 500; round++)
  {
    int which = st_range(5);
    me->lvars[CP_POINT_ANGLE] = (long)st_range(720) - 360;
    me->lvars[CP_FIRE_DELAY1] = st_range(3) == 0 ? 0 : (long)st_range(7);
    me->otype = st_range(2) ? tops[st_range(4)] : st_range(12);
    lev->set_tick_counter(st_rand());

    long ammo = st_range(3) == 0 ? 0 : (long)st_range(5) - 2;
    void *args = NULL;
    push_onto_list(new_lisp_number(ammo), args);
    // one round in eight sends another signal, so the function returns NULL
    push_onto_list(st_range(8) == 0 ? new_lisp_number(5) : l_FIRE, args);

    void *ret = NULL;
    switch (which)
    {
      case 0: ret = laser_ufun(args); break;
      case 1: ret = top_ufun(args); break;
      case 2: ret = plaser_ufun(args); break;
      case 3: ret = lsaber_ufun(args); break;
      default: ret = player_rocket_ufun(args); break;
    }
    cp_ob("cop_fire_which", which);
    cp_ob("cop_fire_ret", ret ? lnumber_value(ret) : 0x7fffffff);
    cp_ob("cop_fire_delay", me->lvars[CP_FIRE_DELAY1]);
    cp_ob("cop_fire_angle", me->lvars[CP_POINT_ANGLE]);

    // player_fire_weapon with no bot returns 0 before it touches anything
    int ang = (int)st_range(720) - 360;
    int pf = player_fire_weapon(me, (int)st_range(12), NULL, ang, st_range(2) ? small_fire_off : large_fire_off);
    cp_ob("cop_pfw", pf);
  }

  S_GRENADE_TOP = sv_gren;
  S_FIREBOMB_TOP = sv_fire;
  S_DFRIS_TOP = sv_dfris;
  lisp_uninit();
  current_object = (game_object *)saved_obj;
  current_level = (level *)saved_lev;
}

// --- cop_mover (the states that need no sequence), top_ai (frozen), sgun_ai (expired) -----------------
ST_TEST(cop_ai)
{
  st_seed(0xa1a1);
  lisp_init(0xf000, 0x400000);
  void *saved_obj = current_object, *saved_lev = current_level;
  level *lev = (level *)calloc(1, sizeof(level));
  current_level = lev;

  for (int round = 0; round < 700; round++)
  {
    game_object *o = cp_obj();
    game_object *top = cp_obj();
    o->add_object(top);                     // one child: the top part, so no creation
    lev->set_tick_counter(st_rand());

    view *v = NULL;
    if (st_range(3))
    {
      v = cp_view();
      v->freeze_time = st_range(3);         // 0 = not frozen, 1..2 = frozen for a few ticks
      v->set_key_down(JK_SPACE, st_range(2));
      v->set_key_down(JK_ENTER, st_range(2));
      v->player_number = 1 + st_range(3);
      o->set_controller(v);
    }
    static const int ai_states[4] = { 0, 2, 4, 6 };
    o->set_aistate(ai_states[st_range(4)]);
    o->set_yvel((long)st_range(41) - 20);
    o->set_yacel((long)st_range(9) - 4);
    o->set_xvel((long)st_range(9) - 4);
    o->set_gravity(st_range(2));
    int xm = (int)st_range(3) - 1, ym = (int)st_range(3) - 1, but = (int)st_range(4);

    current_object = o;
    void *r = cop_mover(xm, ym, but);
    cp_ob("cop_mover_ret", lnumber_value(r));
    cp_ob("cop_mover_aistate", o->aistate());
    cp_ob("cop_mover_yvel", o->yvel());
    cp_ob("cop_mover_yacel", o->yacel());
    cp_ob("cop_mover_tobjs", o->total_objects());
    if (v)
    {
      cp_ob("cop_mover_freeze", v->freeze_time);
      cp_ob("cop_mover_keys", v->key_down(JK_SPACE) != 0 ? 1 : 0);
    }

    // top_ai: frozen player (controller with freeze_time) -> nothing happens; no controller -> nothing
    game_object *q = o->get_object(0);
    view *qv = cp_view();
    qv->freeze_time = 1 + st_range(3);
    q->set_controller(st_range(2) ? qv : NULL);
    current_object = o;
    void *t = top_ai();
    cp_ob("cop_topai_is_true", t == true_symbol);
    cp_ob("cop_topai_dir", o->direction);
    cp_ob("cop_topai_x", q->x);

    // sgun_ai with an expired shot does nothing
    if (st_range(2))
    {
      o->lvars[CP_SGB_LIFETIME] = 0;
      cp_ob("cop_sgun_null", sgun_ai() == NULL);
      cp_ob("cop_sgun_life", o->lvars[CP_SGB_LIFETIME]);
    }
  }

  lisp_uninit();
  current_object = (game_object *)saved_obj;
  current_level = (level *)saved_lev;
}

// --- mover_ai, respawn_ai (without spawning), ladder_ai ---------------------------------------------
ST_TEST(cop_objs)
{
  st_seed(0x0b1e);
  lisp_init(0xf000, 0x400000);
  void *saved_obj = current_object, *saved_lev = current_level, *saved_list = player_list;
  level *lev = (level *)calloc(1, sizeof(level));
  current_level = lev;
  current_object = NULL;

  // mover_ai: two children (the carried one and its carrier)
  for (int round = 0; round < 300; round++)
  {
    game_object *o = cp_obj(), *d = cp_obj(), *obj = cp_obj();
    o->add_object(d);
    o->add_object(obj);
    o->set_aitype(1 + st_range(5));           // mover_ai divides by o's aitype
    d->set_aitype(1 + st_range(5));
    o->set_aistate(st_range(8));
    d->set_aistate(0);
    o->x = (long)st_range(2001) - 1000;
    o->y = (long)st_range(2001) - 1000;
    d->x = (long)st_range(2001) - 1000;
    d->y = (long)st_range(2001) - 1000;
    obj->x = 0;
    obj->y = 0;
    current_object = o;
    mover_ai();
    cp_ob("cop_mover_ai_otobjs", o->total_objects());
    cp_ob("cop_mover_ai_dtobjs", d->total_objects());
    cp_ob("cop_mover_ai_dstate", d->aistate());
    cp_ob("cop_mover_ai_ostate", o->aistate());
    cp_ob("cop_mover_ai_objx", obj->x);
    cp_ob("cop_mover_ai_objy", obj->y);
  }

  // respawn_ai: the last child is compared with the object; xvel is large so no child is ever created
  for (int round = 0; round < 300; round++)
  {
    game_object *o = cp_obj();
    int n = 1 + st_range(3);
    game_object *kids[3];
    for (int k = 0; k < n; k++)
    {
      kids[k] = cp_obj();
      o->add_object(kids[k]);
      kids[k]->set_fade_count(st_range(4));
    }
    o->x = (long)st_range(20) - 10;
    o->y = (long)st_range(20) - 10;
    game_object *last = kids[n - 1];
    if (st_range(2))
    {
      last->x = o->x;
      last->y = o->y;
    }
    else
    {
      last->x = o->x + 1 + (long)st_range(5);
      last->y = o->y;
    }
    o->set_aistate_time((unsigned short)st_range(60000));
    o->set_xvel(65535 + (long)st_range(1000000));
    current_object = o;
    void *r = respawn_ai();
    cp_ob("cop_respawn_true", r == true_symbol);
    cp_ob("cop_respawn_fade", last->fade_count());
    cp_ob("cop_respawn_time", o->aistate_time());
    cp_ob("cop_respawn_tobjs", o->total_objects());
  }

  // ladder_ai: every view in the list is a focus; the ladder object is the first child of current_object
  for (int round = 0; round < 300; round++)
  {
    game_object *ladder = cp_obj(), *other = cp_obj();
    ladder->add_object(other);
    ladder->x = (long)st_range(200) - 100;
    ladder->y = (long)st_range(200) - 100;
    other->x = (long)st_range(200) - 100;
    other->y = (long)st_range(200) - 100;
    int nv = 1 + st_range(3);
    view *first = NULL, *prev = NULL;
    game_object *foc[3];
    for (int k = 0; k < nv; k++)
    {
      view *v = cp_view();
      game_object *f = cp_obj();
      f->x = (long)st_range(200) - 100;
      f->y = (long)st_range(200) - 100;
      f->state = st_range(2) ? (character_state)S_climbing : stopped;
      v->focus = f;
      foc[k] = f;
      if (prev) prev->next = v; else first = v;
      prev = v;
    }
    player_list = first;
    current_object = ladder;
    ladder_ai();
    for (int k = 0; k < nv; k++)
    {
      cp_ob("cop_ladder_x", foc[k]->x);
      cp_ob("cop_ladder_climb", foc[k]->lvars[0]);
    }
  }
  player_list = (view *)saved_list;

  lisp_uninit();
  current_object = (game_object *)saved_obj;
  current_level = (level *)saved_lev;
}

// --- bottom_draw's ramp bookkeeping (the palette copy is loaded and freed; only the lvars are visible),
// top_draw when the bot is in a state that draws nothing, and the no-object cases -------------------
ST_TEST(cop_draw)
{
  st_seed(0xd2a1);
  lisp_init(0xf000, 0x400000);
  void *saved_obj = current_object, *saved_lev = current_level;
  palette *saved_pal = pal;
  level *lev = (level *)calloc(1, sizeof(level));
  current_level = lev;

  palette *p = new palette(256);
  for (int i = 0; i < 256; i++) p->set(i, st_range(256), st_range(256), st_range(256));
  pal = p;

  for (int round = 0; round < 120; round++)
  {
    game_object *o = cp_obj();
    o->lvars[11] = (long)st_range(40) - 10;   // r_ramp
    o->lvars[12] = (long)st_range(40) - 10;   // g_ramp
    o->lvars[13] = (long)st_range(40) - 10;   // b_ramp
    o->set_aistate(0);
    current_object = o;
    bottom_draw();
    st_bytes("cop_ramp_palette", hl_palette, sizeof(hl_palette));   // the copy that palette::load() handed over
    cp_ob("cop_ramp_r", o->lvars[11]);
    cp_ob("cop_ramp_g", o->lvars[12]);
    cp_ob("cop_ramp_b", o->lvars[13]);
  }

  for (int round = 0; round < 120; round++)
  {
    game_object *o = cp_obj();
    game_object *bot = cp_obj();
    o->x = (long)st_range(100);
    o->y = (long)st_range(100);
    if (st_range(4))
    {
      o->add_object(bot);
      static const int quiet[6] = { 0, 1, 3, 7, 8, 9 };
      bot->state = (character_state)quiet[st_range(6)];   // set_state() would need the sequences
      bot->x = (long)st_range(100);
      bot->y = (long)st_range(100);
    }
    current_object = o;
    void *r = top_draw();
    cp_ob("cop_topdraw_null", r == NULL);
    cp_ob("cop_topdraw_x", o->x);
    cp_ob("cop_topdraw_y", o->y);
  }

  pal = saved_pal;
  lisp_uninit();
  current_object = (game_object *)saved_obj;
  current_level = (level *)saved_lev;
}
#endif
