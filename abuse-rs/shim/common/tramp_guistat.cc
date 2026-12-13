// Trampolines for ports/guistat.rs: inline or virtual members of window_manager, jwindow, JCFont and
// visual_object. Non-virtual out-of-line functions (frame_*, new_window, close_window, flush_screen,
// image::bar, JCFont::put_string, time_marker) are linked directly from Rust. No logic here.
#include "guistat.hpp"
#include "fonts.hpp"
#include "image.hpp"
#include "visobj.hpp"

extern "C" {
JCFont *abuse_guistat_wm_font(window_manager *wm) { return wm->font(); }
int abuse_guistat_wm_bright(window_manager *wm) { return wm->bright_color(); }
int abuse_guistat_wm_dark(window_manager *wm) { return wm->dark_color(); }
int abuse_guistat_wm_black(window_manager *wm) { return wm->black(); }

int abuse_guistat_win_x1(jwindow *j) { return j->x1(); }
int abuse_guistat_win_x2(jwindow *j) { return j->x2(); }
int abuse_guistat_win_y1(jwindow *j) { return j->y1(); }
int abuse_guistat_win_y2(jwindow *j) { return j->y2(); }
int abuse_guistat_win_x(jwindow *j) { return j->x; }
int abuse_guistat_win_y(jwindow *j) { return j->y; }
image *abuse_guistat_win_screen(jwindow *j) { return j->screen; }

int abuse_guistat_show_width(visual_object *v, window_manager *wm) { return v->width(wm); }
int abuse_guistat_show_height(visual_object *v, window_manager *wm) { return v->height(wm); }
void abuse_guistat_show_draw(visual_object *v, image *screen, int x, int y, window_manager *wm, filter *f)
{ v->draw(screen, x, y, wm, f); }
}
