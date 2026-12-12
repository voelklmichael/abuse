// help.c (port help): help_handle_event() state machine. draw_help() and the exit path (ESC / last page,
// which calls game::draw on the_game) are not exercised: they need a live game and image cache.
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "event.hpp"
#include "game.hpp"
#include "netcfg.hpp"
#include "keys.hpp"

void help_handle_event(event &ev);
extern int total_help_screens;
extern int *help_screens;
extern game *the_game;
extern net_configuration *main_net_cfg;

ST_TEST(help)
{
  static int screens[4]={1,2,3,4};
  static char dummy_window;
  game *g=(game *)calloc(1,sizeof(game));
  net_configuration *nc=(net_configuration *)calloc(1,sizeof(net_configuration));
  the_game=g;
  help_screens=screens;
  total_help_screens=50;
  main_net_cfg=NULL;
  int in_help_presses=0;
  static const int keys[]={'h','?',JK_F1,'x',' ','H',JK_ESC,'j'};
  for (int i=0;i<3000;i++)
  {
    event e;
    int r=st_range(10);
    if (r==0) e.type=st_range(12);        // any event type
    else e.type=EV_KEY;
    e.key=keys[st_range(8)];
    if (st_range(10)==0) e.key=st_range(256);
    e.window=(st_range(15)==0) ? (jwindow *)&dummy_window : NULL;
    if (st_range(20)==0)
    {
      main_net_cfg=nc;
      switch (st_range(4))
      {
        case 0: nc->state=net_configuration::SINGLE_PLAYER; break;
        case 1: nc->state=net_configuration::SERVER; break;
        case 2: nc->state=net_configuration::CLIENT; break;
        default: nc->state=net_configuration::RESTART_SERVER; break;
      }
    }
    if (st_range(30)==0) main_net_cfg=NULL;
    // never drive the exit path (ESC or last page): it calls game::draw on the zeroed game object
    if (g->state==HELP_STATE && e.key==JK_ESC) e.key='x';
    // emulate the exit path's state change (RUN_STATE) without its game::draw call; then 'h' can re-enter help
    if (g->state==HELP_STATE && in_help_presses>=40) g->state=RUN_STATE;
    int before=g->state;
    help_handle_event(e);
    if (before!=HELP_STATE && g->state==HELP_STATE) in_help_presses=0;
    else if (g->state==HELP_STATE && e.type==EV_KEY && e.window==NULL) in_help_presses++;
    st_out("help.state",g->state);
    st_out("help.type",e.type);
    st_out("help.key",e.key);
  }
}
