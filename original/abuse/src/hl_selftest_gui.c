#ifdef HEADLESS
// gui (gui.c): ico_button (ctor, set_act_id, area, draw, draw_first, handle_event, read) and
// ico_switch_button (ctor, area, unlink with nested switches, handle_event, draw, draw_first, read, dtor).
// Fixtures: a spec file with SPEC_IMAGE entries (the button images, random sizes and pixels), a random
// color table (the help key's colour), a window_manager with a calloc'd event handler (activate and
// message events are read back with event_waiting/get_event), a JCFont over a random letter image, and
// Lisp string symbols GUI_K* for the help keys (symbol_str looks them up). Observed: the fields, the
// areas, the screen after each draw/event (FNV hash), the events pushed, and the current child.
// Not reached: the S_BUTTON_PRESS_SND branch (the sound effect is 0 headless).
// The C++ ctor leaves `act` uninitialised; the driver sets it before any draw.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "hl_selftest.hpp"
#include "lisp.hpp"
#include "clisp.hpp"
#include "dev.hpp"
#include "specs.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "image.hpp"
#include "filter.hpp"
#include "fonts.hpp"
#include "loader2.hpp"
#include "cache.hpp"
#define class struct   // ico_button / ico_switch_button / color_filter / event_handler: members are private by default
#include "gui.hpp"

#define GUI_SW 320
#define GUI_SH 200
#define GUI_NI 8              // registered button images
static int gui_img[GUI_NI];
static const char *gui_keys[] = { NULL, "", "GUI_K0", "GUI_K1", "GUI_K2", "GUI_K3", "GUI_K_TRUNCATED_NAME" };
#define GUI_NK ((int)(sizeof(gui_keys)/sizeof(gui_keys[0])))

static void gui_def(char *src)
{
  char *cs=src;
  eval(compile(cs));
}

// writes a spec file with GUI_NI SPEC_IMAGE entries gui_img0.. (1..40 x 1..30 pixels)
static unsigned char gui_px[40*30];
static void gui_write(const char *fn)
{
  char names[GUI_NI][32];
  int W[GUI_NI], H[GUI_NI];
  for (int k=0;k<GUI_NI;k++)
  {
    sprintf(names[k],"gui_img%d",k);
    W[k]=1+st_range(40); H[k]=1+st_range(30);
  }
  unsigned long off=8+2;                 // signature + entry count
  for (int k=0;k<GUI_NI;k++) off+=1+(1+strlen(names[k])+1)+1+4+4;
  spec_directory sd;
  for (int k=0;k<GUI_NI;k++)
  {
    unsigned long size=4+W[k]*H[k];      // short w, short h, pixels
    sd.add_by_hand(new spec_entry(SPEC_IMAGE,names[k],NULL,size,off));
    off+=size;
  }
  bFILE *f=open_file((char *)fn,(char *)"wb");
  sd.write(f);
  for (int k=0;k<GUI_NI;k++)
  {
    f->write_short(W[k]);
    f->write_short(H[k]);
    for (int i=0;i<W[k]*H[k];i++) gui_px[i]=st_range(256);
    f->write(gui_px,W[k]*H[k]);
  }
  delete f;
  sd.total=0;   // hand-built directory: skip the dtor's frees (test-only leak)
}

static window_manager *gui_wm;
static image *gui_scr;

static void gui_clear(void) { memset(gui_scr->scan_line(0),0,GUI_SW*GUI_SH); }
static void gui_hash(const char *tag) { st_bytes(tag,gui_scr->scan_line(0),GUI_SW*GUI_SH); }

// the events pushed to the window manager since the last call, in order
static void gui_drain(void *obj)
{
  while (gui_wm->eh->event_waiting())
  {
    event ev;
    gui_wm->eh->get_event(ev);
    st_out("ev.type",ev.type);
    st_out("ev.id",ev.message.id);
    st_out("ev.data",ev.message.data==(char *)obj ? 1 : ev.message.data==NULL ? 2 : 3);
  }
}

static int gui_pick_id(void) { return gui_img[st_range(GUI_NI)]; }

static void gui_rand_event(event &ev)
{
  static const int types[4]={EV_KEY,EV_MOUSE_BUTTON,EV_KEY_SPECIAL,0};
  static const int keys[4]={13,9,'a',27};
  ev.type=types[st_range(4)];
  ev.key=keys[st_range(4)];
  ev.mouse_button=st_range(2);
}

static void gui_obs_button(const char *tag, ico_button *b)
{
  st_out(tag,0);
  st_out("b.x",(unsigned long)b->x); st_out("b.y",(unsigned long)b->y); st_out("b.id",(unsigned long)b->id);
  st_out("b.up",(unsigned long)b->up); st_out("b.act",(unsigned long)b->act);
  st_out("b.u",(unsigned long)b->u); st_out("b.d",(unsigned long)b->d);
  st_out("b.ua",(unsigned long)b->ua); st_out("b.da",(unsigned long)b->da);
  st_out("b.activate",(unsigned long)b->activate_id);
  st_out("b.next_null",b->next==NULL);
  st_bytes("b.key",b->key,strlen((char *)b->key)+1);
}

static void gui_ico_button_test(void)
{
  for (int it=0; it<500; it++)
  {
    int X=(int)st_range(300)-20, Y=(int)st_range(190)-10, ID=(int)st_range(100)-5;
    int u=gui_pick_id(), d=gui_pick_id(), ua=gui_pick_id(), da=gui_pick_id();
    int act_id = st_range(3)==0 ? -1 : (int)st_range(200);
    const char *hk = gui_keys[st_range(GUI_NK)];
    ico_button *b=new ico_button(X,Y,ID,u,d,ua,da,NULL,act_id,(char *)hk);
    b->act=st_range(2);                  // the C++ ctor leaves act uninitialised
    gui_obs_button("ctor",b);
    st_out("default_act",act_id);

    int ops=6;
    for (int op=0; op<ops; op++)
    {
      int which=st_range(8);
      st_out("op",which);
      switch (which)
      {
        case 0:
          {
            int x1=0,y1=0,x2=0,y2=0;
            b->area(x1,y1,x2,y2,gui_wm);
            st_out("area.x1",(unsigned long)x1); st_out("area.y1",(unsigned long)y1);
            st_out("area.x2",(unsigned long)x2); st_out("area.y2",(unsigned long)y2);
          }
          break;
        case 1:
        case 2:
          {
            int active=st_range(2);
            gui_clear();
            if (which==1) b->draw(active,gui_scr,gui_wm);
            else b->draw_first(gui_scr,gui_wm);
            gui_hash("draw");
            st_out("draw.act",(unsigned long)b->act);
            st_out("draw.up",(unsigned long)b->up);
            gui_drain(b);
          }
          break;
        case 3:
        case 4:
          {
            event ev;
            gui_rand_event(ev);
            gui_clear();
            b->handle_event(ev,gui_scr,gui_wm,NULL);
            gui_hash("hev");
            st_out("hev.up",(unsigned long)b->up);
            st_out("hev.act",(unsigned long)b->act);
            gui_drain(b);
          }
          break;
        case 5:
          st_out("set_act",(unsigned long)act_id);
          b->set_act_id(st_range(3)==0 ? -1 : (int)st_range(200));
          st_out("set_act.now",(unsigned long)b->activate_id);
          break;
        case 6:
          st_out("read_is_up",b->read()==(char *)&b->up);
          st_out("status",(unsigned long)b->status());
          break;
        default:
          {
            // an activation through the keyboard (key 13) and a mouse click, the common paths
            event ev;
            ev.type=EV_KEY; ev.key=13; ev.mouse_button=0;
            gui_clear();
            b->handle_event(ev,gui_scr,gui_wm,NULL);
            gui_hash("enter");
            ev.type=EV_MOUSE_BUTTON; ev.key=0; ev.mouse_button=1;
            b->handle_event(ev,gui_scr,gui_wm,NULL);
            gui_hash("click");
            st_out("enter.up",(unsigned long)b->up);
            gui_drain(b);
          }
          break;
      }
    }
    delete b;
  }
}

static int gui_count(ico_switch_button *sw)
{
  int n=0;
  for (ifield *c=sw->blist; c; c=c->next) n++;
  return n;
}

static int gui_cur_index(ico_switch_button *sw)
{
  if (!sw->cur_but) return -1;
  int i=0;
  for (ifield *c=sw->blist; c; c=c->next,i++)
    if (sw->read()==c->read()) return i;
  return -2;
}

static void gui_obs_switch(const char *tag, ico_switch_button *sw)
{
  st_out(tag,0);
  st_out("s.x",(unsigned long)sw->x); st_out("s.y",(unsigned long)sw->y); st_out("s.id",(unsigned long)sw->id);
  st_out("s.act",(unsigned long)sw->act);
  st_out("s.count",(unsigned long)gui_count(sw));
  st_out("s.cur",(unsigned long)gui_cur_index(sw));
}

static void gui_ico_switch_test(void)
{
  for (int it=0; it<300; it++)
  {
    int n=1+st_range(4);
    ico_button *kids[4];
    int ids[4];
    ifield *nxt=NULL;
    // children are built back to front so that each one's Next is the one after it
    for (int i=n-1; i>=0; i--)
    {
      int X=(int)st_range(300)-20, Y=(int)st_range(190)-10;
      ids[i]=(int)st_range(50);
      kids[i]=new ico_button(X,Y,ids[i],gui_pick_id(),gui_pick_id(),gui_pick_id(),gui_pick_id(),nxt,
                             st_range(2)?-1:(int)st_range(50),(char *)gui_keys[st_range(GUI_NK)]);
      kids[i]->act=st_range(2);
      nxt=kids[i];
    }
    ifield *head=kids[0];
    // sometimes the first child is a nested switch with two buttons (unlink recurses into it)
    ico_switch_button *inner=NULL;
    if (st_range(3)==0)
    {
      ifield *in_nxt=NULL;
      ico_button *in[2];
      for (int i=1; i>=0; i--)
      {
        in[i]=new ico_button((int)st_range(100),(int)st_range(100),60+i,gui_pick_id(),gui_pick_id(),gui_pick_id(),gui_pick_id(),in_nxt,-1,NULL);
        in[i]->act=st_range(2);
        in_nxt=in[i];
      }
      ifield *after = n>1 ? (ifield *)kids[1] : NULL;
      delete kids[0];       // replaced by the nested switch (not in any list yet)
      inner=new ico_switch_button((int)st_range(100),(int)st_range(100),ids[0]+100,(int)st_range(3),in[0],after);
      head=inner;
    }
    int start_on=(int)st_range(7)-1;
    ico_switch_button *sw=new ico_switch_button((int)st_range(300)-20,(int)st_range(190)-10,(int)st_range(50)+200,start_on,head,NULL);
    sw->act=0;
    gui_obs_switch("s.ctor",sw);
    if (sw->cur_but) st_out("s.cur_id",(unsigned long)sw->cur_but->id);

    for (int op=0; op<8; op++)
    {
      int which=st_range(7);
      st_out("sop",which);
      switch (which)
      {
        case 0:
          {
            int x1=0,y1=0,x2=0,y2=0;
            sw->area(x1,y1,x2,y2,gui_wm);
            st_out("sarea.x1",(unsigned long)x1); st_out("sarea.y1",(unsigned long)y1);
            st_out("sarea.x2",(unsigned long)x2); st_out("sarea.y2",(unsigned long)y2);
          }
          break;
        case 1:
        case 2:
          if (sw->blist)
          {
            event ev;
            gui_rand_event(ev);
            if (st_range(2)) { ev.type=EV_KEY; ev.key=13; }
            gui_clear();
            sw->handle_event(ev,gui_scr,gui_wm,NULL);
            gui_hash("shev");
            st_out("shev.act",(unsigned long)sw->act);
            gui_obs_switch("shev",sw);
            gui_drain(sw);
          }
          break;
        case 3:
          if (sw->blist)
          {
            int active=st_range(2);
            gui_clear();
            if (st_range(2)) sw->draw(active,gui_scr,gui_wm);
            else sw->draw_first(gui_scr,gui_wm);
            gui_hash("sdraw");
            st_out("sdraw.act",(unsigned long)sw->act);
            gui_drain(sw);
          }
          break;
        case 4:
          {
            int id = st_range(3)==0 ? (int)st_range(200) : ids[st_range(n)];
            if (st_range(4)==0) id = ids[0]+100;     // the nested switch's id
            if (st_range(4)==0) id = 60;             // a child of the nested switch (at most one: it never empties)
            ifield *r=sw->unlink(id);
            st_out("unlink.found",r!=NULL);
            if (r)
            {
              st_out("unlink.id",(unsigned long)r->id);
              delete r;   // the removed child is ours to free
            }
            gui_obs_switch("unlink",sw);
          }
          break;
        case 5:
          if (sw->blist)
          {
            st_out("sread",sw->read()==sw->cur_but->read());
          }
          break;
        default:
          {
            // the find() of the switch's children (ifield::find, inherited) through the list
            int hits=0;
            for (ifield *c=sw->blist; c; c=c->next) hits+=c->find(ids[0])!=NULL;
            st_out("find_hits",hits);
          }
          break;
      }
    }
    gui_obs_switch("s.end",sw);
    delete sw;   // frees the children still in the list, and the nested switch's children
  }
}

extern long S_BUTTON_PRESS_SND;

ST_TEST(gui)
{
  lisp_init(0xf000,0x30000);
  gui_def((char *)"(setq GUI_K0 \"Quit\")\n");
  gui_def((char *)"(setq GUI_K1 \"Tab\")\n");
  gui_def((char *)"(setq GUI_K2 \"Q\")\n");
  gui_def((char *)"(setq GUI_K3 \"Start\")\n");
  gui_def((char *)"(setq GUI_K_TRUNCATED \"Trunc\")\n");

  gui_write("hl_gui.spe");
  // the cache entries are looked up through the spec file (cash.reg as statbar does)
  for (int k=0;k<GUI_NI;k++)
  {
    char name[32];
    sprintf(name,"gui_img%d",k);
    gui_img[k]=cash.reg((char *)"hl_gui.spe",name,SPEC_IMAGE,0);
  }

  // colour table: random entries (color_filter::lookup_color reads it at (10,10,10))
  unsigned char *ct=(unsigned char *)malloc(32*32*32);
  for (int i=0;i<32*32*32;i++) ct[i]=st_range(256);
  unsigned char **cf=(unsigned char **)calloc(1,sizeof(void *));   // color_filter: its only member is the table pointer
  *cf=ct;
  color_filter *old_ct=color_table;
  color_table=(color_filter *)cf;

  // font over random letters (a 32x8 grid of glyphs, as in the chat driver)
  image *letters=new image(32*4-1,8*4-1,NULL,1);
  for (int y=0;y<letters->height();y++)
    for (int x=0;x<letters->width();x++) letters->scan_line(y)[x]=st_range(256);
  JCFont *font=new JCFont(letters);

  gui_scr=new image((short)GUI_SW,(short)GUI_SH,NULL,1);
  gui_wm=(window_manager *)calloc(1,sizeof(window_manager));
  gui_wm->fnt=font;
  gui_wm->eh=(event_handler *)calloc(1,sizeof(event_handler));   // only push/event_waiting/get_event are used

  // earlier groups may leave a non-zero sound id here, and then ico_button::handle_event plays a
  // sound that does not exist (crash in both builds): pin it to the headless value 0
  long old_snd=S_BUTTON_PRESS_SND;
  S_BUTTON_PRESS_SND=0;
  st_out("snd",(unsigned long)S_BUTTON_PRESS_SND);
  gui_ico_button_test();
  gui_ico_switch_test();
  S_BUTTON_PRESS_SND=old_snd;
  color_table=old_ct;
}
#endif
