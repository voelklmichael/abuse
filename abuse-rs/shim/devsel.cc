// devsel.c: the ctor, the vtable and the two virtuals (handle_inside_event, scroll_event) stay in C++;
// the logic is in ports/devsel.rs. The functions below are one-line forwards for inline C++ members.
#include "devsel.hpp"
#include "cache.hpp"
#include "game.hpp"
#include "chars.hpp"
#include "seq.hpp"
#include "items.hpp"
#include "timage.hpp"
#include "event.hpp"
#include "objects.hpp"

extern "C" void abuse_devsel_ctor(tile_picker *t, int spec_type, int scale, int scroll_h, int wid);
extern "C" void abuse_devsel_handle_inside_event(tile_picker *t, event *ev, image *screen, window_manager *wm, input_manager *inm);
extern "C" void abuse_devsel_scroll_event(tile_picker *t, int newx, image *screen, window_manager *wm);

tile_picker::tile_picker(int X, int Y, int ID, int spec_type, window_manager *wm,
			 int Scale, int scroll_h, int Wid, ifield *Next)
     : scroller(X,Y,ID,2,2,1,0,Next)
{ abuse_devsel_ctor(this, spec_type, Scale, scroll_h, Wid); }

void tile_picker::handle_inside_event(event &ev, image *screen, window_manager *wm, input_manager *inm)
{ abuse_devsel_handle_inside_event(this, &ev, screen, wm, inm); }

void tile_picker::scroll_event(int newx, image *screen, window_manager *wm)
{ abuse_devsel_scroll_event(this, newx, screen, wm); }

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
