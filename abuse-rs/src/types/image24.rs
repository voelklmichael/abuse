//! imlib/include/image24.hpp: mirror of image24 (no virtuals).
#[repr(C)]
pub struct image24 {
    pub w: i32,
    pub h: i32,
    pub data: *mut u8,
}

layout_check!(abuse_layout_image24, image24, [w, h, data]);
