#ifdef HEADLESS
// lisp_opt.c: l_comp_init (symbol globals) and comp_optimize (if-form rewrites).
// Inputs are random and hand-picked (cond/then/else shapes that hit every rewrite branch, plus
// short and malformed ifs). Output is the printed S-expression before and after, plus whether
// the result is the same object as the input. Symbols are printed by name via identity against
// the globals, so no pointers or uninitialised bytes are observed.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "macs.hpp"
#include "lisp.hpp"
#include "lisp_gc.hpp"
#include "lisp_opt.hpp"

extern void *eq_symbol,*zero_symbol,*eq0_symbol,*not_symbol,*if_1progn,*if_2progn,*if_12progn;
void *comp_optimize(void *list);
void l_comp_init();
void lisp_init(long, long);

static void *lo_x,*lo_y,*lo_z,*lo_str;
static void *lo_atoms[12];
static void *lo_heads[8];
static const char *lo_names[16];
static void *lo_syms[16];
static int lo_nsyms;

static void lo_reg(const char *name, void *p)
{
  lo_names[lo_nsyms]=name; lo_syms[lo_nsyms]=p; lo_nsyms++;
}

static void *lo_atom()
{
  return lo_atoms[st_range(12)];
}

// random form: depth-limited; biased toward heads that trigger the rewrite branches
static void *lo_form(int d);

static void *lo_list(int n, int d, void *head)
{
  void *e[5];
  int i;
  for (i=0;i<n && i<5;i++) e[i]=(i==0 && head) ? head : lo_form(d);
  void *lst=NULL;
  for (i=(n<5?n:5)-1;i>=0;i--)
  {
    cons_cell *c=new_cons_cell();
    c->car=e[i];
    c->cdr=lst;
    lst=c;
  }
  return lst;
}

static void *lo_form(int d)
{
  unsigned k=st_range(16);
  if (d<=0 || k<6) return lo_atom();
  if (k==6) return NULL;
  if (k<=8) return lo_list(2, d-1, not_symbol);                     // (not F)
  if (k==9) return lo_list(3, d-1, eq_symbol);                      // (eq F F) with 0 atoms likely
  if (k==10) return lo_list(1+st_range(3), d-1, progn_symbol);      // (progn F...)
  if (k==11) return lo_list(1+st_range(4), d-1, if_symbol);         // (if F ...)
  if (k==12) return lo_list(1+st_range(3), d-1, lo_heads[st_range(8)]);
  return lo_list(1+st_range(4), d-1, NULL);                         // plain list
}

// top level: mostly (if C T E) with variable length, sometimes a bare form
static void *lo_top()
{
  unsigned k=st_range(8);
  if (k==0) return lo_form(3);
  if (k==1) return lo_list(1+st_range(4), 2, if_symbol);            // malformed ifs
  if (k<=3) return lo_list(3, 2, if_symbol);
  if (k<=5)
  {
    // (if (not X) T E): the not-swap branch
    void *n=lo_list(2, 2, not_symbol);
    void *t=lo_list(1+st_range(3), 2, progn_symbol);
    void *e=lo_list(1+st_range(3), 2, progn_symbol);
    void *tail=NULL;
    void *items[3]={n,t,e};
    int i;
    for (i=2;i>=0;i--)
    {
      cons_cell *c=new_cons_cell();
      c->car=items[i];
      c->cdr=tail;
      tail=c;
    }
    cons_cell *h=new_cons_cell();
    h->car=if_symbol;
    h->cdr=tail;
    return h;
  }
  return lo_list(3, 3, if_symbol);
}

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL
static int lo_item_type(void *c)
{
  return c ? *(long *)c : L_CONS_CELL;
}

static char lo_buf[1<<16];
static int lo_len;

static void lo_put(const char *s)
{
  int n=strlen(s);
  if (lo_len+n < (int)sizeof(lo_buf)-1) { memcpy(lo_buf+lo_len,s,n); lo_len+=n; lo_buf[lo_len]=0; }
}

static void lo_emit(void *x)
{
  if (!x) { lo_put("nil"); return; }
  for (int i=0;i<lo_nsyms;i++)
    if (x==lo_syms[i]) { lo_put(lo_names[i]); return; }
  if (lo_item_type(x)==L_CONS_CELL)
  {
    cons_cell *c=(cons_cell *)x;
    lo_put("(");
    lo_emit(c->car);
    void *d=c->cdr;
    while (d && lo_item_type(d)==L_CONS_CELL)
    {
      lo_put(" ");
      lo_emit(((cons_cell *)d)->car);
      d=((cons_cell *)d)->cdr;
    }
    if (d) { lo_put(" . "); lo_emit(d); }
    lo_put(")");
    return;
  }
  char t[32];
  sprintf(t,"?%d",lo_item_type(x));
  lo_put(t);
}

static void lo_reset_emit() { lo_len=0; lo_buf[0]=0; }

void lisp_uninit();
ST_TEST(lisp_opt)
{
  lisp_init(0xf000,0x400000);                 // lisp allocator (game.c does this at startup)
  l_comp_init();

  // symbol globals: non-null, and identical to the interned symbol of the same name
  struct { const char *name; void *val; } g[]={
    {"T",true_symbol},{"list",list_symbol},{"string",string_symbol},{"quote",quote_symbol},
    {"backquote",backquote_symbol},{"comma",comma_symbol},{"in",in_symbol},{"do",do_symbol},
    {"aref",aref_symbol},{":initial-contents",colon_initial_contents},{":initial-element",colon_initial_element},
    {"if-1progn",if_1progn},{"if-2progn",if_2progn},{"if-12progn",if_12progn},{"if",if_symbol},
    {"progn",progn_symbol},{"not",not_symbol},{"eq",eq_symbol},{"0",zero_symbol},{"eq0",eq0_symbol},
    {"car",car_symbol},{"cdr",cdr_symbol},{"load_warning",load_warning},{":UNDEFINED",l_undefined}};
  for (unsigned i=0;i<sizeof(g)/sizeof(g[0]);i++)
    printf("g %s nonnull=%d interned=%d\n",g[i].name,g[i].val!=NULL,
           g[i].val!=NULL && g[i].val==(void *)make_find_symbol((char *)g[i].name));
  printf("g undef.function=%d undef.value=%d\n",
         ((lisp_symbol *)l_undefined)->function==NULL,((lisp_symbol *)l_undefined)->value==NULL);

  lo_x=make_find_symbol((char *)"lo_x");
  lo_y=make_find_symbol((char *)"lo_y");
  lo_z=make_find_symbol((char *)"lo_z");
  lo_str=new_lisp_string((char *)"lo str");
  lo_reg("x",lo_x); lo_reg("y",lo_y); lo_reg("z",lo_z);
  lo_reg("T",true_symbol); lo_reg("eq",eq_symbol); lo_reg("0",zero_symbol); lo_reg("eq0",eq0_symbol);
  lo_reg("not",not_symbol); lo_reg("progn",progn_symbol); lo_reg("if",if_symbol); lo_reg("quote",quote_symbol);
  lo_reg("if-1progn",if_1progn); lo_reg("if-2progn",if_2progn); lo_reg("if-12progn",if_12progn);
  lo_atoms[0]=lo_x; lo_atoms[1]=lo_y; lo_atoms[2]=lo_z; lo_atoms[3]=lo_str;
  lo_atoms[4]=NULL; lo_atoms[5]=true_symbol; lo_atoms[6]=eq_symbol; lo_atoms[7]=zero_symbol;
  lo_atoms[8]=zero_symbol; lo_atoms[9]=eq0_symbol; lo_atoms[10]=lo_x; lo_atoms[11]=lo_y;
  lo_heads[0]=if_symbol; lo_heads[1]=not_symbol; lo_heads[2]=progn_symbol; lo_heads[3]=eq_symbol;
  lo_heads[4]=eq0_symbol; lo_heads[5]=quote_symbol; lo_heads[6]=lo_x; lo_heads[7]=NULL;

  tmp_space();
  for (int iter=0; iter<2000; iter++)
  {
    void *in=lo_top();
    lo_reset_emit();
    lo_emit(in);
    void *out=comp_optimize(in);
    printf("in %d %s\n",iter,lo_buf);
    lo_reset_emit();
    lo_emit(out);
    printf("out %d %s %s\n",iter,lo_buf,out==in?"same":"new");
  }
  perm_space();

  // fixed edge cases, printed the same way
  void *edge[]={NULL,lo_x,lo_str,NULL};
  for (int i=0;i<4;i++)
  {
    lo_reset_emit(); lo_emit(edge[i]);
    void *out=comp_optimize(edge[i]);
    printf("edge atom %d %s -> ",i,lo_buf);
    lo_reset_emit(); lo_emit(out); printf("%s %s\n",lo_buf,out==edge[i]?"same":"new");
  }
  lisp_uninit();
}
#endif
