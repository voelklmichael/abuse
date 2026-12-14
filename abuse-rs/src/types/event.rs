//! imlib/include/event.hpp: class event : public linked_node (virtual => vptr at 0; sizeof 76).
//! Only the fields endgame.c reads or writes are named (ty, key, window, ...); the layout is the whole class.
use super::linked::linked_node;
use core::ffi::c_void;

#[repr(C)]
pub struct event {
    pub node: linked_node,
    pub ty: i32,
    pub mouse_move_x: i32,
    pub mouse_move_y: i32,
    pub mouse_button: i32,
    pub key: i32,
    pub key_special: [i8; 3],
    pub redraw_x1: i32,
    pub redraw_y1: i32,
    pub redraw_x2: i32,
    pub redraw_y2: i32,
    pub redraw_start: *mut c_void,
    pub window: *mut c_void,
    pub window_position_x: i32,
    pub window_position_y: i32,
    pub message_id: i32,
    pub message_data: *mut u8,
}

layout_check!(abuse_layout_event, event,
    [ty, mouse_button, key, key_special, redraw_x1, redraw_start, window, window_position_x, message_id, message_data]);
