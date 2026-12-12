//! lisp.hpp: mirrors of lisp_symbol and cons_cell (i386 layout, no vptr; ltype = long = i32).
use core::ffi::c_void;

#[repr(C)]
pub struct lisp_symbol {
    pub type_: i32, // C++ `type`
    pub value: *mut c_void,
    pub function: *mut c_void,
    pub name: *mut c_void,
    pub left: *mut lisp_symbol,
    pub right: *mut lisp_symbol,
}

#[repr(C)]
pub struct cons_cell {
    pub type_: i32, // C++ `type`
    pub cdr: *mut c_void,
    pub car: *mut c_void,
}

layout_check!(abuse_layout_lisp_symbol, lisp_symbol, [type_, value, function, name, left, right]);
layout_check!(abuse_layout_cons_cell, cons_cell, [type_, cdr, car]);
