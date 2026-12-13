// Forwarders: the ctor, the global `sbar` (its dynamic initialiser runs the ctor, as in statbar.c) and
// the methods of status_bar stay in C++; the logic is in ports/statbar.rs.
#include "sbar.hpp"

extern "C" {
void abuse_statbar_ctor(status_bar *s);
void abuse_statbar_load(status_bar *s);
void abuse_statbar_redraw(status_bar *s, image *screen);
void abuse_statbar_step(status_bar *s);
void abuse_statbar_draw_health(status_bar *s, image *screen, int amount);
void abuse_statbar_draw_ammo(status_bar *s, image *screen, int weapon_num, int amount, int light);
void abuse_statbar_draw_update(status_bar *s);
void abuse_statbar_area(status_bar *s, int *x1, int *y1, int *x2, int *y2);
void abuse_statbar_draw_num(status_bar *s, image *screen, int x, int y, int num, int *offset);
int abuse_statbar_mouse_in_area(status_bar *s);
}

status_bar sbar;

status_bar::status_bar() { abuse_statbar_ctor(this); }
void status_bar::load() { abuse_statbar_load(this); }
void status_bar::redraw(image *screen) { abuse_statbar_redraw(this, screen); }
void status_bar::step() { abuse_statbar_step(this); }
void status_bar::draw_health(image *screen, int amount) { abuse_statbar_draw_health(this, screen, amount); }
void status_bar::draw_ammo(image *screen, int weapon_num, int amount, int light) { abuse_statbar_draw_ammo(this, screen, weapon_num, amount, light); }
void status_bar::draw_update() { abuse_statbar_draw_update(this); }
void status_bar::area(int &x1, int &y1, int &x2, int &y2) { abuse_statbar_area(this, &x1, &y1, &x2, &y2); }
void status_bar::draw_num(image *screen, int x, int y, int num, int *offset) { abuse_statbar_draw_num(this, screen, x, y, num, offset); }
int status_bar::mouse_in_area() { return abuse_statbar_mouse_in_area(this); }
