//! abuse/inc/view.hpp: class view (no virtuals, so no vptr) and struct suggest_struct.
//! Only the fields the ports touch are named in layout_check!, but the whole class is mirrored so
//! that every offset before them is right. game_object is only used through pointers here.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use core::ffi::c_void;

#[repr(C)]
pub struct suggest_struct {
    pub cx1: i32,
    pub cy1: i32,
    pub cx2: i32,
    pub cy2: i32,
    pub shift_down: i32,
    pub shift_right: i32,
    pub pan_x: i32,
    pub pan_y: i32,
    pub new_weapon: i32,
    pub send_view: u8,
    pub send_weapon_change: u8,
}

#[repr(C)]
pub struct view {
    pub keymap: [u8; 512 / 8],
    pub chat_buf: [i8; 60],
    pub name: [i8; 100],
    pub suggest: suggest_struct,
    pub cx1: i32,
    pub cy1: i32,
    pub cx2: i32,
    pub cy2: i32,
    pub shift_down: i32,
    pub shift_right: i32,
    pub god: i32,
    pub player_number: i32,
    pub draw_solid: i32,
    pub weapons: *mut i32,
    pub last_weapons: *mut i32,
    pub current_weapon: i32,
    pub focus: *mut c_void, // game_object*
    pub x_suggestion: i32,
    pub y_suggestion: i32,
    pub b1_suggestion: i32,
    pub b2_suggestion: i32,
    pub b3_suggestion: i32,
    pub b4_suggestion: i32,
    pub pointer_x: i32,
    pub pointer_y: i32,
    pub freeze_time: i32,
    pub ambient: i16,
    pub pan_x: i32,
    pub pan_y: i32,
    pub no_xleft: i32,
    pub no_xright: i32,
    pub no_ytop: i32,
    pub no_ybottom: i32,
    pub last_x: i32,
    pub last_y: i32,
    pub last_last_x: i32,
    pub last_last_y: i32,
    pub view_percent: i32,
    pub last_left: i32,
    pub last_right: i32,
    pub last_up: i32,
    pub last_down: i32,
    pub last_b1: i32,
    pub last_b2: i32,
    pub last_b3: i32,
    pub last_b4: i32,
    pub last_hp: i32,
    pub last_ammo: i32,
    pub last_type: i32,
    pub secrets: i32,
    pub kills: i32,
    pub tsecrets: i32,
    pub tkills: i32,
    pub next: *mut view,
}

layout_check!(abuse_layout_view, view,
    [suggest, cx1, cy1, cx2, cy2, god, weapons, current_weapon, focus, pointer_x, pointer_y, ambient, pan_x, last_type, tkills, next]);
