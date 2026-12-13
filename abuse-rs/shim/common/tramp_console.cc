// Trampolines for ports/console.rs: inline or virtual members and fields of jwindow, JCFont, window_manager,
// image and shell_term. Non-virtual out-of-line functions are linked directly from Rust.
// (abuse_console_screen_w/h are in tramp_chat.cc; abuse_ev_* in tramp_help.cc.)
#include <stdarg.h>
#include "console.hpp"
#include "fonts.hpp"
#include "image.hpp"

extern "C" {
int abuse_console_jwin_x1(jwindow *j) { return j->x1(); }
int abuse_console_jwin_y1(jwindow *j) { return j->y1(); }
int abuse_console_jwin_x2(jwindow *j) { return j->x2(); }
int abuse_console_jwin_y2(jwindow *j) { return j->y2(); }
int abuse_console_jwin_x(jwindow *j) { return j->x; }
int abuse_console_jwin_y(jwindow *j) { return j->y; }
void abuse_console_jwin_clear(jwindow *j) { j->clear(); }
image *abuse_console_jwin_screen(jwindow *j) { return j->screen; }
int abuse_console_wm_black(window_manager *w) { return w->black(); }
int abuse_console_font_width(JCFont *f) { return f->width(); }
int abuse_console_font_height(JCFont *f) { return f->height(); }
void abuse_console_font_put_char(JCFont *f, image *im, int x, int y, int ch) { f->put_char(im, x, y, (char)ch); }
void abuse_console_image_bar(image *im, int x1, int y1, int x2, int y2, int c) { im->bar(x1, y1, x2, y2, (unsigned char)c); }
void abuse_console_image_set_clip(image *im, int x1, int y1, int x2, int y2) { im->set_clip(x1, y1, x2, y2); }
void abuse_console_call_prompt(shell_term *t) { t->prompt(); }
void abuse_console_call_execute(shell_term *t, char *st) { t->execute(st); }
}
