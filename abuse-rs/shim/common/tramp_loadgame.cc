// Trampolines for the C++ operations that ports/loadgame.rs performs: new/delete of objects whose classes stay in C++,
// virtual calls (bFILE::open_failure, the delete of bFILE/image) and inline members (jwindow frame, image size, game keymap).
#include "gui.hpp"
#include "image.hpp"
#include "specs.hpp"
#include "jwindow.hpp"
#include "game.hpp"
#include "cache.hpp"

extern "C" {
void *abuse_loadgame_new_ico_button(int x, int y, int id, int up, int down, int upa, int downa)
{ return new ico_button(x,y,id,up,down,upa,downa,NULL); }
void abuse_loadgame_ico_set_next(void *a, void *b) { ((ico_button *)a)->next=(ifield *)b; }
int abuse_loadgame_open_failure(bFILE *f) { return f->open_failure(); }
void abuse_loadgame_delete_bfile(bFILE *f) { delete f; }
image *abuse_loadgame_new_image(short w, short h) { return new image(w,h); }
image *abuse_loadgame_new_image_spec(spec_entry *se, bFILE *fp) { return new image(se,fp); }
void abuse_loadgame_delete_image(image *im) { delete im; }
int abuse_loadgame_img_width(image *im) { return im->width(); }
int abuse_loadgame_img_height(image *im) { return im->height(); }
void abuse_loadgame_reset_keymap(game *g) { g->reset_keymap(); }
int abuse_loadgame_win_x(jwindow *j) { return j->x; }
int abuse_loadgame_win_y(jwindow *j) { return j->y; }
int abuse_loadgame_win_l(jwindow *j) { return j->l; }
int abuse_loadgame_win_x1(jwindow *j) { return j->x1(); }
int abuse_loadgame_win_y1(jwindow *j) { return j->y1(); }
image *abuse_loadgame_win_screen(jwindow *j) { return j->screen; }
void abuse_loadgame_win_clear(jwindow *j) { j->clear(); }
}
