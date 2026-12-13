//! imlib/include/visobj.hpp: mirror of string_visual (vptr first).
use core::ffi::c_void;

#[repr(C)]
pub struct string_visual {
    pub vptr: *const c_void,
    pub st: *mut u8,
    pub color: i32,
    pub w: i32,
    pub h: i32,
}

layout_check!(abuse_layout_string_visual, string_visual, [st, color, w, h]);
