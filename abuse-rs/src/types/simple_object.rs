//! extend.hpp: class simple_object (no virtuals, so no vptr). game_object, light_source,
//! view and morph_char are only used through pointers here (opaque).
#![allow(non_snake_case, non_camel_case_types, dead_code)]

pub enum game_object {}
pub enum light_source {}
pub enum view {}
pub enum morph_char {}

#[repr(C)]
pub struct simple_object {
    pub Fade_dir: i8,
    pub Fade_count: u8,
    pub Fade_max: u8,
    pub Flags: u8,
    pub grav_on: u8,
    pub targetable_on: u8,
    pub Xvel: i32,
    pub Yvel: i32,
    pub Xacel: i32,
    pub Yacel: i32,
    pub Fx: u8,
    pub Fy: u8,
    pub Fxvel: u8,
    pub Fyvel: u8,
    pub Fxacel: u8,
    pub Fyacel: u8,
    pub Aitype: u8,
    pub Aistate: u16,
    pub Aistate_time: u16,
    pub Hp: u16,
    pub Mp: u16,
    pub Fmp: u16,
    pub Frame_dir: i8,
    pub tobjs: u8,
    pub tlights: u8,
    pub objs: *mut *mut game_object,
    pub link: *mut game_object,
    pub lights: *mut *mut light_source,
    pub Controller: *mut view,
    pub mc: *mut morph_char,
    pub x: i32,
    pub y: i32,
    pub last_x: i32,
    pub last_y: i32,
    pub direction: i8,
    pub active: i8,
    pub otype: u16,
    pub state: i32, // enum character_state (4 bytes)
    pub current_frame: i16,
}
layout_check!(
    abuse_layout_simple_object,
    simple_object,
    [
        Fade_dir, Fade_count, Fade_max, Flags, grav_on, targetable_on, Xvel, Yvel, Xacel, Yacel,
        Fx, Fy, Fxvel, Fyvel, Fxacel, Fyacel, Aitype, Aistate, Aistate_time, Hp, Mp, Fmp,
        Frame_dir, tobjs, tlights, objs, link, lights, Controller, mc, x, y, last_x, last_y,
        direction, active, otype, state, current_frame
    ]
);
