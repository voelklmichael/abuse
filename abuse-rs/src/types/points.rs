//! points.hpp: mirror of point_list (no vptr; tot first). The port itself is in ports/points.rs.
#[repr(C)]
pub struct point_list {
    pub tot: u8,
    pub data: *mut u8,
}

layout_check!(abuse_layout_point_list, point_list, [tot, data]);
