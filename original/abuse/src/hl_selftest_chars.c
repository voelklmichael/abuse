#ifdef HEADLESS
// chars.c: character_type (ctor from a lisp description, add_state, add_var, add_sequence,
// get_sequence, cache_in, isa_var_name, check_sizes, dtor), l_obj_get/set/print, flinch_state,
// chk_sizes, the name tables, total_weapons / weapon_types.
// Each iteration builds a random lisp description (abilities, funs, flags, range, draw_range, states,
// fields, vars; not logo, which loads an image) in perm space and constructs a character_type from it.
// Object variables are always a dense prefix 0..m-1 (isa_var_name reads vars[0..tiv-1] and would
// dereference a NULL gap, which the C++ does too). The C++ error paths (lbreak, exit) are not
// driven: lbreak waits for input. Observed: scalar fields, abil[], fun_table[] non-NULL, which
// sequence each state resolves to, var indices, return values, and the l_obj accessors on a fake
// game_object (raw storage). Pointers are never printed.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "chars.hpp"
#include "lisp.hpp"
#include "objects.hpp"
#include "ability.hpp"

void lisp_init(long, long);
void lisp_uninit();
void *l_obj_get(long number);
void l_obj_set(long number, void *arg);
void l_obj_print(long number);
void chk_sizes();
void set_dprinter(void (*stat_fun)(char *));
extern void (*dprint_fun)(char *);

// dprintf (used by l_obj_print) goes to the selftest's capture so its text is compared like the rest
static void ch_capture(char *s) { st_bytes("chars.dprint",s,strlen(s)); }

#define CH_ITERS 60
#define CH_VARS 8
#define CH_STATE_SYMS 4        // st_s0..st_s3 are fixed to numbers 11..14 (no auto-assignment in the ctor)

static void *ch_var_sym[CH_VARS];
static void *ch_state_sym[CH_STATE_SYMS];
static void *ch_subs[32];

static void *ch_cons(void *a, void *d)
{
  cons_cell *c=new_cons_cell();
  c->car=a;
  c->cdr=d;
  return c;
}

static void *ch_list(void **items, int n)
{
  void *l=NULL;
  for (int i=n-1;i>=0;i--) l=ch_cons(items[i],l);
  return l;
}

static void *ch_sym(const char *s) { return make_find_symbol((char *)s); }
static void *ch_num(long v) { return new_lisp_number(v); }

// (states "name" (sym nil) ...): the expression of each state is nil, so each sequence is empty
static void *ch_states_entry(void **subs, int k)
{
  return ch_cons(ch_sym("states"), ch_cons(new_lisp_string((char *)"st_states"), ch_list(subs,k)));
}

static void *ch_random_args(void)
{
  void *items[16];
  int n=0, k=0;
  if (st_range(4)!=0)
  {
    for (int a=0;a<TOTAL_ABILITIES;a++)
      if (st_range(2)) { long v=(long)st_range(201)-100; ch_subs[k++]=ch_cons(ch_sym(ability_names[a]), ch_cons(ch_num(v),NULL)); }
    items[n++]=ch_cons(ch_sym("abilities"), ch_list(ch_subs,k));
  }
  k=0;
  if (st_range(2)!=0)
  {
    for (int f=0;f<TOTAL_OFUNS;f++)
      if (st_range(3)==0) ch_subs[k++]=ch_cons(ch_sym(ofun_names[f]), ch_cons(ch_num(1),NULL));
    items[n++]=ch_cons(ch_sym("funs"), ch_list(ch_subs,k));
  }
  k=0;
  if (st_range(2)!=0)
  {
    for (int f=0;f<TOTAL_CFLAGS;f++)
      if (st_range(2)) { long v=st_range(3)?1:0; ch_subs[k++]=ch_cons(ch_sym(cflag_names[f]), ch_cons(ch_num(v),NULL)); }
    items[n++]=ch_cons(ch_sym("flags"), ch_list(ch_subs,k));
  }
  if (st_range(2)!=0)
  {
    long x=(long)st_range(400)-200, y=(long)st_range(400)-200;
    items[n++]=ch_cons(ch_sym("range"), ch_cons(ch_num(x), ch_cons(ch_num(y),NULL)));
  }
  if (st_range(2)!=0)
  {
    long x=(long)st_range(400)-200, y=(long)st_range(400)-200;
    items[n++]=ch_cons(ch_sym("draw_range"), ch_cons(ch_num(x), ch_cons(ch_num(y),NULL)));
  }
  // states: stopped is required by the ctor; the other states are optional
  k=0;
  ch_subs[k++]=ch_cons(ch_sym("stopped"), ch_cons(NULL,NULL));
  if (st_range(2)) ch_subs[k++]=ch_cons(ch_sym("dead"), ch_cons(NULL,NULL));
  if (st_range(2)) ch_subs[k++]=ch_cons(ch_sym("running"), ch_cons(NULL,NULL));
  for (int i=0;i<CH_STATE_SYMS;i++)
    if (st_range(2)) ch_subs[k++]=ch_cons(ch_state_sym[i], ch_cons(NULL,NULL));
  items[n++]=ch_states_entry(ch_subs,k);
  // vars: a dense prefix of the object variables (see the header comment)
  if (st_range(2)!=0)
  {
    int m=(int)st_range(CH_VARS+1);
    k=0;
    for (int v=0;v<m;v++) ch_subs[k++]=ch_var_sym[v];
    items[n++]=ch_cons(ch_sym("vars"), ch_list(ch_subs,k));
  }
  // fields: real names from the object variable table, with a fake descriptive name
  if (st_range(3)==0)
  {
    k=0;
    for (int d=0;d<3;d++)
    {
      char fake[16];
      int o=(int)st_range(TOTAL_OBJECT_VARS);
      sprintf(fake,"fk_%d",d);
      ch_subs[k++]=ch_cons(new_lisp_string(object_descriptions[o].name), ch_cons(new_lisp_string(fake),NULL));
    }
    items[n++]=ch_cons(ch_sym("fields"), ch_list(ch_subs,k));
  }
  return ch_list(items,n);
}

// only stopped and one object variable: used for the sparse add_var test
static void *ch_minimal_args(void)
{
  ch_subs[0]=ch_cons(ch_sym("stopped"), ch_cons(NULL,NULL));
  void *items[1];
  items[0]=ch_states_entry(ch_subs,1);
  return ch_list(items,1);
}

static int ch_seq_index(character_type *o, void *p)
{
  for (int j=0;j<o->ts;j++)
    if (o->seq[j]==p) return j;
  return 999;
}

static void ch_observe(character_type *o)
{
  st_out("ch.ts",o->ts);
  st_out("ch.tv",o->tv);
  st_out("ch.tiv",o->tiv);
  st_out("ch.cflags",o->cflags);
  st_out("ch.total_fields",(unsigned long)(unsigned)o->total_fields);
  st_out("ch.logo",(unsigned long)(unsigned)o->logo);
  st_out("ch.morph_mask",(unsigned long)(unsigned)o->morph_mask);
  st_out("ch.morph_power",(unsigned long)(unsigned)o->morph_power);
  st_out("ch.rangex",(unsigned long)(unsigned)o->rangex);
  st_out("ch.rangey",(unsigned long)(unsigned)o->rangey);
  st_out("ch.draw_rangex",(unsigned long)(unsigned)o->draw_rangex);
  st_out("ch.draw_rangey",(unsigned long)(unsigned)o->draw_rangey);
  for (int a=0;a<TOTAL_ABILITIES;a++)
    st_out("ch.abil",(unsigned long)(unsigned)o->abil[a]);
  for (int f=0;f<TOTAL_OFUNS;f++)
    st_out("ch.fun_set",o->fun_table[f]!=NULL);
  for (int s=0;s<o->ts;s++)
    st_out("ch.seq_set",o->seq[s]!=NULL);
  for (int s=0;s<o->ts;s++)
    st_out("ch.get_sequence",(unsigned long)ch_seq_index(o,o->get_sequence((character_state)s)));
  for (int v=0;v<o->tiv;v++)
    if (o->vars[v]) st_out("ch.var_index",(unsigned long)(unsigned)o->var_index[v]);
  for (int v=0;v<CH_VARS;v++)
  {
    char nm[16];
    sprintf(nm,"st_var%d",v);
    st_out("ch.isa_var",(unsigned long)(unsigned)o->isa_var_name(nm));
  }
  st_out("ch.isa_bogus",(unsigned long)(unsigned)o->isa_var_name((char *)"no_such_var"));
  for (int k=0;k<TOTAL_OBJECT_VARS;k+=5)
    st_out("ch.isa_desc",(unsigned long)(unsigned)o->isa_var_name(object_descriptions[k].name));
}

ST_TEST(chars)
{
  static long lv[32];
  static long gstore[(sizeof(game_object)+sizeof(long)-1)/sizeof(long)];
  static character_type *fig[1];

  lisp_init(0x100000L,0x100000L);
  int sp=current_space;
  character_type **saved_fig=figures;
  game_object *saved_cur=current_object;
  int saved_total=total_objects;

  // pure parts: flinch_state, name tables
  for (int s=0;s<=MAX_STATE+1;s++)
    st_out("chars.flinch_state",(unsigned long)(unsigned)flinch_state(s));
  for (int i=0;i<MAX_STATE;i++) st_bytes("chars.state_name",state_names[i],strlen(state_names[i])+1);
  for (int i=0;i<TOTAL_CFLAGS;i++) st_bytes("chars.cflag_name",cflag_names[i],strlen(cflag_names[i])+1);
  for (int i=0;i<TOTAL_OFUNS;i++) st_bytes("chars.ofun_name",ofun_names[i],strlen(ofun_names[i])+1);

  // lisp symbols: state numbers fixed in advance; object variables are symbols whose values are var numbers
  set_symbol_number(ch_sym("dead"),0);
  set_symbol_number(ch_sym("stopped"),2);
  set_symbol_number(ch_sym("running"),10);
  for (int i=0;i<CH_STATE_SYMS;i++)
  {
    char nm[16];
    sprintf(nm,"st_s%d",i);
    ch_state_sym[i]=ch_sym(nm);
    set_symbol_number(ch_state_sym[i],11+i);
  }
  for (int v=0;v<CH_VARS;v++)
  {
    char nm[16];
    sprintf(nm,"st_var%d",v);
    ch_var_sym[v]=ch_sym(nm);
    set_symbol_value(ch_var_sym[v],new_lisp_object_var((short)v));
  }
  void *name=ch_sym("st_chars_obj");
  void (*saved_dprint)(char *)=dprint_fun;
  set_dprinter(ch_capture);

  // fake game_object: only otype and lvars are touched (through l_obj_get/set/print)
  memset(gstore,0,sizeof(gstore));
  game_object *go=(game_object *)gstore;
  go->otype=0;
  go->lvars=lv;
  fig[0]=NULL;
  figures=fig;

  for (int it=0;it<CH_ITERS;it++)
  {
    current_space=PERM_SPACE;
    void *args=ch_random_args();
    current_space=sp;
    character_type *o=new character_type(args,name);
    st_out("chars.iter_weapons",(unsigned long)(unsigned)total_weapons);
    ch_observe(o);

    // cache_in: first call walks the sequences, second returns at once
    st_out("ch.cache_in",(unsigned long)(unsigned)o->cache_in());
    st_out("ch.cache_in_again",(unsigned long)(unsigned)o->cache_in());
    st_out("ch.cached_bit",(unsigned long)((o->cflags>>8)&1));

    // add_state: a fresh symbol is auto-numbered (>= ts), a predefined one only if its slot is free
    char an[24];
    sprintf(an,"st_auto%d",it);
    st_out("ch.add_state_auto",(unsigned long)(unsigned)o->add_state(ch_sym(an)));
    {
      void *pre[2+CH_STATE_SYMS];
      pre[0]=ch_sym("dead");
      pre[1]=ch_sym("running");
      for (int i=0;i<CH_STATE_SYMS;i++) pre[2+i]=ch_state_sym[i];
      void *sym=pre[st_range(2+CH_STATE_SYMS)];
      int num=lnumber_value(symbol_value(sym));
      if (!(num<o->ts && o->seq[num]!=NULL))
        st_out("ch.add_state_pre",(unsigned long)(unsigned)o->add_state(sym));
    }

    // add_sequence: replaces a state's sequence (the old one is deleted by the C++ code)
    if (o->ts>0)
    {
      int s=(int)st_range(o->ts);
      sequence *ns=new sequence((char *)"st_seq",NULL,NULL);
      o->add_sequence((character_state)s,ns);
      st_out("ch.add_sequence",o->get_sequence((character_state)s)==ns);
    }

    // object accessors on the fake game object (variable numbers that exist)
    fig[0]=o;
    current_object=go;
    for (int i=0;i<32;i++) lv[i]=(long)st_range(2000)-1000;
    for (int v=0;v<o->tiv;v++)
      if (o->vars[v])
      {
        st_out("ch.l_obj_get",(unsigned long)(unsigned)lnumber_value(l_obj_get(v)));
        l_obj_set(v,ch_num((long)st_range(1000)));
        st_out("ch.l_obj_get_set",(unsigned long)(unsigned)lnumber_value(l_obj_get(v)));
        l_obj_print(v);
      }
    st_out("ch.lvars_sum",(unsigned long)(unsigned)(lv[0]+lv[1]+lv[2]+lv[3]));

    // chk_sizes walks figures[0..total_objects-1]
    total_objects=1;
    chk_sizes();
    total_objects=saved_total;
    current_object=saved_cur;

    // sparse var list: var 3 first (creates a gap), then var 1 fills it, then var 0 (no isa_var_name here)
    if (it%8==0)
    {
      void *mo=new character_type(ch_minimal_args(),name);
      character_type *p=(character_type *)mo;
      p->add_var(ch_var_sym[3],name);
      p->add_var(ch_var_sym[1],name);
      p->add_var(ch_var_sym[0],name);
      st_out("ch.sparse_tv",(unsigned long)(unsigned)p->tv);
      st_out("ch.sparse_tiv",(unsigned long)(unsigned)p->tiv);
      for (int v=0;v<p->tiv;v++)
        st_out("ch.sparse_var_index",p->vars[v]?(unsigned long)(unsigned)p->var_index[v]:999UL);
      delete p;
    }

    delete o;
  }

  st_out("chars.total_weapons",(unsigned long)(unsigned)total_weapons);
  for (int k=0;k<total_weapons;k++)
    st_out("chars.weapon_type",(unsigned long)(unsigned)weapon_types[k]);

  figures=saved_fig;
  current_object=saved_cur;
  total_objects=saved_total;
  current_space=sp;
  set_dprinter(saved_dprint);
  st_out("chars.done",1);
  lisp_uninit();
}
#endif
