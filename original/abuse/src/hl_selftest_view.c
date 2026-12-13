#ifdef HEADLESS
// view.c: class view (player viewport, weapons, input) and the packet command processor.
//   view_weapons : ctor/dtor, add_ammo, give_weapon, weapon_total, next_weapon, last_weapon, handle_event
//                  (with the switch_to_powerful symbol defined and undefined)
//   view_state   : xoff/yoff (plain and interpolated), x/y_center, update_scroll, get/set_view_var_value for
//                  every index, get_view_var_name, configure_for_area, set_input, resize_view (no redraw)
//   view_input   : get_input in both branches (lisp get_local_input / get_movement + mouse_to_game), observed
//                  through the bytes written to base->packet
//   view_packet  : process_input, add_chat_key (chat_input defined / undefined), process_packet_commands on
//                  random well-formed packets (resize/weapon/input/keys/chat/sync/reload/delete client),
//                  make_sync, make_player_onodes
//   view_layout  : recalc_local_view_space on random player lists, total_local_players,
//                  set_local_players(exact count), set_login/get_login
// Fakes: game_objects are zeroed (their x/y/hp are the only fields read), the level/game/base are zeroed.
// Review-only (need a real level, figures or drawing): reset_player, set_local_players that creates or
// deletes players, DELETE_CLIENT of a player with a focus object (level::delete_object), the
// draw_character_damage ammo loop and draw_hp bodies (sbar.draw_* need a loaded status bar), the
// resize_view/process_input redraw (the_game->draw) branches, chat console calls (chat != NULL).
// Every Lisp program is well typed; the dgets hook exits(3) with a marker if lbreak is ever reached.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define class struct   // view, game_object: members private by default
#define protected public   // chat_console members
#include "hl_selftest.hpp"
#include "lisp.hpp"
#include "clisp.hpp"
#include "objects.hpp"
#include "level.hpp"
#include "view.hpp"
#include "game.hpp"
#include "sbar.hpp"
#include "demo.hpp"
#include "nfserver.hpp"
#include "loader2.hpp"
#include "keys.hpp"
#include "event.hpp"
#include "jrand.hpp"
#include "id.hpp"

void set_dprinter(void (*stat_fun)(char *));
void set_dgetter(void (*stat_fun)(char *, int));
extern int local_client_number;          // innet.c
extern int key_players;                  // config.c
extern void *key_map;                    // config.c: player_keys[] {joy,left,right,up,down,b1,b2,b3,b4}
extern window_manager *eh;
extern image *small_render;              // dev.c
#include "chat.hpp"
extern char cur_user_name[20];
extern char *get_login();
extern void set_login(char *name);
extern int morph_sel_frame_color;
extern char view_shift_disabled;

static void vw_print(char *s) { printf("%s", s); }
static void vw_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: a view test program is malformed\n");
  fflush(stdout);
  buf[0] = 0;
  exit(3);
}

static void vw_run(const char *src)
{
  char buf[2048];
  strncpy(buf, src, sizeof(buf) - 1);
  buf[sizeof(buf) - 1] = 0;
  char *s = buf;
  while (!end_of_program(s)) eval(compile(s));
}

// ---------- saved globals ----------
struct vw_saved
{
  int total_weapons_, client, key_players_, dev_;
  void *key_map_;
  game *game_;
  level *level_;
  game_object *obj_;
  base_memory_struct *base_;
  window_manager *eh_;
  image *screen_, *small_;
  view *sbar_v, *player_list_;
  demo_manager::demo_state demo_;
  unsigned xres_, yres_;
  int dmx, dmy, dmb;
  char vsd;
  int sbar_sbar;
  chat_console *chat_;
  char name_[20];
};
static vw_saved sv;

static void vw_save()
{
  sv.total_weapons_ = total_weapons;
  sv.client = local_client_number;
  sv.key_players_ = key_players;
  sv.key_map_ = key_map;
  sv.dev_ = dev;
  sv.game_ = the_game;
  sv.level_ = current_level;
  sv.obj_ = current_object;
  sv.base_ = base;
  sv.eh_ = eh;
  sv.screen_ = screen;
  sv.small_ = small_render;
  sv.sbar_v = (view *)sbar.v;
  sv.player_list_ = player_list;
  sv.demo_ = demo_man.state;
  sv.xres_ = xres;
  sv.yres_ = yres;
  sv.dmx = last_demo_mx;
  sv.dmy = last_demo_my;
  sv.dmb = last_demo_mbut;
  sv.vsd = view_shift_disabled;
  sv.sbar_sbar = sbar.sbar;
  sv.chat_ = chat;
  memcpy(sv.name_, cur_user_name, 20);
}

static void vw_restore()
{
  total_weapons = sv.total_weapons_;
  local_client_number = sv.client;
  key_players = sv.key_players_;
  key_map = sv.key_map_;
  dev = sv.dev_;
  the_game = sv.game_;
  current_level = sv.level_;
  current_object = sv.obj_;
  base = sv.base_;
  eh = sv.eh_;
  screen = sv.screen_;
  small_render = sv.small_;
  sbar.associate(sv.sbar_v);
  player_list = sv.player_list_;
  demo_man.state = sv.demo_;
  xres = sv.xres_;
  yres = sv.yres_;
  last_demo_mx = sv.dmx;
  last_demo_my = sv.dmy;
  last_demo_mbut = sv.dmb;
  view_shift_disabled = sv.vsd;
  sbar.sbar = sv.sbar_sbar;
  chat = sv.chat_;
  memcpy(cur_user_name, sv.name_, 20);
}

// ---------- fixtures ----------
// The view ctor leaves many fields uninitialised (last_left.., suggest.cx1.., view_percent): zero the
// storage first so that the observations never depend on heap garbage. `delete v` frees it as usual.
#include <new>
static view *vw_newview(game_object *focus, view *next, int number)
{
  void *m = ::operator new(sizeof(view));
  memset(m, 0, sizeof(view));
  return new (m) view(focus, next, number);
}

static game_object *vw_obj(void)
{
  game_object *o = (game_object *)::operator new(sizeof(game_object));   // may be deleted by the port (jfree)
  memset((void *)o, 0, sizeof(game_object));
  o->otype = 0xffff;                      // level::remove_object skips the figure lookups for this type
  o->x = (long)st_range(2000) - 300;
  o->y = (long)st_range(2000) - 300;
  o->set_hp(st_range(200));
  return o;
}

static void vw_free_obj(game_object *o)
{
  if (o->objs) jfree(o->objs);
  ::operator delete((void *)o);
}

static void vw_obs(const char *tag, view *v)
{
  long b[64];
  int n = 0;
  b[n++] = v->suggest.cx1; b[n++] = v->suggest.cy1; b[n++] = v->suggest.cx2; b[n++] = v->suggest.cy2;
  b[n++] = v->suggest.shift_down; b[n++] = v->suggest.shift_right; b[n++] = v->suggest.pan_x; b[n++] = v->suggest.pan_y;
  b[n++] = v->suggest.new_weapon; b[n++] = v->suggest.send_view; b[n++] = v->suggest.send_weapon_change;
  b[n++] = v->cx1; b[n++] = v->cy1; b[n++] = v->cx2; b[n++] = v->cy2; b[n++] = v->shift_down; b[n++] = v->shift_right;
  b[n++] = v->god; b[n++] = v->player_number; b[n++] = v->draw_solid; b[n++] = v->current_weapon;
  b[n++] = v->x_suggestion; b[n++] = v->y_suggestion; b[n++] = v->b1_suggestion; b[n++] = v->b2_suggestion;
  b[n++] = v->b3_suggestion; b[n++] = v->b4_suggestion; b[n++] = v->pointer_x; b[n++] = v->pointer_y;
  b[n++] = v->freeze_time; b[n++] = v->ambient; b[n++] = v->pan_x; b[n++] = v->pan_y;
  b[n++] = v->no_xleft; b[n++] = v->no_xright; b[n++] = v->no_ytop; b[n++] = v->no_ybottom;
  b[n++] = v->last_x; b[n++] = v->last_y; b[n++] = v->last_last_x; b[n++] = v->last_last_y;
  b[n++] = v->last_left; b[n++] = v->last_right; b[n++] = v->last_up; b[n++] = v->last_down;
  b[n++] = v->last_b1; b[n++] = v->last_b2; b[n++] = v->last_b3; b[n++] = v->last_b4;
  b[n++] = v->last_hp; b[n++] = v->last_ammo; b[n++] = v->last_type;
  b[n++] = v->secrets; b[n++] = v->kills; b[n++] = v->tsecrets; b[n++] = v->tkills;
  st_bytes(tag, b, n * 4);
  unsigned char km[64];
  memset(km, 0, sizeof(km));
  for (int k = 0; k < 512; k++) if (v->key_down(k)) km[k / 8] |= 1 << (k % 8);
  st_bytes(tag, km, 64);
  st_bytes(tag, v->chat_buf, (unsigned)strlen(v->chat_buf));
  st_bytes(tag, v->name, (unsigned)strlen(v->name));
  if (total_weapons && v->weapons)
  {
    st_bytes(tag, v->weapons, total_weapons * 4);
    st_bytes(tag, v->last_weapons, total_weapons * 4);
  }
}

static void vw_obs_packet(const char *tag)
{
  unsigned n = base->packet.packet_size();
  st_out(tag, n);
  st_bytes(tag, base->packet.packet_data(), n);
  base->packet.packet_reset();
}

// ---------- 1. weapons ----------
ST_TEST(view_weapons)
{
  lisp_init(0x20000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e1);
  local_client_number = 0;
  game_object *go = vw_obj();
  const int rounds[6] = { 0, 1, 2, 4, 8, 9 };
  for (int r = 0; r < 6; r++)
  {
    total_weapons = rounds[r];
    for (int k = 0; k < 2; k++)
    {
      view *v = vw_newview(go, NULL, k);        // k==0 is the local player (sbar.associate), k==1 is not
      vw_obs("ctor", v);
      st_out("local", v->local_player());
      st_out("drawable", v->drawable());
      for (int it = 0; it < 700; it++)
      {
        // symbol switch_to_powerful: undefined or true or nil
        void *sym = make_find_symbol((char *)"switch_to_powerful");
        switch (st_range(3))
        {
          case 0: set_symbol_value(sym, l_undefined); break;
          case 1: set_symbol_value(sym, true_symbol); break;
          default: set_symbol_value(sym, NULL); break;
        }
        v->god = st_range(8) == 0;
        if (st_range(4) == 0) v->current_weapon = st_range(total_weapons + 1);
        int op = st_range(9);
        int t = (int)st_range(total_weapons + 3) - 1;
        if (op == 0 || op == 1 || op == 2)
        {
          int amt = (int)st_range(1500) - 500;
          if (st_range(5) == 0) amt = (int)st_range(60) - 30;
          v->add_ammo(t, amt);
        }
        else if (op == 3) v->give_weapon(t);
        else if (op == 4) st_out("wt", v->weapon_total(t));
        else if (op == 5) { if (total_weapons) v->next_weapon(); }
        else if (op == 6) { if (total_weapons) v->last_weapon(); }
        else if (op == 7)
        {
          static const int keys[] = { '1', '2', '3', '4', '5', '6', '7', '0', '8', JK_HOME, JK_CTRL_L, JK_CTRL_R,
                                      JK_PAGEUP, JK_INSERT, 'a', JK_ENTER, 300 };
          event ev;
          ev.type = st_range(8) ? EV_KEY : EV_MOUSE_MOVE;
          ev.key = keys[st_range(sizeof(keys) / sizeof(keys[0]))];
          dev = st_range(2) ? EDIT_MODE : 0;
          st_out("he", v->handle_event(ev));
          dev = 0;
        }
        else
        {
          v->suggest.send_weapon_change = 0;
          v->suggest.new_weapon = -7;
          st_out("has", total_weapons ? v->has_weapon(st_range(total_weapons)) : 0);
        }
        if (it % 7 == 0) vw_obs("it", v);
        else st_out("sug", v->suggest.new_weapon * 4 + v->suggest.send_weapon_change);
      }
      vw_obs("end", v);
      delete v;
      st_out("sbar_v_cleared", sbar.v == NULL);
    }
  }
  vw_free_obj(go);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------- 2. state accessors ----------
ST_TEST(view_state)
{
  lisp_init(0x20000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e2);
  local_client_number = 0;
  total_weapons = 3;
  game *g = (game *)calloc(1, sizeof(game));
  the_game = g;
  g->state = PAUSE_STATE + 5;   // not a playing state: resize_view never redraws
  game_object *go = vw_obj();
  area_controller *a = (area_controller *)calloc(1, sizeof(area_controller));

  for (int k = 0; k < 4; k++)
  {
    view *v = vw_newview(k == 0 ? NULL : go, NULL, k);
    for (int it = 0; it < 800; it++)
    {
      int sel = st_range(14);
      long big = st_range(3) == 0 ? (long)st_rand() : (long)st_range(2000) - 700;
      if (sel == 0) { v->cx1 = st_range(400); v->cx2 = v->cx1 + st_range(400); v->cy1 = st_range(200); v->cy2 = v->cy1 + st_range(300); }
      if (sel == 1) { v->shift_right = (int)st_range(60) - 30; v->shift_down = (int)st_range(60) - 30; v->pan_x = big; v->pan_y = (long)st_range(500) - 250; }
      if (sel == 2) { v->last_x = big; v->last_last_x = (long)st_range(3000) - 500; v->last_y = (long)st_range(3000) - 500; v->last_last_y = (long)st_range(2000); }
      if (sel == 3) { go->x = (long)st_range(3000) - 500; go->y = (long)st_range(3000) - 500; }
      if (sel == 4) { v->no_xleft = st_range(40); v->no_xright = st_range(40); v->no_ytop = st_range(40); v->no_ybottom = st_range(40); }
      if (sel == 5) { v->focus = st_range(4) ? go : NULL; }
      st_out("xoff", v->xoff()); st_out("ixoff", v->interpolated_xoff());
      st_out("yoff", v->yoff()); st_out("iyoff", v->interpolated_yoff());
      st_out("xc", v->x_center()); st_out("yc", v->y_center());
      if (sel >= 6 && sel < 9)
      {
        v->update_scroll();
        st_out("us", v->last_x * 3 + v->last_y * 5 + v->last_last_x * 7 + v->last_last_y * 11);
      }
      if (sel == 9)
      {
        // variable access: out-of-range indices are legal for get (0) and set (ignored)
        int num = (int)st_range(50) - 3;
        long x = (st_range(3) == 0) ? (long)st_rand() : (long)st_range(400) - 100;
        st_out("get0", v->get_view_var_value(num));
        st_out("set", v->set_view_var_value(num, x));
        st_out("get1", v->get_view_var_value(num));
        if (num == 7) v->player_number = k;      // keep the player number (set_view_var_value may re-associate sbar)
      }
      if (sel == 10)
      {
        a->ambient = (int)st_range(80) - 20; a->view_xoff = (int)st_range(200) - 100; a->view_yoff = (int)st_range(200) - 100;
        a->ambient_speed = st_range(30); a->view_xoff_speed = st_range(30); a->view_yoff_speed = st_range(30);
        view_shift_disabled = st_range(4) == 0;
        v->ambient = (short)(st_range(70) - 5);
        for (int s = 0; s < 6; s++) { v->configure_for_area(a); st_out("cfa", v->ambient * 1000 + v->pan_x * 3 + v->pan_y * 7); }
      }
      if (sel == 11)
      {
        long c1 = st_range(3) ? v->cx1 : (long)st_range(300), c2 = st_range(3) ? v->cx2 : (long)st_range(300);
        long d1 = st_range(3) ? v->cy1 : (long)st_range(300), d2 = st_range(3) ? v->cy2 : (long)st_range(300);
        v->resize_view(c1, d1, c2, d2);
      }
      if (sel == 12)
        v->set_input((int)st_rand(), (int)st_rand(), st_range(2), st_range(3), (int)st_rand(), 0, (int)st_range(900) - 100, (int)st_rand());
      if (sel == 13) v->god = st_range(2);
      if (it % 20 == 0) vw_obs("it", v);
    }
    vw_obs("end", v);
    delete v;
  }
  st_out("tvv", total_view_vars());
  for (int i = 0; i < total_view_vars(); i++) st_bytes(get_view_var_name(i), get_view_var_name(i), (unsigned)strlen(get_view_var_name(i)));
  free(a);
  vw_free_obj(go);
  free(g);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------- 3. get_input ----------
ST_TEST(view_input)
{
  lisp_init(0x40000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e3);
  local_client_number = 0;
  total_weapons = 4;
  base = (base_memory_struct *)calloc(1, sizeof(base_memory_struct));
  game *g = (game *)calloc(1, sizeof(game));
  the_game = g;
  dev = 0;
  game_object *go = vw_obj();
  view *v = vw_newview(go, NULL, 0);
  v->cx1 = 10; v->cy1 = 20; v->cx2 = 300; v->cy2 = 190;
  v->pan_x = 3; v->pan_y = -4; v->last_x = 400; v->last_y = 300;
  int *km = (int *)calloc(10, sizeof(int));    // player_keys: joy,left,right,up,down,b1,b2,b3,b4
  km[1] = 'a'; km[2] = 'd'; km[3] = 'w'; km[4] = 's'; km[5] = 'j'; km[6] = 'k'; km[7] = 'l'; km[8] = ';';
  key_map = km;
  key_players = 1;
  static const int kk[] = { 'a', 'd', 'w', 's', 'j', 'k', 'l', ';' };

  // branch 1: get_movement + mouse_to_game (no get_local_input function)
  for (int it = 0; it < 600; it++)
  {
    eh = st_range(5) ? (window_manager *)1 : NULL;
    if (eh == NULL) key_players = st_range(2);       // key_players==0: get_movement leaves b4 alone; avoid
    if (eh == NULL && key_players == 0) key_players = 1;
    for (int j = 0; j < 8; j++) g->set_key_down(kk[j], st_range(3) == 0);
    v->focus = st_range(5) ? go : NULL;
    last_demo_mx = (int)st_range(400) - 50; last_demo_my = (int)st_range(300) - 50; last_demo_mbut = st_range(4);
    v->suggest.send_view = st_range(2);
    v->suggest.send_weapon_change = st_range(2);
    v->suggest.cx1 = (int)st_rand() >> 3; v->suggest.cy1 = (int)st_rand() >> 3; v->suggest.cx2 = (int)st_rand(); v->suggest.cy2 = st_range(300);
    v->suggest.pan_x = (int)st_range(300) - 150; v->suggest.pan_y = (int)st_range(300) - 150;
    v->suggest.shift_down = st_range(40); v->suggest.shift_right = st_range(40); v->suggest.new_weapon = st_range(5);
    v->player_number = st_range(6) == 0 ? (int)st_range(300) : 0;
    v->get_input();
    vw_obs_packet("gi1");
  }
  eh = (window_manager *)1;
  v->player_number = 0;

  // branch 2: (get_local_input) returns (x y b1 b2 z bx by)
  vw_run("(defun get_local_input () (list gi_x gi_y (if (eq gi_b1 1) T nil) (if (eq gi_b2 1) T nil) gi_z gi_bx gi_by))");
  void *sx = make_find_symbol((char *)"gi_x"), *sy = make_find_symbol((char *)"gi_y");
  void *sb1 = make_find_symbol((char *)"gi_b1"), *sb2 = make_find_symbol((char *)"gi_b2"), *sz = make_find_symbol((char *)"gi_z");
  void *sbx = make_find_symbol((char *)"gi_bx"), *sby = make_find_symbol((char *)"gi_by");
  for (int it = 0; it < 600; it++)
  {
    set_symbol_number(sx, (int)st_range(9) - 4);
    set_symbol_number(sy, (int)st_range(9) - 4);
    set_symbol_number(sb1, st_range(2));
    set_symbol_number(sb2, st_range(2));
    set_symbol_number(sz, (int)st_range(5) - 2);
    set_symbol_number(sbx, st_range(4) ? (int)st_range(500) - 100 : (int)(st_rand() >> 10));
    set_symbol_number(sby, st_range(4) ? (int)st_range(400) - 100 : (int)(st_rand() >> 10));
    v->focus = st_range(5) ? go : NULL;
    v->suggest.send_view = st_range(2);
    v->suggest.send_weapon_change = st_range(2);
    v->suggest.cx1 = (int)st_range(1000); v->suggest.cy1 = (int)st_range(1000); v->suggest.cx2 = (int)st_range(1000); v->suggest.cy2 = st_range(300);
    v->suggest.new_weapon = st_range(5);
    v->cx1 = st_range(30); v->cy1 = st_range(30);
    v->get_input();
    vw_obs_packet("gi2");
  }
  vw_obs("end", v);
  delete v;
  free(km);
  vw_free_obj(go);
  free(g);
  free(base);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------- 4. packets ----------
static unsigned char vw_pkt[4096];
static int vw_n;
static void pb(int x) { if (vw_n < 4000) vw_pkt[vw_n++] = (unsigned char)x; }
static void pl(long x) { pb(x & 255); pb((x >> 8) & 255); pb((x >> 16) & 255); pb((x >> 24) & 255); }

// one random well-formed command for one of the views 0..2 (the player numbers present)
static void vw_gen_cmd(int allow_local_resize)
{
  static const int cmds[] = { SCMD_VIEW_RESIZE, SCMD_SET_INPUT, SCMD_WEAPON_CHANGE, SCMD_KEYPRESS, SCMD_KEYRELEASE,
                              SCMD_EXT_KEYPRESS, SCMD_EXT_KEYRELEASE, SCMD_CHAT_KEYPRESS, SCMD_SYNC, SCMD_RELOAD,
                              SCMD_KEYPRESS, SCMD_CHAT_KEYPRESS, SCMD_SET_INPUT };
  int c = cmds[st_range(sizeof(cmds) / sizeof(cmds[0]))];
  int pn = st_range(3);
  if (c == SCMD_VIEW_RESIZE && pn == local_client_number && !allow_local_resize) pn = (pn + 1) % 3;
  if (c == SCMD_RELOAD) { pb(c); return; }
  if (c == SCMD_SYNC) { pb(c); pb(st_range(256)); pb(st_range(256)); return; }
  pb(c);
  pb(pn);
  switch (c)
  {
    case SCMD_VIEW_RESIZE:
      pl((long)st_range(100)); pl((long)st_range(100)); pl((long)st_range(300) + 100); pl((long)st_range(300) + 100);
      pl((long)st_range(100) - 50); pl((long)st_range(100) - 50); pl((long)st_range(50)); pl((long)st_range(50) - 25);
      break;
    case SCMD_WEAPON_CHANGE: pl((long)st_range(8) - 1); break;
    case SCMD_SET_INPUT: pb(st_rand()); pb(st_rand()); pb(st_rand()); pb(st_rand()); pb(st_rand()); break;
    case SCMD_CHAT_KEYPRESS:
      switch (st_range(6))
      {
        case 0: pb(JK_BACKSPACE); break;
        case 1: pb(JK_ENTER); break;
        default: pb(32 + st_range(95)); break;
      }
      break;
    default: pb(st_range(256)); break;
  }
}

ST_TEST(view_packet)
{
  lisp_init(0x40000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e4);
  total_weapons = 5;
  chat = NULL;
  base = (base_memory_struct *)calloc(1, sizeof(base_memory_struct));
  game *g = (game *)calloc(1, sizeof(game));
  the_game = g;
  g->state = PAUSE_STATE + 5;
  level *lev = (level *)calloc(1, sizeof(level));
  current_level = lev;
  game_object *self = vw_obj();
  current_object = self;
  player_list = NULL;
  game_object *gos[4];
  for (int i = 0; i < 4; i++) gos[i] = vw_obj();

  // chat_input: bump a counter and print the string. Phases: (no chat console, no function), (console, no
  // function: put_all), (no console, function), (console, function). The console is a real chat_console.
  vw_run("(setq CHAT \"CHAT\") (setq chat_count 0)");
  for (int phase = 0; phase < 4; phase++)
  {
    if (phase == 2) vw_run("(defun chat_input (s) (setq chat_count (+ chat_count 1)) (print s))");
    image *letters = NULL;
    JCFont *font = NULL;
    chat_console *cc = NULL;
    if (phase & 1)
    {
      letters = new image(32 * 2 - 1, 8 * 2 - 1, NULL, 1);
      font = new JCFont(letters);
      cc = new chat_console(NULL, font, 48 + st_range(8), 4 + st_range(6));
    }
    chat = cc;
    for (int round = 0; round < 12; round++)
    {
      local_client_number = round % 4;             // 3 = nobody is local
      // build the player list 0..2 (singly linked)
      view *a = vw_newview(round % 3 == 0 ? NULL : gos[0], NULL, 0);
      view *b = vw_newview(gos[1], NULL, 1);
      view *c = vw_newview(round % 2 ? gos[2] : NULL, NULL, 2);
      a->next = b; b->next = c;
      player_list = a;
      demo_man.state = (round % 5 == 0) ? demo_manager::PLAYING : demo_manager::NORMAL;
      small_render = NULL;
      for (int pk = 0; pk < 40; pk++)
      {
        vw_n = 0;
        int ncmd = 1 + st_range(8);
        for (int i = 0; i < ncmd; i++) vw_gen_cmd(0);
        if (st_range(12) == 0) { pb(SCMD_KEYPRESS); pb(9); pb(65); pb(SCMD_KEYPRESS); pb(0); pb(66); }   // bad player: stops here
        int size = vw_n;
        unsigned char *buf = (unsigned char *)calloc(1, size + 8);
        memcpy(buf, vw_pkt, size);
        rand_on = st_range(65536);
        process_packet_commands(buf, size);
        free(buf);
        if (pk % 5 == 0) { vw_obs("a", a); vw_obs("b", b); vw_obs("c", c); }
        else st_out("pp", a->current_weapon + b->pointer_x * 3 + c->kills);
        st_out("sync", make_sync());
        if (cc) st_bytes("chat.screen", cc->screen, cc->w * cc->h);
        st_out("chat_count", lnumber_value(symbol_value(make_find_symbol((char *)"chat_count"))));
      }
      // size 0 and packet with only an unknown view
      process_packet_commands(vw_pkt, 0);
      // make_player_onodes: all players, a given player, none; with attached objects
      if (round % 3 == 1) { gos[1]->add_object(gos[2]); gos[1]->add_object(gos[3]); gos[0]->add_object(gos[3]); }
      for (int pn = -1; pn < 4; pn++)
      {
        object_node *on = make_player_onodes(pn);
        int cnt = 0;
        while (on)
        {
          for (int i = 0; i < 4; i++) if (on->me == gos[i]) cnt += (i + 1) * (cnt + 3);
          object_node *l = on;
          on = on->next;
          delete l;
          cnt += 1;
        }
        st_out("onodes", cnt);
      }
      // DELETE_CLIENT of a player without a focus (no level object is touched), middle, head, tail
      for (int del = 0; del < 3; del++)
      {
        view *vv = player_list;
        if (!vv) break;
        int num = (round + del) % 3;
        view *t = player_list;
        while (t && t->player_number != num) t = t->next;
        if (t) t->focus = NULL;
        else continue;
        vw_n = 0;
        pb(SCMD_DELETE_CLIENT); pb(num);
        unsigned char *buf = (unsigned char *)calloc(1, vw_n + 8);
        memcpy(buf, vw_pkt, vw_n);
        int sz = vw_n;
        if (num == 0) a = NULL;
        if (num == 1) b = NULL;
        if (num == 2) c = NULL;
        process_packet_commands(buf, sz);
        free(buf);
        int left = 0;
        for (view *q = player_list; q; q = q->next) left = left * 4 + q->player_number + 1;
        st_out("left", left);
      }
      for (view *q = player_list; q;)
      {
        view *n = q->next;
        delete q;
        q = n;
      }
      player_list = NULL;
      for (int i = 0; i < 4; i++) { if (gos[i]->objs) jfree(gos[i]->objs); gos[i]->objs = NULL; gos[i]->tobjs = 0; }
    }
    chat = NULL;
    delete cc;
    delete font;
    delete letters;
  }
  // direct process_input / add_chat_key on one view (view_resize with small_render set)
  local_client_number = 3;
  view *v = vw_newview(gos[0], NULL, 0);
  image *sr = new image((short)8, (short)8, NULL, 1);
  small_render = sr;
  for (int it = 0; it < 200; it++)
  {
    vw_n = 0;
    int c = st_range(4) ? SCMD_VIEW_RESIZE : SCMD_CHAT_KEYPRESS;
    pb(c);
    if (c == SCMD_VIEW_RESIZE) { pl(st_range(50)); pl(st_range(50)); pl(st_range(100) + 60); pl(st_range(100) + 60); pl(1); pl(2); pl(3); pl(4); }
    else pb(32 + st_range(90));
    unsigned char *pk = vw_pkt + 1;
    int r = v->process_input((char)(vw_pkt[0]), pk);
    st_out("pi", r);
    st_out("pk", (unsigned long)(pk - vw_pkt));
    st_out("sr", sr->width() * 1000 + sr->height());
    if (it % 10 == 0) vw_obs("pi", v);
  }
  delete sr;
  small_render = NULL;
  for (int k = 0; k < 150; k++)
    v->add_chat_key(st_range(6) == 0 ? JK_ENTER : (st_range(8) == 0 ? JK_BACKSPACE : 'a' + (int)st_range(26)));
  vw_obs("chat", v);
  delete v;

  free(lev);
  vw_free_obj(self);
  for (int i = 0; i < 4; i++) vw_free_obj(gos[i]);
  free(g);
  free(base);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------- 5. layout, login ----------
ST_TEST(view_layout)
{
  lisp_init(0x20000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e5);
  image *fake = new image((short)4, (short)4, NULL, 1);
  image *small = new image((short)4, (short)4, NULL, 1);
  game_object *go = vw_obj();
  for (int round = 0; round < 400; round++)
  {
    total_weapons = st_range(3) ? (int)st_range(9) : 0;
    local_client_number = st_range(4);
    int n = 1 + st_range(4);
    view *vs[4];
    for (int i = 0; i < n; i++) vs[i] = vw_newview(go, NULL, st_range(4));
    for (int i = 0; i + 1 < n; i++) vs[i]->next = vs[i + 1];
    player_list = vs[0];
    for (int i = 0; i < n; i++)
    {
      vs[i]->shift_down = (int)st_range(40) - 10; vs[i]->shift_right = (int)st_range(40) - 10;
      vs[i]->pan_x = (int)st_range(100) - 50; vs[i]->pan_y = (int)st_range(100) - 50;
    }
    screen = st_range(8) ? fake : NULL;
    small_render = st_range(2) ? small : NULL;
    xres = 200 + st_range(1500);
    yres = 100 + st_range(1100);
    recalc_local_view_space();
    int tl = total_local_players();
    st_out("tlp", tl);
    for (int i = 0; i < n; i++) vw_obs("rl", vs[i]);
    // exactly the local count: nothing is created or deleted; 0 and negative are ignored
    set_local_players(0);
    set_local_players(-3);
    if (tl) set_local_players(tl);
    st_out("tlp2", total_local_players());
    for (int i = 0; i < n; i++) vw_obs("sl", vs[i]);
    for (int i = 0; i < n; i++) delete vs[i];
    player_list = NULL;
  }
  // login
  static const char *names[] = { "", "bob", "exactly_twenty_chars", "a_name_longer_than_twenty_characters", "x" };
  for (int i = 0; i < 5; i++)
  {
    char tmp[64];
    memset(cur_user_name, 'Z', 20);
    strcpy(tmp, names[i]);
    set_login(tmp);
    st_bytes("login", cur_user_name, 20);
    st_bytes("get_login", get_login(), (unsigned)strlen(get_login()));
  }
  st_out("tvv", total_view_vars());
  delete fake;
  delete small;
  vw_free_obj(go);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------- 6. status bar drawing: only the paths where statbar's draw_num rejects the number ----------
// draw_character_damage / draw_hp call sbar.draw_health / draw_ammo; those return early ("bad number for
// statbar") when the amount is outside 0..999, so hp >= 1000 and weapons -1 / >= 1000 never touch the cache.
ST_TEST(view_draw)
{
  lisp_init(0x20000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e6);
  image *fake = new image((short)4, (short)4, NULL, 1);
  screen = fake;
  sbar.sbar = 0;           // status_bar::area: no cached bar image
  small_render = NULL;
  game_object *go = vw_obj();
  for (int round = 0; round < 6; round++)
  {
    total_weapons = 1 + st_range(8);
    local_client_number = round % 3;
    view *v = vw_newview(st_range(5) ? go : NULL, NULL, round % 2);
    for (int it = 0; it < 150; it++)
    {
      go->set_hp(1000 + st_range(60000));
      for (int i = 0; i < total_weapons; i++)
        v->weapons[i] = st_range(3) ? -1 : 1000 + (int)st_range(500);
      if (st_range(3) == 0) v->focus = st_range(4) ? go : NULL;
      if (st_range(2)) v->last_hp = go->hp();
      for (int i = 0; i < total_weapons; i++) if (st_range(2)) v->last_weapons[i] = v->weapons[i];
      v->current_weapon = st_range(total_weapons);
      st_out("drawable", v->drawable());
      v->draw_character_damage();
      if (v->focus && st_range(2)) { v->draw_hp(); }
      vw_obs("dr", v);
    }
    delete v;
  }
  // no weapons: draw_health is a no-op even for amount 0 (focus NULL draws health 0)
  total_weapons = 0;
  for (int k = 0; k < 2; k++)
  {
    local_client_number = 0;
    view *v = vw_newview(k ? go : NULL, NULL, 0);
    v->draw_hp();
    v->draw_character_damage();
    vw_obs("nw", v);
    delete v;
  }
  delete fake;
  vw_free_obj(go);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}

// ---------- 7. SCMD_DELETE_CLIENT with focus objects: level::delete_object on fake objects ----------
// Objects have otype 0xffff, so level::remove_object skips the figure lookups; they are linked into a
// zeroed level (first/next, first_active/next_active). Each player has a focus object and an attached object;
// some attached objects are shared between players. process_packet_commands deletes (frees) them, so only the
// survivors, found through the level's list, are freed here.
ST_TEST(view_delete)
{
  lisp_init(0x20000, 0x40000);
  set_dprinter(vw_print);
  set_dgetter(vw_dget);
  vw_save();
  st_seed(0x71e7);
  base = (base_memory_struct *)calloc(1, sizeof(base_memory_struct));
  level *lev = (level *)calloc(1, sizeof(level));
  current_level = lev;
  total_weapons = 2;
  for (int round = 0; round < 80; round++)
  {
    local_client_number = st_range(4);
    int n = 1 + st_range(3);
    game_object *fo[3], *at[3], *all[6];
    int tot = 0;
    for (int i = 0; i < n; i++) { fo[i] = vw_obj(); at[i] = vw_obj(); all[tot++] = fo[i]; all[tot++] = at[i]; }
    for (int i = 0; i < n; i++)
    {
      fo[i]->add_object(at[i]);
      if (n > 1 && st_range(3) == 0) fo[i]->add_object(at[(i + 1) % n]);
    }
    // shuffle the level's object list
    for (int i = tot - 1; i > 0; i--) { int j = st_range(i + 1); game_object *t = all[i]; all[i] = all[j]; all[j] = t; }
    lev->first = all[0];
    lev->last = all[tot - 1];
    lev->first_active = all[0];
    lev->total_objs = tot;
    for (int i = 0; i < tot; i++)
    {
      all[i]->next = i + 1 < tot ? all[i + 1] : NULL;
      all[i]->next_active = i + 1 < tot ? all[i + 1] : NULL;
    }
    view *vs[3];
    player_list = NULL;
    for (int i = n - 1; i >= 0; i--)
    {
      vs[i] = vw_newview(fo[i], player_list, i);
      fo[i]->set_controller(vs[i]);
      player_list = vs[i];
    }
    int alive[3] = { 1, 1, 1 };
    for (int left = n; left > 0; left--)
    {
      int num;
      do num = st_range(n); while (!alive[num]);
      vw_n = 0;
      if (st_range(2)) { pb(SCMD_KEYPRESS); pb(num); pb(65); }
      pb(SCMD_DELETE_CLIENT); pb(num);
      unsigned char *buf = (unsigned char *)calloc(1, vw_n + 8);
      memcpy(buf, vw_pkt, vw_n);
      process_packet_commands(buf, vw_n);
      free(buf);
      alive[num] = 0;
      int pl_left = 0;
      for (view *q = player_list; q; q = q->next) pl_left = pl_left * 4 + q->player_number + 1;
      st_out("players", pl_left);
      st_out("total_objs", lev->total_objs);
      int ids = 0;
      for (game_object *o = lev->first; o; o = o->next)
      {
        for (int i = 0; i < tot; i++) if (all[i] == o) ids = ids * 7 + (i + 1) % 7 + (o->total_objects() << 3);
      }
      st_out("level", ids);
      st_out("last_ok", lev->last == NULL ? 0 : (lev->last->next == NULL));
      for (view *q = player_list; q; q = q->next) st_out("focus", q->focus != NULL);
    }
    // survivors: all remaining objects are in the level list
    game_object *rest[6];
    int nr = 0;
    for (game_object *o = lev->first; o; o = o->next) rest[nr++] = o;
    for (int i = 0; i < nr; i++) vw_free_obj(rest[i]);
    lev->first = lev->last = lev->first_active = NULL;
    player_list = NULL;
  }
  free(lev);
  free(base);
  vw_restore();
  set_dprinter(NULL);
  set_dgetter(NULL);
  lisp_uninit();
}
#endif
