// Trampolines for loader2.c: new/delete of C++ classes (allocation and constructor stay in C++).
// Each one is a single expression; the logic is in src/ports/loader2.rs.
#include "specs.hpp"
#include "image.hpp"
#include "fonts.hpp"

extern "C" spec_directory *abuse_loader2_new_spec_directory(bFILE *fp) { return new spec_directory(fp); }
extern "C" void abuse_loader2_delete_spec_directory(spec_directory *sd) { delete sd; }
extern "C" image *abuse_loader2_new_image_spec(spec_entry *e, bFILE *fp) { return new image(e, fp); }
extern "C" image *abuse_loader2_new_image_fp(bFILE *fp) { return new image(fp); }
extern "C" image *abuse_loader2_new_image_wh(short w, short h, unsigned char *page, short create) { return new image(w, h, page, create); }
extern "C" void abuse_loader2_delete_image(image *im) { delete im; }
extern "C" JCFont *abuse_loader2_new_jcfont(image *im) { return new JCFont(im); }
