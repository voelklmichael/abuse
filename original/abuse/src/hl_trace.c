// Headless oracle: one trace record per game::step() (see PLAN.md step 2.1).
// Only compiled into the headless build.  The record covers everything the
// Rust port has to reproduce: tick counter, sync checksum, RNG state, game
// state, level name and a hash of the full object list.
#include <stdio.h>
#include <stdlib.h>
#include "game.hpp"
#include "level.hpp"
#include "objects.hpp"
#include "view.hpp"
#include "jrand.hpp"
#include "headless.h"

static unsigned h32(unsigned h, unsigned long v)
{
  for (int i=0;i<4;i++) { h^=(v>>(i*8))&0xff; h*=16777619u; }
  return h;
}

void hl_trace_step()
{
  static int dump=getenv("ABUSE_HL_OBJDUMP")!=NULL;
  char buf[600];
  unsigned oh=2166136261u;
  int n=0;
  long tick=-1;
  const char *lname="-";
  if (current_level)
  {
    tick=current_level->tick_counter();
    lname=current_level->name();
    for (game_object *o=current_level->first_object();o;o=o->next)
    {
      n++;
      if (dump)
      {
        sprintf(buf,"  o%d type=%d x=%ld y=%ld st=%d fr=%d dir=%d act=%d hp=%u mp=%u fmp=%u v=%ld,%ld a=%ld,%ld f=%u,%u fv=%u,%u fa=%u,%u ai=%u,%u,%u fl=%u g=%u t=%u fd=%d,%u,%u frd=%d tv=%d",
          n,o->otype,o->x,o->y,(int)o->state,o->current_frame,o->direction,o->active,
          (unsigned)o->Hp,(unsigned)o->Mp,(unsigned)o->Fmp,o->Xvel,o->Yvel,o->Xacel,o->Yacel,
          o->Fx,o->Fy,o->Fxvel,o->Fyvel,o->Fxacel,o->Fyacel,o->Aitype,o->Aistate,o->Aistate_time,
          o->Flags,o->grav_on,o->targetable_on,o->Fade_dir,o->Fade_count,o->Fade_max,o->Frame_dir,
          (int)figures[o->otype]->tv);
        hl_trace_line(buf);
        for (int i=0;i<figures[o->otype]->tv;i++)
        { sprintf(buf,"    lv%d=%ld",i,o->lvars[i]); hl_trace_line(buf); }
      }
      oh=h32(oh,o->otype);   oh=h32(oh,o->x);        oh=h32(oh,o->y);
      oh=h32(oh,o->state);   oh=h32(oh,o->current_frame);
      oh=h32(oh,o->direction); oh=h32(oh,o->active);
      oh=h32(oh,o->Hp);      oh=h32(oh,o->Mp);       oh=h32(oh,o->Fmp);
      oh=h32(oh,o->Xvel);    oh=h32(oh,o->Yvel);
      oh=h32(oh,o->Xacel);   oh=h32(oh,o->Yacel);
      oh=h32(oh,o->Fx);      oh=h32(oh,o->Fy);
      oh=h32(oh,o->Fxvel);   oh=h32(oh,o->Fyvel);
      oh=h32(oh,o->Fxacel);  oh=h32(oh,o->Fyacel);
      oh=h32(oh,o->Aitype);  oh=h32(oh,o->Aistate);  oh=h32(oh,o->Aistate_time);
      oh=h32(oh,o->Flags);   oh=h32(oh,o->grav_on);  oh=h32(oh,o->targetable_on);
      oh=h32(oh,o->Fade_dir); oh=h32(oh,o->Fade_count); oh=h32(oh,o->Fade_max);
      oh=h32(oh,o->Frame_dir);
      int tv=figures[o->otype]->tv;
      for (int i=0;i<tv;i++) oh=h32(oh,o->lvars[i]);
    }
  }
  sprintf(buf,"s tick=%ld rand=%u sync=%u state=%d lvl=%s objs=%d oh=%08x",
          tick,(unsigned)rand_on,(unsigned)make_sync(),the_game->state,lname,n,oh);
  hl_trace_line(buf);
}
