//! lisp.hpp: lisp_symbol { ltype type; void *value, *function, *name; lisp_symbol *left,*right; } (no L_PROFILE)
use core::ffi::c_void;

#[repr(C)]
pub struct lisp_symbol {
    pub ty: i32,
    pub value: *mut c_void,
    pub function: *mut c_void,
    pub name: *mut c_void,
    pub left: *mut lisp_symbol,
    pub right: *mut lisp_symbol,
}

layout_check!(abuse_layout_lisp_symbol, lisp_symbol, [ty, value, function, name, left, right]);
