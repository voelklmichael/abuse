//! imlib/include/console.hpp: class console (no virtuals; i386 layout, 44 bytes). Base of chat_console.
use core::ffi::c_void;

#[repr(C)]
pub struct console {
    pub lastx: i32,
    pub lasty: i32,
    pub w: i32,
    pub h: i32,
    pub cx: i32,
    pub cy: i32,
    pub fnt: *mut c_void,
    pub screen: *mut i8, // char*
    pub con_win: *mut c_void,
    pub wm: *mut c_void,
    pub name: *mut i8,
}
layout_check!(abuse_layout_console, console, [lastx, lasty, w, h, cx, cy, fnt, screen, con_win, wm, name]);
