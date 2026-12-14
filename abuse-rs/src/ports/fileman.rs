//! abuse/src/net/unix/fileman.c -- literal port of file_manager (fileman.hpp): the NFS server side (add_nfs_client,
//! process_net, process_nfs_command, nfs_client::send_read) and the client side of remote files (remote_file, rf_*).
//!
//! The virtual calls on net_socket, net_address and net_protocol are made through the vtable slots of sock.hpp (see
//! `vfn` below). The nfs_client and remote_file objects come from operator new (jmalloc) and are built by the helpers here.
//! `fman` (the global file_manager pointer) is defined here.
//!
//! Kept as in C++ (baseline behaviour):
//! - secure_filename: a path containing ".." followed by a "." four characters later (e.g. "../.") never advances
//!   past the dots in the `f[3]=='.'` branch, so the scan does not end. Kept literal; see PLAN.md.
//! - rf_close: `last` is never updated, so for an entry that is not at the head of remote_list the head is dropped
//!   from the list instead of unlinking the entry. Kept literal; see PLAN.md.
//! - remote_file::unbuffered_read copies from buf (not buf+2) after a split read, and a packet size above the
//!   1024-byte buffer overruns it in C++. The port uses a larger buffer so the overrun cannot corrupt memory (only
//!   the out-of-range size case differs, which the selftest never sends).
//! - add_nfs_client's fopen("open.log") result is passed to fprintf unchecked; a failing fopen crashes in C++ and here.
//! - file_manager's constructor leaves remote_list uninitialised in C++; the port sets it to NULL (the only value
//!   the program can use there).
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use core::ffi::{c_char, c_int, c_long, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::ports::innet::prot;
use crate::ports::jmalloc::{operator_delete, operator_new};
use crate::types::file_manager::{file_manager, nfs_client, remote_file};

// netface.hpp
const READ_PACKET_SIZE: usize = 1024;
const NFCMD_CLOSE: i32 = 1;
const NFCMD_READ: i32 = 2;
const NFCMD_SEEK: i32 = 4;
const NFCMD_TELL: i32 = 6;
const CLIENT_NFS: u8 = 50;
const DEFAULT_COMM_PORT: c_int = 20202;
// net_socket::socket_type
const SOCKET_SECURE: c_int = 0;
// fcntl / stat / unistd values for this build (i386 glibc)
const O_RDONLY: c_int = 0;
const O_RDWR: c_int = 0o2;
const O_CREAT: c_int = 0o100;
const S_IRWXUGO: c_int = 0o777;
const SEEK_SET: c_int = 0;
const SEEK_CUR: c_int = 1;
const SEEK_END: c_int = 2;

#[export_name = "fman"]
pub static mut fman: *mut file_manager = null_mut();

extern "C" {
    static mut stderr: *mut c_void;

    fn fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, n: usize) -> isize;
    fn lseek(fd: c_int, offset: c_long, whence: c_int) -> c_long;

}

// ---- small C helpers ----

/// read exactly n bytes: the C++ `sock->read(buf,n)!=n` test
unsafe fn sock_read_exact(s: *mut c_void, buf: *mut c_void, n: c_int) -> bool {
    abuse_fman_sock_read(s, buf, n) == n
}

unsafe fn sock_write_exact(s: *mut c_void, buf: *const c_void, n: c_int) -> bool {
    abuse_fman_sock_write(s, buf, n) == n
}

unsafe fn ptr_eq_c(s: *const c_char, lit: &[u8]) -> bool {
    strcmp(s, lit.as_ptr() as *const c_char) == 0
}

// ---- virtual calls and allocation for the net classes ----
// Slot numbers follow the declaration order in sock.hpp. net_socket: 0 error, 1 ready_to_read, 2 ready_to_write,
// 3 write, 4 read, 5 get_fd, 6 D1, 7 D0 (deleting), 8 read_selectable, 9 read_unselectable, 10 write_selectable,
// 11 write_unselectable. net_address: 5 copy. net_protocol: 1 get_node_address, 2 connect_to_server.
// net_address has no virtual destructor, so `delete a` is operator delete (free).

/// The function pointer in slot `i` of the vtable of `obj`.
#[inline]
pub(crate) unsafe fn vfn<F: Copy>(obj: *mut c_void, i: usize) -> F {
    let vt = *(obj as *const *const *const c_void);
    core::mem::transmute_copy::<*const c_void, F>(&*vt.add(i))
}

type SockIntFn = unsafe extern "C" fn(*mut c_void) -> c_int;
type SockVoidFn = unsafe extern "C" fn(*mut c_void);
type SockRead = unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut *mut c_void) -> c_int;
type SockWrite = unsafe extern "C" fn(*mut c_void, *const c_void, c_int, *mut c_void) -> c_int;
type AddrCopy = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type NodeAddr = unsafe extern "C" fn(*mut c_void, *mut *mut c_char, c_int, c_int) -> *mut c_void;
type Connect = unsafe extern "C" fn(*mut c_void, *mut c_void, c_int) -> *mut c_void;

unsafe fn abuse_fman_sock_error(s: *mut c_void) -> c_int { vfn::<SockIntFn>(s, 0)(s) }
unsafe fn abuse_fman_sock_ready_to_read(s: *mut c_void) -> c_int { vfn::<SockIntFn>(s, 1)(s) }
unsafe fn abuse_fman_sock_ready_to_write(s: *mut c_void) -> c_int { vfn::<SockIntFn>(s, 2)(s) }
unsafe fn abuse_fman_sock_read(s: *mut c_void, buf: *mut c_void, size: c_int) -> c_int {
    vfn::<SockRead>(s, 4)(s, buf, size, null_mut())
}
unsafe fn abuse_fman_sock_write(s: *mut c_void, buf: *const c_void, size: c_int) -> c_int {
    vfn::<SockWrite>(s, 3)(s, buf, size, null_mut())
}
unsafe fn abuse_fman_sock_get_fd(s: *mut c_void) -> c_int { vfn::<SockIntFn>(s, 5)(s) }
unsafe fn abuse_fman_sock_read_unselectable(s: *mut c_void) { vfn::<SockVoidFn>(s, 9)(s) }
unsafe fn abuse_fman_sock_read_selectable(s: *mut c_void) { vfn::<SockVoidFn>(s, 8)(s) }
unsafe fn abuse_fman_sock_write_selectable(s: *mut c_void) { vfn::<SockVoidFn>(s, 10)(s) }
unsafe fn abuse_fman_sock_write_unselectable(s: *mut c_void) { vfn::<SockVoidFn>(s, 11)(s) }
/// `delete s` on a net_socket (virtual destructor: the deleting destructor frees the object)
unsafe fn abuse_fman_delete_socket(s: *mut c_void) { if !s.is_null() { vfn::<SockVoidFn>(s, 7)(s) } }
unsafe fn abuse_fman_addr_copy(a: *mut c_void) -> *mut c_void { vfn::<AddrCopy>(a, 5)(a) }
unsafe fn abuse_fman_delete_address(a: *mut c_void) { operator_delete(a) }
unsafe fn abuse_fman_node_address(p: *mut c_void, name: *mut *mut c_char, port: c_int, force: c_int) -> *mut c_void {
    vfn::<NodeAddr>(p, 1)(p, name, port, force)
}
unsafe fn abuse_fman_connect(p: *mut c_void, addr: *mut c_void) -> *mut c_void {
    vfn::<Connect>(p, 2)(p, addr, SOCKET_SECURE)
}

/// `new file_manager::nfs_client(s, fd, next)` (operator new/delete as in C++, so jmalloc owns the block): the member init, then `sock->read_selectable()`
unsafe fn new_nfs_client(s: *mut c_void, fd: c_int, next: *mut nfs_client) -> *mut nfs_client {
    let c = operator_new(core::mem::size_of::<nfs_client>() as u32) as *mut nfs_client;
    (*c).sock = s;
    (*c).file_fd = fd;
    (*c).next = next;
    (*c).size_to_read = 0;
    abuse_fman_sock_read_selectable(s);
    c
}

/// `delete c` on an nfs_client: ~nfs_client deletes the socket and closes the descriptor, then operator delete
unsafe fn abuse_fman_delete_nfs_client(c: *mut c_void) {
    let c = c as *mut nfs_client;
    abuse_fman_delete_socket((*c).sock);
    if (*c).file_fd >= 0 {
        close((*c).file_fd);
    }
    operator_delete(c as *mut c_void);
}

/// `new file_manager::remote_file(s, filename, mode, next)`: the member init, then the rf_ctor body
unsafe fn new_remote_file(s: *mut c_void, filename: *mut c_char, mode: *mut c_char, next: *mut remote_file) -> *mut remote_file {
    let r = operator_new(core::mem::size_of::<remote_file>() as u32) as *mut remote_file;
    (*r).sock = s;
    abuse_fman_rf_ctor(r, filename, mode, next);
    r
}

/// `delete r` on a remote_file: ~remote_file is r_close(NULL), then operator delete
unsafe fn abuse_fman_delete_remote_file(r: *mut c_void) {
    let r = r as *mut remote_file;
    abuse_fman_rf_r_close(r, null_mut());
    operator_delete(r as *mut c_void);
}

// ---- file_manager ----

/// `file_manager::file_manager(int argc, char **argv, net_protocol *proto)` (the member init of proto is in shim)
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_ctor(this: *mut file_manager, argc: c_int, argv: *mut *mut c_char) {
    (*this).default_fs = null_mut();
    (*this).no_security = 0;
    (*this).nfs_list = null_mut();
    (*this).remote_list = null_mut();
    let mut i = 1;
    while i < argc {
        if ptr_eq_c(*argv.add(i as usize), b"-bastard\0") {
            // this bypasses filename security features
            fprintf(stderr_ptr(), b"Warning : Security measures bypassed (-bastard)\n\0".as_ptr() as *const c_char);
            (*this).no_security = 1;
        }
        i += 1;
    }
}

#[inline]
unsafe fn stderr_ptr() -> *mut c_void {
    stderr
}

/// `void file_manager::process_net()`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_process_net(this: *mut file_manager) {
    let mut last: *mut nfs_client = null_mut();
    let mut nc = (*this).nfs_list;
    while !nc.is_null() {
        // check for nfs request
        let mut ok = 1;
        let sock = (*nc).sock;
        if abuse_fman_sock_error(sock) != 0 {
            ok = 0;
        } else if (*nc).size_to_read != 0 && abuse_fman_sock_ready_to_write(sock) != 0 {
            ok = send_read(nc);
        } else if abuse_fman_sock_ready_to_read(sock) != 0 {
            // if we couldn't process the packeted, delete the connection
            ok = abuse_fman_process_nfs_command(this, nc);
        }

        if ok != 0 {
            last = nc;
            nc = (*nc).next;
        } else {
            if !last.is_null() {
                (*last).next = (*nc).next;
            } else {
                (*this).nfs_list = (*nc).next;
            }
            let c = nc;
            nc = (*nc).next;
            abuse_fman_delete_nfs_client(c as *mut c_void);
        }
    }
}

/// `int file_manager::process_nfs_command(nfs_client *c)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_process_nfs_command(_this: *mut file_manager, c: *mut nfs_client) -> c_int {
    let mut cmd: i8 = 0;
    let sock = (*c).sock;
    if abuse_fman_sock_read(sock, addr_of_mut!(cmd) as *mut c_void, 1) != 1 {
        return 0;
    }
    match cmd as i32 {
        NFCMD_READ => {
            let mut size: c_long = 0;
            if !sock_read_exact(sock, addr_of_mut!(size) as *mut c_void, 4) {
                return 0;
            }
            (*c).size_to_read = size;
            send_read(c)
        }
        NFCMD_CLOSE => 0,
        NFCMD_SEEK => {
            let mut offset: c_long = 0;
            if !sock_read_exact(sock, addr_of_mut!(offset) as *mut c_void, 4) {
                return 0;
            }
            offset = lseek((*c).file_fd, offset, 0);
            if !sock_write_exact(sock, addr_of!(offset) as *const c_void, 4) {
                return 0;
            }
            1
        }
        NFCMD_TELL => {
            let offset: c_long = lseek((*c).file_fd, 0, SEEK_CUR);
            if !sock_write_exact(sock, addr_of!(offset) as *const c_void, 4) {
                return 0;
            }
            1
        }
        _ => {
            fprintf(stderr_ptr(), b"net driver : bad command from nfs client\n\0".as_ptr() as *const c_char);
            0
        }
    }
}

/// `int file_manager::nfs_client::send_read()`: return 0 if failure on socket, not failure to read
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_send_read(c: *mut nfs_client) -> c_int {
    send_read(c)
}

unsafe fn send_read(c: *mut nfs_client) -> c_int {
    let sock = (*c).sock;
    if (*c).file_fd >= 0 && !sock.is_null() {
        // first make sure the socket isn't 'full'
        if abuse_fman_sock_ready_to_write(sock) != 0 {
            let mut buf = [0u8; READ_PACKET_SIZE];
            loop {
                let read_total: i16 = if (*c).size_to_read > (READ_PACKET_SIZE as c_long - 2) {
                    (READ_PACKET_SIZE - 2) as i16
                } else {
                    (*c).size_to_read as i16
                };
                let actual: i16 = read((*c).file_fd, buf.as_mut_ptr().add(2) as *mut c_void, read_total as usize) as i16;
                let hdr = (actual as u16).to_le_bytes();
                buf[0] = hdr[0];
                buf[1] = hdr[1];

                let write_amount = abuse_fman_sock_write(sock, buf.as_ptr() as *const c_void, actual as c_int + 2);
                if write_amount != actual as c_int + 2 {
                    fprintf(stderr_ptr(), b"write failed\n\0".as_ptr() as *const c_char);
                    return 0;
                }

                (*c).size_to_read -= actual as c_long;

                if abuse_fman_sock_ready_to_write(sock) == 0 {
                    abuse_fman_sock_read_unselectable(sock);
                    abuse_fman_sock_write_selectable(sock);
                    return 1; // not ok to write anymore, try again latter
                }
                if !((*c).size_to_read != 0 && actual == read_total) {
                    break;
                }
            }

            abuse_fman_sock_read_selectable(sock);
            abuse_fman_sock_write_unselectable(sock);

            (*c).size_to_read = 0;
            1
        } else {
            abuse_fman_sock_read_unselectable(sock);
            abuse_fman_sock_write_selectable(sock);
            1
        }
    } else {
        0
    }
}

/// `void file_manager::secure_filename(char *filename, char *mode)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_secure_filename(this: *mut file_manager, filename: *mut c_char, _mode: *mut c_char) {
    if (*this).no_security == 0 {
        if *filename == b'/' as c_char {
            *filename = 0;
            return;
        }
        let mut level: c_int = 0;
        let mut f = filename;
        while *f != 0 {
            if *f == b'/' as c_char {
                f = f.add(1);
                level += 1;
            } else if *f == b'.' as c_char && *f.add(1) == b'.' as c_char {
                if *f.add(3) == b'.' as c_char {
                    // kept literal: this loop does not advance when *f is '.' (see the module comment)
                    while *f != b'.' as c_char {
                        f = f.add(1);
                    }
                } else {
                    f = f.add(2);
                    level -= 1;
                }
            } else {
                f = f.add(1);
            }
        }
        if level < 0 {
            *filename = 0;
        }
    }
}

/// `void file_manager::add_nfs_client(net_socket *sock)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_add_nfs_client(this: *mut file_manager, sock: *mut c_void) {
    let mut size = [0u8; 2];
    let mut filename = [0 as c_char; 300];
    let mut mode = [0 as c_char; 20];
    if abuse_fman_sock_read(sock, size.as_mut_ptr() as *mut c_void, 2) != 2 {
        abuse_fman_delete_socket(sock);
        return;
    }
    if abuse_fman_sock_read(sock, filename.as_mut_ptr() as *mut c_void, size[0] as c_int) != size[0] as c_int {
        abuse_fman_delete_socket(sock);
        return;
    }
    if abuse_fman_sock_read(sock, mode.as_mut_ptr() as *mut c_void, size[1] as c_int) != size[1] as c_int {
        abuse_fman_delete_socket(sock);
        return;
    }

    abuse_fman_secure_filename_ptr(this, filename.as_mut_ptr(), mode.as_mut_ptr());
    if filename[0] == 0 {
        fprintf(stderr_ptr(), b"(denied)\n\0".as_ptr() as *const c_char);
        abuse_fman_delete_socket(sock);
        return;
    }

    let mut flags: c_int = 0;
    let mut mp = mode.as_ptr();
    while *mp != 0 {
        if *mp == b'w' as c_char {
            flags |= O_CREAT | O_RDWR;
        } else if *mp == b'r' as c_char {
            flags |= O_RDONLY;
        }
        mp = mp.add(1);
    }

    let mut f: c_int = open(filename.as_ptr(), flags, S_IRWXUGO);

    let fp = fopen(b"open.log\0".as_ptr() as *const c_char, b"ab\0".as_ptr() as *const c_char);
    fprintf(fp, b"open file %s, fd=%d\n\0".as_ptr() as *const c_char, filename.as_ptr(), f);
    fclose(fp);

    if f < 0 {
        f = -1; // make sure this is -1
    }

    let ret: c_long = f as c_long;
    if !sock_write_exact(sock, addr_of!(ret) as *const c_void, 4) {
        abuse_fman_delete_socket(sock);
        return;
    }

    if f < 0 {
        // no file, sorry
        abuse_fman_delete_socket(sock);
    } else {
        let cur_pos: c_long = lseek(f, 0, SEEK_CUR);
        let fsize: c_long = lseek(f, 0, SEEK_END);
        lseek(f, cur_pos, SEEK_SET);
        if !sock_write_exact(sock, addr_of!(fsize) as *const c_void, 4) {
            close(f);
            abuse_fman_delete_socket(sock);
            return;
        }

        let nc = new_nfs_client(sock, f, (*this).nfs_list);
        (*this).nfs_list = nc;
        (*nc).size = fsize;
    }
}

/// the private secure_filename called from add_nfs_client (the same body as the member)
unsafe fn abuse_fman_secure_filename_ptr(this: *mut file_manager, filename: *mut c_char, mode: *mut c_char) {
    abuse_fman_secure_filename(this, filename, mode);
}

// ---- remote_file ----

/// `void file_manager::remote_file::r_close(char *reason)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_r_close(this: *mut remote_file, _reason: *mut c_char) {
    r_close(this);
}

unsafe fn r_close(this: *mut remote_file) {
    if !(*this).sock.is_null() {
        abuse_fman_delete_socket((*this).sock);
        (*this).sock = null_mut();
    }
}

/// `file_manager::remote_file::remote_file(net_socket *sock, char *filename, char *mode, remote_file *Next)`
/// (the init of sock is in shim/fileman.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_ctor(this: *mut remote_file, filename: *mut c_char, mode: *mut c_char, next: *mut remote_file) {
    (*this).next = next;
    (*this).open_local = 0;

    let sock = (*this).sock;
    let sizes: [u8; 3] = [CLIENT_NFS, (strlen(filename) + 1) as u8, (strlen(mode) + 1) as u8];
    if !sock_write_exact(sock, sizes.as_ptr() as *const c_void, 3) {
        r_close(this);
        return;
    }
    if !sock_write_exact(sock, filename as *const c_void, sizes[1] as c_int) {
        r_close(this);
        return;
    }
    if !sock_write_exact(sock, mode as *const c_void, sizes[2] as c_int) {
        r_close(this);
        return;
    }

    let mut remote_file_fd: c_long = 0;
    if !sock_read_exact((*this).sock, addr_of_mut!(remote_file_fd) as *mut c_void, 4) {
        r_close(this);
        return;
    }
    if remote_file_fd < 0 {
        r_close(this);
        return;
    }

    if !sock_read_exact((*this).sock, addr_of_mut!((*this).size) as *mut c_void, 4) {
        r_close(this);
        return;
    }
}

/// `int file_manager::remote_file::unbuffered_read(void *buffer, size_t count)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_unbuffered_read(this: *mut remote_file, buffer: *mut c_void, count: usize) -> c_int {
    let sock = (*this).sock;
    if sock.is_null() || count == 0 {
        return 0;
    }
    let cmd: u8 = NFCMD_READ as u8;
    if !sock_write_exact(sock, addr_of!(cmd) as *const c_void, 1) {
        r_close(this);
        return 0;
    }
    let rsize: c_long = count as c_long;
    if !sock_write_exact(sock, addr_of!(rsize) as *const c_void, 4) {
        r_close(this);
        return 0;
    }

    let mut total_read: c_long = 0;
    let mut count = count;
    let mut dst = buffer as *mut u8;
    // large enough for any 16-bit packet size (see the module comment)
    let mut buf = vec![0u8; 65536 + 8];
    loop {
        let mut packet_size: u16 = 0;
        if !sock_read_exact(sock, addr_of_mut!(packet_size) as *mut c_void, 2) {
            fprintf(stderr_ptr(), b"could not read packet size\n\0".as_ptr() as *const c_char);
            return 0;
        }
        // lstl is the identity on this little-endian build

        let size_read: u16 = abuse_fman_sock_read(sock, buf.as_mut_ptr() as *mut c_void, packet_size as c_int) as u16;

        if size_read != packet_size {
            let rest = packet_size as c_int - size_read as c_int;
            if abuse_fman_sock_read(sock, buf.as_mut_ptr().add(2 + size_read as usize) as *mut c_void, rest) != rest {
                fprintf(stderr_ptr(), b"incomplete packet\n\0".as_ptr() as *const c_char);
                return 0;
            }
        }

        memcpy(dst as *mut c_void, buf.as_ptr() as *const c_void, packet_size as usize);
        dst = dst.add(packet_size as usize);

        total_read += packet_size as c_long;
        count = count.wrapping_sub(packet_size as usize);
        if !(packet_size as usize == READ_PACKET_SIZE - 2 && count != 0) {
            break;
        }
    }
    total_read as c_int
}

/// `long file_manager::remote_file::unbuffered_tell()`: ask the server where the file pointer is
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_unbuffered_tell(this: *mut remote_file) -> c_long {
    let sock = (*this).sock;
    if sock.is_null() {
        return 0;
    }
    let cmd: u8 = NFCMD_TELL as u8;
    if !sock_write_exact(sock, addr_of!(cmd) as *const c_void, 1) {
        r_close(this);
        return 0;
    }
    let mut offset: c_long = 0;
    if !sock_read_exact(sock, addr_of_mut!(offset) as *mut c_void, 4) {
        r_close(this);
        return 0;
    }
    offset
}

/// `long file_manager::remote_file::unbuffered_seek(long offset)`: tell the server to seek
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_unbuffered_seek(this: *mut remote_file, mut offset: c_long) -> c_long {
    let sock = (*this).sock;
    if sock.is_null() {
        return 0;
    }
    let cmd: u8 = NFCMD_SEEK as u8;
    if !sock_write_exact(sock, addr_of!(cmd) as *const c_void, 1) {
        r_close(this);
        return 0;
    }
    let off: c_long = offset;
    if !sock_write_exact(sock, addr_of!(off) as *const c_void, 4) {
        r_close(this);
        return 0;
    }
    if !sock_read_exact(sock, addr_of_mut!(offset) as *mut c_void, 4) {
        r_close(this);
        return 0;
    }
    offset
}

// ---- file_manager: remote files ----

/// `int file_manager::rf_open_file(char *&filename, char *mode)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_open_file(this: *mut file_manager, filename: *mut *mut c_char, mode: *mut c_char) -> c_int {
    let mut fs_server_addr: *mut c_void = null_mut();

    if *(*filename) == b'/' as c_char && *(*filename).add(1) == b'/' as c_char {
        // passive server file reference?
        *filename = (*filename).add(2);

        fs_server_addr = abuse_fman_node_address(prot as *mut c_void, filename, DEFAULT_COMM_PORT, 0);
        if fs_server_addr.is_null() {
            printf(b"couldn not get address for %s\n\0".as_ptr() as *const c_char, *filename);
            return -1;
        }
    } else if !(*this).default_fs.is_null() {
        fs_server_addr = abuse_fman_addr_copy((*this).default_fs);
    }

    if !fs_server_addr.is_null() {
        let sock = abuse_fman_connect((*this).proto, fs_server_addr);
        abuse_fman_delete_address(fs_server_addr);

        if sock.is_null() {
            fprintf(stderr_ptr(), b"unable to connect\n\0".as_ptr() as *const c_char);
            return -1;
        }

        let rf = new_remote_file(sock, *filename, mode, (*this).remote_list);
        if (*rf).sock.is_null() {
            // open_failure()
            abuse_fman_delete_remote_file(rf as *mut c_void);
            return -1;
        } else {
            (*this).remote_list = rf;
            return abuse_fman_sock_get_fd((*rf).sock);
        }
    }

    abuse_fman_secure_filename_ptr(this, *filename, mode);
    if *(*filename) == 0 {
        return -1;
    }

    let mut flags: c_int = 0;
    let mut m = mode as *const c_char;
    while *m != 0 {
        if *m == b'w' as c_char {
            flags |= O_CREAT | O_RDWR;
        } else if *m == b'r' as c_char {
            flags |= O_RDONLY;
        }
        m = m.add(1);
    }

    let mut tmp_name = [0 as c_char; 200];
    let prefix = crate::ports::specs::get_filename_prefix();
    if !prefix.is_null() && *(*filename) != b'/' as c_char {
        sprintf(tmp_name.as_mut_ptr(), b"%s%s\0".as_ptr() as *const c_char, prefix, *filename);
    } else {
        strcpy(tmp_name.as_mut_ptr(), *filename);
    }

    let f = open(tmp_name.as_ptr(), flags, S_IRWXUGO);
    if f >= 0 {
        close(f);
        return -2;
    }

    -1
}

/// `file_manager::remote_file *file_manager::find_rf(int fd)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_find_rf(this: *mut file_manager, fd: c_int) -> *mut remote_file {
    let mut r = (*this).remote_list;
    while !r.is_null() && abuse_fman_sock_get_fd((*r).sock) != fd {
        if abuse_fman_sock_get_fd((*r).sock) == -1 {
            fprintf(stderr_ptr(), b"bad sock\n\0".as_ptr() as *const c_char);
        }
        r = (*r).next;
    }
    if r.is_null() {
        fprintf(stderr_ptr(), b"Bad fd for remote file %d\n\0".as_ptr() as *const c_char, fd);
    }
    r
}

/// `long file_manager::rf_tell(int fd)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_tell(this: *mut file_manager, fd: c_int) -> c_long {
    let rf = abuse_fman_find_rf(this, fd);
    if !rf.is_null() {
        abuse_fman_rf_unbuffered_tell(rf)
    } else {
        0
    }
}

/// `long file_manager::rf_seek(int fd, long offset)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_seek(this: *mut file_manager, fd: c_int, offset: c_long) -> c_long {
    let rf = abuse_fman_find_rf(this, fd);
    if !rf.is_null() {
        abuse_fman_rf_unbuffered_seek(rf, offset)
    } else {
        0
    }
}

/// `int file_manager::rf_read(int fd, void *buffer, size_t count)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_read(this: *mut file_manager, fd: c_int, buffer: *mut c_void, count: usize) -> c_int {
    let rf = abuse_fman_find_rf(this, fd);
    if !rf.is_null() {
        abuse_fman_rf_unbuffered_read(rf, buffer, count)
    } else {
        0
    }
}

/// `int file_manager::rf_close(int fd)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_close(this: *mut file_manager, fd: c_int) -> c_int {
    let mut rf = (*this).remote_list;
    let last: *mut remote_file = null_mut();
    while !rf.is_null() && abuse_fman_sock_get_fd((*rf).sock) != fd {
        rf = (*rf).next;
    }
    if !rf.is_null() {
        // kept literal: `last` is never set, so an entry that is not the head drops the head (see the module comment)
        if !last.is_null() {
            (*last).next = (*rf).next;
        } else {
            (*this).remote_list = (*rf).next;
        }
        abuse_fman_delete_remote_file(rf as *mut c_void);
        1
    } else {
        fprintf(stderr_ptr(), b"Bad fd for remote file %d\n\0".as_ptr() as *const c_char, fd);
        0
    }
}

/// `long file_manager::rf_file_size(int fd)`
#[no_mangle]
pub unsafe extern "C" fn abuse_fman_rf_file_size(this: *mut file_manager, fd: c_int) -> c_long {
    let rf = abuse_fman_find_rf(this, fd);
    if !rf.is_null() {
        (*rf).size
    } else {
        0
    }
}

// ---- C++ names used by the selftest harness and shim/innet.cc (file_manager members; the nested classes are only
// used inside this file, so they keep no C++ names) ----
#[export_name = "_ZN12file_managerC1EiPPcP12net_protocol"]
pub unsafe extern "C" fn file_manager_ctor_c1(this: *mut file_manager, argc: c_int, argv: *mut *mut c_char, p: *mut c_void) {
    (*this).proto = p;
    abuse_fman_ctor(this, argc, argv);
}
#[export_name = "_ZN12file_managerC2EiPPcP12net_protocol"]
pub unsafe extern "C" fn file_manager_ctor_c2(this: *mut file_manager, argc: c_int, argv: *mut *mut c_char, p: *mut c_void) {
    (*this).proto = p;
    abuse_fman_ctor(this, argc, argv);
}
#[export_name = "_ZN12file_manager11process_netEv"]
pub unsafe extern "C" fn file_manager_process_net(this: *mut file_manager) { abuse_fman_process_net(this) }
#[export_name = "_ZN12file_manager14add_nfs_clientEP10net_socket"]
pub unsafe extern "C" fn file_manager_add_nfs_client(this: *mut file_manager, sock: *mut c_void) { abuse_fman_add_nfs_client(this, sock) }
#[export_name = "_ZN12file_manager12rf_open_fileERPcS0_"]
pub unsafe extern "C" fn file_manager_rf_open_file(this: *mut file_manager, filename: *mut *mut c_char, mode: *mut c_char) -> c_int {
    abuse_fman_rf_open_file(this, filename, mode)
}
#[export_name = "_ZN12file_manager12rf_file_sizeEi"]
pub unsafe extern "C" fn file_manager_rf_file_size(this: *mut file_manager, fd: c_int) -> c_long { abuse_fman_rf_file_size(this, fd) }
#[export_name = "_ZN12file_manager7rf_tellEi"]
pub unsafe extern "C" fn file_manager_rf_tell(this: *mut file_manager, fd: c_int) -> c_long { abuse_fman_rf_tell(this, fd) }
#[export_name = "_ZN12file_manager7rf_seekEil"]
pub unsafe extern "C" fn file_manager_rf_seek(this: *mut file_manager, fd: c_int, offset: c_long) -> c_long {
    abuse_fman_rf_seek(this, fd, offset)
}
#[export_name = "_ZN12file_manager7rf_readEiPvj"]
pub unsafe extern "C" fn file_manager_rf_read(this: *mut file_manager, fd: c_int, buffer: *mut c_void, count: usize) -> c_int {
    abuse_fman_rf_read(this, fd, buffer, count)
}
#[export_name = "_ZN12file_manager8rf_closeEi"]
pub unsafe extern "C" fn file_manager_rf_close(this: *mut file_manager, fd: c_int) -> c_int { abuse_fman_rf_close(this, fd) }
