// C++ shim for chat.c: the constructor stays in C++ (it initialises the console base class with
// symbol_str("CHAT")); the body is abuse_chat_console_init in ports/chat.rs.
#include "chat.hpp"

extern char *symbol_str(char *name);
extern "C" void abuse_chat_console_init(console *c);

chat_console::chat_console(window_manager *WM, JCFont *font, int width, int height) :
  console(WM,font,width,height<4 ? 4 : height,symbol_str("CHAT"))
{
  abuse_chat_console_init(this);
}
