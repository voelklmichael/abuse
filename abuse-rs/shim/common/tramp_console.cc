// Trampolines for ports/console.rs: the virtual members shell_term::prompt and shell_term::execute.
// The other accessors moved to Rust (PLAN 4.5); these two go when the vtables move (PLAN 4.5 vtable phase).
#include "console.hpp"

extern "C" {
void abuse_console_call_prompt(shell_term *t) { t->prompt(); }
void abuse_console_call_execute(shell_term *t, char *st) { t->execute(st); }
}
