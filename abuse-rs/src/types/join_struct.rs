//! abuse/inc/netface.hpp: struct join_struct (also used by innet.c; the same layout is checked there).
use core::ffi::{c_char, c_int};

#[repr(C)]
pub struct join_struct {
    pub client_id: c_int,
    pub name: [c_char; 100],
    pub next: *mut join_struct,
}
layout_check!(abuse_layout_join_struct, join_struct, [client_id, name, next]);

