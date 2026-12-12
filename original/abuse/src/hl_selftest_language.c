// language.c (port language): lang_string() for missing symbols. Only names that are not lisp symbols are used
// (the chat group initialises lisp: then ":UNDEFINED" exists with value NULL and DEFINEDP(NULL) is true, so
// lang_string crashes in the C++ too -- a latent C++ bug, not exercised here).
#include <string.h>
#include "hl_selftest.hpp"

char *lang_string(char *symbol);

ST_TEST(language)
{
  static const char *fixed[]={"gamma_msg","","no_such_symbol"};
  for (unsigned i=0;i<sizeof(fixed)/sizeof(fixed[0]);i++)
  {
    char b[64];
    strcpy(b,fixed[i]);
    char *r=lang_string(b);
    st_bytes("language.fixed",r,strlen(r));
  }
  for (int k=0;k<300;k++)
  {
    char b[40];
    int n=1+st_range(20);
    strcpy(b,"zz_");     // avoid lisp symbols: a non-string symbol value would be read as a string (C++ does too)
    for (int i=0;i<n;i++) b[3+i]='a'+st_range(26);
    b[3+n]=0;
    char *r=lang_string(b);
    st_bytes("language.rand",r,strlen(r));
    st_out("language.ptr_ok",r!=NULL);
  }
}
