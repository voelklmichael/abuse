#ifdef HEADLESS
// config.c (port config): binding_for_player, get_key_binding, get_key_bindings, get_movement,
// key_bindings, config_cleanup, get_keycode. The Lisp player/direction symbols get random values per
// iteration: key names (lowercase, '_' for ' ', mixed case, not a key), keyboard/joystick, an unbound
// symbol, a number, or a gap (so key_players stops early). get_movement runs with a random keymap on a
// calloc'd game (the_game) and with eh NULL and non-NULL. Observed: return values, key_players, the
// key_map entries of keyboard players, the out-params (b4 sentinels expose the preserved C++ bugs).
// Not observed: the key_map fields of joystick players (jmalloc memory, never written).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "keys.hpp"
#include "lisp.hpp"
#include "config.hpp"
#include "game.hpp"

struct player_keys { int joy,left,right,up,down,b1,b2,b3,b4; };
extern int key_players;
extern player_keys *key_map;
extern int morph_detail;
extern void *l_undefined;
extern window_manager *eh;
extern game *the_game;
void lisp_init(long, long);
void lisp_uninit();
int binding_for_player(int player);
int get_key_binding(char *dir, int i);

#define CF_ITERS 400
#define CF_DIRS 8

static const char *cf_names[]={
  "up_arrow","down_arrow","left_arrow","right_arrow","left_ctrl","right_ctrl","left_alt","right_alt",
  "left_shift","right_shift","caps_lock","num_lock","home","end","del","f1","f2","f5","f10","insert",
  "pageup","pagedown","command","backspace","tab","enter","esc","space","Up_Arrow","F5","SPACE",
  "a","z","0","=","'","_","bogus_key","up arrow","Left Ctrl","f12","keyboard_x","joystick_x","9"
};
#define CF_NAMES ((int)(sizeof cf_names / sizeof cf_names[0]))
static const char *cf_dirs[CF_DIRS]={"left","right","up","down","b1","b2","b3","b4"};
static const char *cf_bogus_dirs[3]={"b5","fire","LEFT"};

static void *cf_name_sym[sizeof cf_names / sizeof cf_names[0]];
static void *cf_player_sym[5];             // "player1".."player4" (index 1..4)
static void *cf_dir_sym[5][CF_DIRS];       // "player<p>-<dir>"
static void *cf_kbd, *cf_joy, *cf_num, *cf_bogus_val;

static void *cf_value(int slot)
{
  // slot kinds: a key name symbol, keyboard, joystick, unbound, a number, a non-symbol bogus value
  switch (slot)
  {
    case 0 : return cf_kbd;
    case 1 : return cf_joy;
    case 2 : return l_undefined;
    case 3 : return cf_num;
    case 4 : return cf_bogus_val;
    default : return cf_name_sym[st_range(CF_NAMES)];
  }
}

ST_TEST(config)
{
  lisp_init(0xf000,0x400000);            // lisp allocator (as in hl_selftest_compiled.c)
  window_manager *old_eh=eh;
  game *old_game=the_game;
  static char dummy_wm;
  game *g=(game *)calloc(1,sizeof(game));

  for (int i=0;i<CF_NAMES;i++) cf_name_sym[i]=make_find_symbol((char *)cf_names[i]);
  cf_kbd=make_find_symbol((char *)"keyboard");
  cf_joy=make_find_symbol((char *)"joystick");
  cf_num=new_lisp_number(42);
  cf_bogus_val=new_lisp_number(-7);
  for (int p=1;p<=4;p++)
  {
    char tmp[40];
    sprintf(tmp,"player%d",p);
    cf_player_sym[p]=make_find_symbol(tmp);
    for (int d=0;d<CF_DIRS;d++)
    {
      sprintf(tmp,"player%d-%s",p,cf_dirs[d]);
      cf_dir_sym[p][d]=make_find_symbol(tmp);
    }
  }
  st_out("config.morph_detail",(unsigned long)(unsigned)morph_detail);

  for (int it=0;it<CF_ITERS;it++)
  {
    // random bindings: players 1..4 with a random prefix bound; direction symbols random
    int np=(int)st_range(5);
    for (int p=1;p<=4;p++)
    {
      void *v;
      if (p<=np) v=(st_range(4)==0)?cf_joy:cf_kbd;
      else v=(st_range(3)==0)?cf_bogus_val:((st_range(2))?l_undefined:cf_kbd);
      set_symbol_value(cf_player_sym[p],v);
      for (int d=0;d<CF_DIRS;d++)
        set_symbol_value(cf_dir_sym[p][d], (st_range(8)==0) ? l_undefined : cf_value((int)st_range(7)));
    }

    get_key_bindings();
    st_out("config.key_players",(unsigned long)(unsigned)key_players);
    for (int i=0;i<key_players;i++)
    {
      st_out("config.joy",(unsigned long)(unsigned)key_map[i].joy);
      if (key_map[i].joy) continue;
      st_out("config.left",(unsigned long)(unsigned)key_map[i].left);
      st_out("config.right",(unsigned long)(unsigned)key_map[i].right);
      st_out("config.up",(unsigned long)(unsigned)key_map[i].up);
      st_out("config.down",(unsigned long)(unsigned)key_map[i].down);
      st_out("config.b1",(unsigned long)(unsigned)key_map[i].b1);
      st_out("config.b2",(unsigned long)(unsigned)key_map[i].b2);
      st_out("config.b3",(unsigned long)(unsigned)key_map[i].b3);
      st_out("config.b4",(unsigned long)(unsigned)key_map[i].b4);
    }

    for (int p=0;p<6;p++)
      st_out("config.binding_for_player",(unsigned long)(unsigned)binding_for_player(p));

    for (int k=0;k<8;k++)
    {
      char dir[16];
      if (st_range(4)==0) strcpy(dir,cf_bogus_dirs[st_range(3)]);
      else strcpy(dir,cf_dirs[st_range(CF_DIRS)]);
      int pl=(int)st_range(5);
      st_out("config.get_key_binding",(unsigned long)(unsigned)get_key_binding(dir,pl));
    }

    // get_movement: eh NULL or not (then the_game is consulted), random pressed keys
    if (st_range(4)==0) eh=NULL;
    else eh=(window_manager *)&dummy_wm;
    g->reset_keymap();
    for (int k=(int)st_range(12);k>=0;k--) g->set_key_down((int)st_range(JK_MAX_KEY),1);
    the_game=g;
    for (int p=0;p<=key_players;p++)
    {
      int x=(int)st_rand(), y=(int)st_rand(), b1=(int)st_rand(), b2=(int)st_rand();
      int b3=(int)st_rand(), b4=(int)st_rand();     // sentinels: some paths leave b4 unwritten
      get_movement(p,x,y,b1,b2,b3,b4);
      st_out("config.mv.x",(unsigned long)(unsigned)x);
      st_out("config.mv.y",(unsigned long)(unsigned)y);
      st_out("config.mv.b1",(unsigned long)(unsigned)b1);
      st_out("config.mv.b2",(unsigned long)(unsigned)b2);
      st_out("config.mv.b3",(unsigned long)(unsigned)b3);
      st_out("config.mv.b4",(unsigned long)(unsigned)b4);
    }
    eh=old_eh;

    for (int p=0;p<key_players;p++)
    {
      if (key_map[p].joy) continue;
      int l=0,r=0,u=0,d=0,b1=0,b2=0,b3=0,b4=(int)st_rand();
      key_bindings(p,l,r,u,d,b1,b2,b3,b4);
      st_out("config.kb.left",(unsigned long)(unsigned)l);
      st_out("config.kb.right",(unsigned long)(unsigned)r);
      st_out("config.kb.up",(unsigned long)(unsigned)u);
      st_out("config.kb.down",(unsigned long)(unsigned)d);
      st_out("config.kb.b1",(unsigned long)(unsigned)b1);
      st_out("config.kb.b2",(unsigned long)(unsigned)b2);
      st_out("config.kb.b3",(unsigned long)(unsigned)b3);
      st_out("config.kb.b4",(unsigned long)(unsigned)b4);
    }

    for (int k=0;k<10;k++)
    {
      char s[40];
      switch (st_range(5))
      {
        case 0 : s[0]=0; break;
        case 1 : { int c=(int)(st_rand()&255); s[0]=(char)(c?c:'q'); s[1]=0; break; }
        case 2 : strcpy(s,cf_names[st_range(CF_NAMES)]); break;
        case 3 : strcpy(s,"Up Arrow"); break;
        default : { int n=(int)st_range(6); for (int j=0;j<n;j++) s[j]=(char)('a'+st_range(26)); s[n]=0; break; }
      }
      st_out("config.get_keycode",(unsigned long)(unsigned)get_keycode(s));
    }
  }

  config_cleanup();
  key_map=NULL;                          // config_cleanup does not clear key_map (C++ behaviour)
  key_players=0;
  eh=old_eh;
  the_game=old_game;
  free(g);
  st_out("config.done",1);
  lisp_uninit();                         // free lisp spaces so later groups can lisp_init again
}
#endif
