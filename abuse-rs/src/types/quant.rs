//! imlib/include/palette.hpp: quant_node (virtual via linked_node) and quant_palette.
use super::linked::{linked_list, linked_node};
use super::image::palette;

#[repr(C)]
pub struct quant_node {
    pub node: linked_node,
    pub padre: *mut quant_node,
    pub tot: u32,
    pub children: [*mut quant_node; 8],
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[repr(C)]
pub struct quant_palette {
    pub level: [linked_list; 8],
    pub root: *mut quant_node,
    pub nc: i32,
    pub mx: i32,
}

#[allow(dead_code)]
type _P = palette;

layout_check!(abuse_layout_quant_node, quant_node, [padre, tot, children, red, green, blue]);
layout_check!(abuse_layout_quant_palette, quant_palette, [level, root, nc, mx]);
