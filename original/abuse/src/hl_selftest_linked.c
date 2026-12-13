#ifdef HEADLESS
// linked_list / linked_node
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "linked.hpp"

namespace {
struct tnode : public linked_node
{
  int id, k1, k2;
  tnode(int i, int a, int b) : id(i), k1(a), k2(b) { }
  virtual int compare(void *n1, int field)
  {
    tnode *o=(tnode *)n1;
    int a=field==1 ? k1 : k2, b=field==1 ? o->k1 : o->k2;
    return a>b ? 1 : (a<b ? -1 : 0);
  }
};

unsigned long fnv(unsigned long h, unsigned long v) { return (h^v)*16777619UL; }

// observe: count, first/current ids, forward and backward ring walk, node_number/get_node
unsigned long observe(linked_list &l, const char *tag)
{
  unsigned long h=2166136261UL;
  int n=l.number_nodes();
  h=fnv(h,n);
  tnode *f=(tnode *)l.first();
  h=fnv(h,f ? f->id : 0xffff);
  tnode *c=(tnode *)l.current();
  h=fnv(h,c ? c->id : 0xffff);
  if (f)
  {
    tnode *p=f; int steps=0;
    do { h=fnv(h,p->id+1000); p=(tnode *)p->next(); steps++; } while (p!=f && steps<200);
    h=fnv(h,steps);
    p=f; steps=0;
    do { h=fnv(h,p->id+2000); p=(tnode *)p->last(); steps++; } while (p!=f && steps<200);
    h=fnv(h,steps);
    h=fnv(h,((tnode *)l.last())->id);
    for (int x=1;x<=n && x<=200;x++)
    {
      tnode *g=(tnode *)l.get_node(x);
      h=fnv(h,g->id+3000);
      h=fnv(h,l.node_number(g));
    }
  }
  st_out(tag,h);
  return h;
}
}

ST_TEST(linked)
{
  for (int round=0;round<400;round++)
  {
    linked_list *l=new linked_list();
    st_out("ctor_empty_n",l->number_nodes());
    tnode *pool[64]; bool in[64]; int nid=0;
    int krange=(round%3)==0 ? 4 : ((round%3)==1 ? 50 : 1000000);
    int ops=20+st_range(60);
    for (int o=0;o<ops;o++)
    {
      int op=st_range(12);
      int inl=0; for (int i=0;i<nid;i++) if (in[i]) inl++;
      if (op<=5 && nid<64)
      {
        int k1=(int)st_range(2*krange+1)-krange, k2=(int)st_range(2*krange+1)-krange;
        if (st_range(20)==0) { k1=0x7fffffff; k2=(int)0x80000000; }
        tnode *t=new tnode(nid,k1,k2);
        pool[nid]=t; in[nid]=true; nid++;
        if (op==0) l->add_front(t);
        else if (op==1) l->add_end(t);
        else { if (st_range(3)==0) l->set_sort_field(1+st_range(2)); l->insert(t); }
      }
      else if (op<=8 && inl>0)
      {
        int pick=st_range(inl), idx=-1;
        for (int i=0;i<nid;i++) if (in[i] && pick--==0) { idx=i; break; }
        int r=l->unlink(pool[idx]);
        st_out("unlink",r);
        in[idx]=false;
        delete pool[idx];
      }
      else if (op==9 && inl>0)
      {
        int pick=st_range(inl), idx=-1;
        for (int i=0;i<nid;i++) if (in[i] && pick--==0) { idx=i; break; }
        st_out("node_number",l->node_number(pool[idx]));
        int x=1+st_range(l->number_nodes());
        st_out("get_node",((tnode *)l->get_node(x))->id);
        l->set_current(pool[idx]);
        l->go_next(); st_out("go_next",((tnode *)l->current())->id);
        l->go_last(); l->go_last(); st_out("go_last",((tnode *)l->current())->id);
        l->go_end(); st_out("go_end",((tnode *)l->current())->id);
        l->go_first(); st_out("go_first",((tnode *)l->current())->id);
      }
      else if (op==10 && inl>0)
      {
        // unlink a node that is first or last specifically
        int want=st_range(2);
        tnode *t=(tnode *)(want ? l->first() : l->last());
        int id=t->id;
        st_out("unlink_fl",l->unlink(t));
        in[id]=false; delete t;
      }
      else if (op==11)
      {
        // unlink of a node not in the list (a fresh, never linked node whose
        // next/last are NULL is never dereferenced: unlink only follows list nodes)
        tnode *t=new tnode(999,0,0);
        st_out("unlink_absent",l->unlink(t));
        delete t;
      }
      observe(*l,"state");
    }
    // delete list: remaining nodes freed by destructor; unlinked ones already deleted
    delete l;
  }

  // constructor with an existing chain / ring
  for (int round=0;round<300;round++)
  {
    int n=1+st_range(12);
    tnode *ns[12];
    for (int i=0;i<n;i++) ns[i]=new tnode(i,st_range(10),st_range(10));
    int mode=st_range(3);   // 0: NULL-terminated chain, 1: closed ring, 2: single self-ring
    if (mode==2) n=1;
    for (int i=0;i<n;i++)
    {
      ns[i]->set_next(i+1<n ? ns[i+1] : (mode ? ns[0] : NULL));
      ns[i]->set_last(i>0 ? ns[i-1] : (mode ? ns[n-1] : NULL));
    }
    for (int i=n;i<12 && mode==2;i++) delete ns[i];
    for (int i=n;i<12 && mode!=2;i++) ; // all used
    linked_list *l=new linked_list(ns[0]);
    observe(*l,"ctor_ring");
    if (st_range(2)) { tnode *t=new tnode(100,5,5); l->insert(t); observe(*l,"ctor_insert"); }
    if (st_range(2)) { tnode *t=new tnode(101,5,5); l->add_front(t); observe(*l,"ctor_front"); }
    delete l;
  }
  { linked_list *l=new linked_list(NULL); st_out("ctor_null_n",l->number_nodes()); st_out("ctor_null_first",l->first()==NULL); st_out("ctor_null_cur",l->current()==NULL); delete l; }
  // unlink on empty list
  { linked_list l; tnode t(1,1,1); st_out("unlink_empty",l.unlink(&t)); }
  // sort-field behaviour: insert order with set_sort_field(2) then (1)
  for (int round=0;round<100;round++)
  {
    linked_list *l=new linked_list();
    int f=1+st_range(2); l->set_sort_field(f);
    for (int i=0;i<30;i++) l->insert(new tnode(i,st_range(8),st_range(8)));
    observe(*l,"sorted");
    delete l;
  }
}
#endif
