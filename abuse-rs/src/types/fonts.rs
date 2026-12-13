//! imlib/include/fonts.hpp: mirrors of texture_font and JCFont (no vptr).
use super::image::image;

#[repr(C)]
pub struct trans_image {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct texture_font {
    pub tl: i32,
    pub th: i32,
    pub let_: *mut image,
    pub fntpat: *mut image,
}

#[repr(C)]
pub struct JCFont {
    pub tl: i32,
    pub th: i32,
    pub let_: [*mut trans_image; 256],
}

layout_check!(abuse_layout_texture_font, texture_font, [tl, th, let_, fntpat]);
layout_check!(abuse_layout_JCFont, JCFont, [tl, th, let_]);
