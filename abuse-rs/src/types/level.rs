//! level.hpp: class level and class area_controller (no virtuals, so no vptr), plus the one view of
//! game_object that level.c needs: `level_go` = simple_object followed by game_object's own members
//! (`next`, `next_active`, `lvars`; objects.hpp). The class `game_object` itself belongs to the objects
//! mirror owner; this is the minimal, file-local layout with its own layout_check (table
//! abuse_layout_level_go in shim/common/layout_level.cc).
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::simple_object::simple_object;

#[repr(C)]
pub struct area_controller {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub active: i32,
    pub ambient: i32,
    pub view_xoff: i32,
    pub view_yoff: i32,
    pub ambient_speed: i32,
    pub view_xoff_speed: i32,
    pub view_yoff_speed: i32,
    pub next: *mut area_controller,
}
layout_check!(
    abuse_layout_area_controller,
    area_controller,
    [x, y, w, h, active, ambient, view_xoff, view_yoff, ambient_speed, view_xoff_speed, view_yoff_speed, next]
);

#[repr(C)]
pub struct level_go {
    pub base: simple_object,
    pub next: *mut level_go,
    pub next_active: *mut level_go,
    pub lvars: *mut i32,
}
layout_check!(abuse_layout_level_go, level_go, [next, next_active, lvars]);

#[repr(C)]
pub struct level {
    pub map_fg: *mut u16,
    pub map_bg: *mut u16,
    pub bg_width: u16,
    pub bg_height: u16,
    pub fg_width: u16,
    pub fg_height: u16,
    pub Name: *mut i8,
    pub first_name: *mut i8,
    pub total_objs: i32,
    pub first: *mut level_go,
    pub first_active: *mut level_go,
    pub last: *mut level_go,
    pub attack_list: *mut *mut level_go,
    pub attack_list_size: i32,
    pub attack_total: i32,
    pub target_list: *mut *mut level_go,
    pub target_list_size: i32,
    pub target_total: i32,
    pub block_list: *mut *mut level_go,
    pub block_list_size: i32,
    pub block_total: i32,
    pub all_block_list: *mut *mut level_go,
    pub all_block_list_size: i32,
    pub all_block_total: i32,
    pub ctick: u32,
    pub area_list: *mut area_controller,
}
layout_check!(
    abuse_layout_level,
    level,
    [map_fg, map_bg, bg_width, bg_height, fg_width, fg_height, Name, first_name, total_objs, first,
     first_active, last, attack_list, attack_list_size, attack_total, target_list, target_list_size,
     target_total, block_list, block_list_size, block_total, all_block_list, all_block_list_size,
     all_block_total, ctick, area_list]
);
