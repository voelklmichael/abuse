// Trampolines for the virtual calls lisp.c makes (stat_man->push/update/pop, bFILE::file_size).
#include "macs.hpp"
#include "status.hpp"
#include "specs.hpp"

extern "C" void abuse_lisp_stat_push(status_manager *s, char *name, visual_object *show) { s->push(name,show); }
extern "C" void abuse_lisp_stat_update(status_manager *s, int percentage) { s->update(percentage); }
extern "C" void abuse_lisp_stat_pop(status_manager *s) { s->pop(); }
