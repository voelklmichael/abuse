//! macabuse/inc/chars.hpp: `class character_type` (no vptr). Only the ABI prefix up to `abil`
//! is mirrored (plus logo/morph_mask); the remainder (cflags, fields, ...) is opaque padding.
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
    /// [TOTAL_ABILITIES] (10 entries, see ports/ability.rs)
    pub abil: [i32; 10],
    /// void *fun_table[TOTAL_OFUNS] (11 entries)
    _fun_table: [u8; 44],
    pub logo: i32,
    pub morph_mask: i32,
    _tail: [u8; 32],
}

const _: () = assert!(core::mem::size_of::<character_type>() == 148);

layout_check!(abuse_layout_character_type, character_type, [ts, seq, var_index, abil, logo, morph_mask]);
