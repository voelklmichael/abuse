//! abuse/src/net/mac/tcpip.c -- literal port of tcpip_protocol and the out-of-line members of unix_fd.
//!
//! The classes stay in C++ (tcpip.hpp): shim/tcpip.cc owns the vtables (the key functions are defined there),
//! the global `tcpip`, and forwards each out-of-line member to the `abuse_tcpip_*` functions below. Virtual calls
//! on net_address / net_socket go through the vtables (slots listed above the helpers). The `new` of the address and
//! socket classes goes through shim/common/tramp_tcpip.cc (inline constructors). The isllist<RequestItem*> template is mirrored (same node layout, sentinel = the
//! address of the `list` field).
//!
//! Behaviour kept as in C++:
//! - reset_find_list frees the addresses of the RequestItems but not the RequestItems themselves.
//! - handle_responder keeps (does not free) an address that it does not store.
//! - get_node_address copies the name into a 256-byte local without a bound, as the C++ does.
//! - the debug output that the C++ compiles in unconditionally (`Simulating broadcast`) is printed to stderr.
//! - signed arithmetic in the address parsing wraps instead of trapping (C leaves it undefined).
#![allow(non_snake_case, dead_code)]
use crate::ports::fileman::vfn;
use core::ffi::{c_char, c_int, c_long, c_void};
use core::mem::{size_of, zeroed};
use core::ptr::{copy_nonoverlapping, null_mut};

use crate::types::tcpip::{FdSet, IpAddress, IsllNode, Isllist, RequestItem, SockAddrIn, TcpipProtocol, UnixFd};
use crate::types::net_protocol::net_protocol;

const AF_INET: c_int = 2;
const SOCK_STREAM: c_int = 1;
const SOCK_DGRAM: c_int = 2;
const SOL_SOCKET: c_int = 1;
const SO_REUSEADDR: c_int = 2;
const SO_BROADCAST: c_int = 6;
const FD_SETSIZE: c_int = 1024;
// net_socket::socket_type
const SOCKET_SECURE: c_int = 0;
const SOCKET_FAST: c_int = 1;
// net_address::protocol
const PROTOCOL_IP: c_int = 0;

#[repr(C)]
struct Timeval {
    tv_sec: c_long,
    tv_usec: c_long,
}

#[repr(C)]
struct Hostent {
    h_name: *mut c_char,
    h_aliases: *mut *mut c_char,
    h_addrtype: c_int,
    h_length: c_int,
    h_addr_list: *mut *mut c_char,
}

#[repr(C)]
struct SockAddr {
    sa_family: u16,
    sa_data: [u8; 14],
}

extern "C" {
    static mut stderr: *mut c_void;
    static notify_signature: [u8; 20];
    static notify_response: [u8; 5];

    fn fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn gets(s: *mut c_char) -> *mut c_char;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn gethostname(name: *mut c_char, len: usize) -> c_int;
    fn gethostbyname(name: *const c_char) -> *mut Hostent;
    fn socket(domain: c_int, ty: c_int, protocol: c_int) -> c_int;
    fn setsockopt(fd: c_int, level: c_int, name: c_int, val: *const c_void, len: u32) -> c_int;
    fn connect(fd: c_int, addr: *const SockAddr, len: u32) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, n: usize) -> isize;
    fn write(fd: c_int, buf: *const c_void, n: usize) -> isize;
    #[link_name = "select"]
    fn c_select(nfds: c_int, r: *mut FdSet, w: *mut FdSet, e: *mut FdSet, tv: *mut Timeval) -> c_int;

    // shim/common/tramp_tcpip.cc
}

// ---- fd_set (glibc: 1024 bits in 32 words; FD_ZERO)
// ---- virtual calls on net_address / net_socket (sock.hpp vtable slots) and the raw operator new/delete ----
// net_address: 0 protocol_type, 1 equal, 2 set_port, 5 copy, 6 store_string.
// net_socket: 0 error, 1 ready_to_read, 3 write, 4 read, 7 D0 (delete), 8/9 read_selectable/unselectable,
// 10/11 write_selectable/unselectable, 12 listen.
type FnSelf = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnSelfVoid = unsafe extern "C" fn(*mut c_void);
type FnSelfPtr = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;
type FnSelfInt = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;

unsafe fn abuse_tcpip_addr_protocol_type(a: *mut c_void) -> c_int { crate::ports::fileman::vfn::<FnSelf>(a, 0)(a) }
unsafe fn abuse_tcpip_addr_equal(a: *mut c_void, b: *mut c_void) -> c_int { crate::ports::fileman::vfn::<FnSelfPtr>(a, 1)(a, b) }
unsafe fn abuse_tcpip_addr_set_port(a: *mut c_void, port: c_int) -> c_int { crate::ports::fileman::vfn::<FnSelfInt>(a, 2)(a, port) }
unsafe fn abuse_tcpip_addr_store_string(a: *mut c_void, st: *mut c_char, len: c_int) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int)>(a, 6)(a, st, len)
}
unsafe fn abuse_tcpip_addr_copy(a: *mut c_void) -> *mut c_void { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> *mut c_void>(a, 5)(a) }
unsafe fn abuse_tcpip_sock_read_selectable(s: *mut c_void) { crate::ports::fileman::vfn::<FnSelfVoid>(s, 8)(s) }
unsafe fn abuse_tcpip_sock_read_unselectable(s: *mut c_void) { crate::ports::fileman::vfn::<FnSelfVoid>(s, 9)(s) }
unsafe fn abuse_tcpip_sock_write_selectable(s: *mut c_void) { crate::ports::fileman::vfn::<FnSelfVoid>(s, 10)(s) }
unsafe fn abuse_tcpip_sock_write_unselectable(s: *mut c_void) { crate::ports::fileman::vfn::<FnSelfVoid>(s, 11)(s) }
unsafe fn abuse_tcpip_sock_ready_to_read(s: *mut c_void) -> c_int { crate::ports::fileman::vfn::<FnSelf>(s, 1)(s) }
unsafe fn abuse_tcpip_sock_error(s: *mut c_void) -> c_int { crate::ports::fileman::vfn::<FnSelf>(s, 0)(s) }
unsafe fn abuse_tcpip_sock_write(s: *mut c_void, buf: *const c_void, size: c_int, addr: *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *const c_void, c_int, *mut c_void) -> c_int>(s, 3)(s, buf, size, addr)
}
unsafe fn abuse_tcpip_sock_read(s: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut *mut c_void) -> c_int>(s, 4)(s, buf, size, addr)
}
unsafe fn abuse_tcpip_sock_listen(s: *mut c_void, port: c_int) -> c_int { crate::ports::fileman::vfn::<FnSelfInt>(s, 12)(s, port) }
/// `delete s` on a net_socket: the deleting destructor (slot 7).
unsafe fn abuse_tcpip_sock_delete(s: *mut c_void) { crate::ports::fileman::vfn::<FnSelfVoid>(s, 7)(s) }
/// `new ip_address(sockaddr_in *a)`: net_address has no data, so the object is the vptr and the sockaddr.
unsafe fn abuse_tcpip_new_ip_address(a: *const SockAddrIn) -> *mut IpAddress {
    ws_new_ip_from(a) as *mut IpAddress
}
/// `new ip_address()`: the vptr only (the address is left as allocated, as in C++).
unsafe fn abuse_tcpip_new_ip_address_default() -> *mut IpAddress {
    let p = abuse_tcpip_op_new(size_of::<IpAddress>()) as *mut IpAddress;
    (*p)._vptr = IP_ADDRESS_VT.vptr();
    p
}
/// `new tcp_socket(fd)`: unix_fd(fd) (vptr, fd), then listening = 0.
unsafe fn abuse_tcpip_new_tcp_socket(fd: c_int) -> *mut c_void {
    let p = abuse_tcpip_op_new(12) as *mut u8; // vptr, fd, listening
    *(p as *mut *const c_void) = TCP_SOCKET_VT.vptr();
    *(p.add(4) as *mut c_int) = fd;
    *(p.add(8) as *mut c_int) = 0;
    p as *mut c_void
}
/// `new udp_socket(fd)`: unix_fd(fd) (vptr, fd).
unsafe fn abuse_tcpip_new_udp_socket(fd: c_int) -> *mut c_void {
    let p = abuse_tcpip_op_new(8) as *mut u8;
    *(p as *mut *const c_void) = UDP_SOCKET_VT.vptr();
    *(p.add(4) as *mut c_int) = fd;
    p as *mut c_void
}
unsafe fn abuse_tcpip_op_new(n: usize) -> *mut c_void { crate::ports::jmalloc::operator_new(n as u32) }
unsafe fn abuse_tcpip_op_delete(p: *mut c_void) { crate::ports::jmalloc::operator_delete(p) }

unsafe fn fd_zero(s: *mut FdSet) {
    (*s).fds_bits = [0; 32];
}

// ---- isllist<RequestItem*> (inc/isllist.hpp)
unsafe fn isl_end(l: *mut Isllist) -> *mut IsllNode {
    core::ptr::addr_of_mut!((*l).list) as *mut IsllNode
}
unsafe fn isl_begin(l: *mut Isllist) -> *mut IsllNode {
    (*l).list
}
unsafe fn isl_empty(l: *mut Isllist) -> bool {
    isl_begin(l) == isl_end(l)
}
unsafe fn isl_insert(l: *mut Isllist, item: *mut RequestItem) {
    let pos = isl_end(l);
    let p = abuse_tcpip_op_new(size_of::<IsllNode>()) as *mut IsllNode;
    (*p).data = item;
    (*p).next = (*pos).next;
    (*pos).next = p;
}
unsafe fn isl_erase(l: *mut Isllist) {
    let pos = isl_end(l);
    let p = (*pos).next;
    (*pos).next = (*p).next;
    abuse_tcpip_op_delete(p as *mut c_void);
}
unsafe fn isl_erase_all(l: *mut Isllist) {
    while !isl_empty(l) {
        isl_erase(l);
    }
}
// isllist::move_next(p, q) with p and q given as nodes (the sentinels in tcpip.c)
unsafe fn isl_move_next(p: *mut IsllNode, q: *mut IsllNode) {
    let tmp = (*p).next;
    if tmp == q {
        return;
    }
    (*p).next = (*tmp).next;
    (*tmp).next = (*q).next;
    (*q).next = tmp;
}

// ---- helpers for the 16-byte sockaddr_in
unsafe fn set_sin_addr(host: *mut SockAddrIn, tmp: &[c_char; 4]) {
    copy_nonoverlapping(tmp.as_ptr() as *const u8, (*host).sin_addr.as_mut_ptr(), 4);
}

// tcpip.c: unix_fd::read
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_unix_read(this: *mut UnixFd, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int {
    let tr = read((*this).fd, buf, size as usize) as c_int;
    if !addr.is_null() {
        *addr = null_mut();
    }
    tr
}

// tcpip.c: unix_fd::write
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_unix_write(this: *mut UnixFd, buf: *const c_void, size: c_int, addr: *mut c_void) -> c_int {
    if !addr.is_null() {
        fprintf(stderr, b"Cannot change address for this socket type\n\0".as_ptr() as *const c_char);
    }
    write((*this).fd, buf, size as usize) as c_int
}

// tcpip.c: unix_fd::broadcastable
pub unsafe extern "C" fn abuse_tcpip_unix_broadcastable(this: *mut UnixFd) {
    let mut zz: c_int = 0;
    if setsockopt((*this).fd, SOL_SOCKET, SO_BROADCAST, &mut zz as *mut c_int as *const c_void, 4) < 0 {
        fprintf(stderr, b"could not set socket option broadcast\0".as_ptr() as *const c_char);
    }
}

// tcpip.c: tcpip_protocol::tcpip_protocol (the members and the net_protocol base are built by the C++ constructor)
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_ctor(this: *mut TcpipProtocol) {
    fd_zero(&mut (*this).master_set);
    fd_zero(&mut (*this).master_write_set);
    fd_zero(&mut (*this).read_set);
    fd_zero(&mut (*this).exception_set);
    fd_zero(&mut (*this).write_set);
}

// tcpip.c: get_local_address
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_get_local_address(_this: *mut TcpipProtocol) -> *mut c_void {
    let mut my_name = [0 as c_char; 100];
    gethostname(my_name.as_mut_ptr(), 100);
    if my_name[0] < b'0' as c_char || my_name[0] > b'9' as c_char {
        let l_hn = gethostbyname(my_name.as_ptr());
        if !l_hn.is_null() {
            let a = abuse_tcpip_new_ip_address_default();
            memset(core::ptr::addr_of_mut!((*a).addr) as *mut c_void, 0, size_of::<SockAddrIn>());
            copy_nonoverlapping(*(*l_hn).h_addr_list as *const u8, (*a).addr.sin_addr.as_mut_ptr(), 4);
            return a as *mut c_void;
        } else {
            printf(b"Enter ip address:\0".as_ptr() as *const c_char);
            gets(my_name.as_mut_ptr());
        }
    }

    let mut tmp = [0 as c_char; 4];
    let mut np = my_name.as_mut_ptr();
    for i in 0..4 {
        let mut num: c_int = 0;
        while *np != 0 {
            if *np == b'.' as c_char {
                np = np.add(1);
                break;
            }
            num = num.wrapping_mul(10).wrapping_add(*np as c_int).wrapping_sub(b'0' as c_int);
            np = np.add(1);
        }
        tmp[i] = num as c_char;
    }

    let mut host: SockAddrIn = zeroed();
    host.sin_family = AF_INET as u16;
    set_sin_addr(&mut host, &tmp);
    abuse_tcpip_new_ip_address(&host) as *mut c_void
}

// tcpip.c: get_node_address. server_name is advanced in place, as in the C++ reference parameter.
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_get_node_address(
    _this: *mut TcpipProtocol,
    server_name: *mut *mut c_char,
    mut def_port: c_int,
    force_port: c_int,
) -> *mut c_void {
    let first = *server_name;
    if *first >= b'0' as c_char && *first <= b'9' as c_char {
        let mut tmp = [0 as c_char; 4];
        let mut np = first;
        for i in 0..4 {
            let mut num: c_int = 0;
            while *np != 0 && *np != b':' as c_char {
                if *np == b'.' as c_char {
                    np = np.add(1);
                    break;
                }
                num = num.wrapping_mul(10).wrapping_add(*np as c_int).wrapping_sub(b'0' as c_int);
                np = np.add(1);
            }
            tmp[i] = num as c_char;
            if (*np == b':' as c_char) && force_port == 0 {
                let mut x: c_int = 0;
                if sscanf(np.add(1), b"%d\0".as_ptr() as *const c_char, &mut x as *mut c_int) == 1 {
                    def_port = x;
                }
            }
        }
        let mut host: SockAddrIn = zeroed();
        host.sin_family = AF_INET as u16;
        host.sin_port = (def_port as u16).to_be();
        set_sin_addr(&mut host, &tmp);
        return abuse_tcpip_new_ip_address(&host) as *mut c_void;
    }

    let mut name = [0 as c_char; 256];
    let mut np = name.as_mut_ptr();
    let mut sn = first;
    while *sn != 0 && *sn != b':' as c_char && *sn != b'/' as c_char {
        *np = *sn;
        np = np.add(1);
        sn = sn.add(1);
    }
    *np = 0;
    if *sn == b':' as c_char {
        sn = sn.add(1);
        let mut port = [0 as c_char; 256];
        let mut p = port.as_mut_ptr();
        while *sn != 0 && *sn != b'/' as c_char {
            *p = *sn;
            p = p.add(1);
            sn = sn.add(1);
        }
        *p = 0;
        if force_port == 0 {
            let mut x: c_int = 0;
            if sscanf(port.as_ptr(), b"%d\0".as_ptr() as *const c_char, &mut x as *mut c_int) == 1 {
                def_port = x;
            } else {
                *server_name = sn;
                return null_mut();
            }
        }
    }
    if *sn == b'/' as c_char {
        sn = sn.add(1);
    }
    *server_name = sn;

    let hp = gethostbyname(name.as_ptr());
    if hp.is_null() {
        fprintf(stderr, b"unable to locate server named '%s'\n\0".as_ptr() as *const c_char, name.as_ptr());
        return null_mut();
    }
    let mut host: SockAddrIn = zeroed();
    host.sin_family = AF_INET as u16;
    host.sin_port = (def_port as u16).to_be();
    memcpy(
        core::ptr::addr_of_mut!(host.sin_addr) as *mut c_void,
        *(*hp).h_addr_list as *const c_void,
        (*hp).h_length as usize,
    );
    abuse_tcpip_new_ip_address(&host) as *mut c_void
}

// tcpip.c: connect_to_server
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_connect_to_server(_this: *mut TcpipProtocol, addr: *mut c_void, sock_type: c_int) -> *mut c_void {
    if abuse_tcpip_addr_protocol_type(addr) != PROTOCOL_IP {
        fprintf(stderr, b"Procotol type not supported in the executable\n\0".as_ptr() as *const c_char);
        return null_mut();
    }
    let socket_fd = socket(AF_INET, if sock_type == SOCKET_SECURE { SOCK_STREAM } else { SOCK_DGRAM }, 0);
    if socket_fd < 0 {
        fprintf(stderr, b"unable to create socket (too many open files?)\n\0".as_ptr() as *const c_char);
        return null_mut();
    }
    let mut zz: c_int = 0;
    if setsockopt(socket_fd, SOL_SOCKET, SO_REUSEADDR, &mut zz as *mut c_int as *const c_void, 4) < 0 {
        fprintf(stderr, b"could not set socket option reuseaddr\0".as_ptr() as *const c_char);
        return null_mut();
    }
    let ip = addr as *const IpAddress;
    if connect(socket_fd, core::ptr::addr_of!((*ip).addr) as *const SockAddr, 16) == -1 {
        fprintf(stderr, b"unable to connect\n\0".as_ptr() as *const c_char);
        close(socket_fd);
        return null_mut();
    }
    if sock_type == SOCKET_SECURE {
        abuse_tcpip_new_tcp_socket(socket_fd)
    } else {
        abuse_tcpip_new_udp_socket(socket_fd)
    }
}

// tcpip.c: create_listen_socket
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_create_listen_socket(_this: *mut TcpipProtocol, port: c_int, sock_type: c_int) -> *mut c_void {
    let socket_fd = socket(AF_INET, if sock_type == SOCKET_SECURE { SOCK_STREAM } else { SOCK_DGRAM }, 0);
    if socket_fd < 0 {
        fprintf(stderr, b"unable to create socket (too many open files?)\n\0".as_ptr() as *const c_char);
        return null_mut();
    }
    let mut zz: c_int = 0;
    if setsockopt(socket_fd, SOL_SOCKET, SO_REUSEADDR, &mut zz as *mut c_int as *const c_void, 4) < 0 {
        fprintf(stderr, b"could not set socket option reuseaddr\0".as_ptr() as *const c_char);
        return null_mut();
    }
    let s = if sock_type == SOCKET_SECURE { abuse_tcpip_new_tcp_socket(socket_fd) } else { abuse_tcpip_new_udp_socket(socket_fd) };
    if abuse_tcpip_sock_listen(s, port) == 0 {
        abuse_tcpip_sock_delete(s);
        return null_mut();
    }
    s
}

// tcpip.c: start_notify
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_start_notify(this: *mut TcpipProtocol, port: c_int, data: *const c_void, len: c_int) -> *mut c_void {
    if !(*this).responder.is_null() {
        abuse_tcpip_sock_delete((*this).responder);
        abuse_tcpip_op_delete((*this).bcast as *mut c_void);
        (*this).responder = null_mut();
    }

    let resp_len = strlen(notify_response.as_ptr() as *const c_char) as c_int;
    (*this).notify_len = len + resp_len + 1;
    strcpy((*this).notify_data.as_mut_ptr(), notify_response.as_ptr() as *const c_char);
    (*this).notify_data[resp_len as usize] = b'.' as c_char;
    memcpy(
        (*this).notify_data.as_mut_ptr().add(resp_len as usize + 1) as *mut c_void,
        data,
        len as usize,
    );

    (*this).notifier = abuse_tcpip_create_listen_socket(this, port, SOCKET_FAST);
    if !(*this).notifier.is_null() {
        abuse_tcpip_sock_read_selectable((*this).notifier);
        abuse_tcpip_sock_write_unselectable((*this).notifier);
    } else {
        fprintf(stderr, b"Couldn't start notifier\n\0".as_ptr() as *const c_char);
    }
    (*this).notifier
}

// tcpip.c: end_notify
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_end_notify(this: *mut TcpipProtocol) {
    if !(*this).notifier.is_null() {
        abuse_tcpip_sock_delete((*this).notifier);
    }
    (*this).notifier = null_mut();
    (*this).notify_len = 0;
}

// tcpip.c: handle_notification
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_handle_notification(this: *mut TcpipProtocol) -> c_int {
    if (*this).notifier.is_null() {
        return 0;
    }
    let notifier = (*this).notifier;
    if abuse_tcpip_sock_ready_to_read(notifier) != 0 {
        let mut buf = [0 as c_char; 513];
        let mut addr: *mut c_void = null_mut();
        let len = abuse_tcpip_sock_read(notifier, buf.as_mut_ptr() as *mut c_void, 512, &mut addr);
        if !addr.is_null() && len > 0 {
            buf[len as usize] = 0;
            if strcmp(buf.as_ptr(), notify_signature.as_ptr() as *const c_char) == 0 {
                abuse_tcpip_sock_write(notifier, (*this).notify_data.as_ptr() as *const c_void, (*this).notify_len, addr);
            }
            abuse_tcpip_op_delete(addr);
        }
        return 1;
    }
    if abuse_tcpip_sock_error(notifier) != 0 {
        fprintf(stderr, b"Error on notification socket!\n\0".as_ptr() as *const c_char);
        return 1;
    }
    0
}

// tcpip.c: find_address
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_find_address(this: *mut TcpipProtocol, port: c_int, name: *mut c_char) -> *mut c_void {
    let mut s = [0 as c_char; 256];

    abuse_tcpip_end_notify(this);

    if (*this).responder.is_null() {
        (*this).responder = abuse_tcpip_create_listen_socket(this, port, SOCKET_FAST);
        abuse_tcpip_sock_read_selectable((*this).responder);
        abuse_tcpip_sock_write_unselectable((*this).responder);
        (*this).bcast = abuse_tcpip_get_local_address(this) as *mut IpAddress;
        abuse_tcpip_addr_set_port((*this).bcast as *mut c_void, port);

        (*(*this).bcast).addr.sin_addr[3] = 255;
        abuse_tcpip_addr_store_string((*this).bcast as *mut c_void, s.as_mut_ptr(), 256);
        fprintf(stderr, b"Simulating broadcast to [%s]\n\0".as_ptr() as *const c_char, s.as_ptr());
        (*(*this).bcast).addr.sin_addr[3] = 0;
    }

    if !(*this).responder.is_null() {
        let bcast = (*this).bcast;
        for _ in 0..5 {
            let mut found = false;
            let mut p = isl_begin(core::ptr::addr_of_mut!((*this).servers));
            let pend = isl_end(core::ptr::addr_of_mut!((*this).servers));
            while !found && p != pend {
                if abuse_tcpip_addr_equal((*(*p).data).addr as *mut c_void, bcast as *mut c_void) != 0 {
                    found = true;
                }
                p = (*p).next;
            }
            let mut q = isl_begin(core::ptr::addr_of_mut!((*this).returned));
            let qend = isl_end(core::ptr::addr_of_mut!((*this).returned));
            while !found && q != qend {
                if abuse_tcpip_addr_equal((*(*q).data).addr as *mut c_void, bcast as *mut c_void) != 0 {
                    found = true;
                }
                q = (*q).next;
            }

            if !found {
                abuse_tcpip_sock_write((*this).responder, notify_signature.as_ptr() as *const c_void, strlen(notify_signature.as_ptr() as *const c_char) as c_int, bcast as *mut c_void);
                abuse_tcpip_select(this, 0);
            }
            (*bcast).addr.sin_addr[3] = (*bcast).addr.sin_addr[3].wrapping_add(1);

            abuse_tcpip_select(this, 0);

            if !isl_empty(core::ptr::addr_of_mut!((*this).servers)) {
                break;
            }
        }
    }

    if isl_empty(core::ptr::addr_of_mut!((*this).servers)) {
        return null_mut();
    }

    isl_move_next(
        isl_end(core::ptr::addr_of_mut!((*this).servers)),
        isl_end(core::ptr::addr_of_mut!((*this).returned)),
    );
    let first = isl_begin(core::ptr::addr_of_mut!((*this).returned));
    let ret = abuse_tcpip_addr_copy((*(*first).data).addr as *mut c_void);
    strcpy(name, (*(*first).data).name.as_ptr());
    ret
}

// tcpip.c: reset_find_list
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_reset_find_list(this: *mut TcpipProtocol) {
    for l in [core::ptr::addr_of_mut!((*this).servers), core::ptr::addr_of_mut!((*this).returned)] {
        let mut p = isl_begin(l);
        let end = isl_end(l);
        while p != end {
            abuse_tcpip_op_delete((*(*p).data).addr as *mut c_void);
            p = (*p).next;
        }
    }
    isl_erase_all(core::ptr::addr_of_mut!((*this).servers));
    isl_erase_all(core::ptr::addr_of_mut!((*this).returned));
}

// tcpip.c: handle_responder
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_handle_responder(this: *mut TcpipProtocol) -> c_int {
    if (*this).responder.is_null() {
        return 0;
    }
    let responder = (*this).responder;
    if abuse_tcpip_sock_ready_to_read(responder) != 0 {
        let mut buf = [0 as c_char; 513];
        let mut addr: *mut c_void = null_mut();
        let len = abuse_tcpip_sock_read(responder, buf.as_mut_ptr() as *mut c_void, 512, &mut addr);
        if !addr.is_null() && len > 0 {
            buf[len as usize] = 0;
            buf[4] = 0;
            if strcmp(buf.as_ptr(), notify_response.as_ptr() as *const c_char) == 0 {
                let mut found = false;
                let mut p = isl_begin(core::ptr::addr_of_mut!((*this).servers));
                let pend = isl_end(core::ptr::addr_of_mut!((*this).servers));
                while !found && p != pend {
                    if abuse_tcpip_addr_equal((*(*p).data).addr as *mut c_void, addr) != 0 {
                        found = true;
                    }
                    p = (*p).next;
                }
                let mut q = isl_begin(core::ptr::addr_of_mut!((*this).returned));
                let qend = isl_end(core::ptr::addr_of_mut!((*this).returned));
                while !found && q != qend {
                    if abuse_tcpip_addr_equal((*(*q).data).addr as *mut c_void, addr) != 0 {
                        found = true;
                    }
                    q = (*q).next;
                }

                if !found {
                    let r = abuse_tcpip_op_new(size_of::<RequestItem>()) as *mut RequestItem;
                    (*r).addr = addr as *mut IpAddress;
                    strcpy((*r).name.as_mut_ptr(), buf.as_ptr().add(5));
                    isl_insert(core::ptr::addr_of_mut!((*this).servers), r);
                }
            } else {
                abuse_tcpip_op_delete(addr);
            }
        }
        return 1;
    }
    if abuse_tcpip_sock_error(responder) != 0 {
        fprintf(stderr, b"Error on responder socket!\n\0".as_ptr() as *const c_char);
        return 1;
    }
    0
}

// tcpip.c: tcpip_protocol::select
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_select(this: *mut TcpipProtocol, block: c_int) -> c_int {
    (*this).read_set = (*this).master_set;
    (*this).exception_set = (*this).master_set;
    (*this).write_set = (*this).master_write_set;
    let mut ret: c_int;
    if block != 0 {
        ret = 0;
        while ret == 0 {
            ret = c_select(FD_SETSIZE, &mut (*this).read_set, &mut (*this).write_set, &mut (*this).exception_set, null_mut());
            if abuse_tcpip_handle_notification(this) != 0 {
                ret -= 1;
            }
            if abuse_tcpip_handle_responder(this) != 0 {
                ret -= 1;
            }
        }
    } else {
        let mut tv = Timeval { tv_sec: 0, tv_usec: 0 };
        ret = c_select(FD_SETSIZE, &mut (*this).read_set, &mut (*this).write_set, &mut (*this).exception_set, &mut tv);
        if abuse_tcpip_handle_notification(this) != 0 {
            ret -= 1;
        }
        if abuse_tcpip_handle_responder(this) != 0 {
            ret -= 1;
        }
    }
    ret
}

// tcpip.c: tcpip_protocol::cleanup
#[no_mangle]
pub unsafe extern "C" fn abuse_tcpip_cleanup(this: *mut TcpipProtocol) {
    if !(*this).notifier.is_null() {
        abuse_tcpip_end_notify(this);
    }
    abuse_tcpip_reset_find_list(this);
    if !(*this).responder.is_null() {
        abuse_tcpip_sock_delete((*this).responder);
        abuse_tcpip_op_delete((*this).bcast as *mut c_void);
        (*this).responder = null_mut();
    }
}

// ---- vtables, the global `tcpip` and the Itanium names (PLAN 4.5b F6b3). The virtual slots follow the declaration
// order in sock.hpp (net_address, net_socket, net_protocol) and tcpip.hpp. No typeinfo (-fno-rtti).
#[repr(C)]
pub struct NetAddressVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub protocol_type: unsafe extern "C" fn(*const c_void) -> c_int,
    pub equal: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    pub set_port: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pub get_port: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub print: unsafe extern "C" fn(*mut c_void),
    pub copy: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub store_string: unsafe extern "C" fn(*mut c_void, *mut c_char, c_int),
}
#[repr(C)]
pub struct NetSocketVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub error: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub ready_to_read: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub ready_to_write: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub write: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut c_void) -> c_int,
    pub read: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut *mut c_void) -> c_int,
    pub get_fd: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub d1: unsafe extern "C" fn(*mut c_void),
    pub d0: unsafe extern "C" fn(*mut c_void),
    pub read_selectable: unsafe extern "C" fn(*mut c_void),
    pub read_unselectable: unsafe extern "C" fn(*mut c_void),
    pub write_selectable: unsafe extern "C" fn(*mut c_void),
    pub write_unselectable: unsafe extern "C" fn(*mut c_void),
    pub listen: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pub accept: unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void,
}
#[repr(C)]
pub struct NetProtocolVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub get_local_address: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    pub get_node_address: unsafe extern "C" fn(*mut c_void, *mut *mut c_char, c_int, c_int) -> *mut c_void,
    pub connect_to_server: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int) -> *mut c_void,
    pub create_listen_socket: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> *mut c_void,
    pub installed: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub name: unsafe extern "C" fn(*mut c_void) -> *mut c_char,
    pub select: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pub cleanup: unsafe extern "C" fn(*mut c_void),
    pub start_notify: unsafe extern "C" fn(*mut c_void, c_int, *const c_void, c_int) -> *mut c_void,
    pub end_notify: unsafe extern "C" fn(*mut c_void),
    pub find_address: unsafe extern "C" fn(*mut c_void, c_int, *mut c_char) -> *mut c_void,
    pub reset_find_list: unsafe extern "C" fn(*mut c_void),
    pub d1: unsafe extern "C" fn(*mut c_void),
    pub d0: unsafe extern "C" fn(*mut c_void),
}
unsafe impl Sync for NetAddressVt {}
unsafe impl Sync for NetSocketVt {}
unsafe impl Sync for NetProtocolVt {}
impl NetAddressVt { pub fn vptr(&'static self) -> *const c_void { (self as *const Self as *const u8).wrapping_add(8) as *const c_void } }
impl NetSocketVt { pub fn vptr(&'static self) -> *const c_void { (self as *const Self as *const u8).wrapping_add(8) as *const c_void } }
impl NetProtocolVt { pub fn vptr(&'static self) -> *const c_void { (self as *const Self as *const u8).wrapping_add(8) as *const c_void } }

extern "C" {
    #[link_name = "_ZdlPv"]
    fn op_delete_ws(p: *mut c_void);
    #[link_name = "_Znwj"]
    fn op_new_ws(n: u32) -> *mut c_void;
    #[link_name = "_ZN12net_protocol5firstE"]
    static mut net_protocol_first_ws: *mut net_protocol;
    #[link_name = "bind"]
    fn bind_ws(fd: c_int, addr: *const SockAddrIn, len: u32) -> c_int;
    #[link_name = "listen"]
    fn listen_ws(fd: c_int, backlog: c_int) -> c_int;
    #[link_name = "accept"]
    fn accept_ws(fd: c_int, addr: *mut SockAddrIn, len: *mut u32) -> c_int;
    #[link_name = "recv"]
    fn recv_ws(fd: c_int, buf: *mut c_void, n: usize, flags: c_int) -> isize;
    #[link_name = "recvfrom"]
    fn recvfrom_ws(fd: c_int, buf: *mut c_void, n: usize, flags: c_int, addr: *mut SockAddrIn, len: *mut u32) -> isize;
    #[link_name = "sendto"]
    fn sendto_ws(fd: c_int, buf: *const c_void, n: usize, flags: c_int, addr: *const SockAddrIn, len: u32) -> isize;
}

// fd_set bit helpers (glibc on i386: 32-bit words)
#[inline(always)]
unsafe fn ws_isset(s: *const FdSet, fd: c_int) -> c_int {
    (((*s).fds_bits[(fd as usize) / 32] >> ((fd as u32) % 32)) & 1) as c_int
}
#[inline(always)]
unsafe fn ws_set(s: *mut FdSet, fd: c_int) {
    (*s).fds_bits[(fd as usize) / 32] |= 1u32 << ((fd as u32) % 32);
}
#[inline(always)]
unsafe fn ws_clr(s: *mut FdSet, fd: c_int) {
    (*s).fds_bits[(fd as usize) / 32] &= !(1u32 << ((fd as u32) % 32));
}
#[inline(always)]
unsafe fn ws_fd_of(this: *mut c_void) -> c_int { (*(this as *mut UnixFd)).fd }

// ---- ip_address (tcpip.hpp:33-70). Every slot is an override of net_address.
unsafe extern "C" fn ws_ip_protocol_type(_this: *const c_void) -> c_int { 0 } // net_address::IP
unsafe extern "C" fn ws_ip_equal(this: *const c_void, who: *const c_void) -> c_int {
    let a = this as *const IpAddress;
    let b = who as *const IpAddress;
    if (*a).addr.sin_addr == (*b).addr.sin_addr { 1 } else { 0 }
}
unsafe extern "C" fn ws_ip_set_port(this: *mut c_void, port: c_int) -> c_int {
    (*(this as *mut IpAddress)).addr.sin_port = (port as u16).to_be();
    1
}
unsafe extern "C" fn ws_ip_get_port(this: *mut c_void) -> c_int {
    (*(this as *mut IpAddress)).addr.sin_port.to_be() as c_int
}
unsafe extern "C" fn ws_ip_print(this: *mut c_void) {
    let c = (*(this as *mut IpAddress)).addr.sin_addr;
    fprintf(stderr, b"%d.%d.%d.%d ".as_ptr() as *const c_char, c[0] as c_int, c[1] as c_int, c[2] as c_int, c[3] as c_int);
}
unsafe extern "C" fn ws_ip_copy(this: *mut c_void) -> *mut c_void {
    // new ip_address(&addr)
    let p = op_new_ws(core::mem::size_of::<IpAddress>() as u32) as *mut IpAddress;
    (*p)._vptr = IP_ADDRESS_VT.vptr();
    (*p).addr = (*(this as *mut IpAddress)).addr;
    p as *mut c_void
}
unsafe extern "C" fn ws_ip_store_string(this: *mut c_void, st: *mut c_char, st_length: c_int) {
    // sprintf(buf, "%d.%d.%d.%d:%d", c[0..3], htons(port)); strncpy(st, buf, len); st[len-1] = 0;
    let a = &*(this as *mut IpAddress);
    let c = a.addr.sin_addr;
    let mut buf = [0u8; 100];
    let mut n = 0usize;
    let mut i = 0;
    while i < 4 {
        ws_put_dec(&mut buf, &mut n, c[i] as u32);
        buf[n] = if i < 3 { b'.' } else { b':' };
        n += 1;
        i += 1;
    }
    ws_put_dec(&mut buf, &mut n, a.addr.sin_port.to_be() as u32);
    let len = st_length.max(0) as usize;
    let mut k = 0usize;
    while k < len {
        *st.add(k) = if k < n { buf[k] as c_char } else { 0 };
        k += 1;
    }
    if len > 0 { *st.add(len - 1) = 0; }
}
unsafe fn ws_put_dec(buf: &mut [u8; 100], pos: &mut usize, mut v: u32) {
    let mut tmp = [0u8; 10];
    let mut k = 0usize;
    loop {
        tmp[k] = b'0' + (v % 10) as u8;
        v /= 10;
        k += 1;
        if v == 0 { break; }
    }
    while k > 0 {
        k -= 1;
        buf[*pos] = tmp[k];
        *pos += 1;
    }
}
#[export_name = "_ZTV10ip_address"]
pub static IP_ADDRESS_VT: NetAddressVt = NetAddressVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    protocol_type: ws_ip_protocol_type,
    equal: ws_ip_equal,
    set_port: ws_ip_set_port,
    get_port: ws_ip_get_port,
    print: ws_ip_print,
    copy: ws_ip_copy,
    store_string: ws_ip_store_string,
};

// ---- unix_fd (tcpip.hpp:119-147) and the net_socket defaults (sock.hpp)
unsafe extern "C" fn ws_unix_error(this: *mut c_void) -> c_int { ws_isset(&raw const tcpip.exception_set, ws_fd_of(this)) }
unsafe extern "C" fn ws_unix_ready_to_read(this: *mut c_void) -> c_int { ws_isset(&raw const tcpip.read_set, ws_fd_of(this)) }
unsafe extern "C" fn ws_unix_ready_to_write(this: *mut c_void) -> c_int {
    // select(FD_SETSIZE, NULL, &write_check, NULL, &tv) with a zero timeout
    let fd = ws_fd_of(this);
    let mut tv = Timeval { tv_sec: 0, tv_usec: 0 };
    let mut write_check: FdSet = FdSet { fds_bits: [0; 32] };
    ws_set(&raw mut write_check, fd);
    c_select(1024, core::ptr::null_mut(), &raw mut write_check, core::ptr::null_mut(), &raw mut tv);
    ws_isset(&raw const write_check, fd)
}
unsafe extern "C" fn ws_unix_write(this: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut c_void) -> c_int {
    abuse_tcpip_unix_write(this as *mut UnixFd, buf, size, addr)
}
unsafe extern "C" fn ws_unix_read(this: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int {
    abuse_tcpip_unix_read(this as *mut UnixFd, buf, size, addr)
}
unsafe extern "C" fn ws_unix_get_fd(this: *mut c_void) -> c_int { ws_fd_of(this) }
unsafe extern "C" fn ws_unix_read_selectable(this: *mut c_void) { ws_set(&raw mut tcpip.master_set, ws_fd_of(this)) }
unsafe extern "C" fn ws_unix_read_unselectable(this: *mut c_void) { ws_clr(&raw mut tcpip.master_set, ws_fd_of(this)) }
unsafe extern "C" fn ws_unix_write_selectable(this: *mut c_void) { ws_set(&raw mut tcpip.master_write_set, ws_fd_of(this)) }
unsafe extern "C" fn ws_unix_write_unselectable(this: *mut c_void) { ws_clr(&raw mut tcpip.master_write_set, ws_fd_of(this)) }
// ~unix_fd: read_unselectable(); write_unselectable(); close(fd);
unsafe extern "C" fn ws_unix_d1(this: *mut c_void) {
    ws_unix_read_unselectable(this);
    ws_unix_write_unselectable(this);
    close(ws_fd_of(this));
}
unsafe extern "C" fn ws_unix_d0(this: *mut c_void) {
    ws_unix_d1(this);
    op_delete_ws(this);
}
// net_socket defaults (sock.hpp: listen returns 0, accept sets from=0 and returns 0)
unsafe extern "C" fn ws_sock_listen_default(_this: *mut c_void, _port: c_int) -> c_int { 0 }
unsafe extern "C" fn ws_sock_accept_default(_this: *mut c_void, from: *mut *mut c_void) -> *mut c_void {
    *from = core::ptr::null_mut();
    core::ptr::null_mut()
}
#[export_name = "_ZTV7unix_fd"]
pub static UNIX_FD_VT: NetSocketVt = NetSocketVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    error: ws_unix_error,
    ready_to_read: ws_unix_ready_to_read,
    ready_to_write: ws_unix_ready_to_write,
    write: ws_unix_write,
    read: ws_unix_read,
    get_fd: ws_unix_get_fd,
    d1: ws_unix_d1,
    d0: ws_unix_d0,
    read_selectable: ws_unix_read_selectable,
    read_unselectable: ws_unix_read_unselectable,
    write_selectable: ws_unix_write_selectable,
    write_unselectable: ws_unix_write_unselectable,
    listen: ws_sock_listen_default,
    accept: ws_sock_accept_default,
};

// tcp_socket (tcpip.hpp:149-191): { int listening; } after the unix_fd base.
#[repr(C)]
pub struct TcpSocketObj {
    pub _vptr: *const c_void,
    pub fd: c_int,
    pub listening: c_int,
}
unsafe extern "C" fn ws_tcp_listen(this: *mut c_void, port: c_int) -> c_int {
    let fd = ws_fd_of(this);
    let mut host: SockAddrIn = zeroed();
    host.sin_family = 2; // AF_INET
    host.sin_port = (port as u16).to_be();
    host.sin_addr = [0; 4]; // INADDR_ANY
    if bind_ws(fd, &raw const host, size_of::<SockAddrIn>() as u32) == -1 {
        fprintf(stderr, b"net driver : could not bind socket to port %d\n ".as_ptr() as *const c_char, port);
        return 0;
    }
    if listen_ws(fd, 5) == -1 {
        fprintf(stderr, b"net driver : could not listen to socket on port %d\n ".as_ptr() as *const c_char, port);
        return 0;
    }
    (*(this as *mut TcpSocketObj)).listening = 1;
    1
}
unsafe extern "C" fn ws_tcp_accept(this: *mut c_void, addr: *mut *mut c_void) -> *mut c_void {
    if (*(this as *mut TcpSocketObj)).listening != 0 {
        let mut from: SockAddrIn = zeroed();
        let mut addr_len = size_of::<SockAddrIn>() as u32;
        let new_fd = accept_ws(ws_fd_of(this), &raw mut from, &raw mut addr_len);
        if new_fd >= 0 {
            *addr = ws_new_ip_from(&from);
            return abuse_tcpip_new_tcp_socket(new_fd);
        }
        *addr = core::ptr::null_mut();
        return core::ptr::null_mut();
    }
    core::ptr::null_mut()
}
unsafe fn ws_new_ip_from(from: *const SockAddrIn) -> *mut c_void {
    // new ip_address(&from)
    let p = op_new_ws(size_of::<IpAddress>() as u32) as *mut IpAddress;
    (*p)._vptr = IP_ADDRESS_VT.vptr();
    (*p).addr = *from;
    p as *mut c_void
}
#[export_name = "_ZTV10tcp_socket"]
pub static TCP_SOCKET_VT: NetSocketVt = NetSocketVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    error: ws_unix_error,
    ready_to_read: ws_unix_ready_to_read,
    ready_to_write: ws_unix_ready_to_write,
    write: ws_unix_write,
    read: ws_unix_read,
    get_fd: ws_unix_get_fd,
    d1: ws_unix_d1,
    d0: ws_unix_d0,
    read_selectable: ws_unix_read_selectable,
    read_unselectable: ws_unix_read_unselectable,
    write_selectable: ws_unix_write_selectable,
    write_unselectable: ws_unix_write_unselectable,
    listen: ws_tcp_listen,
    accept: ws_tcp_accept,
};

// udp_socket (tcpip.hpp:193-): read, write and listen are its own; accept is the default.
unsafe extern "C" fn ws_udp_read(this: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int {
    let fd = ws_fd_of(this);
    if !addr.is_null() {
        let ip = op_new_ws(size_of::<IpAddress>() as u32) as *mut IpAddress;
        (*ip)._vptr = IP_ADDRESS_VT.vptr();
        *addr = ip as *mut c_void;
        let mut addr_size = size_of::<SockAddrIn>() as u32;
        recvfrom_ws(fd, buf, size as usize, 0, &raw mut (*ip).addr, &raw mut addr_size) as c_int
    } else {
        recv_ws(fd, buf, size as usize, 0) as c_int
    }
}
unsafe extern "C" fn ws_udp_write(this: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut c_void) -> c_int {
    let fd = ws_fd_of(this);
    if !addr.is_null() {
        sendto_ws(fd, buf, size as usize, 0, &raw const (*(addr as *mut IpAddress)).addr, size_of::<SockAddrIn>() as u32) as c_int
    } else {
        write(fd, buf, size as usize) as c_int
    }
}
unsafe extern "C" fn ws_udp_listen(this: *mut c_void, port: c_int) -> c_int {
    let fd = ws_fd_of(this);
    let mut host: SockAddrIn = zeroed();
    host.sin_family = 2;
    host.sin_port = (port as u16).to_be();
    host.sin_addr = [0; 4];
    if bind_ws(fd, &raw const host, size_of::<SockAddrIn>() as u32) == -1 {
        fprintf(stderr, b"net driver : could not bind socket to port %d\n ".as_ptr() as *const c_char, port);
        return 0;
    }
    1
}
#[export_name = "_ZTV10udp_socket"]
pub static UDP_SOCKET_VT: NetSocketVt = NetSocketVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    error: ws_unix_error,
    ready_to_read: ws_unix_ready_to_read,
    ready_to_write: ws_unix_ready_to_write,
    write: ws_udp_write,
    read: ws_udp_read,
    get_fd: ws_unix_get_fd,
    d1: ws_unix_d1,
    d0: ws_unix_d0,
    read_selectable: ws_unix_read_selectable,
    read_unselectable: ws_unix_read_unselectable,
    write_selectable: ws_unix_write_selectable,
    write_unselectable: ws_unix_write_unselectable,
    listen: ws_udp_listen,
    accept: ws_sock_accept_default,
};

// ---- tcpip_protocol (tcpip.hpp:72-117). Its vtable slots forward to the bodies above.
unsafe extern "C" fn ws_pr_get_local_address(this: *mut c_void) -> *mut c_void { abuse_tcpip_get_local_address(this as *mut TcpipProtocol) }
unsafe extern "C" fn ws_pr_get_node_address(this: *mut c_void, server_name: *mut *mut c_char, def_port: c_int, force_port: c_int) -> *mut c_void {
    abuse_tcpip_get_node_address(this as *mut TcpipProtocol, server_name, def_port, force_port)
}
unsafe extern "C" fn ws_pr_connect_to_server(this: *mut c_void, addr: *mut c_void, sock_type: c_int) -> *mut c_void {
    abuse_tcpip_connect_to_server(this as *mut TcpipProtocol, addr, sock_type)
}
unsafe extern "C" fn ws_pr_create_listen_socket(this: *mut c_void, port: c_int, sock_type: c_int) -> *mut c_void {
    abuse_tcpip_create_listen_socket(this as *mut TcpipProtocol, port, sock_type)
}
unsafe extern "C" fn ws_pr_installed(_this: *mut c_void) -> c_int { 1 }
unsafe extern "C" fn ws_pr_name(_this: *mut c_void) -> *mut c_char { b"UNIX generic TCPIP\0".as_ptr() as *mut c_char }
unsafe extern "C" fn ws_pr_select(this: *mut c_void, block: c_int) -> c_int { abuse_tcpip_select(this as *mut TcpipProtocol, block) }
unsafe extern "C" fn ws_pr_cleanup(this: *mut c_void) { abuse_tcpip_cleanup(this as *mut TcpipProtocol) }
unsafe extern "C" fn ws_pr_start_notify(this: *mut c_void, port: c_int, data: *const c_void, len: c_int) -> *mut c_void {
    abuse_tcpip_start_notify(this as *mut TcpipProtocol, port, data, len)
}
unsafe extern "C" fn ws_pr_end_notify(this: *mut c_void) { abuse_tcpip_end_notify(this as *mut TcpipProtocol) }
unsafe extern "C" fn ws_pr_find_address(this: *mut c_void, port: c_int, name: *mut c_char) -> *mut c_void {
    abuse_tcpip_find_address(this as *mut TcpipProtocol, port, name)
}
unsafe extern "C" fn ws_pr_reset_find_list(this: *mut c_void) { abuse_tcpip_reset_find_list(this as *mut TcpipProtocol) }
// ~tcpip_protocol: cleanup(); then ~net_protocol (its cleanup is a no-op)
unsafe extern "C" fn ws_pr_d1(this: *mut c_void) { ws_pr_cleanup(this) }
unsafe extern "C" fn ws_pr_d0(this: *mut c_void) {
    ws_pr_d1(this);
    op_delete_ws(this);
}
#[export_name = "_ZTV14tcpip_protocol"]
pub static TCPIP_PROTOCOL_VT: NetProtocolVt = NetProtocolVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    get_local_address: ws_pr_get_local_address,
    get_node_address: ws_pr_get_node_address,
    connect_to_server: ws_pr_connect_to_server,
    create_listen_socket: ws_pr_create_listen_socket,
    installed: ws_pr_installed,
    name: ws_pr_name,
    select: ws_pr_select,
    cleanup: ws_pr_cleanup,
    start_notify: ws_pr_start_notify,
    end_notify: ws_pr_end_notify,
    find_address: ws_pr_find_address,
    reset_find_list: ws_pr_reset_find_list,
    d1: ws_pr_d1,
    d0: ws_pr_d0,
};

/// `tcpip_protocol::tcpip_protocol()`: the net_protocol base (vptr, debug off, linked into the protocol list),
/// then the members (notifier, notify_len, responder, and the two isllists as sentinels), then the body.
pub unsafe fn tcpip_ctor_body(this: *mut TcpipProtocol) {
    (*this).base._vptr = TCPIP_PROTOCOL_VT.vptr();
    (*this).base.debug_setting = 0;
    (*this).base.next = net_protocol_first_ws;
    net_protocol_first_ws = &raw mut (*this).base;
    (*this).notifier = null_mut();
    (*this).notify_len = 0;
    (*this).responder = null_mut();
    // isllist() { list = (list_node *)&list; } (a sentinel that points at its own field)
    (*this).servers.list = &raw mut (*this).servers.list as *mut IsllNode;
    (*this).returned.list = &raw mut (*this).returned.list as *mut IsllNode;
    abuse_tcpip_ctor(this);
}
#[export_name = "_ZN14tcpip_protocolC2Ev"]
pub unsafe extern "C" fn tcpip_ctor_c2(this: *mut TcpipProtocol) { tcpip_ctor_body(this) }
#[export_name = "_ZN14tcpip_protocolC1Ev"]
pub unsafe extern "C" fn tcpip_ctor_c1(this: *mut TcpipProtocol) { tcpip_ctor_body(this) }
#[export_name = "_ZN14tcpip_protocolD2Ev"]
pub unsafe extern "C" fn tcpip_dtor_d2(this: *mut TcpipProtocol) { ws_pr_cleanup(this as *mut c_void) }
#[export_name = "_ZN14tcpip_protocolD1Ev"]
pub unsafe extern "C" fn tcpip_dtor_d1(this: *mut TcpipProtocol) { ws_pr_cleanup(this as *mut c_void) }

/// The C++ global `tcpip_protocol tcpip;` (tcpip.cc), constructed by static_init from game_main.
#[no_mangle]
pub static mut tcpip: TcpipProtocol = unsafe { zeroed() };
pub unsafe fn static_init() {
    tcpip_ctor_body(&raw mut tcpip);
}

// Non-virtual exports of the shim (their C++ names are used by the C++ harness and by the C++ tramps).
#[export_name = "_ZN7unix_fd13broadcastableEv"]
pub unsafe extern "C" fn unix_fd_broadcastable_x(this: *mut UnixFd) { abuse_tcpip_unix_broadcastable(this) }
#[export_name = "_ZN7unix_fd6get_fdEv"]
pub unsafe extern "C" fn unix_fd_get_fd_x(this: *mut UnixFd) -> c_int { (*this).fd }
#[export_name = "_ZN7unix_fdD2Ev"]
pub unsafe extern "C" fn unix_fd_dtor_d2(this: *mut c_void) { ws_unix_d1(this) }
#[export_name = "_ZN7unix_fdD1Ev"]
pub unsafe extern "C" fn unix_fd_dtor_d1(this: *mut c_void) { ws_unix_d1(this) }
#[export_name = "_ZN7unix_fdD0Ev"]
pub unsafe extern "C" fn unix_fd_dtor_d0(this: *mut c_void) { ws_unix_d0(this) }
#[export_name = "_ZN10net_socket6listenEi"]
pub unsafe extern "C" fn net_socket_listen_x(this: *mut c_void, port: c_int) -> c_int { ws_sock_listen_default(this, port) }
#[export_name = "_ZN10net_socket6acceptERP11net_address"]
pub unsafe extern "C" fn net_socket_accept_x(this: *mut c_void, from: *mut *mut c_void) -> *mut c_void { ws_sock_accept_default(this, from) }

// Itanium names of the methods that the shim defined out of line (called by name from C++ code).
#[export_name = "_ZN14tcpip_protocol10end_notifyEv"]
pub unsafe extern "C" fn tp_end_notify_x(this: *mut c_void) { ws_pr_end_notify(this) }
#[export_name = "_ZN14tcpip_protocol12find_addressEiPc"]
pub unsafe extern "C" fn tp_find_address_x(this: *mut c_void, port: c_int, name: *mut c_char) -> *mut c_void { ws_pr_find_address(this, port, name) }
#[export_name = "_ZN14tcpip_protocol12start_notifyEiPvi"]
pub unsafe extern "C" fn tp_start_notify_x(this: *mut c_void, port: c_int, data: *const c_void, len: c_int) -> *mut c_void { ws_pr_start_notify(this, port, data, len) }
#[export_name = "_ZN14tcpip_protocol15reset_find_listEv"]
pub unsafe extern "C" fn tp_reset_find_list_x(this: *mut c_void) { ws_pr_reset_find_list(this) }
#[export_name = "_ZN14tcpip_protocol16get_node_addressERPcii"]
pub unsafe extern "C" fn tp_get_node_address_x(this: *mut c_void, server_name: *mut *mut c_char, def_port: c_int, force_port: c_int) -> *mut c_void { ws_pr_get_node_address(this, server_name, def_port, force_port) }
#[export_name = "_ZN14tcpip_protocol16handle_responderEv"]
pub unsafe extern "C" fn tp_handle_responder_x(this: *mut TcpipProtocol) -> c_int { abuse_tcpip_handle_responder(this) }
#[export_name = "_ZN14tcpip_protocol17connect_to_serverEP11net_addressN10net_socket11socket_typeE"]
pub unsafe extern "C" fn tp_connect_to_server_x(this: *mut c_void, addr: *mut c_void, sock_type: c_int) -> *mut c_void { ws_pr_connect_to_server(this, addr, sock_type) }
#[export_name = "_ZN14tcpip_protocol17get_local_addressEv"]
pub unsafe extern "C" fn tp_get_local_address_x(this: *mut c_void) -> *mut c_void { ws_pr_get_local_address(this) }
#[export_name = "_ZN14tcpip_protocol19handle_notificationEv"]
pub unsafe extern "C" fn tp_handle_notification_x(this: *mut TcpipProtocol) -> c_int { abuse_tcpip_handle_notification(this) }
#[export_name = "_ZN14tcpip_protocol20create_listen_socketEiN10net_socket11socket_typeE"]
pub unsafe extern "C" fn tp_create_listen_socket_x(this: *mut c_void, port: c_int, sock_type: c_int) -> *mut c_void { ws_pr_create_listen_socket(this, port, sock_type) }
#[export_name = "_ZN14tcpip_protocol4nameEv"]
pub unsafe extern "C" fn tp_name_x(this: *mut c_void) -> *mut c_char { ws_pr_name(this) }
#[export_name = "_ZN14tcpip_protocol6selectEi"]
pub unsafe extern "C" fn tp_select_x(this: *mut c_void, block: c_int) -> c_int { ws_pr_select(this, block) }
#[export_name = "_ZN14tcpip_protocol7cleanupEv"]
pub unsafe extern "C" fn tp_cleanup_x(this: *mut c_void) { ws_pr_cleanup(this) }
#[export_name = "_ZN14tcpip_protocol9installedEv"]
pub unsafe extern "C" fn tp_installed_x(this: *mut c_void) -> c_int { ws_pr_installed(this) }
#[export_name = "_ZN7unix_fd5errorEv"]
pub unsafe extern "C" fn unix_error_x(this: *mut c_void) -> c_int { ws_unix_error(this) }
#[export_name = "_ZN7unix_fd13ready_to_readEv"]
pub unsafe extern "C" fn unix_ready_to_read_x(this: *mut c_void) -> c_int { ws_unix_ready_to_read(this) }
#[export_name = "_ZN7unix_fd14ready_to_writeEv"]
pub unsafe extern "C" fn unix_ready_to_write_x(this: *mut c_void) -> c_int { ws_unix_ready_to_write(this) }
#[export_name = "_ZN7unix_fd5writeEPviP11net_address"]
pub unsafe extern "C" fn unix_write_x(this: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut c_void) -> c_int { ws_unix_write(this, buf, size, addr) }
#[export_name = "_ZN7unix_fd4readEPviPP11net_address"]
pub unsafe extern "C" fn unix_read_x(this: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int { ws_unix_read(this, buf, size, addr) }
#[export_name = "_ZN7unix_fd15read_selectableEv"]
pub unsafe extern "C" fn unix_read_selectable_x(this: *mut c_void) { ws_unix_read_selectable(this) }
#[export_name = "_ZN7unix_fd17read_unselectableEv"]
pub unsafe extern "C" fn unix_read_unselectable_x(this: *mut c_void) { ws_unix_read_unselectable(this) }
#[export_name = "_ZN7unix_fd16write_selectableEv"]
pub unsafe extern "C" fn unix_write_selectable_x(this: *mut c_void) { ws_unix_write_selectable(this) }
#[export_name = "_ZN7unix_fd18write_unselectableEv"]
pub unsafe extern "C" fn unix_write_unselectable_x(this: *mut c_void) { ws_unix_write_unselectable(this) }
