#ifdef HEADLESS
// morpher (morpher.c): morph_char ctor guard logic and the frames_left()/draw() no-op paths.
// Only the early-exit branch is driven: the successful branch needs cached images/figures
// (cash.img / cash.fig), which no tree fixture can provide headless. Every generated pair has at
// least one bad character (no morph_pose sequence, or morph_mask < 0), so the C++ never enters
// the heavy path. Observed: frames_left() and that draw() does nothing. Not covered here:
// anneal table, cx/dcx/cy/dcy math, smorph_player show/draw movement.
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "chars.hpp"
#include "objects.hpp"
#include "morpher.hpp"

#define MT_TYPES 4
#define MT_SEQS 16
static char mt_dummy_seq_bytes[16];     // non-NULL sequence*; never dereferenced on this path

static int mt_has_pose(character_type *t)
{ return 9 < t->ts && t->seq[9] != NULL; }   // morph_pose == 9 in enum character_state

static int mt_good(character_type *t)
{ return mt_has_pose(t) && t->morph_mask >= 0; }

ST_TEST(morpher)
{
  character_type *tbl[MT_TYPES];
  character_type **saved = figures;
  for (int k = 0; k < MT_TYPES; k++)
  {
    tbl[k] = (character_type *)calloc(1, sizeof(character_type));
    tbl[k]->seq = (sequence **)calloc(MT_SEQS, sizeof(sequence *));
  }
  figures = tbl;

  for (int iter = 0; iter < 3000; iter++)
  {
    for (int k = 0; k < MT_TYPES; k++)
    {
      character_type *t = tbl[k];
      t->ts = (ushort)st_range(12);
      t->morph_mask = (int)st_range(5) - 2;
      for (int s = 0; s < MT_SEQS; s++)
        t->seq[s] = st_range(3) == 0 ? NULL : (sequence *)mt_dummy_seq_bytes;
    }
    int all_good = 1;
    for (int k = 0; k < MT_TYPES; k++) all_good = all_good && mt_good(tbl[k]);
    if (all_good) tbl[st_range(MT_TYPES)]->morph_mask = -1;   // make one character bad

    int otype, to_type;
    do {
      otype = (int)st_range(MT_TYPES);
      to_type = (int)st_range(MT_TYPES);
    } while (mt_good(tbl[otype]) && mt_good(tbl[to_type]));

    int anneal = st_range(2) ? -1 : (int)st_range(40);
    int frames = (int)st_range(200);

    game_object *who = (game_object *)calloc(1, sizeof(game_object));
    who->otype = (unsigned short)otype;
    who->direction = st_range(2) ? 1 : -1;
    morph_char *m = new morph_char(who, to_type, NULL, anneal, frames);

    st_out("morpher.otype", (unsigned long)otype);
    st_out("morpher.to_type", (unsigned long)to_type);
    st_out("morpher.frames_left", (unsigned long)(unsigned)m->frames_left());
    m->draw(who, NULL);                 // fleft == 0: must not touch the view or the game
    st_out("morpher.frames_left_after_draw", (unsigned long)(unsigned)m->frames_left());

    delete m;                           // virtual dtor; mor is NULL here
    free(who);
  }
  st_out("morpher.done", 1);

  figures = saved;
  for (int k = 0; k < MT_TYPES; k++)
  {
    free(tbl[k]->seq);
    free(tbl[k]);
  }
}
#endif
