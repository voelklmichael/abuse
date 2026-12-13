//! imlib/include/jwindow.hpp: struct jwindow_properties and class jwindow (no virtuals, members public).
use super::image::image;
use core::ffi::{c_char, c_void};

#[repr(C)]
pub struct jwindow_properties {
    pub moveable: u8,
    pub hidden: u8,
}

#[repr(C)]
pub struct jwindow {
    pub property: jwindow_properties,
    pub next: *mut jwindow,
    pub name: *mut c_char,
    pub x: i32,
    pub y: i32,
    pub l: i32,
    pub h: i32,
    pub backg: i32,
    pub screen: *mut image,
    pub inm: *mut c_void, // input_manager *
    pub local_info: *mut c_void,
}

layout_check!(abuse_layout_jwindow, jwindow,
    [property, next, name, x, y, l, h, backg, screen, inm, local_info]);
