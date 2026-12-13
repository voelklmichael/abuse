//! seq.hpp: mirror of class sequence (no vptr; private members).
#[repr(C)]
pub struct sequence {
    pub total: i32,
    pub seq: *mut i32,
}

layout_check!(abuse_layout_sequence, sequence, [total, seq]);
