//! lisp.hpp: cons_cell { ltype type; void *cdr, *car; }  (ltype = long = i32)
use core::ffi::c_void;

#[repr(C)]
pub struct cons_cell {
    pub ty: i32,
    pub cdr: *mut c_void,
    pub car: *mut c_void,
}

layout_check!(abuse_layout_cons_cell, cons_cell, [ty, cdr, car]);
