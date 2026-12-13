// input.c: the constructors, the destructor of button_box and the virtual methods stay in C++ (the vtables of
// button, button_box, text_field and info_field are emitted here, as in input.o, because these are their key
// functions); each one forwards to ports/input.rs. Non-virtual methods are exported from Rust directly.
#include "input.hpp"

extern "C" {
void abuse_input_button_ctor_text(button *b, int X, int Y, int ID, char *Text, ifield *Next);
void abuse_input_button_ctor_vis(button *b, int X, int Y, int ID, image *vis, ifield *Next);
void abuse_input_button_ctor_pressed(button *b, int X, int Y, int ID, image *Depressed, image *Pressed, image *active, ifield *Next);
void abuse_input_button_area(button *b, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
void abuse_input_button_draw_first(button *b, image *screen, window_manager *wm);
void abuse_input_button_draw(button *b, int active, image *screen, window_manager *wm);
void abuse_input_button_handle_event(button *b, event *ev, image *screen, window_manager *wm, input_manager *im);
void abuse_input_button_remap(button *b, filter *f);
void abuse_input_button_box_ctor(button_box *b, int X, int Y, int ID, int MaxDown, button *Buttons, ifield *Next);
void abuse_input_button_box_dtor(button_box *b);
void abuse_input_button_box_remap(button_box *b, filter *f);
void abuse_input_button_box_area(button_box *b, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
void abuse_input_button_box_draw_first(button_box *b, image *screen, window_manager *wm);
void abuse_input_button_box_draw(button_box *b, int active, image *screen, window_manager *wm);
void abuse_input_button_box_handle_event(button_box *b, event *ev, image *screen, window_manager *wm, input_manager *im);
char *abuse_input_button_box_read(button_box *b);
ifield *abuse_input_button_box_find(button_box *b, int search_id);
void abuse_input_text_field_ctor_text(text_field *t, int X, int Y, int ID, char *Prompt, char *Format, char *Data, ifield *Next);
void abuse_input_text_field_ctor_num(text_field *t, int X, int Y, int ID, char *Prompt, char *Format, double Data, ifield *Next);
void abuse_input_text_field_area(text_field *t, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
void abuse_input_text_field_draw_first(text_field *t, image *screen, window_manager *wm);
void abuse_input_text_field_draw(text_field *t, int active, image *screen, window_manager *wm);
void abuse_input_text_field_handle_event(text_field *t, event *ev, image *screen, window_manager *wm, input_manager *im);
char *abuse_input_text_field_read(text_field *t);
void abuse_input_info_field_ctor(info_field *t, int X, int Y, int ID, char *info, ifield *Next);
void abuse_input_info_field_area(info_field *t, int *x1, int *y1, int *x2, int *y2, window_manager *wm);
void abuse_input_info_field_draw_first(info_field *t, image *screen, window_manager *wm);
}

// button
button::button(int X, int Y, int ID, char *Text, ifield *Next) { abuse_input_button_ctor_text(this, X, Y, ID, Text, Next); }
button::button(int X, int Y, int ID, image *vis, ifield *Next) { abuse_input_button_ctor_vis(this, X, Y, ID, vis, Next); }
button::button(int X, int Y, int ID, image *Depressed, image *Pressed, image *active, ifield *Next)
{ abuse_input_button_ctor_pressed(this, X, Y, ID, Depressed, Pressed, active, Next); }
void button::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm) { abuse_input_button_area(this, &x1, &y1, &x2, &y2, wm); }
void button::draw_first(image *screen, window_manager *wm) { abuse_input_button_draw_first(this, screen, wm); }
void button::draw(int active, image *screen, window_manager *wm) { abuse_input_button_draw(this, active, screen, wm); }
void button::handle_event(event &ev, image *screen, window_manager *wm, input_manager *im) { abuse_input_button_handle_event(this, &ev, screen, wm, im); }
void button::remap(filter *f) { abuse_input_button_remap(this, f); }

// button_box
button_box::button_box(int X, int Y, int ID, int MaxDown, button *Buttons, ifield *Next)
{ abuse_input_button_box_ctor(this, X, Y, ID, MaxDown, Buttons, Next); }
button_box::~button_box() { abuse_input_button_box_dtor(this); }
void button_box::remap(filter *f) { abuse_input_button_box_remap(this, f); }
void button_box::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm) { abuse_input_button_box_area(this, &x1, &y1, &x2, &y2, wm); }
void button_box::draw_first(image *screen, window_manager *wm) { abuse_input_button_box_draw_first(this, screen, wm); }
void button_box::draw(int active, image *screen, window_manager *wm) { abuse_input_button_box_draw(this, active, screen, wm); }
void button_box::handle_event(event &ev, image *screen, window_manager *wm, input_manager *im) { abuse_input_button_box_handle_event(this, &ev, screen, wm, im); }
char *button_box::read() { return abuse_input_button_box_read(this); }
ifield *button_box::find(int search_id) { return abuse_input_button_box_find(this, search_id); }

// text_field
text_field::text_field(int X, int Y, int ID, char *Prompt, char *Format, char *Data, ifield *Next)
{ abuse_input_text_field_ctor_text(this, X, Y, ID, Prompt, Format, Data, Next); }
text_field::text_field(int X, int Y, int ID, char *Prompt, char *Format, double Data, ifield *Next)
{ abuse_input_text_field_ctor_num(this, X, Y, ID, Prompt, Format, Data, Next); }
void text_field::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm) { abuse_input_text_field_area(this, &x1, &y1, &x2, &y2, wm); }
void text_field::draw_first(image *screen, window_manager *wm) { abuse_input_text_field_draw_first(this, screen, wm); }
void text_field::draw(int active, image *screen, window_manager *wm) { abuse_input_text_field_draw(this, active, screen, wm); }
void text_field::handle_event(event &ev, image *screen, window_manager *wm, input_manager *im) { abuse_input_text_field_handle_event(this, &ev, screen, wm, im); }
char *text_field::read() { return abuse_input_text_field_read(this); }

// info_field
info_field::info_field(int X, int Y, int ID, char *info, ifield *Next) { abuse_input_info_field_ctor(this, X, Y, ID, info, Next); }
void info_field::area(int &x1, int &y1, int &x2, int &y2, window_manager *wm) { abuse_input_info_field_area(this, &x1, &y1, &x2, &y2, wm); }
void info_field::draw_first(image *screen, window_manager *wm) { abuse_input_info_field_draw_first(this, screen, wm); }
