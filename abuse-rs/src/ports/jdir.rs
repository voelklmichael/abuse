//! imlib/port/unix/jdir.c -- literal port of `get_directory` (the Unix version: opendir/readdir, the
//! directory is chdir'ed into while its entries are classified, and the old cwd is restored).
//! Entries are kept in readdir order, names are duplicated with jmalloc, and the two output arrays are
//! grown with jrealloc, as in the C++ code. `curdir` is a 200-byte buffer like the original; if getcwd fails
//! the C++ reads uninitialised stack there, which is undefined behaviour in the source and is zeroed here.
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{copy_nonoverlapping, null_mut};

/// glibc i386 `struct dirent`: d_ino (u32), d_off (i32), d_reclen (u16), d_type (u8), d_name[256].
#[repr(C)]
pub struct Dirent {
    d_ino: u32,
    d_off: i32,
    d_reclen: u16,
    d_type: u8,
    d_name: [c_char; 256],
}

extern "C" {
    fn opendir(name: *const c_char) -> *mut c_void;
    fn readdir(d: *mut c_void) -> *mut Dirent;
    fn closedir(d: *mut c_void) -> c_int;
    fn getcwd(buf: *mut c_char, size: usize) -> *mut c_char;
    fn chdir(path: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    // jmalloc.c is compiled as C++ (mangled names, from nm on jmalloc.o)
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const c_char) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what_for: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
}

/// jmalloc'd copy of a NUL-terminated string (strcpy into jmalloc(strlen+1))
unsafe fn dup_name(src: *const c_char, what: *const c_char) -> *mut c_char {
    let n = strlen(src);
    let dst = jmalloc((n + 1) as i32, what) as *mut c_char;
    copy_nonoverlapping(src, dst, n + 1);
    dst
}

/// `void get_directory(char *path, char **&files, int &tfiles, char **&dirs, int &tdirs)`  (jdir.c)
#[export_name = "_Z13get_directoryPcRPS_RiS1_S2_"]
pub unsafe extern "C" fn get_directory(
    path: *mut c_char,
    files: *mut *mut *mut c_char,
    tfiles: *mut i32,
    dirs: *mut *mut *mut c_char,
    tdirs: *mut i32,
) {
    *files = null_mut();
    *dirs = null_mut();
    *tfiles = 0;
    *tdirs = 0;
    let d = opendir(path);
    if d.is_null() {
        return;
    }

    let mut tlist: *mut *mut c_char = null_mut();
    let mut t: i32 = 0;
    let mut curdir = [0 as c_char; 200];
    getcwd(curdir.as_mut_ptr(), 200);
    chdir(path);

    // read every entry (including "." and "..") in readdir order
    loop {
        let de = readdir(d);
        if de.is_null() {
            break;
        }
        t += 1;
        tlist = jrealloc(tlist as *mut c_void, 4 * t, b"tmp file list\0".as_ptr() as *const c_char) as *mut *mut c_char;
        *tlist.add((t - 1) as usize) = dup_name((*de).d_name.as_ptr(), b"tmp file name\0".as_ptr() as *const c_char);
    }
    closedir(d);

    for i in 0..t {
        let name = *tlist.add(i as usize);
        let sub = opendir(name);
        if !sub.is_null() {
            *tdirs += 1;
            *dirs = jrealloc(*dirs as *mut c_void, 4 * *tdirs, b"dir list\0".as_ptr() as *const c_char) as *mut *mut c_char;
            *(*dirs).add((*tdirs - 1) as usize) = dup_name(name, b"tmp file name\0".as_ptr() as *const c_char);
            closedir(sub);
        } else {
            *tfiles += 1;
            *files = jrealloc(*files as *mut c_void, 4 * *tfiles, b"dir list\0".as_ptr() as *const c_char) as *mut *mut c_char;
            *(*files).add((*tfiles - 1) as usize) = dup_name(name, b"tmp file name\0".as_ptr() as *const c_char);
        }
        jfree(name as *mut c_void);
    }
    if t != 0 {
        jfree(tlist as *mut c_void);
    }
    chdir(curdir.as_ptr());
}
