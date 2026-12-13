//! imlib/include/jwindow.hpp: class ifield (virtual => vptr at 0; sizeof 20). Its virtual methods are
//! called through shim/common/tramp_gui.cc; the virtual dtor is ifield's, reached through `delete`
//! in the trampoline. Only the data members the ports read or write are named.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
#[repr(C)]
pub struct ifield {
    pub vptr: *const core::ffi::c_void,
    pub x: i32,
    pub y: i32,
    pub id: i32,
    pub next: *mut ifield,
}

layout_check!(abuse_layout_ifield, ifield, [x, y, id, next]);
