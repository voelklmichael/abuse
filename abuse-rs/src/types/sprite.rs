//! imlib/include/sprite.hpp: mirrors of sprite (derives linked_node, vptr at 0) and sprite_controller.
use super::image::image;
use super::linked::{linked_list, linked_node};

#[repr(C)]
pub struct sprite {
    pub node: linked_node,
    pub visual: *mut image,
    pub screen: *mut image,
    pub save: *mut image,
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct sprite_controller {
    pub sprites: linked_list,
}

layout_check!(abuse_layout_sprite, sprite, [visual, screen, save, x, y]);
layout_check!(abuse_layout_sprite_controller, sprite_controller, [sprites]);
