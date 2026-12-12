//! imlib/include/specs.hpp: mirrors of jFILE (derives bFILE) and spec_directory.
use super::bfile::bFILE;
use super::spec_entry::spec_entry;
use core::ffi::c_void;

#[repr(C)]
pub struct jFILE {
    pub base: bFILE,
    pub fname: *mut i8,
    pub tmp_write_name: *mut i8,
    pub access: i32,
    pub fd: i32,
    pub flags: i32,
    pub start_offset: i32,
    pub file_length: i32,
    pub current_offset: i32,
}

#[repr(C)]
pub struct spec_directory {
    pub total: i32,
    pub entries: *mut *mut spec_entry,
    pub data: *mut c_void,
    pub size: i32,
}

layout_check!(abuse_layout_jfile, jFILE, [fname, tmp_write_name, access, fd, flags, start_offset, file_length, current_offset]);
layout_check!(abuse_layout_spec_directory, spec_directory, [total, entries, data, size]);
