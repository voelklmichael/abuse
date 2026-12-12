// username.c (port username): get_username() returns the headless name in the oracle build.
#include <string.h>
#include "hl_selftest.hpp"

char *get_username();

ST_TEST(username)
{
  for (int i=0;i<4;i++)
  {
    char *n=get_username();
    st_bytes("username.str",n,strlen(n));
    st_out("username.len",strlen(n));
    st_out("username.ptr_same",n==get_username());
  }
}
