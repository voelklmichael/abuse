//! abuse/src/net/sock.c -- literal port. No constructors or vtables are defined in this file, so there is no
//! shim: `net_protocol::connect_to_server` (the one with `char *&`) is exported from here, the virtual calls
//! and the delete of the address go through shim/common/tramp_sock.cc.
//! The two notify strings are read-only data (R symbols); `net_protocol::first` is the static list head that
//! the protocol constructors (header, inline) update.
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;

// sock.c:4-5
#[export_name = "notify_signature"]
pub static notify_signature: [u8; 20] = *b"I wanna play ABUSE!\0";
#[export_name = "notify_response"]
pub static notify_response: [u8; 5] = *b"Yes!\0";

// sock.c:8 net_protocol *net_protocol::first=0;
#[export_name = "_ZN12net_protocol5firstE"]
pub static mut net_protocol_first: *mut c_void = null_mut();

extern "C" {
}

// sock.c:15 net_socket *net_protocol::connect_to_server(char *&server_name, int port, int force_port, socket_type)
#[export_name = "_ZN12net_protocol17connect_to_serverERPciiN10net_socket11socket_typeE"]
pub unsafe extern "C" fn net_protocol_connect_to_server(
    this: *mut c_void,
    server_name: *mut *mut c_char,
    port: i32,
    force_port: i32,
    sock_type: i32,
) -> *mut c_void {
    let a = abuse_sock_get_node_address(this, server_name, port, force_port);
    if a.is_null() {
        return null_mut();
    }
    let s = abuse_sock_connect_virtual(this, a, sock_type);
    abuse_sock_delete_address(a);
    s
}

// ---- net_protocol and net_address calls (formerly shim/common/tramp_sock.cc): get_node_address is slot 1,
// connect_to_server slot 2; net_address has no virtual destructor, so delete is operator delete.
unsafe fn abuse_sock_get_node_address(p: *mut core::ffi::c_void, server_name: *mut *mut i8, port: i32, force_port: i32) -> *mut core::ffi::c_void {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut *mut i8, i32, i32) -> *mut core::ffi::c_void>(p, 1)(p, server_name, port, force_port)
}
unsafe fn abuse_sock_connect_virtual(p: *mut core::ffi::c_void, a: *mut core::ffi::c_void, sock_type: i32) -> *mut core::ffi::c_void {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> *mut core::ffi::c_void>(p, 2)(p, a, sock_type)
}
unsafe fn abuse_sock_delete_address(a: *mut core::ffi::c_void) {
    if !a.is_null() { crate::ports::jmalloc::operator_delete(a) }
}
