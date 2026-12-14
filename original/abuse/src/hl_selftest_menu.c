#ifdef HEADLESS
// menu.c (port menu): every function of the file.
//  tint_area / darken_area / dark_wiget: random rectangles (inside, straddling and outside the clip, degenerate),
//    random percent/amount/colours (incl. out-of-range values), the whole screen hashed after each round.
//  men_str: lisp strings and cons cells (the default branch calls exit(0) and is not run).
//  save_difficulty: every difficulty value and an undefined symbol; the file written in the test's cwd is read back.
//  make_default_buttons / make_conditional_buttons: random x/y, every difficulty, registered and prot on/off,
//    main_net_cfg NULL and SERVER/CLIENT/SINGLE_PLAYER, current_level NULL and non-NULL, append lists; the chain
//    (id, x, y of every element, the y out-parameter and the h-driven increments) is observed.
//  create_volume_window (through menu_handler ID_VOLUME, queued SFX/MUSIC up/down events, ESC) and draw_vol /
//    draw_sfx_vol / draw_music_vol with random volumes; the screen after each window is hashed.
//  menu_handler: ID_RETURN, ID_LOAD_PLAYER_GAME (ESC), the four difficulty ids, EV_CLOSE_WINDOW for a foreign window,
//    ID_START_GAME and the non-matching ids (no-op).
//  main_menu and menu(): queued ID_RETURN, then random navigation / mouse events and ENTER or ESC; the return value,
//    the selection colours and the screen are observed. game::draw runs at the end of menu() on a calloc'd game.
// Not reached: ID_LIGHT_OFF (gamma_correct runs an interactive menu when forced), ID_NETWORKING (net_configuration
// dialog waits for input), ID_SHOW_SELL (show_sell waits for keys; needs help/endgame fixtures), ID_START_GAME with
// a real level (load_level needs levels/*.spe), men_str's default branch (exit), the sfx play branch (sound is off
// headless), the show_load_icon true branch (depends on saved games written by loadgame), the EV_CLOSE_WINDOW branch
// that closes an open volume window.
// Every global the test touches is saved and restored; every loop is ended by a queued event.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include <sys/stat.h>
#include <new>
#include "hl_selftest.hpp"
#define class struct      // cache_list::list/total are private: the fixture forgets the icon files
#include "jwindow.hpp"
#include "event.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "video.hpp"
#include "image.hpp"
#include "specs.hpp"
#include "timing.hpp"
#include "property.hpp"
#include "netcfg.hpp"
#include "gui.hpp"
#include "input.hpp"
#include "id.hpp"
#include "keys.hpp"
#include "filter.hpp"
#include "game.hpp"
#include "menu.hpp"
#include "loader2.hpp"
#include "cache.hpp"
#include "specache.hpp"

// lisp (lisp.c / clisp.c) entry points used to build menu arguments; no header is included for them
void lisp_init(long, long);
void lisp_uninit();
void *compile(char *&s);
void *eval(void *);
void *lcar(void *x);
void *lcdr(void *x);
void *symbol_value(void *x);
void *set_symbol_value(void *sym, void *val);
void set_dgetter(void (*f)(char *, int));
// lbreak asks dgets for input; a Lisp error in this group is a bug, so end loudly and bounded (see hl_selftest_lisp.c)
static void mn_dget(char *buf, int size)
{
  (void)size;
  printf("LISP BREAK REACHED: a menu test program is malformed\n");
  fflush(stdout);
  buf[0]=0;
  exit(3);
}
extern void *l_difficulty, *l_extreme, *l_hard, *l_easy, *l_medium, *l_undefined;
extern int current_space;
extern void *prot;                 // netcfg.c: net_protocol *prot (type not visible here)
extern int c_normal, c_target;     // cursor cache ids (loader2.c): set by earlier groups, so pinned here
extern int title_screen;
extern int registered;
extern int sound_avail;
extern int border_tile;
extern int sfx_volume, music_volume;
extern unsigned int xres, yres;
extern property_manager *prop;
extern palette *pal;
extern color_filter *color_table;
extern image *screen;
extern window_manager *eh;
extern game *the_game;
extern jwindow *volume_window;
extern void *current_demo;

// menu.c functions that menu.hpp does not declare
char *men_str(void *arg);
void tint_area(int x1, int y1, int x2, int y2, int r_to, int g_to, int b_to, int percent);
void darken_area(int x1, int y1, int x2, int y2, int amount);
void dark_wiget(int x1, int y1, int x2, int y2, int br, int dr, int amount);
void save_difficulty();
ico_button *make_default_buttons(int x, int &y, ico_button *append_list);
ico_button *make_conditional_buttons(int x, int &y);
void menu_handler(event &ev, input_manager *inm);
void main_menu();

#define MN_W 320
#define MN_H 200
static unsigned char mn_buf[MN_W*MN_H];       // hash staging (never larger than the screen)
static char mn_dummy_level[64];                // stands for a non-NULL current_level (never dereferenced here)
static int mn_dummy_prot;                      // stands for a non-NULL prot (only its truthiness is read)
static char mn_path[256];

static void mn_hash(const char *tag, image *im)
{
  int w=im->width(), h=im->height(), n=0;
  for (int y=0;y<h;y++)
  {
    memcpy(mn_buf+n, im->scan_line(y), w);
    n+=w;
  }
  st_out(tag,(unsigned long)(w*1000+h));
  st_bytes(tag,mn_buf,n);
}

static palette *mn_pal(void)
{
  palette *p=new palette(256);
  color *c=(color *)p->addr();
  for (int i=0;i<256;i++)
  {
    c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand();
  }
  return p;
}

// one random image in the spec format (short w, short h, rows), as loadgame's icon writer does
static void mn_write_spec(const char *file, int count, const char *const *names)
{
  spec_directory sd;
  unsigned char **px=(unsigned char **)malloc(sizeof(unsigned char *)*count);
  int *ws=(int *)malloc(sizeof(int)*count), *hs=(int *)malloc(sizeof(int)*count);
  for (int i=0;i<count;i++)
  {
    ws[i]=4+st_range(30); hs[i]=3+st_range(20);
    px[i]=(unsigned char *)malloc(ws[i]*hs[i]);
    for (int k=0;k<ws[i]*hs[i];k++) px[i][k]=(unsigned char)st_range(256);
    sd.add_by_hand(new spec_entry(SPEC_IMAGE,(char *)names[i],NULL,4+ws[i]*hs[i],0));
  }
  sd.calc_offsets();
  jFILE *f=sd.write((char *)file);
  for (int i=0;i<count;i++)
  {
    f->write_short(ws[i]); f->write_short(hs[i]);
    f->write(px[i],ws[i]*hs[i]);
    free(px[i]);
  }
  delete f;
  sd.delete_entries(); sd.total=0; sd.entries=NULL;   // the dtor would free the entries array a second time
  free(px); free(ws); free(hs);
}

// art/icons.spe: newi0001.pcx .. newi0036.pcx (the icons of load_icon, nums 0..11), art/frame.spe: the volume window
static const char *mn_icon_names[36];
static const char *mn_frame_names[9]={"u_u","u_ua","u_da","d_u","d_ua","d_da","volume_slide","vcontrol",NULL};
static void mn_write_fixtures(void)
{
  mkdir("art",0777);
  for (int i=0;i<36;i++)
  {
    char *nm=(char *)malloc(32);
    sprintf(nm,"newi%04d.pcx",i+1);
    mn_icon_names[i]=nm;
  }
  mn_write_spec("art/icons.spe",36,mn_icon_names);
  mn_write_spec("art/frame.spe",8,mn_frame_names);
}

// Global state left by earlier groups (loadgame writes its own art/icons.spe and registers its icons in cash; sd_cache
// keys spec directories by file name): forget every entry of the icon files so that this group's fixture is the one
// read. Only this group's own registrations are kept by the cache: the file handles of the earlier group are dropped. Entries are freed as cache_list::unreg frees them, but without its file_number 0 test (the first file of the
// process is number 0 and unreg would treat the entry as free).
static void mn_forget_files(void)
{
  const char *names[]={"art/icons.spe","art/frame.spe"};
  for (int k=0;k<2;k++)
  {
    int fn=crc_man.get_filenumber((char *)names[k]);
    for (long i=0;i<cash.total;i++)
      if (cash.list[i].file_number==fn)
      {
        cash.unmalloc(&cash.list[i]);
        cash.list[i].file_number=-1;
      }
  }
  // cache_list keeps the open file of the last locate() (last_file, fp, last_dir, last_offset): without this reset the
  // next access of an icon would seek in the old file (an unlinked or rewritten one) instead of the fixture
  cash.last_file=-1;
  sd_cache.clear();
}

// the border tile game::draw paints: a registered image of the icon file
static int mn_border_tile(void)
{
  return cash.reg((char *)"art/icons.spe",(char *)"newi0001.pcx",SPEC_IMAGE,1);
}

// lisp values: strings and cons cells are created in the permanent space, so no GC run can reclaim them
static void *mn_str(const char *s)
{
  char prog[80];
  sprintf(prog,"\"%s\"",s);
  char *p=prog;
  return eval(compile(p));
}

struct mn_cell { int type; void *cdr; void *car; };   // lisp.hpp cons cell layout (the car/cdr order used by CAR/CDR)
static void *mn_cons(void *a, void *d)
{
  void *c=new_cons_cell();
  ((mn_cell *)c)->car=a;
  ((mn_cell *)c)->cdr=d;
  return c;
}

static void mn_rand_str(char *b, int maxlen)
{
  int n=st_range(maxlen+1);
  for (int i=0;i<n;i++) b[i]='a'+st_range(26);
  b[n]=0;
}

static void mn_push_key(int key)
{
  event *e=new event;
  e->type=EV_KEY;
  e->key=key;
  eh->push_event(e);
}

// drops the queued events (a load dialog with nothing to load does not read its ESC)
static void mn_drain(void)
{
  while (eh->event_waiting())
  {
    event tmp;
    eh->get_event(tmp);
  }
}

static void mn_push_msg(int id)
{
  eh->push_event(new event(id,NULL));
}

static void mn_push_mouse(int x, int y)
{
  event *e=new event;
  e->type=EV_MOUSE_BUTTON;
  e->mouse_button=1;
  e->mouse_move.x=x;
  e->mouse_move.y=y;
  eh->push_event(e);
}

// menu.c:253 draw helpers and menu_handler: the screen and the globals after each step
static void mn_observe_globals(const char *tag)
{
  char b[64];
  sprintf(b,"%s.sfx",tag); st_out(b,(unsigned long)(sfx_volume+1000));
  sprintf(b,"%s.music",tag); st_out(b,(unsigned long)(music_volume+1000));
  sprintf(b,"%s.vw",tag); st_out(b,volume_window==NULL);
  sprintf(b,"%s.demo",tag); st_out(b,current_demo==NULL);
}

// gui.h ico_switch_button after its ifield base (vptr, x, y, id, next): its own list, current button and act
struct mn_switch { void *vptr; int x, y, id; void *next; void *blist; void *cur_but; int act; };

// the chain of ifields: id, x, y of every element (ico_switch_button's own list is not followed, but its
// selected button and act are observed: the id-0 element of the default buttons is the difficulty switch)
static void mn_observe_chain(const char *tag, ifield *f)
{
  char b[64];
  int n=0;
  while (f && n<64)
  {
    sprintf(b,"%s.id",tag); st_out(b,(unsigned long)(f->id+100000));
    sprintf(b,"%s.x",tag); st_out(b,(unsigned long)(f->x+100000));
    sprintf(b,"%s.y",tag); st_out(b,(unsigned long)(f->y+100000));
    if (f->id==ID_NULL)
    {
      mn_switch *sw=(mn_switch *)f;
      ifield *cb=(ifield *)sw->cur_but;
      sprintf(b,"%s.switch.cur",tag); st_out(b,(unsigned long)((cb ? cb->id : -1)+100000));
      sprintf(b,"%s.switch.act",tag); st_out(b,(unsigned long)(sw->act+100000));
    }
    f=f->next;
    n++;
  }
  sprintf(b,"%s.len",tag); st_out(b,(unsigned long)n);
}

// frees a chain built by the test (virtual dtors free the switch button's own list)
static void mn_free_chain(ifield *f)
{
  int n=0;
  while (f && n<64)
  {
    ifield *nx=f->next;
    delete f;
    f=nx;
    n++;
  }
}

static void mn_read_file(const char *tag, const char *name)
{
  FILE *fp=fopen(name,"rb");
  unsigned char b[256];
  int n=0;
  if (fp)
  {
    n=(int)fread(b,1,sizeof(b),fp);
    fclose(fp);
  }
  st_out(tag,(unsigned long)(n+1));
  st_bytes(tag,b,n);
}

ST_TEST(menu)
{
  // ---- pin every global this group touches ----
  image *s_screen=screen;
  window_manager *s_eh=eh;
  palette *s_pal=pal;
  color_filter *s_ct=color_table;
  game *s_game=the_game;
  property_manager *s_prop=prop;
  jwindow *s_vw=volume_window;
  void *s_cd=current_demo;
  int s_border=border_tile, s_title=title_screen, s_reg=registered, s_sfx=sfx_volume, s_mus=music_volume;
  int s_snd=sound_avail, s_cn=c_normal, s_ct_id=c_target, s_space=current_space;
  level *s_level=current_level;
  song *s_song=current_song;
  void *s_prot=prot;
  net_configuration *s_net=main_net_cfg;
  view *s_pl=player_list;
  void *s_diff=NULL;                // l_difficulty exists after lisp_init
  unsigned int s_xres=xres, s_yres=yres;
  xres=MN_W; yres=MN_H;
  volume_window=NULL;
  current_demo=NULL;
  sound_avail=0;                  // no sound headless: the sfx branch is skipped as in the game
  title_screen=-1;
  player_list=NULL;

  lisp_init(0xf000,0x30000);
  set_dgetter(mn_dget);
  s_diff=symbol_value(l_difficulty);
  current_space=0;                // PERM_SPACE
  // symbol_str finds these without loading lisp/english.lsp (which would exit(0) in the test's cwd)
  set_symbol_value(make_find_symbol((char *)"SFXv"),mn_str("SFX"));
  set_symbol_value(make_find_symbol((char *)"MUSICv"),mn_str("MUSIC"));
  set_symbol_value(make_find_symbol((char *)"LOAD"),mn_str("LOAD"));
  // the help keys of the icons (ico_button::draw reads them with symbol_str when a button is drawn)
  {
    static const char *keys[]={"ic_start","ic_extreme","ic_hard","ic_medium","ic_easy","ic_gamma","ic_volume",
                               "ic_networking","ic_sell","ic_quit","ic_return","ic_load",NULL};
    for (int i=0;keys[i];i++) set_symbol_value(make_find_symbol((char *)keys[i]),mn_str(keys[i]));
  }
  mn_forget_files();
  mn_write_fixtures();

  // ================= tint_area / darken_area / dark_wiget =================
  {
    image *scr=new image(MN_W,MN_H,NULL,1);
    palette *p=mn_pal();
    color_filter *ct=new color_filter(p,5);
    screen=scr;
    pal=p;
    color_table=ct;
    for (int round=0;round<24;round++)
    {
      for (int y=0;y<MN_H;y++)
        for (int x=0;x<MN_W;x++)
          scr->scan_line(y)[x]=(unsigned char)st_range(256);
      scr->clear_dirties();
      short cx1=(short)(st_range(MN_W+20)-10), cy1=(short)(st_range(MN_H+20)-10);
      short cx2=(short)(cx1+st_range(MN_W+20)-5), cy2=(short)(cy1+st_range(MN_H+20)-5);
      if (round%4==0) { cx1=0; cy1=0; cx2=MN_W-1; cy2=MN_H-1; }
      scr->set_clip(cx1,cy1,cx2,cy2);
      for (int k=0;k<12;k++)
      {
        int x1=st_range(MN_W+40)-20, y1=st_range(MN_H+40)-20;
        int x2=x1+st_range(MN_W)-(k%5==0?0:MN_W/3), y2=y1+st_range(MN_H)-(k%7==0?0:MN_H/3);
        int pct=(k%6==0)?(int)st_range(3)*128:(int)st_range(300)-20;
        tint_area(x1,y1,x2,y2,st_range(256),st_range(256),st_range(256),pct);
        scr->clear_dirties();
        int ax1=st_range(MN_W)-5, ay1=st_range(MN_H)-5;
        darken_area(ax1,ay1,ax1+st_range(120)-10,ay1+st_range(90)-10,(k%3==0)?180+(int)st_range(40):(int)st_range(300)-40);
        scr->clear_dirties();
        dark_wiget(x1,y1,x2,y2,st_range(256),st_range(256),(int)st_range(256));
        scr->clear_dirties();
      }
      mn_hash("menu.widget.px",scr);
      st_out("menu.widget.clip",(unsigned long)((cx1+1000)*100000ul+(cy1+1000)*100+(cx2+1000)));
    }
    scr->set_clip(0,0,MN_W-1,MN_H-1);
    screen=s_screen;
    pal=s_pal;
    color_table=s_ct;
    delete ct;
    delete p;
    delete scr;
  }

  // ================= men_str =================
  {
    char buf[32];
    for (int round=0;round<40;round++)
    {
      mn_rand_str(buf,8);
      void *s=mn_str(buf);
      char *r=men_str(s);
      st_bytes("menu.men_str.string",r,(int)strlen(r));
      void *c=mn_cons(mn_str(buf),new_lisp_number(round));
      char *rc=men_str(c);
      st_bytes("menu.men_str.cons",rc,(int)strlen(rc));
      // the cons branch takes the car: the same string object comes back
      st_out("menu.men_str.same",rc==r ? 1 : 0);
    }
  }

  // ================= save_difficulty =================
  {
    void *vals[]={l_extreme,l_hard,l_easy,l_medium,l_undefined,new_lisp_number(7)};
    for (int i=0;i<6;i++)
    {
      set_symbol_value(l_difficulty,vals[i]);
      remove("hardness.lsp");
      save_difficulty();
      mn_read_file("menu.save_difficulty",  "hardness.lsp");
    }
    // a second call on an existing file replaces it
    set_symbol_value(l_difficulty,l_hard);
    save_difficulty();
    mn_read_file("menu.save_difficulty.again","hardness.lsp");
  }

  // ================= make_default_buttons / make_conditional_buttons =================
  {
    static int dummy_prot_slot;
    for (int round=0;round<30;round++)
    {
      int x=(int)st_range(700), y0=(int)st_range(500)-50;
      void *dvals[]={l_extreme,l_hard,l_easy,l_medium,l_undefined};
      set_symbol_value(l_difficulty,dvals[round%5]);
      registered=(int)st_range(2);
      prot=(round%2)?(void *)&dummy_prot_slot:NULL;
      net_configuration *cfg=NULL;
      if (round%4==1) { cfg=new net_configuration; cfg->state=net_configuration::SERVER; }
      if (round%4==2) { cfg=new net_configuration; cfg->state=net_configuration::CLIENT; }
      if (round%4==3) { cfg=new net_configuration; cfg->state=net_configuration::SINGLE_PLAYER; }
      main_net_cfg=cfg;
      current_level=(round%3==0)?(level *)(void *)mn_dummy_level:NULL;

      int y=y0;
      ico_button *cond=make_conditional_buttons(x,y);
      st_out("menu.cond.y",(unsigned long)(y+100000));
      mn_observe_chain("menu.cond",(ifield *)cond);

      int y2=y0+(int)st_range(40);
      ico_button *list=(round%5==4)?NULL:cond;
      ico_button *def=make_default_buttons(x,y2,list);
      st_out("menu.def.y",(unsigned long)(y2+100000));
      mn_observe_chain("menu.def",(ifield *)def);
      // the only elements that are not in the chain are the switch's own list, freed by its virtual dtor
      mn_free_chain((ifield *)def);
      if (cfg) delete cfg;
      main_net_cfg=NULL;
      prot=NULL;
    }
    current_level=s_level;
    registered=s_reg;
    prot=s_prot;
    main_net_cfg=s_net;
  }

  // ================= property manager for prop->getd (volume window) =================
  prop=new property_manager;

  // ================= window manager, font and the game object =================
  palette *wp=mn_pal();
  image *scr=new image(MN_W,MN_H,NULL,1);
  scr->clear();
  screen=scr;
  pal=wp;
  color_table=new color_filter(wp,5);
  image *letters=new image(32*2-1,8*2-1,NULL,1);
  JCFont *font=new JCFont(letters);
  window_manager *wm=new window_manager(scr,wp,1+st_range(255),1+st_range(255),1+st_range(255),font);
  eh=wm;
  game *g=(game *)calloc(1,sizeof(game));
  the_game=g;
  // border_tile: a registered image (game::draw draws it); the status bar of a zeroed game draws nothing
  border_tile=mn_border_tile();
  // the cursor ids are the border tile too (game::set_state and the menu copy cash.img(c_normal/c_target) as the mouse
  // shape); an earlier group may have left them at ids of its own, which this group has forgotten
  c_normal=border_tile;
  c_target=border_tile;
  g->state=3;                      // not RUN_STATE: main_menu keeps going until ID_RETURN

  // ================= create_volume_window through menu_handler(ID_VOLUME) =================
  for (int round=0;round<4;round++)
  {
    // round 0 and 1: silent and full volume (the t==0 branch of draw_vol and the top of the bar)
    sfx_volume=(round==0)?0:(round==1)?127:(int)st_range(128);
    music_volume=(round==0)?0:(round==2)?127:(int)st_range(128);
    scr->clear();
    int nev=2+(int)st_range(5);
    for (int i=0;i<nev;i++)
    {
      int which=(int)st_range(4);
      mn_push_msg(which==0?ID_SFX_UP:which==1?ID_SFX_DOWN:which==2?ID_MUSIC_UP:ID_MUSIC_DOWN);
    }
    if (round==3) { mn_push_msg(ID_SFX_UP); }
    mn_push_key(JK_ESC);
    event ev(ID_VOLUME,NULL);
    menu_handler(ev,NULL);
    mn_observe_globals("menu.volume");
    mn_hash("menu.volume.px",scr);
  }
  // a window that is not the volume window: no-op
  {
    event ev(EV_CLOSE_WINDOW,NULL);
    ev.window=(void *)&mn_dummy_prot;
    menu_handler(ev,NULL);
    mn_observe_globals("menu.close_other");
  }
  // ID_LOAD_PLAYER_GAME: the load dialog is ended by ESC, no game is loaded (got_level 0)
  {
    mn_push_key(JK_ESC);
    event ev(ID_LOAD_PLAYER_GAME,NULL);
    menu_handler(ev,NULL);
    st_out("menu.load_esc.state",(unsigned long)(g->state+10));
    mn_drain();
  }
  // ID_RETURN sets RUN_STATE on the game
  {
    g->state=5;
    event ev(ID_RETURN,NULL);
    menu_handler(ev,NULL);
    st_out("menu.return.state",(unsigned long)(g->state+10));
    g->state=3;
  }
  // the four difficulty ids write hardness.lsp and set the symbol
  {
    int ids[4]={ID_EASY,ID_MEDIUM,ID_HARD,ID_EXTREME};
    for (int i=0;i<4;i++)
    {
      event ev(ids[i],NULL);
      menu_handler(ev,NULL);
      mn_read_file("menu.handler.difficulty","hardness.lsp");
    }
  }
  // a message id with no case: no-op
  {
    event ev(ID_QUIT,NULL);
    menu_handler(ev,NULL);
    st_out("menu.handler.quit_noop",(unsigned long)(g->state+10));
  }

  // ================= main_menu and menu() =================
  for (int round=0;round<6;round++)
  {
    // main_menu returns at once on ID_RETURN; menu() calls it first, so the first queued event ends it
    void *items[8];
    int nitems=1+(int)st_range(6);
    void *list=NULL;
    for (int i=nitems-1;i>=0;i--)
    {
      char nm[16];
      mn_rand_str(nm,9);
      if (nm[0]==0) nm[0]='x', nm[1]=0;
      void *s=mn_str(nm);
      items[i]=(i%3==2)?mn_cons(s,new_lisp_number((int)st_range(50))):s;
      list=mn_cons(items[i],list);
    }
    char title[16];
    mn_rand_str(title,10);
    void *def=(round%2)?new_lisp_number((int)st_range(nitems)):NULL;
    void *args=mn_cons(mn_str(title),mn_cons(list,mn_cons(def,NULL)));
    if (round%3==0) args=mn_cons(NULL,mn_cons(list,mn_cons(def,NULL)));   // no title

    mn_drain();
    mn_push_msg(ID_RETURN);
    int nav=(int)st_range(6);
    for (int i=0;i<nav;i++)
    {
      int r=(int)st_range(5);
      if (r==0) mn_push_key(JK_DOWN);
      else if (r==1) mn_push_key(JK_UP);
      else if (r==2) mn_push_mouse(10+(int)st_range(200),(int)st_range(200));
      else mn_push_mouse((int)st_range(MN_W),(int)st_range(MN_H));
    }
    mn_push_key(JK_ENTER);      // not ESC: ESC sets choice=-1 and the colour branch then calls nth(-1) (C++ bug, lisp break)
    int choice=menu(args,font);
    st_out("menu.menu.choice",(unsigned long)(choice+100000));
    st_out("menu.menu.state",(unsigned long)(g->state+10));
    mn_hash("menu.menu.px",scr);
    g->state=3;
  }
  // main_menu on its own: ESC is turned into ID_QUIT and confirm_quit answers from the queue (not run: it waits)
  {
    mn_drain();
    mn_push_msg(ID_RETURN);
    main_menu();
    st_out("menu.main_menu.state",(unsigned long)(g->state+10));
    mn_hash("menu.main_menu.px",scr);
  }

  // ---- restore ----
  mn_drain();
  mn_forget_files();
  screen=s_screen;
  eh=s_eh;
  pal=s_pal;
  color_table=s_ct;
  the_game=s_game;
  prop=s_prop;
  volume_window=s_vw;
  current_demo=s_cd;
  border_tile=s_border; title_screen=s_title; registered=s_reg; sfx_volume=s_sfx; music_volume=s_mus;
  sound_avail=s_snd; c_normal=s_cn; c_target=s_ct_id; current_space=s_space;
  current_level=s_level; current_song=s_song; prot=s_prot; main_net_cfg=s_net; player_list=s_pl;
  set_symbol_value(l_difficulty,s_diff);
  xres=s_xres; yres=s_yres;
  free(g);
  lisp_uninit();
}
#endif
