// sensor.c (port sensor): sensor_ai() on a single player (no level needed).
// Covered: aistate==0 outside the area; aistate!=0 with lvars[0]==0 and lvars[0]!=0.
// Not covered (set_state / level->attacker paths would need a live level): inside-area and multi-player.
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "objects.hpp"
#include "view.hpp"

void *sensor_ai();
extern game_object *current_object;
extern view *player_list;
extern void *true_symbol;

ST_TEST(sensor)
{
  for (int round=0;round<600;round++)
  {
    game_object *o=(game_object *)calloc(1,sizeof(game_object));
    game_object *p=(game_object *)calloc(1,sizeof(game_object));
    view *v=(view *)calloc(1,sizeof(view));
    long lv[4];
    memset(lv,0,sizeof(lv));
    o->lvars=lv;
    o->x=st_range(400)-200; o->y=st_range(400)-200;
    p->x=st_range(400)-200; p->y=st_range(400)-200;
    long xv=st_range(40), yv=st_range(40);
    o->set_xvel(xv); o->set_yvel(yv);
    o->set_xacel(st_range(40)); o->set_yacel(st_range(40));
    o->set_hp(st_range(3));
    lv[0]=st_range(2);
    int off=st_range(2);
    if (off==0)
    {
      // aistate==0 and outside the area: keep state==stopped (2) so set_state is not called
      o->set_aistate(0);
      o->state=(character_state)2;
      p->x=o->x+xv+st_range(50);           // |dx| >= xvel: outside
    }
    else
    {
      o->set_aistate(1+st_range(5));
      o->state=(character_state)st_range(8);
    }
    v->focus=p; v->next=NULL;
    player_list=v;
    current_object=o;
    void *r=sensor_ai();
    st_out("sensor.ret_true",r==true_symbol);
    st_out("sensor.aistate",o->aistate());
    st_out("sensor.hp",o->hp());
    st_out("sensor.state",o->state);
    st_out("sensor.lv0",lv[0]);
    st_out("sensor.xy",(unsigned long)(o->x*7+o->y));
  }
}
