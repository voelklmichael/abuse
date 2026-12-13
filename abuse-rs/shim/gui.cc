// Forwarders: the ctors, the dtor of ico_switch_button, the methods of ico_button and ico_switch_button
// (ico_button::area is the key function, so the vtables are emitted here) stay in C++; the logic is in
// ports/gui.rs. The ports' ifield mirror and virtual calls go through shim/common/tramp_gui.cc.
#include "gui.hpp"

extern "C" {
void abuse_gui_ico_button_ctor(ico_button *b, int X, int Y, int ID, int Up, int down, int upa, int downa, ifield *Next, int act_id, char *help_key);
void abuse_gui_ico_button_set_act_id(ico_button *b, int id);
void abuse_gui_ico_button_area(ico_button *b, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
void abuse_gui_ico_button_draw(ico_button *b, int active, image *screen, window_manager *wm);
void abuse_gui_ico_button_handle_event(ico_button *b, event *ev, image *screen, window_manager *wm, input_manager *im);
void abuse_gui_ico_switch_ctor(ico_switch_button *b, int X, int Y, int ID, int start_on, ifield *butts, ifield *Next);
void abuse_gui_ico_switch_dtor(ico_switch_button *b);
void abuse_gui_ico_switch_area(ico_switch_button *b, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
ifield *abuse_gui_ico_switch_unlink(ico_switch_button *b, int id);
void abuse_gui_ico_switch_handle_event(ico_switch_button *b, event *ev, image *screen, window_manager *wm, input_manager *im);
}

void ico_button::set_act_id(int id) { abuse_gui_ico_button_set_act_id(this, id); }
void ico_button::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm) { abuse_gui_ico_button_area(this, &x1, &y1, &x2, &y2, wm); }
void ico_button::draw(int active, image *screen, window_manager *wm) { abuse_gui_ico_button_draw(this, active, screen, wm); }
void ico_button::handle_event(event &ev, image *screen, window_manager *wm, input_manager *im) { abuse_gui_ico_button_handle_event(this, &ev, screen, wm, im); }
ico_button::ico_button(int X, int Y, int ID, int Up, int down, int upa, int downa, ifield *Next, int act_id, char *help_key)
{ abuse_gui_ico_button_ctor(this, X, Y, ID, Up, down, upa, downa, Next, act_id, help_key); }

ico_switch_button::ico_switch_button(int X, int Y, int ID, int start_on, ifield *butts, ifield *Next)
{ abuse_gui_ico_switch_ctor(this, X, Y, ID, start_on, butts, Next); }
void ico_switch_button::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm) { abuse_gui_ico_switch_area(this, &x1, &y1, &x2, &y2, wm); }
ifield *ico_switch_button::unlink(int id) { return abuse_gui_ico_switch_unlink(this, id); }
void ico_switch_button::handle_event(event &ev, image *screen, window_manager *wm, input_manager *im) { abuse_gui_ico_switch_handle_event(this, &ev, screen, wm, im); }
ico_switch_button::~ico_switch_button() { abuse_gui_ico_switch_dtor(this); }
