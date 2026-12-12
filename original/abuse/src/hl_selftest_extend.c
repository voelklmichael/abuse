// extend.c (simple_object): ctor, add/remove light and object (dedupe, growth, KNOWN flag side
// effect, known byte of lights), set_morph_status, clean_up (frees lists, clears view focus).
// Observes object state and list contents as pool indices (never raw pointers).
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include "hl_selftest.hpp"
#include "extend.hpp"
#include "view.hpp"
#include "objects.hpp"
#include "light.hpp"

#define NL 6
#define NO 6
#define NV 2
#define NM 3

static light_source *lp[NL];
static game_object *op[NO];
static view *vp[NV];
static morph_char *mp[NM];   // never dereferenced: distinct values only

static int lidx(light_source *l)
{
  for (int i=0;i<NL;i++) if (lp[i]==l) return i;
  return l==NULL ? -1 : 50;
}
static int oidx(game_object *o)
{
  for (int i=0;i<NO;i++) if (op[i]==o) return i;
  return o==NULL ? -1 : 50;
}
static int midx(morph_char *m)
{
  for (int i=0;i<NM;i++) if (mp[i]==m) return i;
  return m==NULL ? -1 : 50;
}

static void show(const char *tag, simple_object *s)
{
  printf("%s tl=%d to=%d fl=%d mc=%d ctl=%d fd=%d fc=%d fm=%d fr=%d grav=%d tgt=%d",
         tag, s->tlights, s->tobjs, s->Flags, midx(s->mc), s->Controller ? 1 : 0,
         s->Fade_dir, s->Fade_count, s->Fade_max, s->Frame_dir, s->grav_on, s->targetable_on);
  printf(" L[");
  for (int i=0;i<s->tlights;i++) printf("%d,", lidx(s->lights[i]));
  printf("] O[");
  for (int i=0;i<s->tobjs;i++) printf("%d,", oidx(s->objs[i]));
  printf("] kn=");
  for (int i=0;i<NL;i++) printf("%d", lp[i]->known);
  printf(" of=");
  for (int i=0;i<NO;i++) printf("%02x,", op[i]->Flags);
  printf(" vf=");
  for (int i=0;i<NV;i++) printf("%d", vp[i]->focus==NULL ? 0 : oidx(vp[i]->focus));
  printf("\n");
}

static void show_ctor(simple_object *s)
{
  printf("ctor x=%ld y=%ld lx=%ld ly=%ld dir=%d act=%d ot=%u st=%d cf=%d\n",
         (long)s->x, (long)s->y, (long)s->last_x, (long)s->last_y, s->direction, s->active,
         (unsigned)s->otype, (int)s->state, (int)s->current_frame);
  printf("ctor fx=%u,%u,%u,%u,%u,%u ai=%u,%u,%u xv=%ld,%ld,%ld,%ld hp=%u,%u,%u\n",
         s->Fx, s->Fy, s->Fxvel, s->Fyvel, s->Fxacel, s->Fyacel, s->Aitype,
         (unsigned)s->Aistate, (unsigned)s->Aistate_time,
         (long)s->Xvel, (long)s->Yvel, (long)s->Xacel, (long)s->Yacel,
         (unsigned)s->Hp, (unsigned)s->Mp, (unsigned)s->Fmp);
  printf("ctor fd=%d fc=%u fm=%u fl=%u grav=%u tgt=%u fr=%d tobj=%u tl=%u ctl=%d mc=%d\n",
         s->Fade_dir, s->Fade_count, s->Fade_max, s->Flags, s->grav_on, s->targetable_on,
         s->Frame_dir, s->tobjs, s->tlights, s->Controller ? 1 : 0, s->mc ? 1 : 0);
}

ST_TEST(extend)
{
  st_seed(0x5eed0e1d);
  for (int i=0;i<NL;i++) lp[i]=(light_source *)calloc(1, sizeof(light_source));
  for (int i=0;i<NO;i++) op[i]=(game_object *)calloc(1, sizeof(game_object));
  for (int i=0;i<NV;i++) vp[i]=(view *)calloc(1, sizeof(view));
  for (int i=0;i<NM;i++) mp[i]=(morph_char *)(intptr_t)(0x1000 + 16*i);

  // default constructor, observed on a fresh object (link is never observed)
  {
    simple_object *c = new simple_object();
    show_ctor(c);
    show("ctor0", c);
    delete c;
  }

  for (int ep=0; ep<400; ep++)
  {
    simple_object *s = new simple_object();
    int nops = 1 + st_range(40);
    for (int k=0;k<nops;k++)
    {
      switch (st_range(9))
      {
        case 0: s->add_light(st_range(12)==0 ? NULL : lp[st_range(NL)]); show("addl", s); break;
        case 1: s->remove_light(st_range(12)==0 ? NULL : lp[st_range(NL)]); show("reml", s); break;
        case 2: s->add_object(st_range(12)==0 ? NULL : op[st_range(NO)]); show("addo", s); break;
        case 3: s->remove_object(st_range(12)==0 ? NULL : op[st_range(NO)]); show("remo", s); break;
        case 4: s->set_morph_status(st_range(4)==0 ? NULL : mp[st_range(NM)]); show("morph", s); break;
        case 5: s->set_controller(st_range(3)==0 ? NULL : vp[st_range(NV)]); show("ctl", s); break;
        case 6: op[st_range(NO)]->set_flags((uint8_t)st_rand()); show("flags", s); break;
        case 7: vp[st_range(NV)]->focus = op[st_range(NO)]; show("focus", s); break;
        default: s->add_object(op[st_range(NO)]); s->add_light(lp[st_range(NL)]); show("both", s); break;
      }
    }
    // every episode ends with clean_up, which frees the lists (never used afterwards) and
    // clears the controller's focus. Leaking the lists (no clean_up) corrupts the jmalloc heap
    // for later groups (the full selftest then dies with "jfree : bad pointer" in the C++ build too).
    s->clean_up();
    printf("clean ep=%d vf=%d,%d\n", ep, vp[0]->focus==NULL, vp[1]->focus==NULL);
    delete s;
  }
}
