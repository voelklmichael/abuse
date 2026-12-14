//! abuse/inc/director.hpp: class director (no virtuals). Ctor and the global scene_director stay in
//! C++ (shim/director.cc); the methods are in ports/director.rs.
use super::time_marker::time_marker;

#[repr(C)]
pub struct director {
    pub tleft: i32,
    pub ttop: i32,
    pub tright: i32,
    pub tbottom: i32,
    pub text_y: i32,
    pub text_step: i32,
    pub pan_xv: i32,
    pub pan_yv: i32,
    pub pan_steps: i32,
    pub frame_speed: i32,
    pub scroll_speed: i32,
    pub pan_speed: i32,
    pub scene_abort: i32,
    pub text: *mut i8,
    pub pan_time: *mut time_marker,
    pub frame_time: *mut time_marker,
    pub text_time: *mut time_marker,
}

layout_check!(abuse_layout_director, director,
    [tleft, ttop, tright, tbottom, text_y, text_step, pan_xv, pan_yv, pan_steps, frame_speed,
     scroll_speed, pan_speed, scene_abort, text, pan_time, frame_time, text_time]);
