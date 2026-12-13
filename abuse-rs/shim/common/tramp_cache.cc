// C++ side of the Rust boundary for cache.c (PLAN 3.2): new/delete of C++ classes that stay in C++,
// virtual calls (bFILE::open_failure, status_manager) and the l_ptr_stack that p_ref pushes.
#include "cache.hpp"
#include "status.hpp"
#include "lisp_gc.hpp"

extern "C" {
bFILE *abuse_cache_new_jfile(char *name, char *mode) { return new jFILE(name, mode); }
void abuse_cache_delete_bfile(bFILE *f) { delete f; }
int abuse_cache_open_failure(bFILE *f) { return f->open_failure(); }
spec_directory *abuse_cache_new_sd(bFILE *fp) { return new spec_directory(fp); }
void abuse_cache_delete_sd(spec_directory *sd) { delete sd; }
void *abuse_cache_new_figure(bFILE *fp, int type) { return new figure(fp, type); }
void abuse_cache_delete_figure(figure *f) { delete f; }
void *abuse_cache_new_backtile(bFILE *fp) { return new backtile(fp); }
void abuse_cache_delete_backtile(backtile *b) { delete b; }
void *abuse_cache_new_foretile(bFILE *fp) { return new foretile(fp); }
void abuse_cache_delete_foretile(foretile *f) { delete f; }
void *abuse_cache_new_image(bFILE *fp) { return new image(fp); }
void abuse_cache_delete_image(image *im) { delete im; }
void *abuse_cache_new_part(bFILE *fp) { return new part_frame(fp); }
void abuse_cache_delete_part(part_frame *p) { delete p; }
void *abuse_cache_new_ctint(bFILE *fp) { return new char_tint(fp); }
void abuse_cache_delete_ctint(char_tint *c) { delete c; }
void *abuse_cache_new_sfx(char *fn) { return new sound_effect(fn); }
void abuse_cache_delete_sfx(sound_effect *s) { delete s; }
void *abuse_cache_new_crced(char *fn) { return new crced_file(fn); }
void abuse_cache_delete_crced(crced_file *c) { delete c; }
void abuse_cache_stat_push(char *msg) { stat_man->push(msg, NULL); }
void abuse_cache_stat_update(int pct) { stat_man->update(pct); }
void abuse_cache_stat_pop() { stat_man->pop(); }
void abuse_cache_push_ref(void **r) { l_ptr_stack.push(r); }
void abuse_cache_pop_ref() { l_ptr_stack.pop(1); }
}
