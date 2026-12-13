//! specache.hpp: mirrors of spec_directory_cache and its nested class filename_node (i386 layout, no vptr).
use super::specs::spec_directory;

#[repr(C)]
pub struct filename_node {
    pub left: *mut filename_node,
    pub right: *mut filename_node,
    pub next: *mut filename_node,
    pub fname: *mut i8, // C++ `fn`
    pub sd: *mut spec_directory,
    pub size: i32,
}

#[repr(C)]
pub struct spec_directory_cache {
    pub fn_root: *mut filename_node,
    pub fn_list: *mut filename_node,
    pub size: i32,
}

layout_check!(abuse_layout_specache_node, filename_node, [left, right, next, fname, sd, size]);
layout_check!(abuse_layout_specache_cache, spec_directory_cache, [fn_root, fn_list, size]);
