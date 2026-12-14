//! specache.c -- literal port (spec_directory_cache, sd_cache).  Ctor/dtor of the cache are inline in
//! specache.hpp, so nothing here needs a C++ shim; `new spec_directory` and bFILE virtuals go via tramp_specache.cc.
use crate::types::bfile::bFILE;
use crate::types::specache::{filename_node, spec_directory_cache};
use crate::types::specs::spec_directory;
use core::ffi::c_void;

extern "C" {
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn strlen(s: *const i8) -> u32;
    fn memcpy(d: *mut c_void, s: *const c_void, n: u32) -> *mut c_void;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(n: i32, name: *const i8) -> *mut c_void;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *mut i8, mode: *mut i8) -> *mut bFILE;
    #[link_name = "_Znwj"]
    fn op_new(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn op_delete(p: *mut c_void);
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bfile_write_short(this: *mut bFILE, x: u16);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, n: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut bFILE, buf: *const c_void, n: u32) -> i32;
    #[link_name = "_ZN14spec_directory5writeEP5bFILE"]
    fn sd_write(this: *mut spec_directory, fp: *mut bFILE) -> i32;
    fn abuse_bfile_open_failure(fp: *mut bFILE) -> i32;
    fn abuse_bfile_delete(fp: *mut bFILE);
}

#[no_mangle]
pub static mut sd_cache: spec_directory_cache = spec_directory_cache {
    fn_root: core::ptr::null_mut(),
    fn_list: core::ptr::null_mut(),
    size: 0,
};

/// `filename_node(char *filename, spec_directory *dir)` ctor, inlined from specache.hpp:11
unsafe fn filename_node_new(filename: *mut i8, dir: *mut spec_directory) -> *mut filename_node {
    let f = op_new(core::mem::size_of::<filename_node>() as u32) as *mut filename_node;
    let n = strlen(filename) + 1;
    (*f).fname = memcpy(jmalloc(n as i32, b"spec_dir cache\0".as_ptr() as *const i8), filename as *const c_void, n) as *mut i8;
    (*f).sd = dir;
    (*f).next = core::ptr::null_mut();
    (*f).left = core::ptr::null_mut();
    (*f).right = core::ptr::null_mut();
    f
}

/// `void spec_directory_cache::load(bFILE *fp)`  // specache.c:6
#[export_name = "_ZN20spec_directory_cache4loadEP5bFILE"]
pub unsafe extern "C" fn load(this: *mut spec_directory_cache, fp: *mut bFILE) {
    let tfn = bfile_read_short(fp) as i16;
    let mut len: u8 = 0;
    let mut fn_buf = [0i8; 256];
    (*this).size = 0;
    let mut i: i32 = 0;
    while i < tfn as i32 {
        bfile_read(fp, &raw mut len as *mut c_void, 1);
        bfile_read(fp, fn_buf.as_mut_ptr() as *mut c_void, len as u32);
        get_spec_directory(this, fn_buf.as_mut_ptr(), fp);
        i += 1;
    }
}

/// `void spec_directory_cache::save(bFILE *fp)`  // specache.c:23
#[export_name = "_ZN20spec_directory_cache4saveEP5bFILE"]
pub unsafe extern "C" fn save(this: *mut spec_directory_cache, fp: *mut bFILE) {
    let mut total: i32 = 0;
    let mut f = (*this).fn_list;
    while !f.is_null() {
        total += 1;
        f = (*f).next;
    }
    bfile_write_short(fp, total as u16);
    f = (*this).fn_list;
    while !f.is_null() {
        // unsigned char len = strlen+1: truncated to 8 bits, as in C++
        let len: u8 = strlen((*f).fname).wrapping_add(1) as u8;
        bfile_write(fp, &raw const len as *const c_void, 1);
        bfile_write(fp, (*f).fname as *const c_void, len as u32);
        sd_write((*f).sd, fp);
        f = (*f).next;
    }
}

/// `spec_directory *spec_directory_cache::get_spec_directory(char *filename, bFILE *fp)`  // specache.c:45
#[export_name = "_ZN20spec_directory_cache18get_spec_directoryEPcP5bFILE"]
pub unsafe extern "C" fn get_spec_directory(
    this: *mut spec_directory_cache,
    filename: *mut i8,
    mut fp: *mut bFILE,
) -> *mut spec_directory {
    let mut parent: *mut *mut filename_node = core::ptr::null_mut();
    let mut p = (*this).fn_root;
    while !p.is_null() {
        let cmp = strcmp((*p).fname, filename);
        if cmp < 0 {
            parent = &raw mut (*p).left;
        } else if cmp > 0 {
            parent = &raw mut (*p).right;
        } else {
            return (*p).sd;
        }
        p = *parent;
    }

    let mut need_close = 0;
    if fp.is_null() {
        fp = open_file(filename, b"rb\0".as_ptr() as *mut i8);
        if abuse_bfile_open_failure(fp) != 0 {
            abuse_bfile_delete(fp);
            return core::ptr::null_mut();
        }
        need_close = 1;
    }

    // new filename_node(filename, new spec_directory(fp)): the directory is read first
    let sd = abuse_specache_new_sd(fp);
    let f = filename_node_new(filename, sd);
    (*f).next = (*this).fn_list;
    (*this).fn_list = f;

    (*this).size = (*this).size.wrapping_add((*(*f).sd).size);
    if !parent.is_null() {
        *parent = f;
    } else {
        (*this).fn_root = f;
    }

    if need_close != 0 {
        abuse_bfile_delete(fp);
    }
    (*f).sd
}

/// `void spec_directory_cache::clear(filename_node *f)`  // specache.c:101 (private, recursive; the root itself is not freed)
#[export_name = "_ZN20spec_directory_cache5clearEPNS_13filename_nodeE"]
pub unsafe extern "C" fn clear_node(this: *mut spec_directory_cache, f: *mut filename_node) {
    if !f.is_null() {
        if !(*f).left.is_null() {
            clear_node(this, (*f).left);
            op_delete((*f).left as *mut c_void);
        }
        if !(*f).right.is_null() {
            clear_node(this, (*f).right);
            op_delete((*f).right as *mut c_void);
        }
    }
}

/// `void spec_directory_cache::clear()`  // specache.c:86
#[export_name = "_ZN20spec_directory_cache5clearEv"]
pub unsafe extern "C" fn clear(this: *mut spec_directory_cache) {
    (*this).size = 0;
    clear_node(this, (*this).fn_root);
    (*this).fn_root = core::ptr::null_mut();
}

extern "C" {
    #[link_name = "_ZN14spec_directoryC1EP5bFILE"]
    fn spec_directory_ctor_c1(this: *mut core::ffi::c_void, fp: *mut bFILE);
}
/// `new spec_directory(fp)` (formerly shim/common/tramp_specache.cc).
pub(crate) unsafe fn abuse_specache_new_sd(fp: *mut bFILE) -> *mut spec_directory {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<spec_directory>() as u32);
    spec_directory_ctor_c1(p as *mut core::ffi::c_void, fp);
    p as *mut spec_directory
}
