//! abuse/src/net/mac/tcpip.hpp: layouts of ip_address, unix_fd and tcpip_protocol. The C++ classes, their vtables
//! and the global `tcpip` stay in shim/tcpip.cc; the isllist<RequestItem*> template is mirrored here.
use core::ffi::{c_char, c_int, c_void};

use crate::types::net_protocol::net_protocol;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SockAddrIn {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: [u8; 4],
    pub sin_zero: [u8; 8],
}

#[repr(C)]
pub struct IpAddress {
    pub _vptr: *const c_void,
    pub addr: SockAddrIn,
}

#[repr(C)]
pub struct UnixFd {
    pub _vptr: *const c_void,
    pub fd: c_int,
}

#[repr(C)]
pub struct RequestItem {
    pub addr: *mut IpAddress,
    pub name: [c_char; 256],
}

// isllist<T>::list_node { list_node *next; T data; }
#[repr(C)]
pub struct IsllNode {
    pub next: *mut IsllNode,
    pub data: *mut RequestItem,
}

// isllist<T> { list_node *list; }  (the sentinel is the address of `list`)
#[repr(C)]
pub struct Isllist {
    pub list: *mut IsllNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FdSet {
    pub fds_bits: [u32; 32],
}

#[repr(C)]
pub struct TcpipProtocol {
    pub base: net_protocol,
    pub servers: Isllist,
    pub returned: Isllist,
    pub responder: *mut c_void,
    pub bcast: *mut IpAddress,
    pub notifier: *mut c_void,
    pub notify_data: [c_char; 512],
    pub notify_len: c_int,
    pub master_set: FdSet,
    pub master_write_set: FdSet,
    pub read_set: FdSet,
    pub exception_set: FdSet,
    pub write_set: FdSet,
}

layout_check!(abuse_layout_ip_address, IpAddress, [addr]);
layout_check!(abuse_layout_unix_fd, UnixFd, [fd]);
layout_check!(
    abuse_layout_tcpip_protocol,
    TcpipProtocol,
    [servers, returned, responder, bcast, notifier, notify_data, notify_len, master_set, master_write_set, read_set, exception_set, write_set]
);
