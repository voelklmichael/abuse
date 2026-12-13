//! imlib/filesel.c: mirror of class file_picker : public spicker : public scroller : public ifield (defined only in
//! filesel.c, so its layout table lives in shim/filesel.cc and the layout_check! is in ports/filesel.rs). ifield and
//! scroller are virtual-based, so the vptr comes first; spicker and scroller members are listed as the C++ declares them.
use core::ffi::{c_char, c_void};

#[repr(C)]
pub struct file_picker {
    pub vptr: *mut c_void,
    // ifield
    pub x: i32,
    pub y: i32,
    pub id: i32,
    pub next: *mut c_void,
    // scroller (l,h,drag,vert,last_click protected; t,sx public)
    pub l: i32,
    pub h: i32,
    pub drag: i32,
    pub vert: i32,
    pub last_click: i32,
    pub t: i32,
    pub sx: i32,
    // spicker (protected)
    pub r: i32,
    pub c: i32,
    pub m: i32,
    pub last_sel: i32,
    pub cur_sel: i32,
    pub select: *mut u8,
    // file_picker (all private in C++)
    pub f: *mut *mut c_char,
    pub d: *mut *mut c_char,
    pub tf: i32,
    pub td: i32,
    pub wid: i32,
    pub sid: i32,
    pub cd: [c_char; 300],
}
