//! imlib/include/input.hpp: class button_box : public ifield (virtual => vptr at 0, sizeof 28).
//! Ctor, dtor and the virtual methods are in shim/input.cc; logic in ports/input.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::button::button;
use super::ifield::ifield;

#[repr(C)]
pub struct button_box {
    pub base: ifield,
    pub buttons: *mut button,
    pub maxdown: i32,
}

layout_check!(abuse_layout_button_box, button_box,
    [buttons, maxdown]);
