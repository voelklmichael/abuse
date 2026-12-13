// netcfg.c (port netcfg): the constructor, restart_state, notify_reset, error (dismissed by a queued CFG_ERR_OK),
// center_ifield, get_options(0) and get_options(1) (confirmed with NET_OK, or cancelled), and input() driven by queued
// events: ESC, NET_CANCEL, NET_SINGLE (state RESTART_SINGLE), NET_SERVER (followed by a cancelled get_options(1)), and
// a joined game (NET_GAME). The net protocol is a static fake whose find_address finds nothing, so no game is listed.
// Global state is pinned and restored: screen, eh, pal, prot, main_net_cfg, xres/yres, start_running, lsf, game_name,
// and the art/frame.spe fixture (its cache entries are forgotten at the end, as the menu group does).
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"
#define class struct
#include "netcfg.hpp"
#include "sock.hpp"
#include "jwindow.hpp"
#include "event.hpp"
#include "fonts.hpp"
#include "image.hpp"
#include "palette.hpp"
#include "input.hpp"
#include "specs.hpp"
#include "cache.hpp"
#include "specache.hpp"
#undef class

extern image *screen;
extern window_manager *eh;
extern palette *pal;
extern net_protocol *prot;
extern net_configuration *main_net_cfg;
extern int start_running;
extern char lsf[256];
extern char game_name[50];
extern unsigned xres, yres;
extern char *symbol_str(char *name);
extern void lisp_init(long, long);
extern void lisp_uninit();
extern crc_manager crc_man;
extern unsigned char *white_light;
extern int current_space;
void *eval(void *);
void *compile(char *&s);

namespace {
const int NC_CFG_ERR_OK=10, NC_NET_OK=1, NC_CANCEL=2, NC_SERVER=11, NC_SINGLE=13, NC_GAME=400;

// a protocol that knows no games (find_address returns NULL), so input() lists nothing
class nc_fake_prot : public net_protocol
{
public :
  net_address *get_local_address() { return 0; }
  net_address *get_node_address(char *&, int, int) { return 0; }
  net_socket *connect_to_server(net_address *, net_socket::socket_type) { return 0; }
  net_socket *create_listen_socket(int, net_socket::socket_type) { return 0; }
  int installed() { return 0; }
  char *name() { return (char *)"nc_fake"; }
  int select(int) { return 0; }
};
nc_fake_prot fake_prot_obj;   // static: net_protocol's constructor links it into a global list and never unlinks it

void nc_hash(const char *tag, image *im)
{
  static unsigned char buf[320*200];
  int w=im->width(), h=im->height(), n=0;
  for (int y=0;y<h;y++) { memcpy(buf+n,im->scan_line(y),w); n+=w; }
  st_out(tag,(unsigned long)(w*1000+h));
  st_bytes(tag,buf,n);
}

// the strings symbol_str looks up (netcfg.c, and error()): defined as Lisp strings in the permanent space, so the
// lookup never loads lisp/english.lsp (which exits the process when the file is missing from the test's cwd)
void nc_define_strings(void)
{
  static const char *keys[]={"cancel_button","cancel_net","client","game_error","input_error","kill_error",
    "kills_to_win","level_size","lvl_2","lvl_4","lvl_8","max_error","max_play","min_play","name_error","Networking",
    "not_there","ok_button","server","server_name","server_port","single_play","use_port","your_name",NULL};
  int sp=current_space;
  current_space=0;               // PERM_SPACE
  for (int i=0;keys[i];i++)
  {
    char prog[80];
    sprintf(prog,"\"%s\"",keys[i]);
    char *p=prog;
    void *v=eval(compile(p));
    set_symbol_value(make_find_symbol((char *)keys[i]),v);
  }
  current_space=sp;
}

void nc_push(int type, int id)
{
  // the queue owns heap events and deletes them when they are read (event_handler::get_event)
  event *ev=new event();
  ev->type=type;
  if (type==EV_MESSAGE) { ev->message.id=id; ev->message.data=NULL; }
  else { ev->key=id; }
  eh->push_event(ev);
}

// art/frame.spe with the three images netcfg reads (random pixels, as the menu fixtures do)
void nc_write_frame(void)
{
  static const char *names[3]={"net_screen","dev_ok","cancel"};
  spec_directory sd;
  unsigned char *px[3];
  int ws[3], hs[3];
  mkdir("art",0777);
  for (int i=0;i<3;i++)
  {
    ws[i]=20+st_range(30); hs[i]=10+st_range(20);
    px[i]=(unsigned char *)malloc(ws[i]*hs[i]);
    for (int k=0;k<ws[i]*hs[i];k++) px[i][k]=(unsigned char)st_range(256);
    sd.add_by_hand(new spec_entry(SPEC_IMAGE,(char *)names[i],NULL,4+ws[i]*hs[i],0));
  }
  sd.calc_offsets();
  jFILE *f=sd.write((char *)"art/frame.spe");
  for (int i=0;i<3;i++)
  {
    f->write_short(ws[i]); f->write_short(hs[i]);
    f->write(px[i],ws[i]*hs[i]);
    free(px[i]);
  }
  delete f;
  sd.delete_entries(); sd.total=0; sd.entries=NULL;
}

// forget the cache entries of art/frame.spe (see hl_selftest_menu.c mn_forget_files)
void nc_forget_frame(void)
{
  int fn=crc_man.get_filenumber((char *)"art/frame.spe");
  for (long i=0;i<cash.total;i++)
    if (cash.list[i].file_number==fn)
    {
      cash.unmalloc(&cash.list[i]);
      cash.list[i].file_number=-1;
    }
  cash.last_file=-1;
  sd_cache.clear();
}
}

ST_TEST(netcfg)
{
  image *s_screen=screen; window_manager *s_eh=eh; palette *s_pal=pal; net_protocol *s_prot=prot;
  net_configuration *s_cfg=main_net_cfg; int s_start=start_running; unsigned s_x=xres, s_y=yres;
  char s_lsf[256]; memcpy(s_lsf,lsf,sizeof(lsf));
  char s_game[50]; memcpy(s_game,game_name,sizeof(game_name));

  lisp_init(0xf000,0x30000);
  nc_define_strings();
  nc_forget_frame();
  nc_write_frame();

  // error() remaps the screen through white_light+30*256 (a light table of at least 31 rows)
  static unsigned char nc_light[64*256];
  unsigned char *s_light=white_light;
  for (int i=0;i<64*256;i++) nc_light[i]=(unsigned char)st_range(256);
  white_light=nc_light;

  xres=320; yres=200;
  pal=new palette(256);
  for (int i=0;i<256;i++) pal->set(i,(unsigned char)st_range(256),(unsigned char)st_range(256),(unsigned char)st_range(256));
  screen=new image(320,200,NULL,1);   // a descriptor: the headless flush tracks dirty rectangles (as console test)
  screen->clear(0);
  image *letters=new image(32*2-1,8*3-1,NULL,1);
  JCFont *f=new JCFont(letters);
  eh=new window_manager(screen,pal,1+st_range(255),1+st_range(255),1+st_range(255),f);
  prot=&fake_prot_obj;
  start_running=1;
  strcpy(lsf,"orig.lsp");
  strcpy(game_name,"game");

  net_configuration *cfg=new net_configuration();
  main_net_cfg=NULL;
  st_out("nc.ctor.state",cfg->state);
  st_out("nc.ctor.port",cfg->port); st_out("nc.ctor.server_port",cfg->server_port);
  st_out("nc.ctor.min",(unsigned long)(unsigned char)cfg->min_players);
  st_out("nc.ctor.max",(unsigned long)(unsigned char)cfg->max_players);
  st_out("nc.ctor.kills",(unsigned long)(unsigned short)cfg->kills);
  st_bytes("nc.ctor.name",cfg->name,strlen(cfg->name)+1);   // the tail of name is not initialised by the ctor

  for (int s=0;s<7;s++) { cfg->state=s; st_out("nc.restart_state",cfg->restart_state()); }
  cfg->state=0;
  st_out("nc.notify_reset",cfg->notify_reset()); st_out("nc.notify_reset.state",cfg->state);

  // error(): the message box returns once a CFG_ERR_OK message is queued
  nc_push(EV_MESSAGE,NC_CFG_ERR_OK);
  cfg->error((char *)"bad value");
  nc_hash("nc.error.screen",screen);

  // get_options(0) cancelled, then get_options(1) confirmed (defaults: 2..8 players, 25 kills)
  nc_push(EV_MESSAGE,NC_CANCEL);
  st_out("nc.get_options0.cancel",cfg->get_options(0));
  nc_hash("nc.get_options0.screen",screen);
  nc_push(EV_MESSAGE,NC_NET_OK);
  st_out("nc.get_options1.ok",cfg->get_options(1));
  st_out("nc.get_options1.min",(unsigned long)(unsigned char)cfg->min_players);
  st_out("nc.get_options1.max",(unsigned long)(unsigned char)cfg->max_players);
  st_out("nc.get_options1.kills",(unsigned long)(unsigned short)cfg->kills);
  st_out("nc.get_options1.state",cfg->state);
  nc_hash("nc.get_options1.screen",screen);

  // input(): ESC leaves with 0
  nc_push(EV_KEY,27);
  st_out("nc.input.esc",cfg->input());
  nc_hash("nc.input.esc.screen",screen);

  // input(): NET_CANCEL
  nc_push(EV_MESSAGE,NC_CANCEL);
  st_out("nc.input.cancel",cfg->input());

  // input(): NET_SINGLE returns 1 with RESTART_SINGLE, start_running cleared and lsf set
  nc_push(EV_MESSAGE,NC_SINGLE);
  st_out("nc.input.single",cfg->input());
  st_out("nc.input.single.state",cfg->state);
  st_out("nc.input.single.start",start_running);
  st_bytes("nc.input.single.lsf",lsf,strlen(lsf)+1);

  // input(): NET_SERVER opens get_options(1); cancelled there, input returns 0
  nc_push(EV_MESSAGE,NC_SERVER);
  nc_push(EV_MESSAGE,NC_CANCEL);
  st_out("nc.input.server.cancel",cfg->input());
  st_out("nc.input.server.state",cfg->state);

  // input(): NET_SERVER then confirmed: RESTART_SERVER and return 1
  nc_push(EV_MESSAGE,NC_SERVER);
  nc_push(EV_MESSAGE,NC_NET_OK);
  st_out("nc.input.server.ok",cfg->input());
  st_out("nc.input.server.ok.state",cfg->state);
  st_out("nc.input.server.ok.kills",(unsigned long)(unsigned short)cfg->kills);

  // input(): a game (NET_GAME) that is not in the list: join_game is set, get_options(0) is cancelled
  nc_push(EV_MESSAGE,NC_GAME);
  nc_push(EV_MESSAGE,NC_CANCEL);
  st_out("nc.input.join.cancel",cfg->input());
  st_out("nc.input.join.state",cfg->state);

  delete cfg;
  main_net_cfg=s_cfg;

  // restore
  delete eh; eh=s_eh;
  delete f; delete letters;
  delete screen; screen=s_screen;
  delete pal; pal=s_pal;
  prot=s_prot;
  start_running=s_start; xres=s_x; yres=s_y; white_light=s_light;
  memcpy(lsf,s_lsf,sizeof(lsf));
  memcpy(game_name,s_game,sizeof(game_name));
  nc_forget_frame();
  lisp_uninit();
}
