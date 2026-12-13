// Headless oracle: one trace record per game::step() (see PLAN.md step 2.1).
// Only compiled into the headless build.  The record covers everything the
// Rust port has to reproduce: tick counter, sync checksum, RNG state, game
// state, level name and a hash of the full object list.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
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

#include "chars.hpp"
#include "lisp.hpp"

// ABUSE_HL_LEVELDUMP=<dir>: once per loaded level, write <dir>/<levelname>.txt
// listing every object (type, position, state, hp, named lvars, links to other
// objects).  Reads state only; does not touch the trace or any game state.
static void hl_level_dump(const char *dir)
{
  static level *last=NULL;
  if (!current_level || current_level==last) return;
  last=current_level;
  const char *nm=current_level->name();
  const char *base=strrchr(nm,'/'); base=base?base+1:nm;
  char path[600];
  sprintf(path,"%s/%s.txt",dir,base);
  FILE *f=fopen(path,"w");
  if (!f) return;
  fprintf(f,"level %s fg=%dx%d bg=%dx%d\n",nm,current_level->foreground_width(),
          current_level->foreground_height(),current_level->background_width(),
          current_level->background_height());
  int n=0;
  for (game_object *o=current_level->first_object();o;o=o->next) n++;
  game_object **list=(game_object **)malloc((n+1)*sizeof(game_object *));
  int i=0;
  for (game_object *o=current_level->first_object();o;o=o->next) list[i++]=o;
  for (i=0;i<n;i++)
  {
    game_object *o=list[i];
    fprintf(f,"obj %d %s x=%ld y=%ld dir=%d hp=%d state=%d ai=%d act=%d",i,object_names[o->otype],
            o->x,o->y,(int)o->direction,(int)o->hp(),(int)o->state,(int)o->aitype(),(int)o->active);
    fprintf(f," xv=%ld yv=%ld xa=%ld ya=%ld",(long)o->xvel(),(long)o->yvel(),(long)o->xacel(),(long)o->yacel());
    character_type *fg=figures[o->otype];
    for (int k=0;k<fg->tiv;k++)
      if (fg->vars[k])
        fprintf(f," %s=%ld",lstring_value(symbol_name(fg->vars[k])),o->lvars[fg->var_index[k]]);
    fprintf(f," links=");
    for (int k=0;k<o->total_objects();k++)
    {
      game_object *t=o->get_object(k);
      int idx=-1;
      for (int j=0;j<n;j++) if (list[j]==t) { idx=j; break; }
      fprintf(f,"%s%d",k?",":"",idx);
    }
    fprintf(f,"\n");
  }
  free(list);
  fclose(f);

  // tile map: one char per foreground cell.  '.' none, 'S' full block, '=' flat floor,
  // '/' slope/odd shape, '!' damaging
  sprintf(path,"%s/%s.map",dir,base);
  f=fopen(path,"w");
  if (!f) return;
  fprintf(f,"tile %dx%d size %dx%d\n",the_game->ftile_width(),the_game->ftile_height(),
          current_level->foreground_width(),current_level->foreground_height());
  for (int y=0;y<current_level->foreground_height();y++)
  {
    for (int x=0;x<current_level->foreground_width();x++)
    {
      foretile *t=the_game->get_fg(current_level->get_fg(x,y));
      char c='.';
      if (t->points && t->points->tot)
      {
        int mnx=255,mxx=0,mny=255,mxy=0;
        for (int k=0;k<t->points->tot;k++)
        {
          int px=t->points->data[k*2],py=t->points->data[k*2+1];
          if (px<mnx) mnx=px; if (px>mxx) mxx=px; if (py<mny) mny=py; if (py>mxy) mxy=py;
        }
        int w=the_game->ftile_width(),h=the_game->ftile_height();
        long area2=0;                                                // shoelace, twice the area
        for (int k=0;k<t->points->tot;k++)
        {
          int k2=(k+1)%t->points->tot;
          area2+=(long)t->points->data[k*2]*t->points->data[k2*2+1]-(long)t->points->data[k2*2]*t->points->data[k*2+1];
        }
        if (area2<0) area2=-area2;
        if (mnx<=0 && mxx>=w-1 && mny<=0 && mxy>=h-1 && area2>=2*w*h*85/100) c='S';   // full block
        else if (t->ylevel!=255) c='=';                             // flat floor part way down
        else c='/';                                                 // slope / odd shape
      }
      if (t->damage) c='!';
      fputc(c,f);
    }
    fputc('\n',f);
  }
  fclose(f);
}

// ABUSE_HL_MAXSAVE=<dir>: once per loaded level, give the local player every
// weapon at 999 ammo and write a full savegame <dir>/<levelname>.spe.  Start
// from it with "-f <path>" (a savegame is an ordinary level file).
static void hl_max_save(const char *dir)
{
  static level *last=NULL;
  if (!current_level || current_level==last || !player_list || !player_list->focus) return;
  last=current_level;
  for (view *v=player_list;v;v=v->next)
    for (int i=0;i<total_weapons;i++) { v->weapons[i]=999; v->last_weapons[i]=-2; }
  const char *nm=current_level->name();
  const char *base=strrchr(nm,'/'); base=base?base+1:nm;
  char path[600];
  sprintf(path,"%s/max-%s",dir,base);
  current_level->save(path,1);
}

void hl_trace_step()
{
  static int dump=getenv("ABUSE_HL_OBJDUMP")!=NULL;
  static const char *ldump=getenv("ABUSE_HL_LEVELDUMP");
  static const char *msave=getenv("ABUSE_HL_MAXSAVE");
  if (ldump) hl_level_dump(ldump);
  if (msave) hl_max_save(msave);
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

  if (hl_live_active())
  {
    // status for a closed-loop driver: player, view offset, nearby objects
    static char st[16384];
    int len=sprintf(st,"S tick=%ld state=%d lvl=%s",tick,the_game->state,lname);
    if (current_level && player_list && player_list->focus)
    {
      game_object *p=player_list->focus;
      long vx=player_list->xoff(), vy=player_list->yoff();
      len+=sprintf(st+len," px=%ld py=%ld hp=%d dir=%d vx=%ld vy=%ld",p->x,p->y,(int)p->hp(),(int)p->direction,vx,vy);
      len+=sprintf(st+len," w=");
      for (int i=0;i<total_weapons;i++) len+=sprintf(st+len,"%s%ld",i?",":"",player_list->weapons[i]);
      // level exits, wherever they are: the driver's goal
      for (game_object *o=current_level->first_object();o && len<15000;o=o->next)
        if (!strncmp(object_names[o->otype],"NEXT_LEVEL",10))
          len+=sprintf(st+len," !%s,%ld,%ld",object_names[o->otype],o->x,o->y);
      int shown=0;
      for (game_object *o=current_level->first_object();o && shown<60 && len<15000;o=o->next)
      {
        if (o==p) continue;
        if (o->x<p->x-260 || o->x>p->x+260 || o->y<p->y-160 || o->y>p->y+160) continue;
        len+=sprintf(st+len," |%s,%ld,%ld,%d,%d,%d,%d",object_names[o->otype],o->x,o->y,(int)o->hp(),o->hurtable(),(int)o->aistate(),(int)o->state);
        shown++;
      }
    }
    hl_live_sync(st);
    int wx,wy;
    if (hl_live_warp(&wx,&wy) && player_list && player_list->focus)
    { player_list->focus->x=wx; player_list->focus->y=wy; }
  }
}
