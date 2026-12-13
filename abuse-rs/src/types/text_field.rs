//! imlib/include/input.hpp: class text_field : public ifield (virtual => vptr at 0, sizeof 36).
//! Ctors and the virtual methods are in shim/input.cc; logic in ports/input.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::ifield::ifield;
use core::ffi::c_char;

#[repr(C)]
pub struct text_field {
    pub base: ifield,
    pub cur: i32,
    pub prompt: *mut c_char,
    pub data: *mut c_char,
    pub format: *mut c_char,
}

layout_check!(abuse_layout_text_field, text_field,
    [cur, prompt, data, format]);
