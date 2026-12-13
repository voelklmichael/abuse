#ifdef HEADLESS
// compiled.c: compiled_init()/compiled_uninit()/c_state(). Lisp symbols are created at random iterations
// (find_symbol NULL branch before that) and given random values: numbers, strings, undefined, NULL, cons,
// so every c_state branch runs. bad_guy_list gets undefined, NULL (empty) or random in-range object numbers
// (out-of-range would call lbreak(), which reads stdin and is never generated). last_save_game gets numbers
// or undefined. Observes every S_* global, compile_error, last_save_game_number and bad_guy_array contents.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "lisp.hpp"

extern int total_objects;               // C++ global
extern int last_save_game_number;       // loadgame.c
extern int compile_error;               // compiled.c
extern unsigned char *bad_guy_array;    // compiled.c
extern void *l_undefined;               // lisp_opt.hpp
extern void compiled_init();
extern void compiled_uninit();
extern long c_state(char *name);
extern long S_fall_start;
extern long S_falling;
extern long S_landing;
extern long S_pounce_wait;
extern long S_turn_around;
extern long S_fire_wait;
extern long S_ceil_fire;
extern long S_top_walk;
extern long S_jump_up;
extern long S_rotate;
extern long S_hiding;
extern long S_weapon_fire;
extern long S_climbing;
extern long S_climb_off;
extern long S_blown_back_dead;
extern long S_hanging;
extern long S_blocking;
extern long S_fly_stopped;
extern long S_fast_stopped;
extern long S_fast_running;
extern long S_fly_running;
extern long S_fly_start_run_jump;
extern long S_fly_run_jump;
extern long S_fly_run_jump_fall;
extern long S_fly_end_run_jump;
extern long S_fast_start_run_jump;
extern long S_fast_run_jump;
extern long S_fast_run_jump_fall;
extern long S_fast_end_run_jump;
extern long S_bright_tint;
extern long S_climb_on;
extern long S_ALAND_SND;
extern long S_ASCREAM_SND;
extern long S_ASLASH_SND;
extern long S_GRENADE_TOP;
extern long S_FIREBOMB_TOP;
extern long S_ANT_ROOF;
extern long S_MGUN_TOP;
extern long S_DFRIS_TOP;
extern long S_ROCKET_TOP;
extern long S_BFG_TOP;
extern long S_CLOUD;
extern long S_HIDDEN_ANT;
extern long S_health_image;
extern long S_fly_image;
extern long S_sneaky_image;
extern long S_fast_image;
extern long S_EXPLODE5;
extern long S_EXPLODE3;
extern long S_ROCKET;
extern long S_TRACK_GUN;
extern long S_SPRAY_GUN;
extern long S_LPING_SND;
extern long S_FLY_SND;
extern long S_SPEED_SND;
extern long S_LOW_HEALTH_SND;
extern long S_SCARE_SND;
extern long S_BUTTON_PRESS_SND;
extern long S_LINK_SND;
extern long S_DELETE_SND;

struct cs_entry { const char *name; long *var; };
static struct cs_entry cs_tab[] = {
  {"fall_start", &S_fall_start},
  {"falling", &S_falling},
  {"landing", &S_landing},
  {"pounce_wait", &S_pounce_wait},
  {"turn_around", &S_turn_around},
  {"fire_wait", &S_fire_wait},
  {"ceil_fire", &S_ceil_fire},
  {"top_walk", &S_top_walk},
  {"jump_up", &S_jump_up},
  {"rotate", &S_rotate},
  {"hiding", &S_hiding},
  {"weapon_fire", &S_weapon_fire},
  {"climbing", &S_climbing},
  {"climb_off", &S_climb_off},
  {"blown_back_dead", &S_blown_back_dead},
  {"hanging", &S_hanging},
  {"blocking", &S_blocking},
  {"fly_stopped", &S_fly_stopped},
  {"fast_stopped", &S_fast_stopped},
  {"fast_running", &S_fast_running},
  {"fly_running", &S_fly_running},
  {"fly_start_run_jump", &S_fly_start_run_jump},
  {"fly_run_jump", &S_fly_run_jump},
  {"fly_run_jump_fall", &S_fly_run_jump_fall},
  {"fly_end_run_jump", &S_fly_end_run_jump},
  {"fast_start_run_jump", &S_fast_start_run_jump},
  {"fast_run_jump", &S_fast_run_jump},
  {"fast_run_jump_fall", &S_fast_run_jump_fall},
  {"fast_end_run_jump", &S_fast_end_run_jump},
  {"bright_tint", &S_bright_tint},
  {"climb_on", &S_climb_on},
  {"ALAND_SND", &S_ALAND_SND},
  {"ASCREAM_SND", &S_ASCREAM_SND},
  {"ASLASH_SND", &S_ASLASH_SND},
  {"GRENADE_TOP", &S_GRENADE_TOP},
  {"FIREBOMB_TOP", &S_FIREBOMB_TOP},
  {"ANT_ROOF", &S_ANT_ROOF},
  {"MGUN_TOP", &S_MGUN_TOP},
  {"DFRIS_TOP", &S_DFRIS_TOP},
  {"ROCKET_TOP", &S_ROCKET_TOP},
  {"BFG_TOP", &S_BFG_TOP},
  {"CLOUD", &S_CLOUD},
  {"HIDDEN_ANT", &S_HIDDEN_ANT},
  {"health_image", &S_health_image},
  {"fly_image", &S_fly_image},
  {"sneaky_image", &S_sneaky_image},
  {"fast_image", &S_fast_image},
  {"EXPLODE5", &S_EXPLODE5},
  {"EXPLODE3", &S_EXPLODE3},
  {"ROCKET", &S_ROCKET},
  {"TRACK_GUN", &S_TRACK_GUN},
  {"SPRAY_GUN", &S_SPRAY_GUN},
  {"LPING_SND", &S_LPING_SND},
  {"FLY_SND", &S_FLY_SND},
  {"SPEED_SND", &S_SPEED_SND},
  {"LOW_HEALTH_SND", &S_LOW_HEALTH_SND},
  {"SCARE_SND", &S_SCARE_SND},
  {"BUTTON_PRESS_SND", &S_BUTTON_PRESS_SND},
  {"LINK_OBJECT_SND", &S_LINK_SND},
  {"DEL_OBJECT_SND", &S_DELETE_SND},
};
#define CS_NT (sizeof(cs_tab)/sizeof(cs_tab[0]))
#define CS_ITERS 400

static void *cs_idx[300];       // lisp numbers 0..299 (in-range bad guy entries)
static void *cs_vals[16];       // lisp numbers with random values (may be negative)

static void *cs_list(int n, int total)
{
  cons_cell *head=NULL, *tail=NULL;
  for (int i=0;i<n;i++)
  {
    cons_cell *c=new_cons_cell();
    c->car=cs_idx[st_range(total)];
    c->cdr=NULL;
    if (!head) head=c; else tail->cdr=c;
    tail=c;
  }
  return head;
}

void lisp_uninit();
ST_TEST(compiled)
{
  lisp_init(0xf000,0x400000);            // lisp allocator (game.c does this at startup)
  for (int i=0;i<300;i++) cs_idx[i]=new_lisp_number(i);
  for (int i=0;i<16;i++) cs_vals[i]=new_lisp_number((long)(int)st_rand());
  void *str_val=new_lisp_string((char *)"compiled_str");
  int created_at[CS_NT];
  int maxc=0;
  for (unsigned k=0;k<CS_NT;k++) { created_at[k]= st_range(4)==0 ? (int)st_range(CS_ITERS/2) : 0; if (created_at[k]>maxc) maxc=created_at[k]; }
  for (int iter=0; iter<CS_ITERS; iter++)
  {
    total_objects=1+(int)st_range(300);
    int clean=iter>=maxc && st_range(3)==0;   // all symbols exist and hold numbers: the c_state success path
    for (unsigned k=0;k<CS_NT;k++)
    {
      if (iter<created_at[k]) continue;   // symbol not created yet: find_symbol gives NULL
      void *sym=make_find_symbol((char *)cs_tab[k].name);
      int r= clean ? (int)st_range(7) : (int)st_range(12);
      void *v;
      if (r<7) v=cs_vals[st_range(16)];
      else if (r==7) v=str_val;
      else if (r==8) v=l_undefined;
      else if (r==9) v=NULL;
      else if (r==10) v=new_cons_cell();
      else continue;                      // keep the previous value
      set_symbol_value(sym,v);
    }
    {
      int r=st_range(5);
      void *bl;
      if (r==0) bl=l_undefined;
      else if (r==1) bl=NULL;             // defined but empty
      else bl=cs_list(1+(int)st_range(40),total_objects);
      set_symbol_value(make_find_symbol((char *)"bad_guy_list"),bl);
    }
    {
      int r=st_range(3);
      void *v= r==0 ? l_undefined : cs_vals[st_range(16)];
      set_symbol_value(make_find_symbol((char *)"last_save_game"),v);
    }

    compile_error=0;
    last_save_game_number=(int)st_rand();  // sentinel: init must overwrite it
    bad_guy_array=NULL;
    compiled_init();
    st_out("compiled.compile_error",(unsigned long)(unsigned)compile_error);
    st_out("compiled.last_save",(unsigned long)(unsigned)last_save_game_number);
    st_out("compiled.bad_present",bad_guy_array!=NULL);
    if (bad_guy_array) st_bytes("compiled.bad_bytes",bad_guy_array,(unsigned)total_objects);
    for (unsigned k=0;k<CS_NT;k++) st_out(cs_tab[k].name,(unsigned long)(unsigned)*cs_tab[k].var);
    compiled_uninit();

    compile_error=0;
    unsigned k=st_range(CS_NT);
    st_out("compiled.c_state",(unsigned long)(unsigned)c_state((char *)cs_tab[k].name));
    st_out("compiled.c_state_err",(unsigned long)(unsigned)c_state((char *)"no_such_symbol_xyz"));
    st_out("compiled.c_state_flag",(unsigned long)(unsigned)compile_error);
  }
  st_out("compiled.done",1);
  lisp_uninit();   // free lisp spaces so later groups can lisp_init again
}
#endif
