//! imlib/specs.c -- literal port. ctors/dtors/virtuals + static objects are in shim/specs.cc.
use crate::types::bfile::bFILE;
use crate::types::spec_entry::spec_entry;
use crate::types::specs::{jFILE, spec_directory};
use core::ffi::c_void;
use core::ptr::null_mut;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(format: *const u8, ...);
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);
    fn printf(fmt: *const u8, ...) -> i32;
    fn puts(s: *const u8) -> i32;
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn strcpy(d: *mut i8, s: *const i8) -> *mut i8;
    fn __strcpy_chk(d: *mut i8, s: *const i8, n: usize) -> *mut i8;
    fn __sprintf_chk(d: *mut i8, flag: i32, n: usize, fmt: *const u8, ...) -> i32;
    fn strlen(s: *const i8) -> usize;
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn toupper(c: i32) -> i32;
    fn unlink(p: *const i8) -> i32;
    fn open(p: *const i8, flags: i32, ...) -> i32;
    fn __open_2(p: *const i8, flags: i32) -> i32;
    fn close(fd: i32) -> i32;
    fn lseek(fd: i32, off: i32, whence: i32) -> i32;
    #[link_name = "read"]
    fn sys_read(fd: i32, buf: *mut c_void, n: usize) -> i32;
    #[link_name = "write"]
    fn sys_write(fd: i32, buf: *const c_void, n: usize) -> i32;
    fn modf(x: f64, ip: *mut f64) -> f64;
    fn fread(p: *mut c_void, s: usize, n: usize, f: *mut c_void) -> usize;
    fn fwrite(p: *const c_void, s: usize, n: usize, f: *mut c_void) -> usize;
    fn fgetc(f: *mut c_void) -> i32;
    fn fputc(c: i32, f: *mut c_void) -> i32;

}

const SEEK_SET: i32 = 0;
const SEEK_CUR: i32 = 1;
const SEEK_END: i32 = 2;
const O_RDONLY: i32 = 0;
const O_WRONLY: i32 = 1;
const O_RDWR: i32 = 2;
const O_CREAT: i32 = 0o100;
const O_APPEND: i32 = 0o2000;
const S_IRWXUGO: u32 = 0o777;
const JFILE_CLONED: i32 = 1;
const SPEC_SIG_SIZE: usize = 8;
const SPEC_SEARCH_INSIDE_OUTSIDE: i32 = 1;
const SPEC_SEARCH_OUTSIDE_INSIDE: i32 = 2;

macro_rules! cs { ($s:expr) => { concat!($s, "\0").as_ptr() as *mut i8 }; }

// specs.c:13
#[no_mangle]
pub static mut spec_types: [*mut i8; 24] = [
    cs!("Invalid type"), cs!("Color table"), cs!("Palette"), cs!("Invalid Type"), cs!("Image"),
    cs!("Fore Tile"), cs!("Back Tile"), cs!("Character"), cs!("8 Morph"), cs!("16 Morph"),
    cs!("Grue objs"), cs!("Extern WAV"), cs!("DMX MUS"), cs!("Patched morph"), cs!("Normal file"),
    cs!("Compress1 file"), cs!("Vector Image"), cs!("Light list"), cs!("Grue fgmap"), cs!("Grue bgmap"),
    cs!("Data array"), cs!("Character2"), cs!("Particle"), cs!("Extern lcache"),
];

#[no_mangle]
pub static mut total_files_open: i32 = 0;
#[no_mangle]
pub static mut spec_main_file: [i8; 100] = [0; 100];

static mut spec_prefix: *mut i8 = null_mut();
static mut save_spec_prefix: *mut i8 = null_mut();
static mut spec_main_fd: i32 = -1;
static mut spec_main_offset: i32 = -1;
static mut fast_load_fd: i32 = -1;
static mut fast_load_mode: i32 = 0;

#[no_mangle]
pub static mut search_order: i32 = SPEC_SEARCH_OUTSIDE_INSIDE;
static mut no_space_handle_fun: Option<unsafe extern "C" fn()> = None;
static mut open_file_fun: Option<unsafe extern "C" fn(*mut i8, *mut i8) -> *mut bFILE> = None;
#[no_mangle]
pub static mut verify_file_fun: Option<unsafe extern "C" fn(*mut i8, *mut i8) -> i32> = None;

// specs.c:49
#[export_name = "_Z19set_filename_prefixPc"]
pub unsafe extern "C" fn set_filename_prefix(prefix: *mut i8) {
    if !spec_prefix.is_null() { jfree(spec_prefix as *mut c_void); }
    if !prefix.is_null() {
        spec_prefix = strcpy(jmalloc((strlen(prefix) as i32).wrapping_add(2), cs!("prefix_name") as *const u8) as *mut i8, prefix);
        let len = strlen(prefix) as i32;
        let c = *prefix.offset((len - 1) as isize);
        if c != b'\\' as i8 && c != b'/' as i8 {
            *spec_prefix.offset(len as isize) = b'/' as i8;
            *spec_prefix.offset((len + 1) as isize) = 0;
        }
    } else { spec_prefix = null_mut(); }
}

// specs.c:66
#[export_name = "_Z19get_filename_prefixv"]
pub unsafe extern "C" fn get_filename_prefix() -> *mut i8 { spec_prefix }

// specs.c:72
#[export_name = "_Z24set_save_filename_prefixPc"]
pub unsafe extern "C" fn set_save_filename_prefix(prefix: *mut i8) {
    if !save_spec_prefix.is_null() { jfree(save_spec_prefix as *mut c_void); }
    if !prefix.is_null() {
        save_spec_prefix = strcpy(jmalloc((strlen(prefix) as i32).wrapping_add(1), cs!("prefix_name") as *const u8) as *mut i8, prefix);
        let len = strlen(prefix) as i32;
        let c = *prefix.offset((len - 1) as isize);
        if c != b'\\' as i8 && c != b'/' as i8 {
            *save_spec_prefix.offset(len as isize) = b'/' as i8;
            *save_spec_prefix.offset((len + 1) as isize) = 0;
        }
    } else { save_spec_prefix = null_mut(); }
}

// specs.c:88
#[export_name = "_Z24get_save_filename_prefixv"]
pub unsafe extern "C" fn get_save_filename_prefix() -> *mut i8 { save_spec_prefix }

// specs.c:97
#[export_name = "_Z20set_no_space_handlerPFvvE"]
pub unsafe extern "C" fn set_no_space_handler(f: Option<unsafe extern "C" fn()>) { no_space_handle_fun = f; }

// specs.c:103  bFILE::bFILE()
#[export_name = "_ZN5bFILEC2Ev"]
pub unsafe extern "C" fn abuse_bfile_ctor(this: *mut bFILE) {
    (*this).vptr = BFILE_VT.vptr();
    (*this).rbuf_size = 8192;
    (*this).rbuf = jmalloc((*this).rbuf_size as i32, cs!("File read buffer") as *const u8) as *mut u8;
    (*this).rbuf_start = 0;
    (*this).rbuf_end = 0;
    (*this).wbuf_size = 8192;
    (*this).wbuf = jmalloc((*this).wbuf_size as i32, cs!("File write buffer") as *const u8) as *mut u8;
    (*this).wbuf_end = 0;
}

// specs.c:114  bFILE::~bFILE()
#[export_name = "_ZN5bFILED2Ev"]
pub unsafe extern "C" fn abuse_bfile_dtor(this: *mut bFILE) {
    if !(*this).rbuf.is_null() { jfree((*this).rbuf as *mut c_void); }
    flush_writes(this);
    if !(*this).wbuf.is_null() { jfree((*this).wbuf as *mut c_void); }
}

// specs.c:121
#[export_name = "_ZN5bFILE12flush_writesEv"]
pub unsafe extern "C" fn flush_writes(this: *mut bFILE) -> i32 {
    if (*this).wbuf_end != 0 {
        let ret = abuse_bfile_unbuffered_write(this, (*this).wbuf as *mut c_void, (*this).wbuf_end);
        if (ret as u32) != (*this).wbuf_end {
            if let Some(f) = no_space_handle_fun { f(); }
        }
        (*this).wbuf_end = 0;
        return ret;
    }
    0
}

// specs.c:133
#[export_name = "_ZN5bFILE4readEPvj"]
pub unsafe extern "C" fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32 {
    let mut buf = buf;
    let mut count = count;
    if abuse_bfile_allow_read_buffering(this) == 0 {
        return abuse_bfile_unbuffered_read(this, buf, count);
    }
    let mut total_read: i32 = 0;
    let mut error = 0;
    if count == 0 { return 0; }
    while count != 0 && error == 0 {
        if (*this).rbuf_start < (*this).rbuf_end {
            let avail_size = (*this).rbuf_end.wrapping_sub((*this).rbuf_start) as i32;
            let copy_size: i32 = if (avail_size as u32) > count { count as i32 } else { avail_size };
            memcpy(buf, (*this).rbuf.add((*this).rbuf_start as usize) as *const c_void, copy_size as usize);
            buf = (buf as *mut u8).offset(copy_size as isize) as *mut c_void;
            (*this).rbuf_start = (*this).rbuf_start.wrapping_add(copy_size as u32);
            if (*this).rbuf_start >= (*this).rbuf_end {
                if (*this).rbuf_end != (*this).rbuf_size { error = 1; }
                (*this).rbuf_start = 0;
                (*this).rbuf_end = 0;
            }
            total_read = total_read.wrapping_add(copy_size);
            count = count.wrapping_sub(copy_size as u32);
        } else {
            (*this).rbuf_end = abuse_bfile_unbuffered_read(this, (*this).rbuf as *mut c_void, (*this).rbuf_size) as u32;
            if (*this).rbuf_end == 0 { error = 1; }
            (*this).rbuf_start = 0;
        }
    }
    total_read
}

// specs.c:170
#[export_name = "_ZN5bFILE5writeEPvj"]
pub unsafe extern "C" fn bfile_write(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32 {
    let mut buf = buf;
    let mut count = count;
    if abuse_bfile_allow_write_buffering(this) != 0 {
        let mut total_written: i32 = 0;
        while count != 0 {
            let copy_size: i32 = if (*this).wbuf_end.wrapping_add(count) <= (*this).wbuf_size { count as i32 }
                else { (*this).wbuf_size.wrapping_sub((*this).wbuf_end) as i32 };
            memcpy((*this).wbuf.add((*this).wbuf_end as usize) as *mut c_void, buf as *const c_void, copy_size as usize);
            (*this).wbuf_end = (*this).wbuf_end.wrapping_add(copy_size as u32);
            count = count.wrapping_sub(copy_size as u32);
            buf = (buf as *mut u8).offset(copy_size as isize) as *mut c_void;
            if (*this).wbuf_end == (*this).wbuf_size {
                if (flush_writes(this) as u32) != (*this).wbuf_size { return total_written; }
            }
            total_written = total_written.wrapping_add(copy_size);
        }
        return total_written;
    } else {
        let ret = abuse_bfile_unbuffered_write(this, buf, count);
        if (ret as u32) != count {
            if let Some(f) = no_space_handle_fun { f(); }
        }
    }
    0
}

// specs.c:196
#[export_name = "_ZN5bFILE4seekEli"]
pub unsafe extern "C" fn bfile_seek(this: *mut bFILE, offset: i32, whence: i32) -> i32 {
    let mut offset = offset;
    let realpos = abuse_bfile_unbuffered_tell(this);
    let curpos = (realpos as u32).wrapping_sub((*this).rbuf_end).wrapping_add((*this).rbuf_start) as i32;
    if whence == SEEK_CUR { offset = offset.wrapping_add(curpos); }
    else if whence == SEEK_END { offset = abuse_bfile_file_size(this).wrapping_sub(offset); }

    if (offset as u32) < (realpos as u32).wrapping_sub((*this).rbuf_end) || offset >= realpos {
        (*this).rbuf_start = 0;
        (*this).rbuf_end = 0;
        abuse_bfile_unbuffered_seek(this, offset, SEEK_SET);
    } else {
        (*this).rbuf_start = (*this).rbuf_end.wrapping_sub((realpos as u32).wrapping_sub(offset as u32));
    }
    1
}

// specs.c:215
#[export_name = "_ZN5bFILE4tellEv"]
pub unsafe extern "C" fn bfile_tell(this: *mut bFILE) -> i32 {
    (abuse_bfile_unbuffered_tell(this) as u32).wrapping_sub((*this).rbuf_end).wrapping_add((*this).rbuf_start)
        .wrapping_add((*this).wbuf_end) as i32
}

// specs.c:221
#[export_name = "_ZN5bFILE20allow_read_bufferingEv"]
pub unsafe extern "C" fn abuse_bfile_allow_read_buffering_impl(_this: *mut bFILE) -> i32 { 1 }
#[export_name = "_ZN5bFILE21allow_write_bufferingEv"]
pub unsafe extern "C" fn abuse_bfile_allow_write_buffering_impl(_this: *mut bFILE) -> i32 { 1 }

// specs.c:224
#[export_name = "_ZN5bFILE20set_read_buffer_sizeEl"]
pub unsafe extern "C" fn bfile_set_read_buffer_size(this: *mut bFILE, size: i32) {
    abuse_bfile_unbuffered_seek(this, bfile_tell(this), SEEK_SET);
    (*this).rbuf_start = 0;
    (*this).rbuf_end = 0;
    if !(*this).rbuf.is_null() { jfree((*this).rbuf as *mut c_void); }
    (*this).rbuf_size = size as u32;
    (*this).rbuf = jmalloc((*this).rbuf_size as i32, cs!("File buffer") as *const u8) as *mut u8;
}

// specs.c:234
#[export_name = "_Z18set_spec_main_filePci"]
pub unsafe extern "C" fn set_spec_main_file(filename: *mut i8, Search_order: i32) {
    dprintf(cs!("Specs : main file set to %s\n") as *const u8, filename);
    __strcpy_chk(spec_main_file.as_mut_ptr(), filename, 100);
    search_order = Search_order;

    let j = abuse_spec_main_jfile();
    jfile_open_external(j, filename, cs!("rb"), O_RDONLY);
    spec_main_fd = (*j).fd;
    spec_directory_startup(abuse_spec_main_sd(), j as *mut bFILE);
}

// specs.c:252
#[export_name = "_Z25fast_load_start_recordingPc"]
pub unsafe extern "C" fn fast_load_start_recording(filename: *mut i8) {
    fast_load_fd = open(filename, O_CREAT | O_RDWR, S_IRWXUGO);
    fast_load_mode = 1;
}
// specs.c:261
#[export_name = "_Z24fast_load_stop_recordingv"]
pub unsafe extern "C" fn fast_load_stop_recording() { fast_load_mode = 0; }
// specs.c:266
#[export_name = "_Z25fast_load_start_reloadingPc"]
pub unsafe extern "C" fn fast_load_start_reloading(filename: *mut i8) {
    fast_load_fd = __open_2(filename, O_RDONLY);
    fast_load_mode = 2;
}
// specs.c:275
#[export_name = "_Z24fast_load_stop_reloadingv"]
pub unsafe extern "C" fn fast_load_stop_reloading() { fast_load_mode = 0; }

// specs.c:280  jFILE::jFILE(FILE*)
#[export_name = "_ZN5jFILEC2EP8_IO_FILE"]
pub unsafe extern "C" fn abuse_jfile_ctor_file(this: *mut jFILE, _file_pointer: *mut c_void) {
    abuse_bfile_ctor(this as *mut bFILE);
    (*this).base.vptr = JFILE_VT.vptr();
    (*this).access = 0;
    (*this).fd = -1;
    (*this).file_length = 0;
    (*this).start_offset = 0;
    (*this).flags = JFILE_CLONED;
}

// specs.c:289
#[export_name = "_ZN5jFILE13open_externalEPcS0_i"]
pub unsafe extern "C" fn jfile_open_external(this: *mut jFILE, filename: *mut i8, _mode: *mut i8, flags: i32) {
    let mut flags = flags;
    let mut skip_size = 0;
    let mut tmp_name = [0i8; 200];
    if !spec_prefix.is_null() && *filename != b'/' as i8 {
        __sprintf_chk(tmp_name.as_mut_ptr(), 1, 200, cs!("%s%s") as *const u8, spec_prefix, filename);
    } else { __strcpy_chk(tmp_name.as_mut_ptr(), filename, 200); }

    if flags & O_WRONLY != 0 {
        if flags & O_APPEND == 0 {
            skip_size = 1;
            let _errval = unlink(tmp_name.as_ptr());
        }
        flags -= O_WRONLY;
        flags |= O_CREAT | O_RDWR;
        (*this).fd = open(tmp_name.as_ptr(), flags, S_IRWXUGO);
    } else {
        (*this).fd = __open_2(tmp_name.as_ptr(), flags);
    }

    if (*this).fd >= 0 && skip_size == 0 {
        (*this).file_length = lseek((*this).fd, 0, SEEK_END);
        if flags & O_APPEND == 0 { lseek((*this).fd, 0, SEEK_SET); }
        else { (*this).current_offset = (*this).file_length; }
        (*this).start_offset = 0;
    } else {
        (*this).file_length = 0;
        (*this).start_offset = 0;
    }
}

// specs.c:355
#[export_name = "_Z15set_file_openerPFP5bFILEPcS1_E"]
pub unsafe extern "C" fn set_file_opener(open_fun: Option<unsafe extern "C" fn(*mut i8, *mut i8) -> *mut bFILE>) {
    open_file_fun = open_fun;
}

// specs.c:360
#[export_name = "_Z9open_filePcS_"]
pub unsafe extern "C" fn open_file(filename: *mut i8, mode: *mut i8) -> *mut bFILE {
    let ok = match verify_file_fun { None => true, Some(f) => f(filename, mode) != 0 };
    if ok {
        if let Some(f) = open_file_fun { f(filename, mode) }
        else { abuse_jfile_new(filename, mode) as *mut bFILE }
    } else { abuse_null_file_new() }
}

// specs.c:370
#[export_name = "_ZN5jFILE13open_internalEPcS0_i"]
pub unsafe extern "C" fn jfile_open_internal(this: *mut jFILE, filename: *mut i8, mode: *mut i8, _flags: i32) {
    let mut wr = 0;
    let mut s = mode;
    while *s != 0 {
        if toupper(*s as i32) == b'A' as i32 || toupper(*s as i32) == b'W' as i32 { wr = 1; }
        s = s.add(1);
    }
    if wr != 0 {
        (*this).fd = -1;
    } else {
        (*this).fd = spec_main_fd;
        if (*this).fd >= 0 {
            (*this).start_offset = 0;
            let se = spec_directory_find_name(abuse_spec_main_sd(), filename);
            if !se.is_null() {
                (*this).start_offset = (*se).offset as i32;
                (*this).current_offset = 0;
                (*this).file_length = (*se).size as i32;
                (*this).base.rbuf_start = 0;
                (*this).base.rbuf_end = 0;
            } else {
                close((*this).fd);
                (*this).fd = -1;
            }
        }
    }
}

// specs.c:398  jFILE::jFILE(char*,char*)
#[export_name = "_ZN5jFILEC2EPcS0_"]
pub unsafe extern "C" fn abuse_jfile_ctor(this: *mut jFILE, filename: *mut i8, access_string: *mut i8) {
    abuse_bfile_ctor(this as *mut bFILE);
    (*this).base.vptr = JFILE_VT.vptr();
    (*this).access = 0;
    (*this).flags = 0;
    let mut s = access_string;
    while *s != 0 {
        if toupper(*s as i32) == b'R' as i32 { (*this).access = O_RDONLY; }
        s = s.add(1);
    }
    s = access_string;
    while *s != 0 {
        if toupper(*s as i32) == b'W' as i32 {
            if (*this).access != 0 { (*this).access = O_RDWR; } else { (*this).access = O_WRONLY; }
        }
        s = s.add(1);
    }
    s = access_string;
    while *s != 0 {
        if toupper(*s as i32) == b'A' as i32 { (*this).access |= O_APPEND | O_WRONLY; }
        s = s.add(1);
    }
    (*this).start_offset = -1;
    (*this).file_length = -1;
    (*this).current_offset = 0;

    (*this).fd = -1;
    if search_order == SPEC_SEARCH_OUTSIDE_INSIDE {
        jfile_open_external(this, filename, access_string, (*this).access);
    }
    if (*this).fd < 0 {
        jfile_open_internal(this, filename, access_string, (*this).access);
    }
    if (*this).fd < 0 && search_order == SPEC_SEARCH_INSIDE_OUTSIDE {
        jfile_open_external(this, filename, access_string, (*this).access);
    }
    total_files_open = total_files_open.wrapping_add(1);
}

// specs.c:430  jFILE::~jFILE()
pub unsafe extern "C" fn abuse_jfile_dtor(this: *mut jFILE) {
    flush_writes(this as *mut bFILE);
    if (*this).fd >= 0 && ((*this).flags & JFILE_CLONED) == 0 {
        total_files_open = total_files_open.wrapping_sub(1);
        if (*this).fd != spec_main_fd { close((*this).fd); }
    }
}

// specs.c:440
#[no_mangle]
pub unsafe extern "C" fn abuse_jfile_unbuffered_tell(this: *mut jFILE) -> i32 { (*this).current_offset }

// specs.c:448
#[no_mangle]
pub unsafe extern "C" fn abuse_jfile_unbuffered_read(this: *mut jFILE, buf: *mut c_void, count: u32) -> i32 {
    let mut len: i32 = 0;
    let fd = (*this).fd;
    if fd == spec_main_fd {
        match fast_load_mode {
            0 => {
                if (*this).current_offset.wrapping_add((*this).start_offset) != spec_main_offset {
                    spec_main_offset = lseek(fd, (*this).start_offset.wrapping_add((*this).current_offset), SEEK_SET);
                }
                len = sys_read(fd, buf, count as usize);
            }
            1 => {
                if (*this).current_offset.wrapping_add((*this).start_offset) != spec_main_offset {
                    spec_main_offset = lseek(fd, (*this).start_offset.wrapping_add((*this).current_offset), SEEK_SET);
                }
                len = sys_read(fd, buf, count as usize);
                sys_write(fast_load_fd, &len as *const i32 as *const c_void, 4);
                sys_write(fast_load_fd, buf, count as usize);
            }
            2 => {
                sys_read(fast_load_fd, &mut len as *mut i32 as *mut c_void, 4);
                len = sys_read(fast_load_fd, buf, len as usize);
            }
            _ => {}
        }
        spec_main_offset = spec_main_offset.wrapping_add(len);
    } else {
        match fast_load_mode {
            0 => { len = sys_read(fd, buf, count as usize); }
            1 => {
                len = sys_read(fd, buf, count as usize);
                sys_write(fast_load_fd, &len as *const i32 as *const c_void, 4);
                sys_write(fast_load_fd, buf, count as usize);
            }
            2 => {
                sys_read(fast_load_fd, &mut len as *mut i32 as *mut c_void, 4);
                len = sys_read(fast_load_fd, buf, len as usize);
                if count != len as u32 {
                    printf(cs!("short read! %d:%d\n") as *const u8, (*this).current_offset, len);
                }
            }
            _ => {}
        }
    }
    (*this).current_offset = (*this).current_offset.wrapping_add(len);
    len
}

// specs.c:508
#[no_mangle]
pub unsafe extern "C" fn abuse_jfile_unbuffered_write(this: *mut jFILE, buf: *mut c_void, count: u32) -> i32 {
    let ret = sys_write((*this).fd, buf, count as usize);
    (*this).current_offset = (*this).current_offset.wrapping_add(ret);
    ret
}

// specs.c:515
#[no_mangle]
pub unsafe extern "C" fn abuse_jfile_unbuffered_seek(this: *mut jFILE, offset: i32, whence: i32) -> i32 {
    let mut ret: i32 = 0;
    if fast_load_mode == 2 {
        match whence {
            SEEK_SET => { (*this).current_offset = (*this).start_offset.wrapping_add(offset); }
            SEEK_END => {
                (*this).current_offset = (*this).start_offset.wrapping_add((*this).file_length).wrapping_sub(offset);
            }
            SEEK_CUR => { (*this).current_offset = (*this).current_offset.wrapping_add(offset); }
            _ => { ret = -1; }
        }
        let _ = ret;
        return (*this).current_offset;
    }
    match whence {
        SEEK_SET => { ret = lseek((*this).fd, (*this).start_offset.wrapping_add(offset), SEEK_SET); }
        SEEK_END => {
            ret = lseek((*this).fd, (*this).start_offset.wrapping_add((*this).file_length).wrapping_sub(offset), SEEK_SET);
        }
        SEEK_CUR => { ret = lseek((*this).fd, offset, SEEK_CUR); }
        _ => { ret = -1; }
    }
    if ret >= 0 {
        (*this).current_offset = ret.wrapping_sub((*this).start_offset);
        if spec_main_fd == (*this).fd { spec_main_offset = ret; }
        ret
    } else { -1 }
}

// specs.c:565
#[export_name = "_ZN5bFILE9read_byteEv"]
pub unsafe extern "C" fn bfile_read_byte(this: *mut bFILE) -> u8 {
    let mut x: u8 = 0;
    bfile_read(this, &mut x as *mut u8 as *mut c_void, 1);
    x
}
// specs.c:571
#[export_name = "_ZN5bFILE10read_shortEv"]
pub unsafe extern "C" fn bfile_read_short(this: *mut bFILE) -> u16 {
    let mut x: u16 = 0;
    bfile_read(this, &mut x as *mut u16 as *mut c_void, 2);
    x
}
// specs.c:578
#[export_name = "_ZN5bFILE9read_longEv"]
pub unsafe extern "C" fn bfile_read_long(this: *mut bFILE) -> u32 {
    let mut x: u32 = 0;
    bfile_read(this, &mut x as *mut u32 as *mut c_void, 4);
    x
}
// specs.c:585
#[export_name = "_ZN5bFILE10write_byteEh"]
pub unsafe extern "C" fn bfile_write_byte(this: *mut bFILE, x: u8) {
    let mut x = x;
    bfile_write(this, &mut x as *mut u8 as *mut c_void, 1);
}
// specs.c:590
#[export_name = "_ZN5bFILE11write_shortEt"]
pub unsafe extern "C" fn bfile_write_short(this: *mut bFILE, x: u16) {
    let mut x = x;
    bfile_write(this, &mut x as *mut u16 as *mut c_void, 2);
}
// specs.c:597
#[export_name = "_ZN5bFILE10write_longEm"]
pub unsafe extern "C" fn bfile_write_long(this: *mut bFILE, x: u32) {
    let mut x = x;
    bfile_write(this, &mut x as *mut u32 as *mut c_void, 4);
}

/// x87 fistp truncation semantics: out of range / NaN gives the "integer indefinite" value.
fn x87_to_long(v: f64) -> i32 {
    if v.is_nan() || v >= 2147483648.0 || v <= -2147483649.0 { i32::MIN } else { v as i32 }
}

// specs.c:603
#[export_name = "_ZN5bFILE12write_doubleEd"]
pub unsafe extern "C" fn bfile_write_double(this: *mut bFILE, x: f64) {
    let mut a: f64 = 0.0;
    let frac = modf(x, &mut a);
    bfile_write_long(this, x87_to_long(frac * -2147483648.0) as u32);
    bfile_write_long(this, x87_to_long(a) as u32);
}

// specs.c:610
#[export_name = "_ZN5bFILE11read_doubleEv"]
pub unsafe extern "C" fn bfile_read_double(this: *mut bFILE) -> f64 {
    let a = bfile_read_long(this) as i32;
    let b = bfile_read_long(this) as i32;
    (b as f64) + (a as f64) * -4.656612873077393e-10
}

// specs.c:618
#[export_name = "_ZN14spec_directoryD2Ev"]
pub unsafe extern "C" fn abuse_spec_directory_dtor(this: *mut spec_directory) {
    if (*this).total != 0 {
        jfree((*this).data);
        jfree((*this).entries as *mut c_void);
    }
}

// specs.c:626
#[export_name = "_ZN10spec_entry5printEv"]
pub unsafe extern "C" fn spec_entry_print(this: *mut spec_entry) {
    printf(cs!("%15s%25s%8ld%8ld\n") as *const u8, spec_types[(*this).type_ as usize], (*this).name, (*this).size, (*this).offset);
}

// specs.c:631
#[export_name = "_ZN14spec_directory12calc_offsetsEv"]
pub unsafe extern "C" fn spec_directory_calc_offsets(this: *mut spec_directory) {
    let mut o: i32 = (SPEC_SIG_SIZE as i32) + 2;
    if (*this).total != 0 {
        let mut e = (*this).entries;
        let mut i = 0;
        while i < (*this).total {
            o = o.wrapping_add((1 + 1 + strlen((**e).name) as i32 + 1 + 1 + 8) as i32);
            i += 1;
            e = e.add(1);
        }
        e = (*this).entries;
        i = 0;
        while i < (*this).total {
            (**e).offset = o as u32;
            o = o.wrapping_add((**e).size as i32);
            i += 1;
            e = e.add(1);
        }
    }
}

// specs.c:649
#[export_name = "_ZN14spec_directory4findEPci"]
pub unsafe extern "C" fn spec_directory_find_name_type(this: *mut spec_directory, name: *mut i8, type_: i32) -> *mut spec_entry {
    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if strcmp((**e).name, name) == 0 && (**e).type_ as i32 == type_ { return *e; }
        i += 1;
        e = e.add(1);
    }
    null_mut()
}

// specs.c:658
#[export_name = "_ZN14spec_directory4findEPc"]
pub unsafe extern "C" fn spec_directory_find_name(this: *mut spec_directory, name: *mut i8) -> *mut spec_entry {
    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if strcmp((**e).name, name) == 0 { return *e; }
        i += 1;
        e = e.add(1);
    }
    null_mut()
}

// specs.c:667
#[export_name = "_ZN14spec_directory11find_numberEPc"]
pub unsafe extern "C" fn spec_directory_find_number_name(this: *mut spec_directory, name: *mut i8) -> i32 {
    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if strcmp((**e).name, name) == 0 { return i; }
        i += 1;
        e = e.add(1);
    }
    -1
}

// specs.c:676
#[export_name = "_ZN14spec_directory4findEi"]
pub unsafe extern "C" fn spec_directory_find_type(this: *mut spec_directory, type_: i32) -> *mut spec_entry {
    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if (**e).type_ as i32 == type_ { return *e; }
        i += 1;
        e = e.add(1);
    }
    null_mut()
}

// specs.c:685
#[export_name = "_ZN14spec_directory10type_totalEi"]
pub unsafe extern "C" fn spec_directory_type_total(this: *mut spec_directory, type_: i32) -> i32 {
    let mut x = 0;
    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if (**e).type_ as i32 == type_ { x += 1; }
        i += 1;
        e = e.add(1);
    }
    x
}

// specs.c:694
#[export_name = "_ZN14spec_directory11find_numberEi"]
pub unsafe extern "C" fn spec_directory_find_number_type(this: *mut spec_directory, type_: i32) -> i32 {
    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if (**e).type_ as i32 == type_ { return i; }
        i += 1;
        e = e.add(1);
    }
    -1
}

// specs.c:703
#[export_name = "_ZN14spec_directory5printEv"]
pub unsafe extern "C" fn spec_directory_print(this: *mut spec_directory) {
    puts(cs!("[   Entry type   ][   Entry name   ][  Size  ][ Offset ]") as *const u8);
    let mut se = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        spec_entry_print(*se);
        i += 1;
        se = se.add(1);
    }
}

// specs.c:714
#[export_name = "_ZN14spec_directory7startupEP5bFILE"]
pub unsafe extern "C" fn spec_directory_startup(this: *mut spec_directory, fp: *mut bFILE) {
    let mut buf = [0i8; 256];
    bfile_read(fp, buf.as_mut_ptr() as *mut c_void, 8);
    buf[9] = 0;
    (*this).size = 0;
    if strcmp(buf.as_ptr(), cs!("SPEC1.0") as *const i8) == 0 {
        (*this).total = bfile_read_short(fp) as i32;
        (*this).entries = jmalloc(
            (core::mem::size_of::<*mut spec_entry>() as i32).wrapping_mul((*this).total),
            cs!("spec_directory::entries") as *const u8,
        ) as *mut *mut spec_entry;
        let start = bfile_tell(fp);

        let mut i = 0;
        while i < (*this).total {
            bfile_read(fp, buf.as_mut_ptr() as *mut c_void, 2);
            let mut entry_size: i32 = (core::mem::size_of::<spec_entry>() as i32).wrapping_add(buf[1] as u8 as i32);
            entry_size = entry_size.wrapping_add(3) & !3;
            bfile_read(fp, buf.as_mut_ptr() as *mut c_void, buf[1] as u8 as u32);
            bfile_read(fp, buf.as_mut_ptr() as *mut c_void, 9);
            (*this).size = (*this).size.wrapping_add(entry_size);
            i += 1;
        }
        (*this).data = jmalloc((*this).size, cs!("spec_directory::data") as *const u8);
        let mut dp = (*this).data as *mut u8;
        bfile_seek(fp, start, SEEK_SET);
        i = 0;
        while i < (*this).total {
            let se = dp as *mut spec_entry;
            *(*this).entries.offset(i as isize) = se;

            let mut len: u8 = 0;
            let mut flags: u8 = 0;
            let mut type_: u8 = 0;
            bfile_read(fp, &mut type_ as *mut u8 as *mut c_void, 1);
            bfile_read(fp, &mut len as *mut u8 as *mut c_void, 1);
            (*se).type_ = type_;
            (*se).name = dp.add(core::mem::size_of::<spec_entry>()) as *mut i8;
            bfile_read(fp, (*se).name as *mut c_void, len as u32);
            bfile_read(fp, &mut flags as *mut u8 as *mut c_void, 1);

            (*se).size = bfile_read_long(fp);
            (*se).offset = bfile_read_long(fp);
            dp = dp.offset((((core::mem::size_of::<spec_entry>() + len as usize) + 3) & !3usize) as isize);
            i += 1;
        }
    } else {
        (*this).total = 0;
        (*this).data = null_mut();
        (*this).entries = null_mut();
    }
}

// specs.c:776
#[export_name = "_ZN14spec_directoryC2EP5bFILE"]
pub unsafe extern "C" fn abuse_spec_directory_ctor_bfile(this: *mut spec_directory, fp: *mut bFILE) {
    spec_directory_startup(this, fp);
}

// specs.c:779
#[export_name = "_ZN14spec_directoryC2EP8_IO_FILE"]
pub unsafe extern "C" fn abuse_spec_directory_ctor_file(this: *mut spec_directory, fp: *mut c_void) {
    let mut jfp = [0u32; 32];
    let p = jfp.as_mut_ptr() as *mut c_void;
    abuse_jfile_ctor_inplace(p, fp);
    spec_directory_startup(this, p as *mut bFILE);
    abuse_jfile_dtor_inplace(p);
}

// specs.c:785
#[export_name = "_ZN14spec_directoryC2Ev"]
pub unsafe extern "C" fn abuse_spec_directory_ctor(this: *mut spec_directory) {
    (*this).size = 0;
    (*this).total = 0;
    (*this).data = null_mut();
    (*this).entries = null_mut();
}

// specs.c:815
#[export_name = "_Z12write_stringP5bFILEPc"]
pub unsafe extern "C" fn write_string(fp: *mut bFILE, st: *mut i8) -> i32 {
    let mut length: u8 = (strlen(st) as u32).wrapping_add(1) as u8;
    if bfile_write(fp, &mut length as *mut u8 as *mut c_void, 1) != 1 { return 0; }
    if bfile_write(fp, st as *mut c_void, length as u32) != length as i32 { return 0; }
    1
}

// specs.c:823
#[export_name = "_ZN14spec_directory17data_start_offsetEv"]
pub unsafe extern "C" fn spec_directory_data_start_offset(this: *mut spec_directory) -> i32 {
    let mut i = 0;
    while i < (*this).total {
        return (**(*this).entries.offset(i as isize)).offset as i32;
    }
    (SPEC_SIG_SIZE as i32) + 2
}

// specs.c:833
#[export_name = "_ZN14spec_directory15data_end_offsetEv"]
pub unsafe extern "C" fn spec_directory_data_end_offset(this: *mut spec_directory) -> i32 {
    let e = (*this).entries;
    let mut i = (*this).total - 1;
    while i >= 0 {
        return ((**e).offset as i32).wrapping_add((**e).size as i32);
    }
    (SPEC_SIG_SIZE as i32) + 2
}

// specs.c:842
#[export_name = "_ZN14spec_directory5writeEP5bFILE"]
pub unsafe extern "C" fn spec_directory_write_bfile(this: *mut spec_directory, fp: *mut bFILE) -> i32 {
    let mut sig = [0i8; SPEC_SIG_SIZE];
    let mut flags: u8;
    strcpy(sig.as_mut_ptr(), cs!("SPEC1.0") as *const i8);

    if bfile_write(fp, sig.as_mut_ptr() as *mut c_void, SPEC_SIG_SIZE as u32) != SPEC_SIG_SIZE as i32 { return 0; }
    bfile_write_short(fp, (*this).total as u16);

    let mut e = (*this).entries;
    let mut i = 0;
    while i < (*this).total {
        if bfile_write(fp, &mut (**e).type_ as *mut u8 as *mut c_void, 1) != 1 { return 0; }
        if write_string(fp, (**e).name) == 0 { return 0; }
        flags = 0;
        if bfile_write(fp, &mut flags as *mut u8 as *mut c_void, 1) != 1 { return 0; }

        let mut data_size: u32 = (**e).size;
        if bfile_write(fp, &mut data_size as *mut u32 as *mut c_void, 4) != 4 { return 0; }
        let mut offset: u32 = (**e).offset;
        if bfile_write(fp, &mut offset as *mut u32 as *mut c_void, 4) != 4 { return 0; }
        i += 1;
        e = e.add(1);
    }
    1
}

// specs.c:870
#[export_name = "_ZN14spec_directory5writeEPc"]
pub unsafe extern "C" fn spec_directory_write_name(this: *mut spec_directory, filename: *mut i8) -> *mut jFILE {
    let fp = abuse_jfile_new(filename, cs!("wb"));
    if abuse_bfile_open_failure(fp as *mut bFILE) != 0 { abuse_bfile_delete(fp as *mut bFILE); return null_mut(); }
    if spec_directory_write_bfile(this, fp as *mut bFILE) == 0 {
        abuse_bfile_delete(fp as *mut bFILE);
        null_mut()
    } else { fp }
}

// specs.c:882
#[export_name = "_Z10read_shortP8_IO_FILE"]
pub unsafe extern "C" fn read_short_file(fp: *mut c_void) -> u16 {
    let mut x: u16 = 0;
    fread(&mut x as *mut u16 as *mut c_void, 1, 2, fp);
    x
}
// specs.c:889
#[export_name = "_Z9read_longP8_IO_FILE"]
pub unsafe extern "C" fn read_long_file(fp: *mut c_void) -> u32 {
    let mut x: u32 = 0;
    fread(&mut x as *mut u32 as *mut c_void, 1, 4, fp);
    x
}
// specs.c:895
#[export_name = "_Z11write_shortP8_IO_FILEt"]
pub unsafe extern "C" fn write_short_file(fp: *mut c_void, x: u16) {
    let x = x;
    fwrite(&x as *const u16 as *const c_void, 1, 2, fp);
}
// specs.c:901
#[export_name = "_Z10write_longP8_IO_FILEm"]
pub unsafe extern "C" fn write_long_file(fp: *mut c_void, x: u32) {
    let x = x;
    fwrite(&x as *const u32 as *const c_void, 1, 4, fp);
}
// specs.c:907
#[export_name = "_Z9read_byteP8_IO_FILE"]
pub unsafe extern "C" fn read_byte_file(fp: *mut c_void) -> u8 { (fgetc(fp) & 0xff) as u8 }
// specs.c:908
#[export_name = "_Z10write_byteP8_IO_FILEh"]
pub unsafe extern "C" fn write_byte_file(fp: *mut c_void, x: u8) { fputc(x as i32, fp); }

// specs.c:910  (returns unsigned short, truncating the byte-swapped long)
#[export_name = "_Z15read_other_longP8_IO_FILE"]
pub unsafe extern "C" fn read_other_long(fp: *mut c_void) -> u16 {
    let mut x: u32 = 0;
    fread(&mut x as *mut u32 as *mut c_void, 1, 4, fp);
    long_swap(x) as u16
}
// specs.c:917
#[export_name = "_Z16read_other_shortP8_IO_FILE"]
pub unsafe extern "C" fn read_other_short(fp: *mut c_void) -> u32 {
    let mut x: u16 = 0;
    fread(&mut x as *mut u16 as *mut c_void, 1, 2, fp);
    ((x as u32) << 8) | ((x as u32) >> 8)   // short_swap(x) is computed in int and not truncated
}
// specs.c:925
#[export_name = "_Z17write_other_shortP8_IO_FILEt"]
pub unsafe extern "C" fn write_other_short(fp: *mut c_void, x: u16) {
    let x = short_swap(x);
    fwrite(&x as *const u16 as *const c_void, 1, 2, fp);
}
// specs.c:931
#[export_name = "_Z16write_other_longP8_IO_FILEm"]
pub unsafe extern "C" fn write_other_long(fp: *mut c_void, x: u32) {
    let x = long_swap(x);
    fwrite(&x as *const u32 as *const c_void, 1, 4, fp);
}
#[inline(always)]
fn short_swap(x: u16) -> u16 { (x << 8) | (x >> 8) }
#[inline(always)]
fn long_swap(x: u32) -> u32 { x.swap_bytes() }

// specs.c:938
#[export_name = "_ZN14spec_directory6removeEP10spec_entry"]
pub unsafe extern "C" fn spec_directory_remove(this: *mut spec_directory, e: *mut spec_entry) {
    let mut i: i32 = 0;
    while i < (*this).total && *(*this).entries.offset(i as isize) != e { i += 1; }

    if *(*this).entries.offset(i as isize) == e {
        if !(*e).name.is_null() { jfree((*e).name as *mut c_void); }
        operator_delete(e as *mut c_void);
        (*this).total -= 1;
        while i < (*this).total {
            *(*this).entries.offset(i as isize) = *(*this).entries.offset((i + 1) as isize);
            i += 1;
        }
        (*this).entries = jrealloc(
            (*this).entries as *mut c_void,
            (core::mem::size_of::<*mut spec_entry>() as i32).wrapping_mul((*this).total),
            cs!("spec_directory::entries") as *const u8,
        ) as *mut *mut spec_entry;
    } else {
        printf(cs!("Spec_directory::remove bad entry pointer\n") as *const u8);
    }
}

// specs.c:957
#[export_name = "_ZN14spec_directory11add_by_handEP10spec_entry"]
pub unsafe extern "C" fn spec_directory_add_by_hand(this: *mut spec_directory, e: *mut spec_entry) {
    (*this).total += 1;
    (*this).entries = jrealloc(
        (*this).entries as *mut c_void,
        (core::mem::size_of::<*mut spec_entry>() as i32).wrapping_mul((*this).total),
        cs!("spec_directory::entries") as *const u8,
    ) as *mut *mut spec_entry;
    *(*this).entries.offset(((*this).total - 1) as isize) = e;
}

// specs.c:964
#[export_name = "_ZN14spec_directory14delete_entriesEv"]
pub unsafe extern "C" fn spec_directory_delete_entries(this: *mut spec_directory) {
    let mut i = 0;
    while i < (*this).total {
        let e = *(*this).entries.offset(i as isize);
        if !e.is_null() {
            if !(*e).name.is_null() { jfree((*e).name as *mut c_void); }
            operator_delete(e as *mut c_void);
        }
        i += 1;
    }
    if (*this).total != 0 { jfree((*this).entries as *mut c_void); }
}

// specs.c:975
#[export_name = "_Z12note_open_fdiPc"]
pub unsafe extern "C" fn note_open_fd(_fd: i32, _str: *mut i8) { total_files_open = total_files_open.wrapping_add(1); }
// specs.c:980
#[export_name = "_Z13note_close_fdi"]
pub unsafe extern "C" fn note_close_fd(_fd: i32) { total_files_open = total_files_open.wrapping_sub(1); }
// specs.c:985
#[export_name = "_Z13list_open_fdsv"]
pub unsafe extern "C" fn list_open_fds() {
    printf(cs!("Total open dos fds=%d\n") as *const u8, total_files_open);
}

#[export_name = "_ZN5bFILEC1Ev"]
pub unsafe extern "C" fn bfile_ctor_c1(this: *mut bFILE) {
    abuse_bfile_ctor(this)
}

#[export_name = "_ZN5bFILED1Ev"]
pub unsafe extern "C" fn bfile_dtor_d1(this: *mut bFILE) {
    abuse_bfile_dtor(this)
}

#[export_name = "_ZN5jFILEC1EP8_IO_FILE"]
pub unsafe extern "C" fn jfile_ctor_file_c1(this: *mut jFILE, _file_pointer: *mut c_void) {
    abuse_jfile_ctor_file(this, _file_pointer)
}

#[export_name = "_ZN5jFILEC1EPcS0_"]
pub unsafe extern "C" fn jfile_ctor_c1(this: *mut jFILE, filename: *mut i8, access_string: *mut i8) {
    abuse_jfile_ctor(this, filename, access_string)
}

#[export_name = "_ZN14spec_directoryC1EP5bFILE"]
pub unsafe extern "C" fn sd_ctor_bfile_c1(this: *mut spec_directory, fp: *mut bFILE) {
    abuse_spec_directory_ctor_bfile(this, fp)
}

#[export_name = "_ZN14spec_directoryC1EP8_IO_FILE"]
pub unsafe extern "C" fn sd_ctor_file_c1(this: *mut spec_directory, fp: *mut c_void) {
    abuse_spec_directory_ctor_file(this, fp)
}

#[export_name = "_ZN14spec_directoryC1Ev"]
pub unsafe extern "C" fn sd_ctor_c1(this: *mut spec_directory) {
    abuse_spec_directory_ctor(this)
}

#[export_name = "_ZN14spec_directoryD1Ev"]
pub unsafe extern "C" fn sd_dtor_d1(this: *mut spec_directory) {
    abuse_spec_directory_dtor(this)
}

// ---- vtables and the C++ file objects of shim/specs.cc (PLAN 4.5b F6a). The slots follow the declaration
// order in specs.hpp: bFILE's unbuffered_read, unbuffered_write, unbuffered_tell, unbuffered_seek,
// allow_read_buffering, allow_write_buffering, open_failure, file_size, then ~bFILE (D1, D0).
// No typeinfo (-fno-rtti).
#[repr(C)]
pub struct FileVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub unbuffered_read: unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32,
    pub unbuffered_write: unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32,
    pub unbuffered_tell: unsafe extern "C" fn(*mut c_void) -> i32,
    pub unbuffered_seek: unsafe extern "C" fn(*mut c_void, i32, i32) -> i32,
    pub allow_read_buffering: unsafe extern "C" fn(*mut c_void) -> i32,
    pub allow_write_buffering: unsafe extern "C" fn(*mut c_void) -> i32,
    pub open_failure: unsafe extern "C" fn(*mut c_void) -> i32,
    pub file_size: unsafe extern "C" fn(*mut c_void) -> i32,
    pub d1: unsafe extern "C" fn(*mut c_void),
    pub d0: unsafe extern "C" fn(*mut c_void),
}
unsafe impl Sync for FileVt {}
impl FileVt {
    pub fn vptr(&'static self) -> *const c_void {
        (self as *const FileVt as *const u8).wrapping_add(8) as *const c_void
    }
}

extern "C" {
    #[link_name = "_Znwj"]
    fn op_new_specs(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn op_delete_specs(p: *mut c_void);
    #[link_name = "abort"]
    fn abort_specs() -> !;
}

// bFILE's pure virtuals: never reached, since every bFILE is a jFILE or a null_file.
unsafe extern "C" fn bfile_pure_rw(_this: *mut c_void, _buf: *mut c_void, _count: u32) -> i32 { abort_specs() }
unsafe extern "C" fn bfile_pure_tell(_this: *mut c_void) -> i32 { abort_specs() }
unsafe extern "C" fn bfile_pure_seek(_this: *mut c_void, _offset: i32, _whence: i32) -> i32 { abort_specs() }
unsafe extern "C" fn bfile_pure_open_failure(_this: *mut c_void) -> i32 { abort_specs() }
unsafe extern "C" fn bfile_pure_file_size(_this: *mut c_void) -> i32 { abort_specs() }
pub(crate) unsafe extern "C" fn bfile_allow_read(this: *mut c_void) -> i32 { abuse_bfile_allow_read_buffering_impl(this as *mut bFILE) }
pub(crate) unsafe extern "C" fn bfile_allow_write(this: *mut c_void) -> i32 { abuse_bfile_allow_write_buffering_impl(this as *mut bFILE) }
unsafe extern "C" fn bfile_d1(this: *mut c_void) { abuse_bfile_dtor(this as *mut bFILE) }
unsafe extern "C" fn bfile_d0(this: *mut c_void) { abuse_bfile_dtor(this as *mut bFILE); op_delete_specs(this) }

#[export_name = "_ZTV5bFILE"]
pub static BFILE_VT: FileVt = FileVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    unbuffered_read: bfile_pure_rw,
    unbuffered_write: bfile_pure_rw,
    unbuffered_tell: bfile_pure_tell,
    unbuffered_seek: bfile_pure_seek,
    allow_read_buffering: bfile_allow_read,
    allow_write_buffering: bfile_allow_write,
    open_failure: bfile_pure_open_failure,
    file_size: bfile_pure_file_size,
    d1: bfile_d1,
    d0: bfile_d0,
};

#[export_name = "_ZN5bFILED0Ev"]
pub unsafe extern "C" fn bfile_dtor_d0_export(this: *mut bFILE) { bfile_d0(this as *mut c_void) }

// jFILE (specs.hpp:109-135): its own overrides; ~jFILE is abuse_jfile_dtor, then ~bFILE.
unsafe extern "C" fn jfile_unbuffered_read(this: *mut c_void, buf: *mut c_void, count: u32) -> i32 {
    abuse_jfile_unbuffered_read(this as *mut jFILE, buf, count)
}
unsafe extern "C" fn jfile_unbuffered_write(this: *mut c_void, buf: *mut c_void, count: u32) -> i32 {
    abuse_jfile_unbuffered_write(this as *mut jFILE, buf, count)
}
unsafe extern "C" fn jfile_unbuffered_tell(this: *mut c_void) -> i32 {
    abuse_jfile_unbuffered_tell(this as *mut jFILE)
}
unsafe extern "C" fn jfile_unbuffered_seek(this: *mut c_void, offset: i32, whence: i32) -> i32 {
    abuse_jfile_unbuffered_seek(this as *mut jFILE, offset, whence)
}
unsafe extern "C" fn jfile_open_failure(this: *mut c_void) -> i32 { ((*(this as *mut jFILE)).fd < 0) as i32 }
unsafe extern "C" fn jfile_file_size(this: *mut c_void) -> i32 { (*(this as *mut jFILE)).file_length }
unsafe extern "C" fn jfile_d1(this: *mut c_void) {
    abuse_jfile_dtor(this as *mut jFILE);
    abuse_bfile_dtor(this as *mut bFILE);
}
unsafe extern "C" fn jfile_d0(this: *mut c_void) {
    jfile_d1(this);
    op_delete_specs(this);
}
#[export_name = "_ZTV5jFILE"]
pub static JFILE_VT: FileVt = FileVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    unbuffered_read: jfile_unbuffered_read,
    unbuffered_write: jfile_unbuffered_write,
    unbuffered_tell: jfile_unbuffered_tell,
    unbuffered_seek: jfile_unbuffered_seek,
    allow_read_buffering: bfile_allow_read,
    allow_write_buffering: bfile_allow_write,
    open_failure: jfile_open_failure,
    file_size: jfile_file_size,
    d1: jfile_d1,
    d0: jfile_d0,
};

#[export_name = "_ZN5jFILED2Ev"]
pub unsafe extern "C" fn jfile_dtor_d2(this: *mut jFILE) { jfile_d1(this as *mut c_void) }
#[export_name = "_ZN5jFILED1Ev"]
pub unsafe extern "C" fn jfile_dtor_d1(this: *mut jFILE) { jfile_d1(this as *mut c_void) }
#[export_name = "_ZN5jFILED0Ev"]
pub unsafe extern "C" fn jfile_dtor_d0(this: *mut jFILE) { jfile_d0(this as *mut c_void) }

// null_file (shim/specs.cc): a bFILE whose unbuffered calls do nothing. `new null_file` is op new, then the
// bFILE constructor, then the null_file vptr.
unsafe extern "C" fn null_open_failure(_this: *mut c_void) -> i32 { 1 }
unsafe extern "C" fn null_zero_rw(_this: *mut c_void, _buf: *mut c_void, _count: u32) -> i32 { 0 }
unsafe extern "C" fn null_zero_tell(_this: *mut c_void) -> i32 { 0 }
unsafe extern "C" fn null_zero_seek(_this: *mut c_void, _offset: i32, _whence: i32) -> i32 { 0 }
unsafe extern "C" fn null_file_size(_this: *mut c_void) -> i32 { 0 }
#[export_name = "_ZTV9null_file"]
pub static NULL_FILE_VT: FileVt = FileVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    unbuffered_read: null_zero_rw,
    unbuffered_write: null_zero_rw,
    unbuffered_tell: null_zero_tell,
    unbuffered_seek: null_zero_seek,
    allow_read_buffering: bfile_allow_read,
    allow_write_buffering: bfile_allow_write,
    open_failure: null_open_failure,
    file_size: null_file_size,
    d1: bfile_d1,
    d0: bfile_d0,
};

/// shim/specs.cc: `bFILE *abuse_null_file_new() { return new null_file; }`
#[no_mangle]
pub unsafe extern "C" fn abuse_null_file_new() -> *mut bFILE {
    let p = op_new_specs(core::mem::size_of::<bFILE>() as u32) as *mut bFILE;
    abuse_bfile_ctor(p);
    (*p).vptr = NULL_FILE_VT.vptr();
    p
}

// The two C++ file-scope objects (`static jFILE spec_main_jfile((FILE*)0); static spec_directory spec_main_sd;`)
// are Rust statics built by static_init (called first in game_main), in the same order.
#[no_mangle]
pub static mut spec_main_jfile_obj: jFILE = unsafe { core::mem::zeroed() };
#[no_mangle]
pub static mut spec_main_sd_obj: spec_directory = unsafe { core::mem::zeroed() };

pub unsafe fn static_init() {
    abuse_jfile_ctor_file(&raw mut spec_main_jfile_obj, null_mut());
    abuse_spec_directory_ctor(&raw mut spec_main_sd_obj);
}

#[no_mangle]
pub unsafe extern "C" fn abuse_spec_main_jfile() -> *mut jFILE { &raw mut spec_main_jfile_obj }
#[no_mangle]
pub unsafe extern "C" fn abuse_spec_main_sd() -> *mut spec_directory { &raw mut spec_main_sd_obj }

// Non-virtual-call names of jFILE's virtuals (C++ code calls them qualified, e.g. hl_selftest_*.c).
#[export_name = "_ZN5jFILE15unbuffered_readEPvj"]
pub unsafe extern "C" fn jfile_unbuffered_read_named(this: *mut jFILE, buf: *mut c_void, count: u32) -> i32 { jfile_unbuffered_read(this as *mut c_void, buf, count) }
#[export_name = "_ZN5jFILE16unbuffered_writeEPvj"]
pub unsafe extern "C" fn jfile_unbuffered_write_named(this: *mut jFILE, buf: *mut c_void, count: u32) -> i32 { jfile_unbuffered_write(this as *mut c_void, buf, count) }
#[export_name = "_ZN5jFILE15unbuffered_seekEli"]
pub unsafe extern "C" fn jfile_unbuffered_seek_named(this: *mut jFILE, offset: i32, whence: i32) -> i32 { jfile_unbuffered_seek(this as *mut c_void, offset, whence) }
#[export_name = "_ZN5jFILE15unbuffered_tellEv"]
pub unsafe extern "C" fn jfile_unbuffered_tell_named(this: *mut jFILE) -> i32 { jfile_unbuffered_tell(this as *mut c_void) }
#[export_name = "_ZN5jFILE12open_failureEv"]
pub unsafe extern "C" fn jfile_open_failure_named(this: *mut jFILE) -> i32 { jfile_open_failure(this as *mut c_void) }
#[export_name = "_ZN5jFILE9file_sizeEv"]
pub unsafe extern "C" fn jfile_file_size_named(this: *mut jFILE) -> i32 { jfile_file_size(this as *mut c_void) }

// ---- bFILE and jFILE virtuals and constructions (formerly shim/common/tramp_specs.cc and trampolines.cc).
// bFILE vtable slots: 0 unbuffered_read, 1 unbuffered_write, 2 unbuffered_tell, 3 unbuffered_seek,
// 4 allow_read_buffering, 5 allow_write_buffering, 6 open_failure, 7 file_size, 8 D1, 9 D0 (deleting).
extern "C" {
    #[link_name = "_ZN5jFILEC1EPcS0_"]
    fn jfile_ctor_names(this: *mut c_void, filename: *mut i8, mode: *mut i8);
    #[link_name = "_ZN5jFILEC1EP8_IO_FILE"]
    fn jfile_ctor_fp(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN5jFILED1Ev"]
    fn jfile_dtor_d1_link(this: *mut c_void);
}
pub(crate) unsafe fn abuse_bfile_unbuffered_read(f: *mut bFILE, buf: *mut c_void, count: u32) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32>(f as *mut c_void, 0)(f as *mut c_void, buf, count)
}
pub(crate) unsafe fn abuse_bfile_unbuffered_write(f: *mut bFILE, buf: *mut c_void, count: u32) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, u32) -> i32>(f as *mut c_void, 1)(f as *mut c_void, buf, count)
}
pub(crate) unsafe fn abuse_bfile_unbuffered_tell(f: *mut bFILE) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 2)(f as *mut c_void)
}
pub(crate) unsafe fn abuse_bfile_unbuffered_seek(f: *mut bFILE, offset: i32, whence: i32) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, i32) -> i32>(f as *mut c_void, 3)(f as *mut c_void, offset, whence)
}
pub(crate) unsafe fn abuse_bfile_allow_read_buffering(f: *mut bFILE) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 4)(f as *mut c_void)
}
pub(crate) unsafe fn abuse_bfile_allow_write_buffering(f: *mut bFILE) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 5)(f as *mut c_void)
}
pub(crate) unsafe fn abuse_bfile_open_failure(f: *mut bFILE) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 6)(f as *mut c_void)
}
pub(crate) unsafe fn abuse_bfile_file_size(f: *mut bFILE) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 7)(f as *mut c_void)
}
/// `delete f` on a bFILE: the deleting destructor (slot 9); null is a no-op.
pub(crate) unsafe fn abuse_bfile_delete(f: *mut bFILE) {
    if !f.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(f as *mut c_void, 9)(f as *mut c_void) }
}
/// `new jFILE(filename, mode)`.
pub(crate) unsafe fn abuse_jfile_new(filename: *mut i8, mode: *mut i8) -> *mut jFILE {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<jFILE>() as u32);
    jfile_ctor_names(p, filename, mode);
    p as *mut jFILE
}
/// `new(mem) jFILE(fp)`.
pub(crate) unsafe fn abuse_jfile_ctor_inplace(mem: *mut c_void, fp: *mut c_void) {
    jfile_ctor_fp(mem, fp)
}
/// `((jFILE *)mem)->~jFILE()`: the complete-object destructor called directly.
pub(crate) unsafe fn abuse_jfile_dtor_inplace(mem: *mut c_void) {
    jfile_dtor_d1_link(mem)
}
