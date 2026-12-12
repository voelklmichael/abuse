#ifdef HEADLESS
// sequence (seq.c): list/string ctor, cache registration ids, dtor, cache_in, size.
// Observes total, registered ids (per element), cache_in/size results. Names come from a small
// pool so rm_dups dedupe is exercised and the cache stays bounded. No figure files exist in the
// tree, so nothing is ever loaded: size() is always 0 here (its loop body is not observable).
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "lisp.hpp"
#include "seq.hpp"
#include "specs.hpp"

struct seq_view { int total; int *seq; };   // layout of sequence (no vptr)

static char sq_names[6][32];
static const char *sq_files[2]={"seqtest_a.spe","seqtest_b.spe"};

static void *sq_strs[6];        // lisp strings, created once (lisp space is small and never freed)
static void *sq_pairs[2][6];    // (filename . name) pairs handled by reg_object's cons path

static void *sq_elem(int mode)
{
  int k=st_range(6);
  if (mode==0 || (mode==2 && st_range(2)==0)) return sq_strs[k];
  return sq_pairs[st_range(2)][k];
}

static void *sq_list(int n, int mode)
{
  cons_cell *head=NULL, *tail=NULL;
  for (int i=0;i<n;i++)
  {
    cons_cell *c=new_cons_cell();
    c->car=sq_elem(mode);
    c->cdr=NULL;
    if (!head) head=c; else tail->cdr=c;
    tail=c;
  }
  return head;
}

static void sq_make_spe(const char *path, int n)
{
  spec_directory sd;
  for (int i=0;i<n;i++) sd.add_by_hand(new spec_entry(SPEC_CHARACTER2,sq_names[i],NULL,8,0));
  sd.calc_offsets();
  jFILE *fp=sd.write((char *)path);
  unsigned char b[8]={1,2,3,4,5,6,7,8};
  for (int i=0;i<n;i++) fp->write(b,8);
  delete fp;
  sd.total=0; sd.entries=NULL;   // entries leaked, as in hl_selftest_specs.c
}

void lisp_uninit();
ST_TEST(seq)
{
  lisp_init(0xf000,0x400000);                 // lisp allocator (game.c does this at startup)
  for (int k=0;k<6;k++)
  {
    sprintf(sq_names[k],"seqtest_art%d",k);
    sq_strs[k]=new_lisp_string(sq_names[k]);
    for (int f=0;f<2;f++)
    {
      cons_cell *c=new_cons_cell();
      c->car=new_lisp_string((char *)sq_files[f]);
      c->cdr=sq_strs[k];
      sq_pairs[f][k]=c;
    }
  }
  sq_make_spe(sq_files[0],6);      // reg() needs a real spec directory with character items
  sq_make_spe(sq_files[1],6);
  for (int iter=0; iter<2500; iter++)
  {
    int kind=st_range(8);
    void *list;
    char *fn=(char *)sq_files[st_range(2)];
    if (kind==0) list=NULL;                                   // empty list: total 0
    else if (kind==1) list=sq_strs[st_range(6)];              // single string
    else if (kind==2) list=sq_list(1,0);                      // one-element list of strings
    else if (kind==3) list=sq_list(1,1);                      // one-element list of pairs
    else if (kind<=5) list=sq_list(1+st_range(10),0);         // strings
    else if (kind==6) list=sq_list(1+st_range(10),1);         // pairs
    else list=sq_list(1+st_range(10),2);                      // mixed

    st_out("seq.kind",kind);
    {
      sequence s(fn,list,NULL);
      struct seq_view *v=(struct seq_view *)&s;
      st_out("seq.total",(unsigned long)(unsigned)v->total);
      st_out("seq.length",(unsigned long)(unsigned)s.length());
      for (int i=0;i<v->total;i++) st_out("seq.id",(unsigned long)(unsigned)v->seq[i]);
      st_out("seq.cache_in",(unsigned long)(unsigned)s.cache_in());
      st_out("seq.size",(unsigned long)(unsigned)s.size());
    }   // dtor -> jfree(seq)
  }
  st_out("seq.done",1);
  lisp_uninit();   // free lisp spaces so later groups can lisp_init again
}
#endif
