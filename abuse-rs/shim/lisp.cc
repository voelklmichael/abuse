// lisp.c: lbreak is variadic (not expressible in stable Rust). The shim takes the va_list and
// forwards it to Rust, which does the vsprintf and the interactive loop (lisp.c:100-151).
#include <stdarg.h>
#include "macs.hpp"
#include "lisp.hpp"

extern "C" void abuse_lisp_lbreak_v(const char *format, va_list ap);

extern "C" void lbreak(const char *format, ...)
{
  va_list ap;
  va_start(ap, format);
  abuse_lisp_lbreak_v(format, ap);
  va_end(ap);
}
