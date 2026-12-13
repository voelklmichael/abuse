#ifdef HEADLESS
// ability.c: get_ability / get_ability_default / ability_names / abil_def
// Fake character types: raw zeroed storage of sizeof(character_type); only abil[] is touched.
#include <string.h>
#include "hl_selftest.hpp"
#include "chars.hpp"
#include "ability.hpp"

#define ST_NCH 8

ST_TEST(ability)
{
  st_seed(0xab11);
  for (int i=0;i<TOTAL_ABILITIES;i++)
  {
    st_out("ability_default",(unsigned)get_ability_default((ability)i));
    st_bytes("ability_name",ability_names[i],strlen(ability_names[i])+1);
  }

  static unsigned char store[ST_NCH][sizeof(character_type)];
  static character_type *fake[ST_NCH];
  for (int c=0;c<ST_NCH;c++)
  {
    memset(store[c],0,sizeof(store[c]));
    fake[c]=(character_type *)store[c];
  }

  character_type **saved=figures;
  figures=fake;
  for (int it=0;it<4000;it++)
  {
    for (int c=0;c<ST_NCH;c++)
      for (int a=0;a<TOTAL_ABILITIES;a++)
      {
        int v;
        switch (st_range(8))
        {
          case 0:  v=(int)0x80000000u; break;
          case 1:  v=0x7fffffff; break;
          case 2:  v=(int)st_range(65536)-32768; break;
          case 3:  v=-1; break;
          default: v=(int)st_rand(); break;
        }
        fake[c]->abil[a]=v;
      }
    int who=st_range(ST_NCH);
    int a=st_range(TOTAL_ABILITIES);
    st_out("get_ability",(unsigned)get_ability(who,(ability)a));
    if (it%50==0)
      for (int b=0;b<TOTAL_ABILITIES;b++)
        st_out("get_ability_row",(unsigned)get_ability(who,(ability)b));
    if (it%97==0)
      st_out("default_rand",(unsigned)get_ability_default((ability)st_range(TOTAL_ABILITIES)));
  }
  figures=saved;
}
#endif
