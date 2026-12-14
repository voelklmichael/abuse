//! imlib/include/input.hpp: class info_field : public ifield (virtual => vptr at 0, sizeof 32).
//! Ctor and the virtual methods are in shim/input.cc; logic in ports/input.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::ifield::ifield;
use core::ffi::c_char;

#[repr(C)]
pub struct info_field {
    pub base: ifield,
    pub text: *mut c_char,
    pub w: i32,
    pub h: i32,
}

layout_check!(abuse_layout_info_field, info_field,
    [text, w, h]);
