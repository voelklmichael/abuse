// chat.c (port chat): constructor body, clear, put_all, draw_user on a real chat_console (no window: redraw is a no-op).
#define protected public
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include "hl_selftest.hpp"
#include "chat.hpp"
#include "image.hpp"
#include "fonts.hpp"

// the constructor reads symbol_str("CHAT"): define that lisp string here (symbol_str otherwise loads game data)
void lisp_init(long, long);
void *eval(void *prog);
void *compile(char *&s);

ST_TEST(chat)
{
  lisp_init(0xf000L,0x30000L);
  char prog[]="(setq CHAT \"CHAT\")\n";
  char *cs=prog;
  eval(compile(cs));
  for (int round=0;round<60;round++)
  {
    int tl=1+st_range(4),th=1+st_range(4);
    image *letters=new image(32*tl-1,8*th-1,NULL,1);
    JCFont *f=new JCFont(letters);
    int w=1+st_range(50),h=st_range(12);     // h<4 is clamped to 4 by the constructor
    chat_console *c=new chat_console(NULL,f,w,h);
    st_out("chat.w",c->w); st_out("chat.h",c->h);
    st_out("chat.cx",c->cx); st_out("chat.cy",c->cy);
    st_out("chat.lastx",c->lastx); st_out("chat.lasty",c->lasty);
    st_bytes("chat.ctor_screen",c->screen,c->w*c->h);
    for (int k=0;k<40;k++)
    {
      char s[200];
      int op=st_range(3);
      int n=st_range(w+1);         // strings never longer than a line (the C++ has no bounds check)
      for (int i=0;i<n;i++) s[i]=32+st_range(95);
      s[n]=0;
      if (op==0) c->put_all(s);
      else if (op==1) c->draw_user(s);
      else c->clear();
      st_out("chat.op",op);
      st_out("chat.cx",c->cx); st_out("chat.cy",c->cy);
      st_bytes("chat.screen",c->screen,c->w*c->h);
    }
  }
}
