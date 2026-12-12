//! imlib/include/timage.hpp: mirror of trans_image (no virtuals).
#[repr(C)]
pub struct trans_image {
    pub data: *mut u8,
    pub w: i16,
    pub h: i16,
}

layout_check!(abuse_layout_trans_image, trans_image, [data, w, h]);
