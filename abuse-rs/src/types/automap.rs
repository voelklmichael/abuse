//! automap.hpp: class automap (no virtuals; i386 layout, 28 bytes). Its ctor is in shim/automap.cc;
//! the methods are in ports/automap.rs.
use core::ffi::c_void;

#[repr(C)]
pub struct automap {
    pub automap_window: *mut c_void, // jwindow *
    pub cur_lev: *mut c_void,        // level *
    pub tick: i32,
    pub w: i32,
    pub h: i32,
    pub old_dx: i32,
    pub old_dy: i32,
}
layout_check!(abuse_layout_automap, automap, [automap_window, cur_lev, tick, w, h, old_dx, old_dy]);
