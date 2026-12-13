// Trampolines for ports/menu.rs: new/delete of objects whose classes stay in C++ (image, time_marker, ico_button,
// ico_switch_button, info_field, input_manager, net_configuration), inline members of window_manager, JCFont,
// image, game and net_configuration, and the one inline push. Each one is the C++ expression of menu.c, nothing more.
#include "gui.hpp"
#include "input.hpp"
#include "image.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"
#include "timing.hpp"
#include "game.hpp"
#include "netcfg.hpp"
#include "event.hpp"
#include "id.hpp"

extern "C" {
void *abuse_menu_new_image(short w, short h) { return new image(w,h); }
void abuse_menu_delete_image(image *im) { delete im; }
void *abuse_menu_new_time_marker() { return new time_marker; }
void abuse_menu_delete_time_marker(time_marker *t) { delete t; }
void abuse_menu_set_mouse_shape(image *im, int x, int y) { eh->set_mouse_shape(im,x,y); }
int abuse_menu_font_height(JCFont *f) { return f->height(); }
int abuse_menu_font_width(JCFont *f) { return f->width(); }
int abuse_menu_event_waiting() { return eh->event_waiting(); }
void abuse_menu_push_quit() { eh->push_event(new event(ID_QUIT,NULL)); }
void *abuse_menu_new_ico_button(int x, int y, int id, int up, int down, int upa, int downa, ifield *next, int act, char *key)
{ return new ico_button(x,y,id,up,down,upa,downa,next,act,key); }
void *abuse_menu_new_ico_button_def(int x, int y, int id, int up, int down, int upa, int downa, ifield *next)
{ return new ico_button(x,y,id,up,down,upa,downa,next); }
void *abuse_menu_new_ico_switch(int x, int y, int id, int start_on, ifield *butts, ifield *next)
{ return new ico_switch_button(x,y,id,start_on,butts,next); }
void *abuse_menu_new_info_field(int x, int y, int id, char *text, ifield *next)
{ return new info_field(x,y,id,text,next); }
void *abuse_menu_new_input_manager(image *screen, window_manager *wm, ifield *list) { return new input_manager(screen,wm,list); }
void abuse_menu_delete_input_manager(input_manager *inm) { delete inm; }
void *abuse_menu_new_net_config() { return new net_configuration; }
void abuse_menu_delete_net_config(net_configuration *c) { delete c; }
int abuse_menu_net_state(net_configuration *c) { return c->state; }
void abuse_menu_reset_keymap() { the_game->reset_keymap(); }
int abuse_menu_game_state() { return the_game->state; }
}
