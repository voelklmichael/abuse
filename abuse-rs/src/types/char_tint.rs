//! items.hpp: mirror of class char_tint (no vptr).
#[repr(C)]
pub struct char_tint {
    pub data: [u8; 256],
}

layout_check!(abuse_layout_char_tint, char_tint, [data]);
