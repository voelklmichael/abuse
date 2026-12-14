//! imlib/port/unix/jnet.c: unix_out_socket and unix_in_socket (their vtables and code are in ports/jnet.rs), and the
//! C sockaddr_in they hold (i386 glibc layout). The out_socket / in_socket bases are the vptr only.
use core::ffi::{c_int, c_long, c_void};

#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: u32,
    pub sin_zero: [u8; 8],
}

#[repr(C)]
pub struct unix_out_socket {
    pub vptr: *mut c_void,
    pub fd: c_int,
    pub type_: c_int,
    pub pk_buffer: [u8; 2000],
    pub pk_buffer_ro: c_long,
    pub pk_buffer_last: c_long,
}
layout_check!(abuse_layout_unix_out_socket, unix_out_socket, [fd, type_, pk_buffer, pk_buffer_ro, pk_buffer_last]);

#[repr(C)]
pub struct unix_in_socket {
    pub vptr: *mut c_void,
    pub fd: c_int,
    pub host: sockaddr_in,
    pub port: c_int,
}
layout_check!(abuse_layout_unix_in_socket, unix_in_socket, [fd, host, port]);
