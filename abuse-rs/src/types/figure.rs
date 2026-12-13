//! items.hpp: mirror of class figure (no vptr). height()/width() are inline in the C++ header.
use super::timage::trans_image;
use core::ffi::c_void;

#[repr(C)]
pub struct figure {
    pub forward: *mut trans_image,
    pub backward: *mut trans_image,
    pub hit_damage: u8,
    pub xcfg: u8,
    pub advance: i8,
    pub hit: *mut c_void,
    pub f_damage: *mut c_void,
    pub b_damage: *mut c_void,
}

layout_check!(abuse_layout_figure, figure, [forward, backward, xcfg, advance, hit, f_damage, b_damage]);
