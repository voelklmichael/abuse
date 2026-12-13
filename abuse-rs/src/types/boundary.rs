//! items.hpp: mirror of class boundary : public point_list { unsigned char *inside; } (no vptr).
use super::points::point_list;

#[repr(C)]
pub struct boundary {
    pub base: point_list,
    pub inside: *mut u8,
}

layout_check!(abuse_layout_boundary, boundary, [inside]);
