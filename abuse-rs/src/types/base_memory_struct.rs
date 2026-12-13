//! abuse/inc/netface.hpp: struct base_memory_struct (shared with the engine; no virtuals).
use core::ffi::c_void;
use crate::types::net_packet::net_packet;

#[repr(C)]
pub struct base_memory_struct {
    pub packet: net_packet,
    pub last_packet: net_packet,
    pub mem_lock: i16,
    pub calc_crcs: i16,
    pub get_lsf: i16,
    pub wait_reload: i16,
    pub need_reload: i16,
    pub input_state: i16,
    pub current_tick: i16,
    pub join_list: *mut c_void,
}

layout_check!(abuse_layout_base_memory_struct, base_memory_struct,
    [packet, last_packet, mem_lock, calc_crcs, get_lsf, wait_reload, need_reload, input_state, current_tick, join_list]);
