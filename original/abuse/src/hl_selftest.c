#ifdef HEADLESS
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "hl_selftest.hpp"

static unsigned st_state=1;
void st_seed(unsigned s) { st_state=s*2654435761u+12345; }
unsigned st_rand()
{
  st_state=st_state*1664525u+1013904223u;
  unsigned x=st_state;
  x^=x>>15; x*=2246822519u; x^=x>>13;      // scramble: LCG low bits are weak
  return x;
}
unsigned st_range(unsigned n) { return n ? st_rand()%n : 0; }

void st_out(const char *test, unsigned long v) { printf("%s: %08lx\n",test,v&0xffffffffUL); }
void st_bytes(const char *test, const void *p, unsigned n)
{
  unsigned h=2166136261u;
  const unsigned char *c=(const unsigned char *)p;
  for (unsigned i=0;i<n;i++) { h^=c[i]; h*=16777619u; }
  printf("%s: n=%u h=%08x\n",test,n,h);
}

struct st_entry { const char *name; void (*fn)(); };
static st_entry st_tests[256];
static int st_count=0;
void st_register(const char *name, void (*fn)())
{
  if (st_count<256) { st_tests[st_count].name=name; st_tests[st_count].fn=fn; st_count++; }
}

void hl_selftest_run(int argc, char **argv)
{
  int want_any=0;
  for (int i=1;i<argc;i++)           // names follow -selftest
    if (!strcmp(argv[i],"-selftest")) { want_any=i+1; break; }
  // sort by name so the order is independent of static-initialiser order
  for (int i=0;i<st_count;i++) for (int j=i+1;j<st_count;j++)
    if (strcmp(st_tests[j].name,st_tests[i].name)<0) { st_entry t=st_tests[i]; st_tests[i]=st_tests[j]; st_tests[j]=t; }
  for (int t=0;t<st_count;t++)
  {
    int run=1;
    if (want_any && want_any<argc && argv[want_any][0]!='-')
    {
      run=0;
      for (int i=want_any;i<argc && argv[i][0]!='-';i++) if (!strcmp(argv[i],st_tests[t].name)) run=1;
    }
    if (!run) continue;
    printf("== %s\n",st_tests[t].name);
    fflush(stdout);
    st_seed(1);
    st_tests[t].fn();
    fflush(stdout);
  }
  printf("== done (%d groups)\n",st_count);
  fflush(stdout);
  _exit(0);
}
#endif
