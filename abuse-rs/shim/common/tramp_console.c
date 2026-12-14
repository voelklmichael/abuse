/* console::printf(const char *format, ...) (C++ member, _ZN7console6printfEPKcz): variadic, so it stays in
   C (Rust cannot define C-variadic functions on stable). Forwards the va_list to the Rust abuse_console_printf_v. */
#include <stdarg.h>

struct console;
void abuse_console_printf_v(struct console *c, const char *format, va_list ap);

void abuse_console_printf_mangled(struct console *this, const char *format, ...) __asm__("_ZN7console6printfEPKcz");
void abuse_console_printf_mangled(struct console *this, const char *format, ...)
{
  va_list ap;
  va_start(ap, format);
  abuse_console_printf_v(this, format, ap);
  va_end(ap);
}
