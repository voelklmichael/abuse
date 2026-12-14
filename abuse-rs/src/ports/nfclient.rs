//! abuse/src/nfclient.c -- literal port: class nfs_file (a bFILE that reads through NFS or a local jFILE),
//! open_nfs_file, set_file_server (net_address* and char* overloads), remove_client, and net_crcs.
//! The class itself stays in C++ (shim/nfclient.cc: vtable, C1/C2, D0/D1/D2); each member forwards to the
//! `abuse_nfs_*` functions below. Virtual calls (bFILE::open_failure, file_size, delete; net_protocol::
//! get_node_address), `new jFILE` and `new crc_manager` go through shim/common/tramp_nfclient.cc.
//! Non-virtual C++ methods are called by their mangled names (nm of the baseline nfclient.o and innet.o).
//! Notes:
//! - No floating point, no argument with side effects in a multi-argument call (checked: the only call
//!   with two side-effecting arguments does not exist), so g++'s right-to-left order does not matter.
//! - `a > count` in unbuffered_read compares a `long` with a `size_t`: both are converted to unsigned.
//! - Preserved C++ bugs: the name buffers are 256 bytes and filled without a bound (a name of 256 or more
//!   characters overflows the stack); `"//server/name"` without a second '/' steps one past the NUL;
//!   unbuffered_write on a non-local file prints and exits (no way to write to NFS); `unbuffered_seek`
//!   with whence != SEEK_SET prints "JC's a fork" and returns 0.
//! - Preserved: `nfs_file` has no `new_read` (declared in the class, never defined; not called).
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::bfile::bFILE;
use crate::types::nfs_file::nfs_file;
use crate::ports::specs::{abuse_bfile_file_size};

type P = *mut c_void;

const SEEK_SET: i32 = 0; // glibc
const DEFAULT_COMM_PORT: i32 = 20202; // net/unix/undrv.hpp
const NET_CRC_FILENAME: *const u8 = b"#net_crc\0".as_ptr(); // netface.hpp

extern "C" {
    #[link_name = "_Z12NF_open_filePcS_"]
    fn NF_open_file(filename: *mut i8, mode: *mut i8) -> i32;
    #[link_name = "_Z8NF_closei"]
    fn NF_close(fd: i32) -> i32;
    #[link_name = "_Z7NF_readiPvl"]
    fn NF_read(fd: i32, buf: P, size: i32) -> i32;
    #[link_name = "_Z13NF_filelengthi"]
    fn NF_filelength(fd: i32) -> i32;
    #[link_name = "_Z7NF_seekil"]
    fn NF_seek(fd: i32, offset: i32) -> i32;
    #[link_name = "_Z7NF_telli"]
    fn NF_tell(fd: i32) -> i32;
    #[link_name = "_Z18NF_set_file_serverP11net_address"]
    fn NF_set_file_server(addr: P) -> i32;
    #[link_name = "_ZN5bFILE12flush_writesEv"]
    fn bfile_flush_writes(this: P) -> i32;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: P, buf: P, count: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: P, buf: P, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(this: P, offset: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE4tellEv"]
    fn bfile_tell(this: P) -> i32;
    #[link_name = "_Z8crc_fileP5bFILE"]
    fn crc_file(fp: P) -> u32;
    #[link_name = "_ZN11crc_manager14get_filenumberEPc"]
    fn crc_get_filenumber(this: P, filename: *mut i8) -> i32;
    #[link_name = "_ZN11crc_manager7get_crcElRi"]
    fn crc_get_crc(this: P, filenumber: i32, failed: *mut i32) -> u32;
    #[link_name = "_ZN11crc_manager7set_crcElm"]
    fn crc_set_crc(this: P, filenumber: i32, crc: u32);
    #[link_name = "_ZN11crc_manager8clean_upEv"]
    fn crc_clean_up(this: P);
    #[link_name = "_ZN11crc_manager13load_crc_fileEPc"]
    fn crc_load_crc_file(this: P, filename: *mut i8) -> i32;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const u8, ...);
    #[link_name = "crc_man"]
    static mut crc_man: u8; // crc_manager object (cache.hpp)
    #[link_name = "prot"]
    static mut prot: P; // innet.c
    static stderr: P;
    fn fprintf(fp: P, fmt: *const u8, ...) -> i32;
    fn exit(code: i32) -> !;
    fn toupper(c: i32) -> i32;
    fn strstr(haystack: *const i8, needle: *const u8) -> *mut i8;
    fn strcpy(dst: *mut i8, src: *const i8) -> *mut i8;
}

/// nfclient.c:23 `crc_manager *net_crcs=NULL;`
#[no_mangle]
pub static mut net_crcs: P = null_mut();

#[inline]
unsafe fn crc_man_ptr() -> P {
    addr_of_mut!(crc_man) as P
}

/// nfclient.c:20 `void remove_client(int client_number) { ; }`
#[export_name = "_Z13remove_clienti"]
pub unsafe extern "C" fn remove_client(_client_number: i32) {}

/// nfclient.c:42 `bFILE *open_nfs_file(char *filename,char *mode) { return new nfs_file(filename,mode); }`
#[export_name = "_Z13open_nfs_filePcS_"]
pub unsafe extern "C" fn open_nfs_file(filename: *mut i8, mode: *mut i8) -> *mut bFILE {
    abuse_nfs_new(filename, mode) as *mut bFILE
}

/// shim/nfclient.cc: `new nfs_file(filename, mode)`: op new, then the nfs_file constructor.
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_new(filename: *mut i8, mode: *mut i8) -> P {
    let p = nfs_op_new(core::mem::size_of::<nfs_file>() as u32) as *mut nfs_file;
    abuse_nfs_ctor(p, filename, mode);
    p as P
}
extern "C" {
    #[link_name = "_Znwj"]
    fn nfs_op_new(n: u32) -> P;
    #[link_name = "_ZdlPv"]
    fn nfs_op_delete(p: P);
}

/// nfclient.c:48 nfs_file::nfs_file(char *filename, char *mode)
#[export_name = "_ZN8nfs_fileC2EPcS0_"]
pub unsafe extern "C" fn abuse_nfs_ctor(this: *mut nfs_file, filename: *mut i8, mode: *mut i8) {
    // the bFILE base constructor, then the nfs_file vptr
    crate::ports::specs::abuse_bfile_ctor(this as *mut bFILE);
    (*this).base.vptr = NFS_FILE_VT.vptr();
    (*this).local = null_mut();
    (*this).nfs_fd = -1;

    let mut local_only: i32 = 0;
    let mut s = mode;
    while *s != 0 {
        // check to see if writeable file, if so don't go through nfs
        let c = *s as u8;
        if c == b'w' || c == b'W' || c == b'a' || c == b'A' {
            local_only = 1;
        }
        s = s.add(1);
    }

    let mut name = [0i8; 256];
    let nm = name.as_mut_ptr();
    let mut c: usize = 0;
    let mut f = filename;
    while *f != 0 {
        *nm.add(c) = *f;
        f = f.add(1);
        *nm.add(c) = toupper(*nm.add(c) as i32) as i8;
        c += 1;
    }
    *nm.add(c) = 0;
    if !strstr(nm, b"REGISTER\0".as_ptr()).is_null() {
        local_only = 1;
    }

    if !net_crcs.is_null() && local_only == 0 {
        let mut fail1: i32 = 0;
        let mut fail2: i32 = 0;
        let mut fail3: i32 = 0;
        let mut local_filename = filename;
        if *filename.add(0) as u8 == b'/' && *filename.add(1) as u8 == b'/' {
            local_filename = local_filename.add(2);
            while *local_filename != 0 && *local_filename as u8 != b'/' {
                local_filename = local_filename.add(1);
            }
            local_filename = local_filename.add(1);
        }

        let remote_file_num = crc_get_filenumber(net_crcs, local_filename);
        let remote_crc = crc_get_crc(net_crcs, remote_file_num, &mut fail2);
        if fail2 == 0 {
            let local_file_num = crc_get_filenumber(crc_man_ptr(), local_filename);
            let mut local_crc = crc_get_crc(crc_man_ptr(), local_file_num, &mut fail1);
            if fail1 != 0 {
                let fp = abuse_nfclient_new_jfile(local_filename, b"rb\0".as_ptr() as *mut i8);
                if abuse_nfclient_bfile_open_failure(fp) == 0 {
                    local_crc = crc_file(fp);
                    crc_set_crc(crc_man_ptr(), local_file_num, local_crc);
                } else {
                    fail3 = 1;
                }
                abuse_nfclient_bfile_delete(fp);
            }

            if fail3 == 0 && local_crc == remote_crc {
                local_only = 1;
            }
        }
    }

    if local_only != 0 {
        (*this).local = abuse_nfclient_new_jfile(filename, mode) as *mut bFILE;
        if abuse_nfclient_bfile_open_failure((*this).local as P) != 0 {
            abuse_nfclient_bfile_delete((*this).local as P);
            (*this).local = null_mut();
        }
    } else {
        let mut buf = [0i8; 256];
        strcpy(buf.as_mut_ptr(), filename);
        (*this).nfs_fd = NF_open_file(buf.as_mut_ptr(), mode);
        if (*this).nfs_fd == -2 {
            (*this).local = abuse_nfclient_new_jfile(buf.as_mut_ptr(), mode) as *mut bFILE;
            if abuse_nfclient_bfile_open_failure((*this).local as P) != 0 {
                abuse_nfclient_bfile_delete((*this).local as P);
                (*this).local = null_mut();
            }
            (*this).nfs_fd = -1;
        }
    }
}

/// nfclient.c:123 int nfs_file::open_failure()
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_open_failure(this: *mut nfs_file) -> i32 {
    if (*this).local.is_null() && (*this).nfs_fd < 0 {
        1
    } else {
        0
    }
}

/// nfclient.c:130 int nfs_file::unbuffered_read(void *buf, size_t count)
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_unbuffered_read(this: *mut nfs_file, buf: P, count: u32) -> i32 {
    if !(*this).local.is_null() {
        bfile_read((*this).local as P, buf, count)
    } else if (*this).nfs_fd >= 0 {
        let a = NF_read((*this).nfs_fd, buf, count as i32);
        if (a as u32) > count {
            // long vs size_t: the comparison is unsigned
            fprintf(stderr, b"ooch read too much\n\0".as_ptr());
        }
        a
    } else {
        0
    }
}

/// nfclient.c:146 int nfs_file::unbuffered_write(void *buf, size_t count)
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_unbuffered_write(this: *mut nfs_file, buf: P, count: u32) -> i32 {
    if !(*this).local.is_null() {
        bfile_write((*this).local as P, buf, count)
    } else {
        fprintf(stderr, b"write to nfs file not allowed for now!\n\0".as_ptr());
        exit(0);
    }
}

/// nfclient.c:159 int nfs_file::unbuffered_seek(long offset, int whence)
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_unbuffered_seek(this: *mut nfs_file, off: i32, whence: i32) -> i32 {
    if !(*this).local.is_null() {
        return bfile_seek((*this).local as P, off, whence);
    } else if (*this).nfs_fd >= 0 {
        if whence != SEEK_SET {
            fprintf(stderr, b"JC's a fork\n\0".as_ptr());
        } else {
            return NF_seek((*this).nfs_fd, off);
        }
    }
    0
}

/// nfclient.c:173 int nfs_file::unbuffered_tell()
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_unbuffered_tell(this: *mut nfs_file) -> i32 {
    if !(*this).local.is_null() {
        bfile_tell((*this).local as P)
    } else if (*this).nfs_fd >= 0 {
        NF_tell((*this).nfs_fd)
    } else {
        0
    }
}

/// nfclient.c:181 int nfs_file::file_size()
#[no_mangle]
pub unsafe extern "C" fn abuse_nfs_file_size(this: *mut nfs_file) -> i32 {
    if !(*this).local.is_null() {
        abuse_bfile_file_size((*this).local as *mut crate::types::bfile::bFILE)
    } else if (*this).nfs_fd >= 0 {
        NF_filelength((*this).nfs_fd)
    } else {
        0
    }
}

/// nfclient.c:188 nfs_file::~nfs_file() (the base class destructor runs after this, in the shim)
pub unsafe extern "C" fn abuse_nfs_dtor(this: *mut nfs_file) {
    bfile_flush_writes(this as P);
    if !(*this).local.is_null() {
        abuse_nfclient_bfile_delete((*this).local as P);
    } else if (*this).nfs_fd >= 0 {
        NF_close((*this).nfs_fd);
    }
}

/// nfclient.c:195 int set_file_server(net_address *addr)
#[export_name = "_Z15set_file_serverP11net_address"]
pub unsafe extern "C" fn set_file_server_addr(addr: P) -> i32 {
    if NF_set_file_server(addr) != 0 {
        if !net_crcs.is_null() {
            crc_clean_up(net_crcs);
            abuse_nfclient_delete_crc_manager(net_crcs);
        }

        net_crcs = abuse_nfclient_new_crc_manager();
        if crc_load_crc_file(net_crcs, NET_CRC_FILENAME as *mut i8) == 0 {
            abuse_nfclient_delete_crc_manager(net_crcs);
            net_crcs = null_mut();
            return 0;
        }
        return 1;
    }
    0
}

/// nfclient.c:218 int set_file_server(char *name)
#[export_name = "_Z15set_file_serverPc"]
pub unsafe extern "C" fn set_file_server_name(name: *mut i8) -> i32 {
    if !prot.is_null() {
        let mut nm = name;
        let addr = abuse_nfclient_get_node_address(prot, &mut nm, DEFAULT_COMM_PORT, 0);
        if addr.is_null() {
            dprintf(b"\nUnable to locate server\n\0".as_ptr());
            return 0;
        }
        if set_file_server_addr(addr) == 0 {
            abuse_nfclient_delete_net_address(addr);
            0
        } else {
            1
        }
    } else {
        0
    }
}

#[export_name = "_ZN8nfs_fileC1EPcS0_"]
pub unsafe extern "C" fn nfs_ctor_c1(this: *mut nfs_file, filename: *mut i8, mode: *mut i8) {
    abuse_nfs_ctor(this, filename, mode)
}

// ---- nfs_file's vtable (nfclient.c class nfs_file : bFILE). Overrides: open_failure, unbuffered_*, file_size,
// ~nfs_file (the body, then ~bFILE). allow_*_buffering and the rest are bFILE's.
unsafe extern "C" fn nfs_open_failure(this: *mut c_void) -> i32 { abuse_nfs_open_failure(this as *mut nfs_file) }
unsafe extern "C" fn nfs_unbuffered_read(this: *mut c_void, buf: *mut c_void, count: u32) -> i32 {
    abuse_nfs_unbuffered_read(this as *mut nfs_file, buf, count)
}
unsafe extern "C" fn nfs_unbuffered_write(this: *mut c_void, buf: *mut c_void, count: u32) -> i32 {
    abuse_nfs_unbuffered_write(this as *mut nfs_file, buf, count)
}
unsafe extern "C" fn nfs_unbuffered_seek(this: *mut c_void, off: i32, whence: i32) -> i32 {
    abuse_nfs_unbuffered_seek(this as *mut nfs_file, off, whence)
}
unsafe extern "C" fn nfs_unbuffered_tell(this: *mut c_void) -> i32 { abuse_nfs_unbuffered_tell(this as *mut nfs_file) }
unsafe extern "C" fn nfs_file_size(this: *mut c_void) -> i32 { abuse_nfs_file_size(this as *mut nfs_file) }
unsafe extern "C" fn nfs_d1(this: *mut c_void) {
    abuse_nfs_dtor(this as *mut nfs_file);
    crate::ports::specs::abuse_bfile_dtor(this as *mut bFILE);
}
unsafe extern "C" fn nfs_d0(this: *mut c_void) {
    nfs_d1(this);
    nfs_op_delete(this as P);
}
#[export_name = "_ZTV8nfs_file"]
pub static NFS_FILE_VT: crate::ports::specs::FileVt = crate::ports::specs::FileVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    unbuffered_read: nfs_unbuffered_read,
    unbuffered_write: nfs_unbuffered_write,
    unbuffered_tell: nfs_unbuffered_tell,
    unbuffered_seek: nfs_unbuffered_seek,
    allow_read_buffering: crate::ports::specs::bfile_allow_read,
    allow_write_buffering: crate::ports::specs::bfile_allow_write,
    open_failure: nfs_open_failure,
    file_size: nfs_file_size,
    d1: nfs_d1,
    d0: nfs_d0,
};

// ---- formerly shim/common/tramp_nfclient.cc: jFILE new, bFILE virtuals (specs.rs), crc_manager new/delete (no
// destructor body), the virtual net_protocol::get_node_address (slot 1; the name is passed through as char *&) and
// the operator delete of a net_address (no virtual destructor).
#[allow(dead_code)]
unsafe fn abuse_nfclient_new_jfile(filename: *mut i8, mode: *mut i8) -> P {
    crate::ports::specs::abuse_jfile_new(filename, mode) as P
}
unsafe fn abuse_nfclient_bfile_open_failure(f: P) -> i32 {
    crate::ports::specs::abuse_bfile_open_failure(f as *mut bFILE)
}
unsafe fn abuse_nfclient_bfile_delete(f: P) {
    crate::ports::specs::abuse_bfile_delete(f as *mut bFILE)
}
extern "C" {
    #[link_name = "_ZN11crc_managerC1Ev"]
    fn crc_manager_ctor(this: *mut c_void);
}
unsafe fn abuse_nfclient_new_crc_manager() -> P {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::cache::crc_manager>() as u32);
    crc_manager_ctor(p);
    p
}
unsafe fn abuse_nfclient_delete_crc_manager(c: P) {
    if !c.is_null() { crate::ports::jmalloc::operator_delete(c) }
}
unsafe fn abuse_nfclient_get_node_address(p: P, name: *mut *mut i8, port: i32, force: i32) -> P {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(P, *mut *mut i8, i32, i32) -> P>(p, 1)(p, name, port, force)
}
unsafe fn abuse_nfclient_delete_net_address(a: P) {
    if !a.is_null() { crate::ports::jmalloc::operator_delete(a) }
}
