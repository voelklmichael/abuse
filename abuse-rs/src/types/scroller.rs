//! imlib/include/scroller.hpp: mirrors of class scroller : ifield, spicker : scroller, pick_list : scroller.
//! ifield is virtual, so each class starts with the vptr. Members are flattened (base first), as in
//! types/tile_picker.rs. Layouts are checked at startup against shim/common/layout_scroller.cc.
use core::ffi::c_void;

#[repr(C)]
pub struct scroller {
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
}

layout_check!(abuse_layout_scroller, scroller,
    [x, y, id, next, l, h, drag, vert, last_click, t, sx]);

#[repr(C)]
pub struct spicker {
    pub vptr: *mut c_void,
    pub x: i32,
    pub y: i32,
    pub id: i32,
    pub next: *mut c_void,
    pub l: i32,
    pub h: i32,
    pub drag: i32,
    pub vert: i32,
    pub last_click: i32,
    pub t: i32,
    pub sx: i32,
    // spicker (all protected/private)
    pub r: i32,
    pub c: i32,
    pub m: i32,
    pub last_sel: i32,
    pub cur_sel: i32,
    pub select: *mut u8,
}

layout_check!(abuse_layout_spicker, spicker,
    [x, y, id, next, l, h, drag, vert, last_click, t, sx, r, c, m, last_sel, cur_sel, select]);

#[repr(C)]
pub struct pick_list {
    pub vptr: *mut c_void,
    pub x: i32,
    pub y: i32,
    pub id: i32,
    pub next: *mut c_void,
    pub l: i32,
    pub h: i32,
    pub drag: i32,
    pub vert: i32,
    pub last_click: i32,
    pub t: i32,
    pub sx: i32,
    // pick_list (all private)
    pub last_sel: i32,
    pub cur_sel: i32,
    pub th: i32,
    pub wid: i32,
    pub lis: *mut c_void, // pick_list_item *
    pub key_hist: [i8; 20],
    pub key_hist_total: i8,
    pub tex: *mut c_void, // image *
}

layout_check!(abuse_layout_pick_list, pick_list,
    [x, y, id, next, l, h, drag, vert, last_click, t, sx, last_sel, cur_sel, th, wid, lis, key_hist, key_hist_total, tex]);
