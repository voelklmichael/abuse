// C++ shim for console.c: the constructors, the destructor, the variadic console::printf and the shell_term
// virtuals prompt/execute (they fill the shell_term vtable) stay in C++; the bodies are in ports/console.rs.
#include <stdarg.h>
#include "console.hpp"

extern "C" {
void abuse_console_init(console *c, window_manager *WM, JCFont *font, int width, int height, char *Name);
void abuse_console_dtor(console *c);
void abuse_console_printf_v(console *c, const char *format, va_list ap);
void abuse_shell_term_init(shell_term *t);
void abuse_shell_term_prompt(shell_term *t);
void abuse_shell_term_execute(shell_term *t, char *st);
}

console::console(window_manager *WM, JCFont *font, int width, int height, char *Name)
{ abuse_console_init(this, WM, font, width, height, Name); }

console::~console() { abuse_console_dtor(this); }

void console::printf(const char *format, ...)
{
  va_list ap;
  va_start(ap, format);
  abuse_console_printf_v(this, format, ap);
  va_end(ap);
}

shell_term::shell_term(window_manager *WM, JCFont *font, int width, int height, char *Name) :
  console(WM,font,width,height,Name)
{ abuse_shell_term_init(this); }

void shell_term::prompt() { abuse_shell_term_prompt(this); }

void shell_term::execute(char *st) { abuse_shell_term_execute(this, st); }
