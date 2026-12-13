#ifdef HEADLESS
// collide.c (port collide): add_collide() and collide_patch::copy(). add_collide is called only by
// itself in the game, so this test is its only exerciser. Random rectangles on small and large grids
// hit the enclosed, covering, partial-overlap and disjoint branches. Observed: the patch list after
// every insertion (rect, count, touched objects as indices into a fixed table, list order) and the
// result of copy(). check_collisions() needs live game objects and figures; the oracle covers it.
#include <stdio.h>
#include "hl_selftest.hpp"

class game_object;                        // opaque here: only pointer identity is used
class collide_patch
{
  public :
  long total,x1,y1,x2,y2;
  game_object **touch;
  collide_patch *next;
  collide_patch *copy(collide_patch *Next);
} ;
void add_collide(collide_patch *&first, long x1, long y1, long x2, long y2, game_object *who);

#define NOBJ 16
static char obj_mem[NOBJ];                // game_object* are only compared, never dereferenced

static game_object *obj(int i) { return (game_object *)&obj_mem[i]; }
static int obj_index(game_object *g)
{
  for (int i=0;i<NOBJ;i++) if (g==obj(i)) return i;
  return -1;
}

static void dump_patch(const char *tag, collide_patch *p)
{
  printf("%s [%ld %ld %ld %ld] n=%ld touch:", tag, p->x1, p->y1, p->x2, p->y2, p->total);
  for (long t=0;t<p->total;t++) printf(" %d", obj_index(p->touch[t]));
  printf("\n");
}

static void dump_list(const char *tag, collide_patch *first)
{
  int n=0;
  for (collide_patch *p=first;p && n<64;p=p->next,n++) dump_patch(tag,p);
  printf("%s count=%d\n",tag,n);
}

// random rectangle inside [0,span) (valid: x1<=x2, y1<=y2)
static void rect(long span, long *x1, long *y1, long *x2, long *y2)
{
  long a=st_range(span), b=st_range(span), c=st_range(span), d=st_range(span);
  *x1 = a<b ? a : b; *x2 = a<b ? b : a;
  *y1 = c<d ? c : d; *y2 = c<d ? d : c;
  if (st_range(4)==0) { *x2 = *x1 + st_range(3); *y2 = *y1 + st_range(3); }   // small patches
}

ST_TEST(collide)
{
  for (int round=0;round<300;round++)
  {
    st_seed(7000+round);
    long span = (round%3==0) ? 200 : (round%3==1) ? 24 : 8;
    int nops = 1+st_range(round%5==0 ? 14 : 8);
    collide_patch *first=NULL;
    for (int op=0;op<nops;op++)
    {
      long x1,y1,x2,y2;
      rect(span,&x1,&y1,&x2,&y2);
      add_collide(first,x1,y1,x2,y2,obj(op));
      printf("add %d (%ld %ld %ld %ld):\n",op,x1,y1,x2,y2);
      dump_list("list",first);
    }
    // copy(): each patch copied onto either NULL or the list head (touch arrays are copied, not shared)
    int k=0;
    for (collide_patch *p=first;p && k<64;p=p->next,k++)
    {
      collide_patch *c=p->copy(st_range(2) ? first : NULL);
      dump_patch("copy",c);
      printf("copy next=%s\n", c->next ? "list" : "null");
    }
    st_out("round",round);
  }
}
#endif
