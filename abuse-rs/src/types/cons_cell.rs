//! lisp.hpp: struct cons_cell (ltype type; void *cdr, *car). ltype = long = i32 on i386.
#[repr(C)]
pub struct cons_cell {
    pub ty: i32,
    pub cdr: *mut core::ffi::c_void,
    pub car: *mut core::ffi::c_void,
}

layout_check!(abuse_layout_cons_cell, cons_cell, [ty, cdr, car]);
