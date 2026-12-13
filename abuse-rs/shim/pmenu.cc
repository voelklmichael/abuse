// pmenu.c: constructors and destructors stay in C++ (g++ emits the C1/C2 and D1/D2 aliases); they forward
// to ports/pmenu.rs. The trampolines below are the C++ `delete` (runs the destructor) and the
// `wm->push_event(new event(...))` that the Rust code cannot express itself.
#include <stddef.h>
#include "jwindow.hpp"
#include "event.hpp"
#include "pmenu.hpp"

extern "C" {
void abuse_pmenu_init(pmenu *t, int X, int Y, pmenu_item *first, image *screen, window_manager *wm);
void abuse_pmenu_dtor(pmenu *t);
void abuse_pmenu_item_init_id(pmenu_item *t, int ID, char *name, char *on_off_flag, int hotkey, pmenu_item *next);
void abuse_pmenu_item_init_sub(pmenu_item *t, char *name, psub_menu *sub, pmenu_item *next, int xpos);
void abuse_pmenu_item_dtor(pmenu_item *t);
void abuse_psub_menu_dtor(psub_menu *t);
}

pmenu::pmenu(int X, int Y, pmenu_item *first, image *screen, window_manager *wmanager)
{ abuse_pmenu_init(this, X, Y, first, screen, wmanager); }

pmenu::~pmenu() { abuse_pmenu_dtor(this); }

pmenu_item::pmenu_item(int ID, char *Name, char *on_off_flag, int Hotkey, pmenu_item *Next)
{ abuse_pmenu_item_init_id(this, ID, Name, on_off_flag, Hotkey, Next); }

pmenu_item::pmenu_item(char *Name, psub_menu *Sub, pmenu_item *Next, int xpos)
{ abuse_pmenu_item_init_sub(this, Name, Sub, Next, xpos); }

pmenu_item::~pmenu_item() { abuse_pmenu_item_dtor(this); }

psub_menu::~psub_menu() { abuse_psub_menu_dtor(this); }

extern "C" void abuse_pmenu_item_delete(pmenu_item *p) { delete p; }
extern "C" void abuse_psub_menu_delete(psub_menu *s) { delete s; }
extern "C" void abuse_pmenu_push_event(window_manager *wm, int id, void *data)
{ wm->push_event(new event(id, (char *)data)); }
