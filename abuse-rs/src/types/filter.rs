//! imlib/include/filter.hpp: mirrors of filter and color_filter (no virtuals).
#[repr(C)]
pub struct filter {
    pub fdat: *mut u8,
    pub nc: i32,
}

#[repr(C)]
pub struct color_filter {
    pub color_table: *mut u8,
}

layout_check!(abuse_layout_filter, filter, [fdat, nc]);
layout_check!(abuse_layout_color_filter, color_filter, [color_table]);
