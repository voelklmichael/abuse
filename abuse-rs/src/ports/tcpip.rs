//! abuse/src/net/mac/tcpip.c -- literal port of tcpip_protocol and the out-of-line members of unix_fd.
//!
//! The classes stay in C++ (tcpip.hpp): shim/tcpip.cc owns the vtables (the key functions are defined there),
//! the global `tcpip`, and forwards each out-of-line member to the `abuse_tcpip_*` functions below. Virtual calls
//! on net_address / net_socket and the `new` of the socket and address classes go through
//! shim/common/tramp_tcpip.cc. The isllist<RequestItem*> template is mirrored (same node layout, sentinel = the
//! address of the `list` field).
//!
//! Behaviour kept as in C++:
//! - reset_find_list frees the addresses of the RequestItems but not the RequestItems themselves.
//! - handle_responder keeps (does not free) an address that it does not store.
//! - get_node_address copies the name into a 256-byte local without a bound, as the C++ does.
//! - the debug output that the C++ compiles in unconditionally (`Simulating broadcast`) is printed to stderr.
//! - signed arithmetic in the address parsing wraps instead of trapping (C leaves it undefined).
#![allow(non_snake_case, dead_code)]
use core::ffi::{c_char, c_int, c_long, c_void};
use core::mem::{size_of, zeroed};
use core::ptr::{copy_nonoverlapping, null_mut};

use crate::types::tcpip::{FdSet, IpAddress, IsllNode, Isllist, RequestItem, SockAddrIn, TcpipProtocol, UnixFd};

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
    fn abuse_tcpip_addr_protocol_type(a: *mut c_void) -> c_int;
    fn abuse_tcpip_addr_equal(a: *mut c_void, b: *mut c_void) -> c_int;
    fn abuse_tcpip_addr_set_port(a: *mut c_void, port: c_int) -> c_int;
    fn abuse_tcpip_addr_store_string(a: *mut c_void, st: *mut c_char, len: c_int);
    fn abuse_tcpip_addr_copy(a: *mut c_void) -> *mut c_void;
    fn abuse_tcpip_new_ip_address(a: *const SockAddrIn) -> *mut IpAddress;
    fn abuse_tcpip_new_ip_address_default() -> *mut IpAddress;
    fn abuse_tcpip_new_tcp_socket(fd: c_int) -> *mut c_void;
    fn abuse_tcpip_new_udp_socket(fd: c_int) -> *mut c_void;
    fn abuse_tcpip_sock_read_selectable(s: *mut c_void);
    fn abuse_tcpip_sock_read_unselectable(s: *mut c_void);
    fn abuse_tcpip_sock_write_selectable(s: *mut c_void);
    fn abuse_tcpip_sock_write_unselectable(s: *mut c_void);
    fn abuse_tcpip_sock_ready_to_read(s: *mut c_void) -> c_int;
    fn abuse_tcpip_sock_error(s: *mut c_void) -> c_int;
    fn abuse_tcpip_sock_write(s: *mut c_void, buf: *const c_void, size: c_int, addr: *mut c_void) -> c_int;
    fn abuse_tcpip_sock_read(s: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int;
    fn abuse_tcpip_sock_listen(s: *mut c_void, port: c_int) -> c_int;
    fn abuse_tcpip_sock_delete(s: *mut c_void);
    fn abuse_tcpip_op_new(n: usize) -> *mut c_void;
    fn abuse_tcpip_op_delete(p: *mut c_void);
}

// ---- fd_set (glibc: 1024 bits in 32 words; FD_ZERO)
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
#[no_mangle]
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
