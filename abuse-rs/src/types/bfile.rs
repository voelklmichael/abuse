//! imlib/include/specs.hpp: class bFILE (i386 layout; virtual => vptr at 0).
#[repr(C)]
pub struct bFILE {
    pub vptr: *const core::ffi::c_void,
    pub rbuf: *mut u8,
    pub wbuf: *mut u8,
    pub rbuf_start: u32,
    pub rbuf_end: u32,
    pub rbuf_size: u32,
    pub wbuf_end: u32,
    pub wbuf_size: u32,
}
layout_check!(abuse_layout_bfile, bFILE, [rbuf, wbuf, rbuf_start, rbuf_end, rbuf_size, wbuf_end, wbuf_size]);
