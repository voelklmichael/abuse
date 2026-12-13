//! abuse/src/net/inc/sock.hpp: class net_protocol (virtual; only debug_setting and next are mirrored).
use core::ffi::c_void;

#[repr(C)]
pub struct net_protocol {
    pub _vptr: *const c_void,
    pub debug_setting: i32,
    pub next: *mut net_protocol,
}

layout_check!(abuse_layout_net_protocol, net_protocol, [debug_setting, next]);
