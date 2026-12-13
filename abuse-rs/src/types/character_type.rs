//! chars.hpp: `class character_type` (no vptr), i386 layout, 148 bytes. Mirrored in full so that
//! ports/chars.rs can read and write every field it touches.
use core::ffi::c_void;

#[repr(C)]
pub struct character_type {
    pub ts: u16,
    pub tiv: u16,
    pub tv: u16,
    pub seq: *mut *mut c_void,     // sequence **
    pub seq_syms: *mut *mut c_void, // void **
    pub vars: *mut *mut c_void,    // void **
    pub var_index: *mut i16,       // short *
    /// [TOTAL_ABILITIES] (10 entries, see ports/ability.rs)
    pub abil: [i32; 10],
    /// void *fun_table[TOTAL_OFUNS] (11 entries)
    pub fun_table: [*mut c_void; 11],
    pub logo: i32,
    pub morph_mask: i32,
    pub morph_power: i32,
    pub rangex: i32,
    pub rangey: i32,
    pub draw_rangex: i32,
    pub draw_rangey: i32,
    pub cflags: u16,
    pub total_fields: i32,
    pub fields: *mut *mut c_void,  // named_field **
}

const _: () = assert!(core::mem::size_of::<character_type>() == 148);

layout_check!(
    abuse_layout_character_type,
    character_type,
    [ts, tiv, tv, seq, seq_syms, vars, var_index, abil, fun_table, logo, morph_mask, morph_power,
     rangex, rangey, draw_rangex, draw_rangey, cflags, total_fields, fields]
);
