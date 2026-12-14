#include <stdarg.h>
// Trampoline for ports/console.rs: the variadic console::printf (C++ varargs cannot be written in Rust). It calls
// the Rust abuse_console_printf_v. The shell_term virtuals prompt/execute are called through the vtable in Rust.
#include "console.hpp"

// variadic console::printf (C++ varargs cannot be written in Rust); calls the Rust abuse_console_printf_v
extern "C" void abuse_console_printf_v(console *c, const char *format, va_list ap);
void console::printf(const char *format, ...)
{
  va_list ap;
  va_start(ap, format);
  abuse_console_printf_v(this, format, ap);
  va_end(ap);
}
