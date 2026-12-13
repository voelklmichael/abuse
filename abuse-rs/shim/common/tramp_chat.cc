// Trampolines for the inline console::screen_w()/screen_h() (console.hpp), called from ports/chat.rs.
#include "console.hpp"

extern "C" int abuse_console_screen_w(console *c) { return c->screen_w(); }
extern "C" int abuse_console_screen_h(console *c) { return c->screen_h(); }
