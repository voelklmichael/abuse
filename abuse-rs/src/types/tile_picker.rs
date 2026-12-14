//! devsel.hpp: mirror of class tile_picker : public scroller : public ifield (ifield is virtual, so the
//! vptr comes first; the vptr itself is not named in the layout table).
use core::ffi::c_void;

#[repr(C)]
pub struct tile_picker {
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
    // tile_picker (all private)
    pub th: i32,
    pub last_sel: i32,
    pub kind: i32, // C++ member `type`
    pub scale: i32,
    pub wid: i32,
    pub rev: i32,
}

layout_check!(abuse_layout_tile_picker, tile_picker,
    [x, y, id, next, l, h, drag, vert, last_click, t, sx, th, last_sel, kind, scale, wid, rev]);
