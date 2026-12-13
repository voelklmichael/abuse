//! imlib/include/event.hpp: class event_handler (no virtuals; members private in C++).
use super::linked::linked_list;
use super::mouse::JCMouse;
use super::sprite::sprite_controller;

#[repr(C)]
pub struct event_handler {
    pub sc: sprite_controller,
    pub mhere: i32,
    pub ewaiting: i32,
    pub last_keystat: i32,
    pub last_key: i32,
    pub events: linked_list,
    pub mouse: *mut JCMouse,
}

layout_check!(abuse_layout_event_handler, event_handler, [sc, mhere, ewaiting, last_keystat, last_key, events, mouse]);
