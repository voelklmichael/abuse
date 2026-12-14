/* dprintf(const char *format, ...) of dprint.hpp (C++ linkage: _Z7dprintfPKcz). C has no way to write a C++
   mangled name, so the asm label gives the symbol the C++ name the Rust side links to. Rust cannot define a
   C-variadic function on stable, so the va_list goes to the Rust abuse_dprintf_v. */
#include <stdarg.h>

void abuse_dprintf_v(const char *format, va_list ap);

void abuse_dprintf_mangled(const char *format, ...) __asm__("_Z7dprintfPKcz");
void abuse_dprintf_mangled(const char *format, ...)
{
  va_list ap;
  va_start(ap, format);
  abuse_dprintf_v(format, ap);
  va_end(ap);
}
