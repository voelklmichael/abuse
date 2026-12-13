//! imlib/include/status.hpp: class text_status_manager (i386 layout; virtual => vptr at 0).
#[repr(C)]
pub struct text_status_manager {
    pub vptr: *const core::ffi::c_void,
    pub level: i32,
    pub first: *mut u8, // text_status_node*
}
layout_check!(abuse_layout_text_status_manager, text_status_manager, [level, first]);
