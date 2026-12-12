// Shim: Rust cannot define C-variadic functions on stable; forward the va_list.
#include <stdarg.h>
extern "C" void abuse_dprintf_v(const char *format, va_list ap);
void dprintf(const char *format, ...)
{
  va_list ap;
  va_start(ap, format);
  abuse_dprintf_v(format, ap);
  va_end(ap);
}
