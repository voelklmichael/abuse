// loadgame.c (port loadgame): the save-game slot helpers and the load/save UI on a real window_manager (headless
// screen, virtual clock). Fixtures are written into the test's private cwd (selftest.sh runs in a fresh temp dir):
// art/icons.spe (the 15 "nums%04d.pcx" icons) and save0001..0005.spe in three kinds:
// valid thumbnail, no thumbnail entry, thumbnail entry of the wrong type, absent.
// Covered: load_number_icons, last_savegame_name, get_savegame_name (edge values incl. INT_MIN/INT_MAX), show_load_icon,
// create_num_window (with and without a thumbnail array), get_save_spot (the event-loop path, slot 5 present),
// load_game (show_all 0/1, preview events, ESC and button exits, nothing-saved path).
// Events are queued with event_handler::push_event; every loop is terminated by a queued event, so no test can hang.
// Not reached (documented in the port): get_save_spot when slot 5 is missing: the C++ calls fclose(NULL) and crashes.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"
#include "video.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "image.hpp"
#include "specs.hpp"
#include "cache.hpp"
#include "game.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "gui.hpp"
#include "keys.hpp"
#include "id.hpp"
#include "lisp.hpp"
#include "loadgame.hpp"

extern window_manager *eh;          // game.c
extern JCFont *console_font;        // loadgame.c
extern int last_save_game_number;   // loadgame.c
extern int save_buts[];             // loadgame.c
extern int last_demo_mx;            // demo.c
extern image *screen;               // video.hpp users (flush_screen draws through the global)
extern unsigned int xres, yres;
extern game *the_game;
void lisp_init(long, long);
void lisp_uninit();
void *compile(char *&s);
void *eval(void *);
jwindow *create_num_window(int mx, int total_saved, image **thumb_nails);   // loadgame.c (not in loadgame.hpp)

#define LG_MAX 5
static unsigned char lg_buf[640*480];       // hash staging (never larger than the screen)

static void lg_hash_image(const char *tag, image *im)
{
  int w=im->width(), h=im->height(), n=0;
  for (int y=0;y<h;y++)
  {
    memcpy(lg_buf+n, im->scan_line(y), w);
    n+=w;
  }
  st_out(tag,(unsigned long)(w*1000+h));
  st_bytes(tag,lg_buf,n);
}

static palette *lg_pal(void)
{
  palette *p=new palette(256);
  color *c=(color *)p->addr();
  for (int i=0;i<256;i++)
  {
    c[i].red=st_rand(); c[i].green=st_rand(); c[i].blue=st_rand();
  }
  return p;
}

// one random image in the .spe thumbnail format (short w, short h, rows), returned as the pixels for the caller
static void lg_fill(unsigned char *px, int n)
{
  for (int i=0;i<n;i++) px[i]=(unsigned char)st_range(256);
}

// art/icons.spe: the fifteen icons used by load_number_icons (their sizes are random, their pixels too)
static void lg_write_icons(void)
{
  mkdir("art",0777);
  spec_directory sd;
  unsigned char *px[3*LG_MAX];
  int ws[3*LG_MAX], hs[3*LG_MAX];
  for (int i=0;i<3*LG_MAX;i++)
  {
    char nm[32];
    ws[i]=8+st_range(40); hs[i]=6+st_range(30);
    px[i]=(unsigned char *)malloc(ws[i]*hs[i]);
    lg_fill(px[i],ws[i]*hs[i]);
    sprintf(nm,"nums%04d.pcx",i+1);
    sd.add_by_hand(new spec_entry(SPEC_IMAGE,nm,NULL,4+ws[i]*hs[i],0));
  }
  sd.calc_offsets();
  jFILE *f=sd.write((char *)"art/icons.spe");
  for (int i=0;i<3*LG_MAX;i++)
  {
    f->write_short(ws[i]); f->write_short(hs[i]);
    f->write(px[i],ws[i]*hs[i]);
    free(px[i]);
  }
  delete f;
  sd.delete_entries(); sd.total=0; sd.entries=NULL;   // the dtor would free the entries array a second time
}

// kind 0: thumbnail present (plus a junk entry sometimes); 1: no "thumb nail" entry; 2: "thumb nail" of the wrong type
static void lg_write_save(int slot, int kind)
{
  char nm[32];
  sprintf(nm,"save%04d.spe",slot);
  spec_directory sd;
  int tw=1+st_range(60), th=1+st_range(40);
  int junk=st_range(2);
  if (junk) sd.add_by_hand(new spec_entry(SPEC_DATA_ARRAY,"player_info",NULL,3,0));
  if (kind==0) sd.add_by_hand(new spec_entry(SPEC_IMAGE,"thumb nail",NULL,4+tw*th,0));
  else if (kind==1) sd.add_by_hand(new spec_entry(SPEC_DATA_ARRAY,"other",NULL,4,0));
  else sd.add_by_hand(new spec_entry(SPEC_DATA_ARRAY,"thumb nail",NULL,4,0));
  sd.calc_offsets();
  jFILE *f=sd.write(nm);
  if (junk) { unsigned char j[3]={1,2,3}; f->write(j,3); }
  if (kind==0)
  {
    unsigned char *px=(unsigned char *)malloc(tw*th);
    lg_fill(px,tw*th);
    f->write_short(tw); f->write_short(th);
    f->write(px,tw*th);
    free(px);
  }
  else
  {
    unsigned char z[4]={0,0,0,0};
    f->write(z,4);
  }
  delete f;
  sd.delete_entries(); sd.total=0; sd.entries=NULL;
}

static void lg_clear_saves(void)
{
  char nm[32];
  for (int i=1;i<=LG_MAX;i++)
  {
    sprintf(nm,"save%04d.spe",i);
    remove(nm);
  }
}

static void lg_push_msg(int id)
{
  event *e=new event(id,NULL);
  eh->push_event(e);
}

static void lg_push_other(int type, int key)
{
  event *e=new event();
  e->type=type;
  e->key=key;
  e->window=NULL;
  eh->push_event(e);
}

// noise that neither loop accepts as a terminator: spurious events, keys (never ESC), messages outside the
// number range [3000,3100) and, when preview is set, preview messages for the given thumbnail indices
// for_load: load_game also quits on ANY EV_CLOSE_WINDOW and on ESC, so those are not noise there;
// get_save_spot only quits on a close of its own window (never queued here), so ESC and close are harmless.
static void lg_noise(int n, int *preview_ok, int npreview, int for_load)
{
  for (int i=0;i<n;i++)
  {
    switch (st_range(6))
    {
      case 0: lg_push_other(EV_SPURIOUS,0); break;
      case 1: { int k=st_range(256); if (for_load && k==JK_ESC) k='x'; lg_push_other(EV_KEY,k); } break;
      case 2: lg_push_msg(st_range(3000)); break;
      case 3: lg_push_msg(3200+st_range(50)); break;
      case 4: if (npreview) lg_push_msg(ID_LOAD_GAME_PREVIEW+preview_ok[st_range(npreview)]); break;
      default: if (!for_load) lg_push_other(EV_CLOSE_WINDOW,0); break;   // window NULL: not get_save_spot's own window
    }
  }
}

// the window manager queues activation messages (ico_button::activate_id, preview ids) when windows are drawn;
// nothing else consumes them, so they are drained before a loop is primed
static void lg_drain(void)
{
  for (int n=0;n<1000 && eh->event_waiting();n++)
  {
    event ev;
    eh->get_event(ev);
  }
}

static char *lg_title(void)
{
  static char t[16];
  int n=st_range(12);
  for (int i=0;i<n;i++) t[i]=(char)(65+st_range(26));
  t[n]=0;
  return t;
}

ST_TEST(loadgame)
{
  unsigned int saved_xres=xres, saved_yres=yres;
  window_manager *saved_eh=eh;
  JCFont *saved_font=console_font;
  game *saved_game=the_game;
  image *saved_screen=screen;
  int saved_lsn=last_save_game_number;
  int saved_mx=last_demo_mx;
  xres=640; yres=480;

  lisp_init(0xf000,0x30000);
  char prog[]="(setq no_saved \"No saved game\")\n";   // symbol_str("no_saved") then finds it (no english.lsp load)
  char *cs=prog;
  eval(compile(cs));
  lg_write_icons();
  lg_clear_saves();

  for (int round=0;round<6;round++)
  {
    // ---- the screen, font and window manager of this round ----
    palette *pal=lg_pal();
    image *scr=new image(640,480,NULL,1);
    scr->clear();
    screen=scr;
    int tl=1+st_range(4), th=1+st_range(4);
    image *letters=new image(32*tl-1,8*th-1,NULL,1);
    JCFont *f=new JCFont(letters);
    window_manager *wm=new window_manager(scr,pal,1+st_range(255),1+st_range(255),1+st_range(255),f);
    eh=wm;
    console_font=f;
    game *g=(game *)calloc(1,sizeof(game));
    the_game=g;
    last_demo_mx=st_range(700)-30;

    // ---- last_savegame_name / get_savegame_name over edge and random counters ----
    int edge[]={0,1,2,3,4,5,6,-1,-4,-5,-6,INT_MAX,INT_MAX-1,INT_MIN,INT_MIN+1,INT_MIN+4};
    for (int k=0;k<(int)(sizeof(edge)/sizeof(edge[0]))+8;k++)
    {
      int v = k<(int)(sizeof(edge)/sizeof(edge[0])) ? edge[k] : (int)st_rand();
      char buf[64];
      memset(buf,0,sizeof(buf));
      last_save_game_number=v;
      last_savegame_name(buf);
      st_bytes("lg.last.name",buf,strlen(buf));
      st_out("lg.last.lsn",(unsigned long)(unsigned)last_save_game_number);
      for (int j=0;j<3;j++)
      {
        char nb[64];
        memset(nb,0,sizeof(nb));
        get_savegame_name(nb);
        st_bytes("lg.get.name",nb,strlen(nb));
        st_out("lg.get.lsn",(unsigned long)(unsigned)last_save_game_number);
      }
    }

    // ---- load_number_icons: registration ids, sizes and pixels of the icons ----
    load_number_icons();
    for (int i=0;i<3*LG_MAX;i++)
    {
      st_out("lg.icon.id",(unsigned long)(unsigned)save_buts[i]);
      image *im=cash.img(save_buts[i]);
      st_out("lg.icon.w",(unsigned long)im->width());
      st_out("lg.icon.h",(unsigned long)im->height());
      lg_hash_image("lg.icon.px",im);
    }

    // ---- show_load_icon: which slots exist ----
    for (int v=0;v<4;v++)
    {
      lg_clear_saves();
      for (int s=1;s<=LG_MAX;s++)
        if (v==0 ? 0 : (v==1 ? 1 : st_range(2))) lg_write_save(s,st_range(3));
      st_out("lg.showicon",(unsigned long)show_load_icon());
    }
    lg_clear_saves();

    // ---- create_num_window: the buttons and the window they make (thumbnail array with gaps, or NULL) ----
    for (int total=1;total<=LG_MAX;total++)
      for (int mode=0;mode<2;mode++)
      {
        static char dummy_thumb[16];       // create_num_window only tests thumbnail pointers for NULL
        image *th_arr[LG_MAX]={NULL,NULL,NULL,NULL,NULL};
        if (mode==1)
        {
          int placed=0;
          while (placed<total)
          {
            int x=st_range(LG_MAX);
            if (!th_arr[x]) { th_arr[x]=(image *)dummy_thumb; placed++; }
          }
        }
        int mx=st_range(700)-30;
        jwindow *w=create_num_window(mx,total,mode ? th_arr : NULL);
        st_out("lg.cnw.x",(unsigned long)(unsigned)w->x);
        st_out("lg.cnw.y",(unsigned long)(unsigned)w->y);
        st_out("lg.cnw.l",(unsigned long)(unsigned)w->l);
        st_out("lg.cnw.h",(unsigned long)(unsigned)w->h);
        eh->flush_screen();
        lg_hash_image("lg.cnw.px",w->screen);
        eh->close_window(w);
        lg_drain();
      }

    // ---- get_save_spot: slot 5 present, so the loop runs; the queued button message ends it ----
    for (int rep=0;rep<4;rep++)
    {
      lg_clear_saves();
      for (int s=1;s<=LG_MAX;s++)
        if (s==LG_MAX || st_range(2)) lg_write_save(s,0);
      int noise=st_range(7);
      lg_drain();
      lg_noise(noise,NULL,0,0);
      int k=st_range(LG_MAX);
      lg_push_msg(ID_LOAD_GAME_NUMBER+k);
      int got=get_save_spot();
      st_out("lg.gss.ret",(unsigned long)(unsigned)got);
      lg_hash_image("lg.gss.px",scr);     // no flush here: the windows were drawn by the loop's last flush, before close
      lg_clear_saves();
    }

    // ---- load_game: thumbnails, the nothing-saved path, preview messages, ESC / button exits ----
    for (int rep=0;rep<8;rep++)
    {
      int show_all=st_range(2);
      int kinds[LG_MAX];
      int valid[LG_MAX], nvalid=0;     // indices whose thumbnail is non-NULL in load_game
      lg_clear_saves();
      for (int s=0;s<LG_MAX;s++)
      {
        int kind=st_range(5);           // 0,1,2: valid thumbnail; 3: present but failing; 4: absent
        kinds[s]= kind<3 ? 0 : (kind==3 ? 1 : 2);   // 0 ok, 1 failing (file), 2 absent
        if (kinds[s]==0) lg_write_save(s+1,0);
        else if (kinds[s]==1) lg_write_save(s+1, st_range(2) ? 1 : 2);
        if (kinds[s]==0) valid[nvalid++]=s;
        else if (show_all) valid[nvalid++]=s;   // a failing or absent slot gets the no_saved thumbnail
      }
      // the preview indices are the non-NULL thumbnails; the number buttons are the same indices
      int total=0;
      for (int s=0;s<LG_MAX;s++) if (kinds[s]==0 || show_all) total++;
      if (total==0)
      {
        st_out("lg.load.ret",(unsigned long)(unsigned)load_game(show_all,lg_title()));
        eh->flush_screen();
        lg_hash_image("lg.load.px",scr);
        continue;
      }
      char *title=lg_title();
      int mode=st_range(3);            // 1: ESC after the noise and previews; otherwise a number button
      lg_drain();
      lg_noise(st_range(4),valid,nvalid,1);
      for (int p=0;p<st_range(4);p++)
        lg_push_msg(ID_LOAD_GAME_PREVIEW+valid[st_range(nvalid)]);
      if (mode==1)
      {
        lg_push_other(EV_KEY,JK_ESC);
      }
      else
      {
        lg_push_msg(ID_LOAD_GAME_NUMBER+valid[st_range(nvalid)]);
      }
      int got=load_game(show_all,title);
      st_out("lg.load.ret",(unsigned long)(unsigned)got);
      lg_hash_image("lg.load.px",scr);    // no flush here: shows the windows as the loop last drew them
      lg_clear_saves();
    }

    // ---- teardown of this round ----
    lg_clear_saves();
    eh=saved_eh;
    the_game=saved_game;
    last_save_game_number=saved_lsn;
    (void)pal;
  }

  lg_clear_saves();
  remove("art/icons.spe");
  lisp_uninit();
  xres=saved_xres; yres=saved_yres;
  eh=saved_eh; console_font=saved_font; the_game=saved_game; screen=saved_screen;
  last_save_game_number=saved_lsn; last_demo_mx=saved_mx;
  st_out("lg.done",1);
}
