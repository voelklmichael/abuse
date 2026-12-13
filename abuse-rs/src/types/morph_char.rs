//! morpher.hpp: mirror of class morph_char (virtual dtor, so a vptr comes first).
use super::supmorph::smorph_player;
use core::ffi::c_void;

#[repr(C)]
pub struct morph_char {
    pub vptr: *mut c_void,
    pub cx: i32,
    pub dcx: i32,
    pub cy: i32,
    pub dcy: i32,
    pub mor: *mut smorph_player,
    pub end_type: i32,
    pub fleft: i32,
}

layout_check!(abuse_layout_morph_char, morph_char, [cx, dcx, cy, dcy, mor, end_type, fleft]);
