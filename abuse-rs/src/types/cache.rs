//! cache.hpp: mirrors of cache_item, crced_file, crc_manager and cache_list (i386 layout, no vptr).
//! The cache_list class and the crc_man/cash globals are owned by cache.c (ports/cache.rs);
//! the globals are defined in shim/cache.cc because their constructors run at static-init time.
use super::bfile::bFILE;
use super::specs::spec_directory;
use core::ffi::c_void;

#[repr(C)]
pub struct cache_item {
    pub data: *mut c_void,
    pub last_access: i32,
    pub type_: u8, // C++ `type`
    pub file_number: i16,
    pub offset: i32,
}
layout_check!(abuse_layout_cache_item, cache_item, [data, last_access, type_, file_number, offset]);

#[repr(C)]
pub struct crced_file {
    pub crc_calculated: i32,
    pub crc: u32,
    pub filename: *mut i8,
}
layout_check!(abuse_layout_crced_file, crced_file, [crc_calculated, crc, filename]);

#[repr(C)]
pub struct crc_manager {
    pub total_files: i32,
    pub files: *mut *mut crced_file,
}
layout_check!(abuse_layout_crc_manager, crc_manager, [total_files, files]);

#[repr(C)]
pub struct cache_list {
    pub list: *mut cache_item,
    pub total: i32,
    pub last_registered: i32,
    pub last_access: i32,
    pub poll_start_access: i32,
    pub last_file: i16,
    pub fp: *mut bFILE,
    pub cache_file: *mut bFILE,
    pub cache_read_file: *mut bFILE,
    pub last_dir: *mut spec_directory,
    pub last_offset: i32,
    pub lcache_number: i16,
    pub used: i32,
    pub ful: i32,
    pub prof_data: *mut i32,
}
layout_check!(
    abuse_layout_cache_list,
    cache_list,
    [list, total, last_registered, last_access, poll_start_access, last_file, fp, cache_file, cache_read_file,
     last_dir, last_offset, lcache_number, used, ful, prof_data]
);
