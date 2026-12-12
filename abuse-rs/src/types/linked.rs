//! imlib/include/linked.hpp: classes linked_node (virtual => vptr at 0) and linked_list.
#[repr(C)]
pub struct linked_node {
    pub vptr: *const core::ffi::c_void,
    pub nextp: *mut linked_node,
    pub lastp: *mut linked_node,
}
layout_check!(abuse_layout_linked_node, linked_node, [nextp, lastp]);

#[repr(C)]
pub struct linked_list {
    pub fn_: *mut linked_node,
    pub cn: *mut linked_node,
    pub nn: i32,
    pub sortby: i8,
}
layout_check!(abuse_layout_linked_list, linked_list, [fn_, cn, nn, sortby]);
