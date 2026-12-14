#ifdef HEADLESS
// statbar (statbar.c): class status_bar through its public API (load, redraw, draw_update, draw_health,
// draw_ammo, step, the ctor) and its private helpers (area, draw_num, mouse_in_area: reached with
// `#define class struct`). Fixtures: a synthetic spec file with SPEC_IMAGE entries for bweap/dweap/bnum/
// sbar/sbar_select/sbar_numpad (random pixels, named by the sbar_file symbol), a calloc'd view and
// game_object, and the_game->state. Observed: the status_bar fields, the cache ids load() hands out,
// the screen after each draw (FNV hash), area/mouse_in_area results, and the view fields step() writes.
// Not reached: the set_mouse_shape branch of draw_update (it needs the mouse). draw_update runs only with
// the pointer at (0,0), outside the bar, so it reaches the redraw-when-need_rf path and the no-cursor
// path; mouse_in_area() itself is called directly with inside and outside pointers.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "hl_selftest.hpp"
#define class struct   // status_bar: members and helpers are default-private
#include "sbar.hpp"
#include "view.hpp"
#include "game.hpp"
#include "objects.hpp"
#include "specs.hpp"
#include "lisp.hpp"
#include "clisp.hpp"
#include "chars.hpp"
#include "demo.hpp"
#include "dev.hpp"
#include "video.hpp"

void lisp_init(long, long);
void lisp_uninit();

#define SB_SW 640
#define SB_SH 480
static unsigned char sb_buf[SB_SW*SB_SH];
static image *sb_scr;          // draw target
static image *sb_small;        // non-NULL small_render (only the pointer's truthiness matters to statbar)
static void *sb_num0, *sb_num1;

static void sb_set_sym(void *sym, void *val)
{
  int sp=current_space;
  current_space=PERM_SPACE;
  set_symbol_value(sym,val);
  current_space=sp;
}

static void sb_hash(const char *tag, image *im)
{
  int w=im->width(), h=im->height();
  for (int y=0;y<h;y++) memcpy(sb_buf+y*w, im->scan_line(y), w);
  st_bytes(tag, sb_buf, w*h);
}

static void sb_clear(void) { memset(sb_scr->scan_line(0), 0, SB_SW*SB_SH); }

// writes a spec file: entries bweap0001..8.pcx, dweap0001..8.pcx, bnum00..29, sbar, sbar_select, sbar_numpad
static unsigned char sb_px[256*64];   // largest entry is sbar, 220x32
static void sb_write(const char *fn)
{
  enum { NE = 8+8+30+3 };
  char names[NE][32];
  int W[NE], H[NE];
  int n=0;
  for (int i=0;i<8;i++) sprintf(names[n++],"bweap%04d.pcx",i+1);
  for (int i=0;i<8;i++) sprintf(names[n++],"dweap%04d.pcx",i+1);
  for (int i=0;i<30;i++) sprintf(names[n++],"bnum%02d",i);
  strcpy(names[n++],"sbar");
  strcpy(names[n++],"sbar_select");
  strcpy(names[n++],"sbar_numpad");
  for (int k=0;k<NE;k++)
  {
    if (k<16) { W[k]=16+st_range(20); H[k]=12+st_range(10); }
    else if (k<46) { W[k]=5+st_range(6); H[k]=7+st_range(5); }
    else if (k==46) { W[k]=160+st_range(60); H[k]=20+st_range(12); }   // sbar
    else if (k==47) { W[k]=24+st_range(16); H[k]=18+st_range(10); }   // sbar_select
    else { W[k]=8+st_range(8); H[k]=8+st_range(6); }                   // sbar_numpad
  }
  unsigned long off=8+2;                 // signature + entry count
  for (int k=0;k<NE;k++) off+=1+(1+strlen(names[k])+1)+1+4+4;
  spec_directory sd;
  for (int k=0;k<NE;k++)
  {
    unsigned long size=4+W[k]*H[k];      // short w, short h, pixels
    sd.add_by_hand(new spec_entry(SPEC_IMAGE,names[k],NULL,size,off));
    off+=size;
  }
  bFILE *f=open_file((char*)fn,(char*)"wb");
  sd.write(f);
  for (int k=0;k<NE;k++)
  {
    f->write_short(W[k]);
    f->write_short(H[k]);
    for (int i=0;i<W[k]*H[k];i++) sb_px[i]=st_range(256);
    f->write(sb_px,W[k]*H[k]);
  }
  delete f;
  sd.total=0;   // hand-built directory: skip the dtor's frees (test-only leak)
}

ST_TEST(statbar)
{
  lisp_init(0xf000,0x400000);            // symbols: sbar_file, mouse_can_switch
  sb_scr=new image((short)SB_SW,(short)SB_SH,NULL,1);
  sb_small=new image((short)8,(short)8,NULL,1);
  sb_num0=new_lisp_number(0);
  sb_num1=new_lisp_number(1);

  image *old_screen=screen;
  image *old_small=small_render;
  int old_tw=total_weapons;
  game *old_game=the_game;
  unsigned old_xres=xres, old_yres=yres;
  int old_mx=last_demo_mx, old_my=last_demo_my, old_mbut=last_demo_mbut;

  game *g=(game *)calloc(1,sizeof(game));
  the_game=g;
  view *v=(view *)calloc(1,sizeof(view));           // never constructed or destructed: plain storage
  long *wp=(long *)calloc(8,sizeof(long));
  v->weapons=wp;
  game_object *go=(game_object *)calloc(1,sizeof(game_object));

  // ctor (placement new runs status_bar::status_bar, the forwarder to the port)
  new (&sbar) status_bar();
  st_out("ctor.v",(unsigned long)sbar.v);
  st_out("ctor.need_rf",sbar.need_rf);
  st_out("ctor.icon",(unsigned long)sbar.icon_in_selection);
  st_out("ctor.cur",(unsigned long)sbar.currently_selected_weapon);

  for (int round=0; round<3; round++)
  {
    char fn[40];
    sprintf(fn,"hl_statbar_%d.spe",round);
    sb_write(fn);
    sb_set_sym(make_find_symbol((char *)"sbar_file"),new_lisp_string(fn));
    sbar.load();
    st_out("round",round);
    for (int i=0;i<8;i++) st_out("bweap",sbar.bweap[i]);
    for (int i=0;i<8;i++) st_out("dweap",sbar.dweap[i]);
    for (int i=0;i<30;i++) st_out("bnum",sbar.bnum[i]);
    st_out("sbar",sbar.sbar); st_out("sbar_select",sbar.sbar_select); st_out("sbar_numpad",sbar.sbar_numpad);

    for (int it=0; it<60; it++)
    {
      // randomised fixture state
      xres=320+st_range(321);
      yres=200+st_range(281);
      total_weapons=st_range(10);
      small_render = st_range(2) ? sb_small : NULL;
      g->state = st_range(3);                   // RUN, PAUSE, other
      sbar.v = st_range(8) ? v : NULL;
      int m=st_range(4);
      sb_set_sym(l_mouse_can_switch, m==0 ? l_undefined : m==1 ? sb_num0 : sb_num1);
      v->god = st_range(4)==0;
      for (int i=0;i<8;i++) wp[i] = st_range(3)==0 ? -1 : st_range(120);
      v->current_weapon = st_range(10)-1;
      v->focus = st_range(4) ? (game_object *)go : NULL;
      go->Hp = st_range(1100);
      v->cx1=st_range(64); v->cy1=st_range(64);
      v->cx2=300+st_range(300); v->cy2=200+st_range(200);
      v->pointer_x=st_range(640); v->pointer_y=st_range(480);
      screen=sb_scr;

      int op=st_range(8);
      st_out("op",op);
      switch (op)
      {
        case 0:
          sb_clear();
          sbar.redraw(sb_scr);
          sb_hash("redraw",sb_scr);
          st_out("redraw.need_rf",sbar.need_rf);
          break;
        case 1:
          sb_clear();
          v->pointer_x=0; v->pointer_y=0;   // outside the bar: no cursor change
          sbar.need_rf = st_range(2);
          sbar.draw_update();
          sb_hash("update",sb_scr);
          st_out("update.need_rf",sbar.need_rf);
          st_out("update.changed",sbar.changed_cursor);
          break;
        case 2:
          sb_clear();
          sbar.draw_health(sb_scr, (int)st_range(1400)-200);
          sb_hash("health",sb_scr);
          break;
        case 3:
          sb_clear();
          sbar.draw_ammo(sb_scr, (int)st_range(8), (int)st_range(1400)-200, (int)st_range(2));
          sb_hash("ammo",sb_scr);
          break;
        case 4:
          {
            int x1=0,y1=0,x2=0,y2=0;
            sbar.area(x1,y1,x2,y2);
            last_demo_mx=(int)st_range(700)-20;
            last_demo_my=(int)st_range(520)-20;
            if (st_range(3))
            {
              // aim at the icon boundaries: offset 47+33k+d past the bar's left edge, d in -1..1
              int off=47+33*(int)st_range(6)+(int)st_range(3)-1;
              if (small_render) last_demo_mx=v->cx1+(x1+2*off-v->cx1)/2;   // step() maps by 2 when small
              else last_demo_mx=x1+off;
              last_demo_my=y1+(int)st_range(y2-y1+2)-1;
            }
          }
          last_demo_mbut=(int)st_range(3);
          sbar.step();
          st_out("step.icon",(unsigned long)sbar.icon_in_selection);
          st_out("step.cur",(unsigned long)sbar.currently_selected_weapon);
          st_out("step.need_rf",sbar.need_rf);
          st_out("step.send_view",v->suggest.send_view);
          st_out("step.cx1",(unsigned long)v->suggest.cx1);
          st_out("step.cy1",(unsigned long)v->suggest.cy1);
          st_out("step.cx2",(unsigned long)v->suggest.cx2);
          st_out("step.cy2",(unsigned long)v->suggest.cy2);
          st_out("step.send_wc",v->suggest.send_weapon_change);
          st_out("step.new_weapon",(unsigned long)v->suggest.new_weapon);
          break;
        case 5:
        {
          int x1=0,y1=0,x2=0,y2=0;
          sbar.area(x1,y1,x2,y2);
          st_out("area.x1",(unsigned long)x1);
          st_out("area.y1",(unsigned long)y1);
          st_out("area.x2",(unsigned long)x2);
          st_out("area.y2",(unsigned long)y2);
          break;
        }
        case 6:
        {
          // pointer inside or outside the bar, from the same area() the port uses
          int x1=0,y1=0,x2=0,y2=0;
          sbar.area(x1,y1,x2,y2);
          int px=(int)st_range(700)-30, py=(int)st_range(520)-30;
          if (st_range(2)) { px=x1+(int)st_range(x2-x1+3)-1; py=y1+(int)st_range(y2-y1+3)-1; }
          v->pointer_x=px; v->pointer_y=py;
          st_out("mouse_in_area",(unsigned long)sbar.mouse_in_area());
          break;
        }
        case 7:
        {
          sb_clear();
          int x=(int)st_range(700)-20, y=(int)st_range(520)-20;
          int num=(int)st_range(1400)-200;
          sbar.draw_num(sb_scr, x, y, num, sbar.bnum + (st_range(3)*10));
          sb_hash("draw_num",sb_scr);
          break;
        }
      }
    }
    // the ctor again, mid-run: it resets v, need_rf, changed_cursor, icon_in_selection and currently_selected_weapon
    if (round==1) { new (&sbar) status_bar(); st_out("reset.need_rf",sbar.need_rf); }
  }

  sbar.v=NULL;
  free(go);
  free(wp);
  free(v);
  free(g);
  the_game=old_game;
  screen=old_screen;
  small_render=old_small;
  total_weapons=old_tw;
  xres=old_xres; yres=old_yres;
  last_demo_mx=old_mx; last_demo_my=old_my; last_demo_mbut=old_mbut;
  sb_set_sym(l_mouse_can_switch,l_undefined);
  lisp_uninit();
}

#endif
