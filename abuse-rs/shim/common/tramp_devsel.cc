#include "devsel.hpp"
#include "cache.hpp"
#include "game.hpp"
#include "chars.hpp"
#include "seq.hpp"
#include "items.hpp"
#include "timage.hpp"
#include "event.hpp"
#include "objects.hpp"
// Trampolines for the virtual calls that ports/devsel.rs makes (dynamic dispatch stays in C++).
#include "devsel.hpp"

extern "C" void abuse_devsel_vset_x(void *o, int x, image *screen, window_manager *wm) { ((scroller *)o)->set_x(x,screen,wm); }
extern "C" void abuse_devsel_vscroll_event(void *o, int newx, image *screen, window_manager *wm) { ((tile_picker *)o)->scroll_event(newx,screen,wm); }

// ---- accessors for inline C++ members and the C++ objects devsel.c needs ----
extern "C" foretile *abuse_devsel_get_fg(int i) { return the_game->get_fg(i); }
extern "C" backtile *abuse_devsel_get_bg(int i) { return the_game->get_bg(i); }
extern "C" trans_image *abuse_devsel_char_forward(int i) { return figures[i]->get_sequence(stopped)->get_figure(0)->forward; }
extern "C" int abuse_devsel_wm_black(window_manager *wm) { return wm->black(); }
extern "C" int abuse_devsel_wm_bright(window_manager *wm) { return wm->bright_color(); }
extern "C" image *abuse_devsel_new_image(short w, short h) { return new image(w,h); }
extern "C" void abuse_devsel_delete_image(image *im) { delete im; }
extern "C" int abuse_devsel_ev_type(event *e) { return e->type; }
extern "C" int abuse_devsel_ev_x(event *e) { return e->mouse_move.x; }
extern "C" int abuse_devsel_ev_y(event *e) { return e->mouse_move.y; }
