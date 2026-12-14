//! abuse/imlib/port/unix/jnet.c -- literal port of the unix socket layer (jnet.hpp).
//!
//! The classes unix_out_socket and unix_in_socket: their vtables (`_ZTV15unix_out_socket`, `_ZTV14unix_in_socket`),
//! constructors, destructors, the `new` expressions (create_in_socket, create_out_socket, check_for_connect) and the
//! member bodies are here. out_socket and in_socket are abstract with empty destructors, so they have no code. The fd_set operations are done on the i386 glibc layout
//! (1024 bits in 32-bit words), the same bits FD_SET / FD_ISSET use.
//!
//! Kept as in C++ (baseline behaviour):
//! - try_connect tests `if (!rhost)` (the name, which is never NULL) instead of `hp`: a failed gethostbyname
//!   dereferences NULL. The "tcp/" prefix test reads rhost[1] where rhost[3] was meant, so the type is always
//!   SOCK_DGRAM.
//! - get_local_address reaches the end of the function without a return (undefined behaviour in C++). The port
//!   returns the allocated address, which is the evident intent.
//! - get() on an end-of-stream read (0 bytes) loops forever in fill_buffer; kept.
//! - FD_SET with a negative descriptor aborts in glibc (__fdelt_chk); the port aborts too (index out of range).
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use core::ffi::{c_char, c_int, c_long, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::types::jnet::{sockaddr_in, unix_in_socket, unix_out_socket};
use crate::types::packet::packet;

// jnet.hpp
const SOCK_BAD_HOST: c_int = -1;
const SOCK_CONNECT_FAIL: c_int = -2;
const SOCK_BIND_FAIL: c_int = -3;
const SOCK_LISTEN_FAIL: c_int = -4;
const SOCK_NAMELOOKUP_FAIL: c_int = -5;
const SOCK_ACCEPT_FAIL: c_int = -6;
const SOCK_CREATE_FAIL: c_int = -8;
const TCPIP_PROTOCOL: c_int = 2;
const PK_BUFFER_SIZE: usize = 2000;
// sys/socket.h, netinet/in.h, sys/select.h (Linux)
const AF_INET: c_int = 2;
const SOCK_STREAM: c_int = 1;
const SOCK_DGRAM: c_int = 2;
const FD_SETSIZE: c_int = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
struct timeval {
    tv_sec: c_long,
    tv_usec: c_long,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct hostent {
    h_name: *mut c_char,
    h_aliases: *mut *mut c_char,
    h_addrtype: c_int,
    h_length: c_int,
    h_addr_list: *mut *mut c_char,
}

impl hostent {
    /// `hp->h_addr` is `h_addr_list[0]`
    unsafe fn h_addr(&self) -> *mut c_char {
        *self.h_addr_list
    }
}

/// glibc fd_set on i386: 1024 bits in 32 unsigned longs (32-bit words)
#[repr(C)]
#[derive(Clone, Copy)]
struct fd_set {
    bits: [u32; 32],
}

impl fd_set {
    fn zero() -> Self {
        fd_set { bits: [0; 32] }
    }
    fn set(&mut self, fd: c_int) {
        let fd = fd as u32;
        self.bits[(fd / 32) as usize] |= 1u32 << (fd % 32);
    }
    fn isset(&self, fd: c_int) -> bool {
        let fd = fd as u32;
        (self.bits[(fd / 32) as usize] >> (fd % 32)) & 1 != 0
    }
}

extern "C" {
    fn socket(domain: c_int, ty: c_int, protocol: c_int) -> c_int;
    fn bind(fd: c_int, addr: *const sockaddr_in, len: u32) -> c_int;
    fn listen(fd: c_int, backlog: c_int) -> c_int;
    fn accept(fd: c_int, addr: *mut sockaddr_in, len: *mut u32) -> c_int;
    fn connect(fd: c_int, addr: *const sockaddr_in, len: u32) -> c_int;
    fn select(nfds: c_int, r: *mut fd_set, w: *mut fd_set, e: *mut fd_set, tv: *mut timeval) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, n: usize) -> isize;
    fn write(fd: c_int, buf: *const c_void, n: usize) -> isize;
    fn gethostname(name: *mut c_char, len: usize) -> c_int;
    fn gethostbyname(name: *const c_char) -> *mut hostent;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(dst: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;

    // jmalloc(long, char*) from imlib (C++ linkage), packet::make_bigger (ported in ports/packet.rs)
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: c_long, what: *const c_char) -> *mut c_void;
    #[link_name = "_ZN6packet11make_biggerEi"]
    fn packet_make_bigger(this: *mut packet, max: c_int);
}

// ---- globals (imlib/port/unix/jnet.c) ----
#[export_name = "last_sock_err"]
pub static mut last_sock_err: [c_char; 200] = [0; 200];
#[export_name = "current_sock_err"]
pub static mut current_sock_err: c_int = 0;

unsafe fn last_err_ptr() -> *mut c_char {
    addr_of_mut!(last_sock_err) as *mut c_char
}

/// `int net_init(int protocol)`
#[export_name = "_Z8net_initi"]
pub unsafe extern "C" fn net_init(protocol: c_int) -> c_int {
    // UNIX always has TCPIP!
    if protocol == TCPIP_PROTOCOL {
        1
    } else {
        0
    }
}

// net_uninit() (jnet.c's is a no-op) is not exported here: innet.c defines the same symbol, and the link keeps
// innet's (kill_net), so the port of innet.c owns it.

/// `void set_sock_err(int x)`
#[export_name = "_Z12set_sock_erri"]
pub unsafe extern "C" fn set_sock_err(x: c_int) {
    current_sock_err = x;
}

/// `uchar *get_local_address()` (the caller frees the result with jfree)
#[export_name = "_Z17get_local_addressv"]
pub unsafe extern "C" fn get_local_address() -> *mut u8 {
    let mut name = [0 as c_char; 80];
    let ip = jmalloc(4, b"IP address\0".as_ptr() as *const c_char) as *mut u8;

    if gethostname(name.as_mut_ptr(), 80) != 0 {
        *ip.add(0) = 127;
        *ip.add(1) = 0;
        *ip.add(2) = 0;
        *ip.add(3) = 1;
    } else {
        let me = gethostbyname(name.as_ptr());
        memcpy(ip as *mut c_void, (*me).h_addr() as *const c_void, 4);
    }
    // the C++ function has no return here (undefined); the allocated address is returned
    ip
}

// ---- unix_out_socket ----

/// `int unix_out_socket::ready_to_read()`
#[export_name = "_ZN15unix_out_socket13ready_to_readEv"]
pub unsafe extern "C" fn abuse_jnet_out_ready_to_read(this: *mut unix_out_socket) -> c_int {
    if (*this).pk_buffer_last > (*this).pk_buffer_ro {
        return 1;
    }
    let mut tv = timeval { tv_sec: 0, tv_usec: 0 };
    let mut set = fd_set::zero();
    set.set((*this).fd);
    let mut ex_set = fd_set::zero();
    ex_set.set((*this).fd);
    select(FD_SETSIZE, addr_of_mut!(set), null_mut(), addr_of_mut!(ex_set), addr_of_mut!(tv)); // check for exception
    (set.isset((*this).fd) || ex_set.isset((*this).fd)) as c_int
}

/// `int unix_out_socket::ready_to_write()`
#[export_name = "_ZN15unix_out_socket14ready_to_writeEv"]
pub unsafe extern "C" fn abuse_jnet_out_ready_to_write(this: *mut unix_out_socket) -> c_int {
    let mut tv = timeval { tv_sec: 0, tv_usec: 0 };
    let mut set = fd_set::zero();
    set.set((*this).fd);
    select(FD_SETSIZE, null_mut(), addr_of_mut!(set), null_mut(), addr_of_mut!(tv)); // check for exception
    set.isset((*this).fd) as c_int
}

/// `void unix_out_socket::fill_buffer()`
#[export_name = "_ZN15unix_out_socket11fill_bufferEv"]
pub unsafe extern "C" fn abuse_jnet_out_fill_buffer(this: *mut unix_out_socket) {
    while abuse_jnet_out_ready_to_read(this) == 0 {}
    (*this).pk_buffer_last = read((*this).fd, addr_of_mut!((*this).pk_buffer) as *mut c_void, PK_BUFFER_SIZE) as c_long;
    (*this).pk_buffer_ro = 0;
}

/// `int unix_out_socket::get(packet &pk)`
#[export_name = "_ZN15unix_out_socket3getER6packet"]
pub unsafe extern "C" fn abuse_jnet_out_get(this: *mut unix_out_socket, pk: *mut packet) -> c_int {
    (*pk).ro = 2;
    (*pk).wo = 2;

    let mut size: u16 = 0;
    if (*this).pk_buffer_last == (*this).pk_buffer_ro {
        abuse_jnet_out_fill_buffer(this);
    }

    let buf = addr_of_mut!((*this).pk_buffer) as *mut u8;
    if (*this).pk_buffer_last - (*this).pk_buffer_ro < 2 {
        // make sure the two bytes for the size are in the same packet
        let mut two = [0u8; 2];
        two[0] = *buf.add((*this).pk_buffer_ro as usize);
        abuse_jnet_out_fill_buffer(this);
        if (*this).pk_buffer_last - (*this).pk_buffer_ro < 2 {
            // if still not enough info, something is screwy
            puts(b"Incomplete packet\0".as_ptr() as *const c_char);
            return 0;
        }
        two[1] = *buf.add((*this).pk_buffer_ro as usize);
        (*this).pk_buffer_ro += 1;
        size = u16::from_le_bytes(two);
    } else {
        size = u16::from_le_bytes([*buf.add((*this).pk_buffer_ro as usize), *buf.add((*this).pk_buffer_ro as usize + 1)]);
        (*this).pk_buffer_ro += 2;
    }
    (*pk).rend = size as c_long as i32 + 2;
    packet_make_bigger(pk, (*pk).rend);

    let mut pk_off = (*pk).buf.add(2);
    while size != 0 {
        if (*this).pk_buffer_last == (*this).pk_buffer_ro {
            abuse_jnet_out_fill_buffer(this);
        }
        let avail = (*this).pk_buffer_last - (*this).pk_buffer_ro;
        let rs: c_long = if avail > size as c_long { size as c_long } else { avail };
        memcpy(
            pk_off as *mut c_void,
            buf.add((*this).pk_buffer_ro as usize) as *const c_void,
            rs as usize,
        );
        (*this).pk_buffer_ro += rs;
        size = size.wrapping_sub(rs as u16);
        pk_off = pk_off.add(rs as usize);
    }

    1
}

/// `int unix_out_socket::send(packet &pk)`
#[export_name = "_ZN15unix_out_socket4sendER6packet"]
pub unsafe extern "C" fn abuse_jnet_out_send(this: *mut unix_out_socket, pk: *mut packet) -> c_int {
    while abuse_jnet_out_ready_to_write(this) == 0 {}
    let size: u16 = ((*pk).wo - 2) as u16;
    memcpy((*pk).buf as *mut c_void, addr_of!(size) as *const c_void, 2);
    (write((*this).fd, (*pk).buf as *const c_void, (*pk).wo as usize) == (*pk).wo as isize) as c_int
}

/// `int unix_out_socket::try_connect(char *rhost, int port)`
#[export_name = "_ZN15unix_out_socket11try_connectEPci"]
pub unsafe extern "C" fn abuse_jnet_out_try_connect(this: *mut unix_out_socket, rhost: *mut c_char, port: c_int) -> c_int {
    // kept literal: rhost[1] where rhost[3] was meant, so the stream type is never chosen
    if strlen(rhost) > 5 && *rhost.add(0) == b't' as c_char && *rhost.add(1) == b'c' as c_char
        && *rhost.add(2) == b'p' as c_char && *rhost.add(1) == b'/' as c_char
    {
        (*this).type_ = SOCK_STREAM;
    } else {
        (*this).type_ = SOCK_DGRAM;
    }

    if (*this).fd == -1 {
        (*this).fd = socket(AF_INET, (*this).type_, 0);
    }
    if (*this).fd == -1 {
        set_sock_err(SOCK_CREATE_FAIL);
        sprintf(last_err_ptr(), b"Failed to create socket (too many file descriptors open?)\0".as_ptr() as *const c_char);
        return 0;
    }

    let hp = gethostbyname(rhost);
    // kept literal: the test is on rhost, not hp (see the module comment)
    if rhost.is_null() {
        set_sock_err(SOCK_NAMELOOKUP_FAIL);
        sprintf(last_err_ptr(), b"Unable to get address for name %s\0".as_ptr() as *const c_char, rhost);
        return 0;
    }
    let mut host: sockaddr_in = core::mem::zeroed();
    memset(addr_of_mut!(host) as *mut c_void, 0, core::mem::size_of::<sockaddr_in>());
    host.sin_family = AF_INET as u16;
    host.sin_port = (port as u16).to_be();
    host.sin_addr = 0u32.to_be(); // INADDR_ANY
    memcpy(addr_of_mut!(host.sin_addr) as *mut c_void, (*hp).h_addr() as *const c_void, (*hp).h_length as usize);

    if connect((*this).fd, addr_of!(host), core::mem::size_of::<sockaddr_in>() as u32) == -1 {
        set_sock_err(SOCK_CONNECT_FAIL);
        sprintf(
            last_err_ptr(),
            b"Unable to connect to address %s on port %d\0".as_ptr() as *const c_char,
            rhost,
            port,
        );
        return 0;
    }

    1
}

/// `unix_out_socket::~unix_out_socket()`
#[no_mangle]
pub unsafe extern "C" fn abuse_jnet_out_dtor(this: *mut unix_out_socket) {
    close((*this).fd);
}

/// `unix_out_socket::unix_out_socket()` (the shim's member init of fd is -1)
#[no_mangle]
pub unsafe extern "C" fn abuse_jnet_out_init(this: *mut unix_out_socket, fd: c_int) {
    (*this).pk_buffer_ro = 0;
    (*this).pk_buffer_last = 0;
    (*this).fd = fd;
}

// ---- unix_in_socket ----

/// `unix_in_socket::unix_in_socket(int Port)`
#[no_mangle]
pub unsafe extern "C" fn abuse_jnet_in_init(this: *mut unix_in_socket, port: c_int) {
    (*this).port = port;
    (*this).fd = socket(AF_INET, SOCK_STREAM, 0);
    memset(addr_of_mut!((*this).host) as *mut c_void, 0, core::mem::size_of::<sockaddr_in>());
    (*this).host.sin_family = AF_INET as u16;
    (*this).host.sin_port = (port as u16).to_be();
    (*this).host.sin_addr = 0u32.to_be(); // INADDR_ANY
    if bind((*this).fd, addr_of!((*this).host), core::mem::size_of::<sockaddr_in>() as u32) == -1 {
        set_sock_err(SOCK_BIND_FAIL);
        sprintf(last_err_ptr(), b"Unable to bind to port %d\0".as_ptr() as *const c_char, port);
    } else if listen((*this).fd, 1) == -1 {
        set_sock_err(SOCK_LISTEN_FAIL);
        sprintf(last_err_ptr(), b"Unable to listen to port %d\0".as_ptr() as *const c_char, port);
    }
}

/// `unix_in_socket::~unix_in_socket()`
#[no_mangle]
pub unsafe extern "C" fn abuse_jnet_in_dtor(this: *mut unix_in_socket) {
    close((*this).fd);
}

/// The accept half of `unix_in_socket::check_for_connect`: -1 when nobody is waiting, -2 when accept fails
/// (the error is set), otherwise the new descriptor (check_for_connect wraps it in a unix_out_socket).
#[no_mangle]
pub unsafe extern "C" fn abuse_jnet_in_check(this: *mut unix_in_socket) -> c_int {
    let mut tv = timeval { tv_sec: 0, tv_usec: 0 };
    let mut set = fd_set::zero();
    set.set((*this).fd);

    select(FD_SETSIZE, addr_of_mut!(set), null_mut(), null_mut(), addr_of_mut!(tv)); // check for exception

    if set.isset((*this).fd) {
        let mut len: u32 = core::mem::size_of::<sockaddr_in>() as u32;
        let new_fd = accept((*this).fd, addr_of_mut!((*this).host), addr_of_mut!(len));
        if new_fd < 0 {
            set_sock_err(SOCK_ACCEPT_FAIL);
            sprintf(last_err_ptr(), b"Accept failure on port %d\0".as_ptr() as *const c_char, (*this).port);
            return -2;
        }
        new_fd
    } else {
        -1
    }
}

unsafe fn puts(s: *const c_char) {
    printf(b"%s\n\0".as_ptr() as *const c_char, s);
}

// ---- vtables, constructors, destructors and the `new` expressions ----

extern "C" {
    #[link_name = "_Znwj"]
    fn jnet_op_new(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn jnet_op_delete(p: *mut c_void);
}

/// unix_out_socket's vtable: out_socket's four pure virtuals and its virtual destructor (D1, D0) in declaration
/// order, then unix_out_socket's own new virtual try_connect. The vptr is the address point (table + 8).
#[repr(C)]
pub struct UnixOutVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub ready_to_read: unsafe extern "C" fn(*mut unix_out_socket) -> c_int,
    pub ready_to_write: unsafe extern "C" fn(*mut unix_out_socket) -> c_int,
    pub send: unsafe extern "C" fn(*mut unix_out_socket, *mut packet) -> c_int,
    pub get: unsafe extern "C" fn(*mut unix_out_socket, *mut packet) -> c_int,
    pub d1: unsafe extern "C" fn(*mut unix_out_socket),
    pub d0: unsafe extern "C" fn(*mut unix_out_socket),
    pub try_connect: unsafe extern "C" fn(*mut unix_out_socket, *mut c_char, c_int) -> c_int,
}
unsafe impl Sync for UnixOutVt {}

#[export_name = "_ZTV15unix_out_socket"]
pub static UNIX_OUT_VT: UnixOutVt = UnixOutVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    ready_to_read: abuse_jnet_out_ready_to_read,
    ready_to_write: abuse_jnet_out_ready_to_write,
    send: abuse_jnet_out_send,
    get: abuse_jnet_out_get,
    d1: unix_out_dtor_d1,
    d0: unix_out_dtor_d0,
    try_connect: abuse_jnet_out_try_connect,
};

fn unix_out_vptr() -> *mut c_void {
    (&UNIX_OUT_VT as *const UnixOutVt as *const u8).wrapping_add(8) as *mut c_void
}

/// `unix_out_socket::unix_out_socket()`: the vptr, then the shim's member init (fd = -1).
#[export_name = "_ZN15unix_out_socketC2Ev"]
pub unsafe extern "C" fn unix_out_ctor(this: *mut unix_out_socket) {
    (*this).vptr = unix_out_vptr();
    abuse_jnet_out_init(this, -1);
}
#[export_name = "_ZN15unix_out_socketC1Ev"]
pub unsafe extern "C" fn unix_out_ctor_c1(this: *mut unix_out_socket) {
    unix_out_ctor(this)
}

#[export_name = "_ZN15unix_out_socketD2Ev"]
pub unsafe extern "C" fn unix_out_dtor_d2(this: *mut unix_out_socket) {
    abuse_jnet_out_dtor(this)
}
#[export_name = "_ZN15unix_out_socketD1Ev"]
pub unsafe extern "C" fn unix_out_dtor_d1(this: *mut unix_out_socket) {
    abuse_jnet_out_dtor(this)
}
#[export_name = "_ZN15unix_out_socketD0Ev"]
pub unsafe extern "C" fn unix_out_dtor_d0(this: *mut unix_out_socket) {
    abuse_jnet_out_dtor(this);
    jnet_op_delete(this as *mut c_void);
}

/// `new unix_out_socket(fd)` (check_for_connect) and `new unix_out_socket()` (fd = -1): operator new, then the
/// constructor.
unsafe fn unix_out_new_fd(fd: c_int) -> *mut unix_out_socket {
    let p = jnet_op_new(core::mem::size_of::<unix_out_socket>() as u32) as *mut unix_out_socket;
    (*p).vptr = unix_out_vptr();
    abuse_jnet_out_init(p, fd);
    p
}

/// unix_in_socket's vtable: check_for_connect, then the virtual destructor (D1, D0).
#[repr(C)]
pub struct UnixInVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub check_for_connect: unsafe extern "C" fn(*mut unix_in_socket) -> *mut c_void,
    pub d1: unsafe extern "C" fn(*mut unix_in_socket),
    pub d0: unsafe extern "C" fn(*mut unix_in_socket),
}
unsafe impl Sync for UnixInVt {}

#[export_name = "_ZTV14unix_in_socket"]
pub static UNIX_IN_VT: UnixInVt = UnixInVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    check_for_connect: unix_in_check_for_connect,
    d1: unix_in_dtor_d1,
    d0: unix_in_dtor_d0,
};

fn unix_in_vptr() -> *mut c_void {
    (&UNIX_IN_VT as *const UnixInVt as *const u8).wrapping_add(8) as *mut c_void
}

/// `unix_in_socket::unix_in_socket(int Port)`
#[export_name = "_ZN14unix_in_socketC2Ei"]
pub unsafe extern "C" fn unix_in_ctor(this: *mut unix_in_socket, port: c_int) {
    (*this).vptr = unix_in_vptr();
    abuse_jnet_in_init(this, port);
}
#[export_name = "_ZN14unix_in_socketC1Ei"]
pub unsafe extern "C" fn unix_in_ctor_c1(this: *mut unix_in_socket, port: c_int) {
    unix_in_ctor(this, port)
}

#[export_name = "_ZN14unix_in_socketD2Ev"]
pub unsafe extern "C" fn unix_in_dtor_d2(this: *mut unix_in_socket) {
    abuse_jnet_in_dtor(this)
}
#[export_name = "_ZN14unix_in_socketD1Ev"]
pub unsafe extern "C" fn unix_in_dtor_d1(this: *mut unix_in_socket) {
    abuse_jnet_in_dtor(this)
}
#[export_name = "_ZN14unix_in_socketD0Ev"]
pub unsafe extern "C" fn unix_in_dtor_d0(this: *mut unix_in_socket) {
    abuse_jnet_in_dtor(this);
    jnet_op_delete(this as *mut c_void);
}

/// `out_socket *unix_in_socket::check_for_connect()`: NULL when nobody connected or accept failed, otherwise a
/// new unix_out_socket on the accepted descriptor.
#[export_name = "_ZN14unix_in_socket17check_for_connectEv"]
pub unsafe extern "C" fn unix_in_check_for_connect(this: *mut unix_in_socket) -> *mut c_void {
    let new_fd = abuse_jnet_in_check(this);
    if new_fd < 0 {
        return null_mut();
    }
    unix_out_new_fd(new_fd) as *mut c_void
}

/// `in_socket *create_in_socket(int port)`
#[export_name = "_Z16create_in_socketi"]
pub unsafe extern "C" fn create_in_socket(port: c_int) -> *mut c_void {
    let p = jnet_op_new(core::mem::size_of::<unix_in_socket>() as u32) as *mut unix_in_socket;
    unix_in_ctor(p, port);
    p as *mut c_void
}

/// `out_socket *create_out_socket(char *name, int port)`: connect, or delete the socket and return NULL.
#[export_name = "_Z17create_out_socketPci"]
pub unsafe extern "C" fn create_out_socket(name: *mut c_char, port: c_int) -> *mut c_void {
    let s = unix_out_new_fd(-1);
    if abuse_jnet_out_try_connect(s, name, port) != 0 {
        return s as *mut c_void;
    }
    unix_out_dtor_d0(s);
    null_mut()
}
