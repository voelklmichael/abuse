// jwindow.c: the constructors and destructors of input_manager, window_manager and jwindow, the virtual
// destructor of ifield (its key function, so the vtable for ifield is emitted here) are defined in C++ and
// forward to ports/jwindow.rs. The C++ new/delete and the ifield trampolines are in shim/common/tramp_jwindow.cc.
#include <stddef.h>
#include "jwindow.hpp"

extern "C" {
void abuse_jwindow_ifield_dtor(ifield *f);
void abuse_jwindow_wm_ctor(window_manager *wm, image *Screen, palette *Pal, int Hi, int Med, int Low, JCFont *Font);
void abuse_jwindow_im_ctor(input_manager *im, image *Screen, window_manager *WM, ifield *First);
void abuse_jwindow_im_dtor(input_manager *im);
void abuse_jwindow_ctor(jwindow *j, int X, int Y, int L, int H, window_manager *wm, ifield *fields, char *Name);
}

ifield::~ifield() { abuse_jwindow_ifield_dtor(this); }

window_manager::window_manager(image *Screen, palette *Pal, int Hi, int Med, int Low, JCFont *Font)
{ abuse_jwindow_wm_ctor(this, Screen, Pal, Hi, Med, Low, Font); }

input_manager::input_manager(image *Screen, window_manager *WM, ifield *First)
{ abuse_jwindow_im_ctor(this, Screen, WM, First); }

input_manager::~input_manager() { abuse_jwindow_im_dtor(this); }

jwindow::jwindow(int X, int Y, int L, int H, window_manager *wm, ifield *fields, char *Name)
{ abuse_jwindow_ctor(this, X, Y, L, H, wm, fields, Name); }
