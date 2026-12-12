//! imlib/include/image.hpp + palette.hpp: mirrors of image, image_descriptor, dirty_rect, palette, color.
use super::linked::{linked_list, linked_node};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[repr(C)]
pub struct palette {
    pub node: linked_node,
    pub pal: *mut color,
    pub usd: *mut u8,
    pub ncolors: i16,
    pub bg: i32,
}

#[repr(C)]
pub struct dirty_rect {
    pub node: linked_node,
    pub dx1: i16,
    pub dy1: i16,
    pub dx2: i16,
    pub dy2: i16,
}

#[repr(C)]
pub struct image_descriptor {
    pub l: i16,
    pub h: i16,
    pub clipx1: i16,
    pub clipy1: i16,
    pub clipx2: i16,
    pub clipy2: i16,
    pub keep_dirt: u8,
    pub static_mem: u8,
    pub dirties: linked_list,
    pub extended_descriptor: *mut core::ffi::c_void,
}

#[repr(C)]
pub struct image {
    pub node: linked_node,
    pub data: *mut u8,
    pub w: i16,
    pub h: i16,
    pub special: *mut image_descriptor,
}

layout_check!(abuse_layout_palette, palette, [pal, usd, ncolors, bg]);
layout_check!(abuse_layout_dirty_rect, dirty_rect, [dx1, dy1, dx2, dy2]);
layout_check!(abuse_layout_image_descriptor, image_descriptor,
    [l, h, clipx1, clipy1, clipx2, clipy2, keep_dirt, static_mem, dirties, extended_descriptor]);
layout_check!(abuse_layout_image, image, [data, w, h, special]);
