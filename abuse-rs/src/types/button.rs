//! imlib/include/input.hpp: class button : public ifield (virtual => vptr at 0, sizeof 48).
//! Ctors, the virtual methods and the forwarders are in shim/input.cc; logic in ports/input.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::ifield::ifield;
use super::image::image;
use core::ffi::c_char;

#[repr(C)]
pub struct button {
    pub base: ifield,
    pub up: i32,
    pub act: i32,
    pub text: *mut c_char,
    pub visual: *mut image,
    pub pressed: *mut image,
    pub act_pict: *mut image,
    pub act_id: i32,
}

layout_check!(abuse_layout_button, button,
    [up, act, text, visual, pressed, act_pict, act_id]);
