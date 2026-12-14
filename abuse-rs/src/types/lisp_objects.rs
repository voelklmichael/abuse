//! lisp.hpp: the Lisp object structs that share the heap with cons_cell and lisp_symbol.
//! ltype is `long` (i32 on i386); every object starts with the type word.
use core::ffi::c_void;

#[repr(C)]
pub struct lisp_object_var {
    pub ty: i32,
    pub number: i32,
}

#[repr(C)]
pub struct lisp_number {
    pub ty: i32,
    pub num: i32,
}

#[repr(C)]
pub struct lisp_collected_object {
    pub ty: i32,
    pub new_reference: *mut c_void,
}

#[repr(C)]
pub struct lisp_sys_function {
    pub ty: i32,
    pub min_args: i16,
    pub max_args: i16,
    pub fun_number: i16,
}

#[repr(C)]
pub struct lisp_user_function {
    pub ty: i32,
    pub alist: i32,
    pub blist: i32,
}

#[repr(C)]
pub struct lisp_1d_array {
    pub ty: i32,
    pub size: u16,
}

#[repr(C)]
pub struct lisp_string {
    pub ty: i32,
}

#[repr(C)]
pub struct lisp_character {
    pub ty: i32,
    pub pad: i16,
    pub ch: u16,
}

#[repr(C)]
pub struct lisp_pointer {
    pub ty: i32,
    pub addr: *mut c_void,
}

#[repr(C)]
pub struct lisp_fixed_point {
    pub ty: i32,
    pub x: i32,
}

layout_check!(abuse_layout_lisp_object_var, lisp_object_var, [ty, number]);
layout_check!(abuse_layout_lisp_number, lisp_number, [ty, num]);
layout_check!(abuse_layout_lisp_collected_object, lisp_collected_object, [ty, new_reference]);
layout_check!(abuse_layout_lisp_sys_function, lisp_sys_function, [ty, min_args, max_args, fun_number]);
layout_check!(abuse_layout_lisp_user_function, lisp_user_function, [ty, alist, blist]);
layout_check!(abuse_layout_lisp_1d_array, lisp_1d_array, [ty, size]);
layout_check!(abuse_layout_lisp_string, lisp_string, [ty]);
layout_check!(abuse_layout_lisp_character, lisp_character, [ty, pad, ch]);
layout_check!(abuse_layout_lisp_pointer, lisp_pointer, [ty, addr]);
layout_check!(abuse_layout_lisp_fixed_point, lisp_fixed_point, [ty, x]);
