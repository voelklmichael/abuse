//! imlib/include/mouse.hpp: class JCMouse (no virtuals; members private in C++). Layout from mouse.o:
//! here 0, but 4, sp 8, screen 12, lx 16, ly 20, lbut 24, mx 28, my 32, cx 36, cy 40; sizeof 44.
use super::image::image;
use super::sprite::sprite;

#[repr(C)]
pub struct JCMouse {
    pub here: i32,
    pub but: i32,
    pub sp: *mut sprite,
    pub screen: *mut image,
    pub lx: i32,
    pub ly: i32,
    pub lbut: i32,
    pub mx: i32,
    pub my: i32,
    pub cx: i32,
    pub cy: i32,
}

layout_check!(abuse_layout_JCMouse, JCMouse, [here, but, sp, screen, lx, ly, lbut, mx, my, cx, cy]);
