//! macabuse/inc/chars.hpp: `class character_type` (no vptr). Only the ABI prefix up to `abil`
//! is mirrored; the remainder (fun_table, cflags, fields, ...) is opaque padding of 84 bytes.
use core::ffi::c_void;

#[repr(C)]
pub struct character_type {
    pub ts: u16,
    pub tiv: u16,
    pub tv: u16,
    pub seq: *mut *mut c_void,
    pub seq_syms: *mut *mut c_void,
    pub vars: *mut *mut c_void,
    pub var_index: *mut i16,
    /// [TOTAL_ABILITIES] (10 entries, see types/ability.rs or ports/ability.rs)
    pub abil: [i32; 10],
    _tail: [u8; 84],
}

const _: () = assert!(core::mem::size_of::<character_type>() == 148);

layout_check!(abuse_layout_character_type, character_type, [ts, seq, var_index, abil]);
