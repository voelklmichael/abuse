//! abuse/src/cache.c -- literal port of the resource cache: crc_manager, crced_file, cache_list (cash),
//! the compiled-lisp cache file and the profile/preload logic. Build flags: NO_CHECK (CHECK/CONDITION are
//! no-ops), HAVE_ATEXIT (exit_proc is atexit), HEADLESS (ABUSE_TMP_PATH honoured), no SCADALISP
//! (can_cache_lisp() is 1). Ctors/dtors of crced_file, crc_manager and cache_list, and the globals crc_man
//! and cash, are in shim/cache.cc; new/delete and virtual calls go through shim/common/tramp_cache.cc.
//! Integer rules: `long` is i32; `ushort` parameters are u16. C++ bugs are preserved (see the reports).
#![allow(non_upper_case_globals, clippy::missing_safety_doc)]
use crate::types::bfile::bFILE;
use crate::types::cache::{cache_item, cache_list, crc_manager, crced_file};
use crate::types::character_type::character_type;
use crate::types::cons_cell::cons_cell;
use crate::types::level::{level, level_go};
use crate::types::specache::spec_directory_cache;
use crate::types::specs::spec_directory;
use crate::types::spec_entry::spec_entry;
use core::ffi::c_void;
use core::ptr::null_mut;
use core::mem::size_of;

// specs.hpp
const SPEC_PALETTE: i32 = 2;
const SPEC_IMAGE: i32 = 4;
const SPEC_FORETILE: i32 = 5;
const SPEC_BACKTILE: i32 = 6;
const SPEC_CHARACTER: i32 = 7;
const SPEC_EXTERN_SFX: i32 = 11;
const SPEC_CHARACTER2: i32 = 21;
const SPEC_PARTICLE: i32 = 22;
const SPEC_EXTERNAL_LCACHE: i32 = 23;
// chars.hpp (enum CFLAG_*, enum OFUN_*)
const CFLAG_CACHED_IN: i32 = 8;
const CFLAG_NEED_CACHE_IN: i32 = 9;
const OFUN_GET_CACHE_LIST: usize = 9;
// jmalloc.hpp, lisp.hpp
const ALLOC_SPACE_CACHE: i32 = 1;
const PERM_SPACE: i32 = 0;
const L_CONS_CELL: i32 = 1;
// lcache.hpp: can_cache_lisp() is 1 in this build
const CAN_CACHE_LISP: bool = true;

// fcntl.h / stdio.h / stdlib.h values (i386 Linux)
const O_CREAT: i32 = 0o100;
const O_RDWR: i32 = 2;
const SEEK_SET: i32 = 0;

extern "C" {
    // globals
    static mut sd_cache: spec_directory_cache; // specache.rs
    static mut figures: *mut *mut character_type; // chars.rs
    static mut backtiles: *mut i32; // loader2.c
    static mut foretiles: *mut i32;
    static mut nforetiles: i32;
    static mut nbacktiles: i32;
    static mut total_objects: i32; // objects.hpp
    static mut alloc_space: i32; // jmalloc.hpp
    static mut current_space: i32; // lisp.hpp
    static mut the_game: *mut c_void; // game.hpp
    static mut stat_man: *mut c_void; // status.hpp
    static mut spec_types: [*mut i8; 24]; // specs.hpp

    // libc
    fn printf(fmt: *const i8, ...) -> i32;
    fn fprintf(f: *mut c_void, fmt: *const i8, ...) -> i32;
    static mut stderr: *mut c_void;
    fn sprintf(buf: *mut i8, fmt: *const i8, ...) -> i32;
    fn exit(code: i32) -> !;
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn strlen(s: *const i8) -> u32;
    fn strcpy(d: *mut i8, s: *const i8) -> *mut i8;
    fn memcmp(a: *const c_void, b: *const c_void, n: u32) -> i32;
    fn memset(p: *mut c_void, c: i32, n: u32) -> *mut c_void;
    fn qsort(base: *mut c_void, n: u32, size: u32, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> i32);
    fn getenv(name: *const i8) -> *mut i8;
    fn open(path: *const i8, flags: i32, ...) -> i32;
    fn close(fd: i32) -> i32;
    fn unlink(path: *const i8) -> i32;
    fn atexit(f: unsafe extern "C" fn()) -> i32;
    #[link_name = "_ZdlPv"]
    fn op_delete(p: *mut c_void);

    // C++ functions that stay in C++ (mangled as in cache.o's U symbols)
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(n: i32, name: *const i8) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, n: i32, name: *const i8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut i8) -> *mut i8;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const i8, ...);
    #[link_name = "lbreak"]
    fn lbreak(fmt: *const i8, ...);
    #[link_name = "_Z14close_graphicsv"]
    fn close_graphics();
    #[link_name = "_Z10mem_reportPc"]
    fn mem_report(name: *mut i8);
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *mut i8, mode: *mut i8) -> *mut bFILE;
    #[link_name = "_Z8crc_fileP5bFILE"]
    fn crc_file(fp: *mut bFILE) -> u32;
    #[link_name = "_ZN4game9show_helpEPc"]
    fn game_show_help(this: *mut c_void, st: *mut i8);
    #[link_name = "_ZN14spec_directory4findEPc"]
    fn sd_find(this: *mut spec_directory, name: *mut i8) -> *mut spec_entry;
    #[link_name = "_ZN14spec_directory4findEPci"]
    fn sd_find_type(this: *mut spec_directory, name: *mut i8, t: i32) -> *mut spec_entry;
    #[link_name = "_ZN20spec_directory_cache18get_spec_directoryEPcP5bFILE"]
    fn sdc_get_spec_directory(this: *mut spec_directory_cache, name: *mut i8, fp: *mut bFILE) -> *mut spec_directory;
    #[link_name = "_ZN14character_type8cache_inEv"]
    fn character_cache_in(this: *mut character_type);
    #[link_name = "_Z10block_sizePv"]
    fn block_size(block: *mut c_void) -> i32;
    #[link_name = "_Z10load_blockP5bFILE"]
    fn load_block(fp: *mut bFILE) -> *mut c_void;
    #[link_name = "_Z11write_levelP5bFILEPv"]
    fn write_level(fp: *mut bFILE, block: *mut c_void);
    #[link_name = "_Z14use_user_spacePvl"]
    fn use_user_space(addr: *mut c_void, size: i32);
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function(sym: *mut c_void, args: *mut c_void) -> *mut c_void;
    #[link_name = "_Z14push_onto_listPvRS_"]
    fn push_onto_list(obj: *mut c_void, list: *mut *mut c_void);
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(n: i32) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(x: *mut c_void) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(x: *mut c_void) -> *mut i8;
    #[link_name = "_Z4lcarPv"]
    fn lcar(x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z6lprintPv"]
    fn lprint(x: *mut c_void);

    // bFILE methods (non-virtual; bFILE::open_failure is virtual and goes through a trampoline)
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bf_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_longEv"]
    fn bf_read_long(this: *mut bFILE) -> u32;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bf_read_byte(this: *mut bFILE) -> u8;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bf_read(this: *mut bFILE, buf: *mut c_void, n: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bf_write(this: *mut bFILE, buf: *const c_void, n: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bf_seek(this: *mut bFILE, off: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE4tellEv"]
    fn bf_tell(this: *mut bFILE) -> i32;
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bf_write_short(this: *mut bFILE, x: u16);
    #[link_name = "_ZN5bFILE10write_longEm"]
    fn bf_write_long(this: *mut bFILE, x: u32);
    #[link_name = "_ZN5bFILE10write_byteEh"]
    fn bf_write_byte(this: *mut bFILE, x: u8);
    #[link_name = "_ZN5bFILE20set_read_buffer_sizeEl"]
    fn bf_set_read_buffer_size(this: *mut bFILE, size: i32);

    // C++ only: figure and foretile are deleted in shim/common/tramp_cache.cc (their C++ destructors inline the
    // destructors of trans_image, point_list and boundary)
    fn abuse_cache_delete_figure(p: *mut c_void);
    fn abuse_cache_delete_foretile(p: *mut c_void);
    // C++ constructors and destructors used by the cache's new/delete
    #[link_name = "_ZN5jFILEC1EPcS0_"] fn jfile_ctor_c1(this: *mut c_void, name: *mut i8, mode: *mut i8);
    #[link_name = "_ZN14spec_directoryC1EP5bFILE"] fn sd_ctor_c1(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN14spec_directoryD1Ev"] fn sd_dtor_d1(this: *mut c_void);
    #[link_name = "_ZN6figureC1EP5bFILEi"] fn figure_ctor_c1(this: *mut c_void, fp: *mut c_void, t: i32);
    #[link_name = "_ZN8backtileC1EP5bFILE"] fn backtile_ctor_c1(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN8foretileC1EP5bFILE"] fn foretile_ctor_c1(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN5imageC1EP5bFILE"] fn image_ctor_c1(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN10part_frameC1EP5bFILE"] fn part_ctor_c1(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN10part_frameD1Ev"] fn part_dtor_d1(this: *mut c_void);
    #[link_name = "_ZN9char_tintC1EP5bFILE"] fn ctint_ctor_c1(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN12sound_effectC1EPc"] fn sfx_ctor_c1(this: *mut c_void, fname: *mut i8);
    #[link_name = "_ZN12sound_effectD1Ev"] fn sfx_dtor_d1(this: *mut c_void);
    #[link_name = "_ZN10crced_fileC1EPc"] fn crced_ctor_c1(this: *mut c_void, fname: *mut i8);
    #[link_name = "_ZN10crced_fileD1Ev"] fn crced_dtor_d1(this: *mut c_void);
}

// Fully qualified C string literal (mutable pointer type as the C++ API takes char*).
macro_rules! c {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *mut i8
    };
}

/// `touch(x)` macro (cache.c:12): stamps the item with the next access time.
unsafe fn touch(this: *mut cache_list, me: *mut cache_item) {
    (*me).last_access = (*this).last_access;
    (*this).last_access = (*this).last_access.wrapping_add(1);
    if (*me).last_access < 0 {
        cache_list_normalize(this);
        (*me).last_access = 1;
    }
}

/// `if (x) delete x` for a bFILE (virtual dtor) pointer, as the C++ code writes it.
unsafe fn delete_bfile(f: *mut bFILE) {
    abuse_cache_delete_bfile(f);
}

unsafe fn item(this: *mut cache_list, id: i32) -> *mut cache_item {
    (*this).list.offset(id as isize)
}

/// get_cflag/set_cflag from chars.hpp (inline in C++).
unsafe fn get_cflag(c: *mut character_type, name: i32) -> i32 {
    ((*c).cflags as i32) & (1 << name)
}
unsafe fn set_cflag(c: *mut character_type, name: i32, x: i32) {
    if x != 0 {
        (*c).cflags = (((*c).cflags as i32) | (1 << name)) as u16;
    } else {
        (*c).cflags = (((*c).cflags as i32) & !(1 << name)) as u16;
    }
}

/// `CAR(x)` / `CDR(x)` (lisp.hpp).
unsafe fn car(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).car
}
unsafe fn cdr(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).cdr
}

/// `item_type(c)` macro (lisp.hpp:127): `(c) ? *((ltype *)c) : L_CONS_CELL`, ltype is long.
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() {
        L_CONS_CELL
    } else {
        *(c as *const i32)
    }
}

/// `p_ref r(x)` (lisp_gc.hpp): pushes the address on l_ptr_stack; the matching pop is explicit.
unsafe fn push_ref(r: *mut *mut c_void) {
    abuse_cache_push_ref(r);
}
unsafe fn pop_ref() {
    abuse_cache_pop_ref();
}

/// `spec_types[t]` without a bounds check (C++ indexes the array directly).
unsafe fn spec_type_name(t: i32) -> *mut i8 {
    *(&raw const spec_types as *const *mut i8).offset(t as isize)
}

// ------------------------------------------------------------------------------ globals
#[no_mangle]
// cache.c: name of the compiled lisp code cache file. The C array is char[100] and cache.c:682 sprintf()s
// `prefix` + name into it, so a long ABUSE_TMP_PATH overflowed into the next static (key_map) in the Rust link.
// Sized for PATH_MAX here (deliberate deviation, bug fix).
pub static mut lfname: [i8; 4096] = [0; 4096];
#[no_mangle]
pub static mut past_startup: i32 = 0;
#[no_mangle]
pub static mut sorted_id_list: *mut i32 = null_mut();

unsafe fn lfname_ptr() -> *mut i8 {
    &raw mut lfname as *mut i8
}

// ------------------------------------------------------------------------------ crc_manager

/// `int crc_man_write_crc_file(char *filename)` (cache.c:12)
#[export_name = "_Z22crc_man_write_crc_filePc"]
pub unsafe extern "C" fn crc_man_write_crc_file(filename: *mut i8) -> i32 {
    crc_manager_write_crc_file(&raw mut crc_man, filename)
}

/// `int crc_manager::write_crc_file(char *filename)` (cache.c:17), returns 0 on failure
#[export_name = "_ZN11crc_manager14write_crc_fileEPc"]
pub unsafe extern "C" fn crc_manager_write_crc_file(this: *mut crc_manager, filename: *mut i8) -> i32 {
    let _ = filename; // C++ never reads its argument (the file list is used instead)
    let mut msg = [0i8; 100];
    sprintf(msg.as_mut_ptr(), symbol_str(c!("calc_crc")) as *const i8); // status text, may take a while
    if !stat_man.is_null() {
        abuse_cache_stat_push(msg.as_mut_ptr());
    }

    let mut i: i32;
    let mut total: i32 = 0;
    i = 0;
    while i < (*this).total_files {
        let mut failed: i32 = 0;
        crc_manager_get_crc(this, i, &mut failed);
        if failed != 0 {
            let fp = abuse_cache_new_jfile(crc_manager_get_filename(this, i), c!("rb"));
            if abuse_cache_open_failure(fp) == 0 {
                crc_manager_set_crc(this, i, crc_file(fp));
                total += 1;
            }
            delete_bfile(fp);
        } else {
            total += 1;
        }
        if !stat_man.is_null() {
            abuse_cache_stat_update(i.wrapping_mul(100) / (*this).total_files);
        }
        i += 1;
    }
    if !stat_man.is_null() {
        abuse_cache_stat_pop();
    }
    let fp = abuse_cache_new_jfile(c!("#net_crc"), c!("wb"));
    if abuse_cache_open_failure(fp) != 0 {
        delete_bfile(fp);
        return 0;
    }

    bf_write_short(fp, total as u16);
    total = 0;
    i = 0;
    while i < (*this).total_files {
        let mut failed: i32 = 0;
        let crc = crc_manager_get_crc(this, i, &mut failed);
        if failed == 0 {
            bf_write_long(fp, crc);
            let len = strlen(crc_manager_get_filename(this, i)).wrapping_add(1) as u8;
            bf_write_byte(fp, len);
            bf_write(fp, crc_manager_get_filename(this, i) as *const c_void, len as u32);
            total += 1;
        }
        i += 1;
    }
    delete_bfile(fp);
    1
}

/// `int crc_manager::load_crc_file(char *filename)` (cache.c:58)
#[export_name = "_ZN11crc_manager13load_crc_fileEPc"]
pub unsafe extern "C" fn crc_manager_load_crc_file(this: *mut crc_manager, filename: *mut i8) -> i32 {
    let fp = open_file(filename, c!("rb"));
    if abuse_cache_open_failure(fp) != 0 {
        delete_bfile(fp);
        return 0;
    }
    let total = bf_read_short(fp) as i16 as i32;
    let mut i = 0;
    while i < total {
        let mut name = [0i8; 256]; // uninitialised in C++; only the first len bytes are read
        let crc = bf_read_long(fp);
        let len = bf_read_byte(fp);
        bf_read(fp, name.as_mut_ptr() as *mut c_void, len as u32);
        let n = crc_manager_get_filenumber(this, name.as_mut_ptr());
        crc_manager_set_crc(this, n, crc);
        i += 1;
    }
    delete_bfile(fp);
    1
}

/// `void crc_manager::clean_up()` (cache.c:95)
#[export_name = "_ZN11crc_manager8clean_upEv"]
pub unsafe extern "C" fn crc_manager_clean_up(this: *mut crc_manager) {
    let mut i = 0;
    while i < (*this).total_files {
        abuse_cache_delete_crced(*(*this).files.offset(i as isize));
        i += 1;
    }
    if (*this).total_files != 0 {
        jfree((*this).files as *mut c_void);
    }
    (*this).total_files = 0;
    (*this).files = null_mut();
}

/// `crced_file::crced_file(char *name)` body (shim/cache.cc forwards here) (cache.c:113)
#[no_mangle]
pub unsafe extern "C" fn abuse_crced_file_init(this: *mut crced_file, name: *mut i8) {
    (*this).filename = strcpy(jmalloc(strlen(name).wrapping_add(1) as i32, c!("crc_file")) as *mut i8, name);
    (*this).crc_calculated = 0;
}

/// `crced_file::~crced_file()` body (cache.c:107)
#[no_mangle]
pub unsafe extern "C" fn abuse_crced_file_fini(this: *mut crced_file) {
    jfree((*this).filename as *mut c_void);
}

/// `crc_manager::crc_manager()` body (cache.c:125)
#[no_mangle]
pub unsafe extern "C" fn abuse_crc_manager_init(this: *mut crc_manager) {
    (*this).total_files = 0;
    (*this).files = null_mut();
}

/// `long crc_manager::get_filenumber(char *filename)` (cache.c:131)
#[export_name = "_ZN11crc_manager14get_filenumberEPc"]
pub unsafe extern "C" fn crc_manager_get_filenumber(this: *mut crc_manager, filename: *mut i8) -> i32 {
    let mut i = 0;
    while i < (*this).total_files {
        if strcmp(filename, (**(*this).files.offset(i as isize)).filename) == 0 {
            return i;
        }
        i += 1;
    }
    (*this).total_files += 1;
    (*this).files = jrealloc(
        (*this).files as *mut c_void,
        ((*this).total_files as i32).wrapping_mul(4),
        c!("crc_file_list"),
    ) as *mut *mut crced_file;
    *(*this).files.offset(((*this).total_files - 1) as isize) = abuse_cache_new_crced(filename);
    (*this).total_files - 1
}

/// `char *crc_manager::get_filename(long filenumber)` (cache.c:145)
#[export_name = "_ZN11crc_manager12get_filenameEl"]
pub unsafe extern "C" fn crc_manager_get_filename(this: *mut crc_manager, filenumber: i32) -> *mut i8 {
    (**(*this).files.offset(filenumber as isize)).filename
}

/// `ulong crc_manager::get_crc(long filenumber, int &failed)` (cache.c:152)
#[export_name = "_ZN11crc_manager7get_crcElRi"]
pub unsafe extern "C" fn crc_manager_get_crc(this: *mut crc_manager, filenumber: i32, failed: *mut i32) -> u32 {
    let f = *(*this).files.offset(filenumber as isize);
    if (*f).crc_calculated != 0 {
        *failed = 0;
        return (*f).crc;
    }
    *failed = 1;
    0
}

/// `void crc_manager::set_crc(long filenumber, ulong crc)` (cache.c:164)
#[export_name = "_ZN11crc_manager7set_crcElm"]
pub unsafe extern "C" fn crc_manager_set_crc(this: *mut crc_manager, filenumber: i32, crc: u32) {
    let f = *(*this).files.offset(filenumber as isize);
    (*f).crc_calculated = 1;
    (*f).crc = crc;
}

// ------------------------------------------------------------------------------ cache_list: small helpers

/// `void cache_list::unmalloc(cache_item *i)` (cache.c:172)
#[export_name = "_ZN10cache_list8unmallocEP10cache_item"]
pub unsafe extern "C" fn cache_list_unmalloc(this: *mut cache_list, i: *mut cache_item) {
    let _ = this;
    match (*i).type_ as i32 {
        SPEC_CHARACTER2 | SPEC_CHARACTER => abuse_cache_delete_figure((*i).data),
        SPEC_FORETILE => abuse_cache_delete_foretile((*i).data),
        SPEC_BACKTILE => abuse_cache_delete_backtile((*i).data),
        SPEC_IMAGE => abuse_cache_delete_image((*i).data),
        SPEC_EXTERN_SFX => abuse_cache_delete_sfx((*i).data),
        SPEC_PARTICLE => abuse_cache_delete_part((*i).data),
        SPEC_EXTERNAL_LCACHE => {
            if !(*i).data.is_null() {
                jfree((*i).data);
            }
        }
        SPEC_PALETTE => abuse_cache_delete_ctint((*i).data),
        _ => {
            printf(c!("Trying to unmalloc unknown type\n"));
        }
    }
    (*i).data = null_mut();
    (*i).last_access = -1;
}

/// `void cache_list::prof_init()` (cache.c:208)
#[export_name = "_ZN10cache_list9prof_initEv"]
pub unsafe extern "C" fn cache_list_prof_init(this: *mut cache_list) {
    if !(*this).prof_data.is_null() {
        jfree((*this).prof_data as *mut c_void);
    }
    (*this).prof_data = jmalloc((*this).total.wrapping_mul(4), c!("cache profile")) as *mut i32;
    memset((*this).prof_data as *mut c_void, 0, ((*this).total as u32).wrapping_mul(4));
}

unsafe extern "C" fn c_sorter(a: *const c_void, b: *const c_void) -> i32 {
    cache_list_compare(&raw mut cash, *(a as *const i32), *(b as *const i32))
}

/// `int cache_list::compare(int a, int b)` (cache.c:221)
#[export_name = "_ZN10cache_list7compareEii"]
pub unsafe extern "C" fn cache_list_compare(this: *mut cache_list, a: i32, b: i32) -> i32 {
    let pa = *(*this).prof_data.offset(a as isize);
    let pb = *(*this).prof_data.offset(b as isize);
    if pa < pb {
        1
    } else if pa > pb {
        -1
    } else {
        0
    }
}

/// `int cache_list::prof_size()` (cache.c:233)
#[export_name = "_ZN10cache_list9prof_sizeEv"]
pub unsafe extern "C" fn cache_list_prof_size(this: *mut cache_list) -> i32 {
    let mut size: i32 = 0;
    size = size.wrapping_add(2); // total filenames
    let mut i = 0;
    while i < (*crc_man_ptr()).total_files {
        size = size.wrapping_add(strlen(crc_manager_get_filename(crc_man_ptr(), i)) as i32 + 2);
        i += 1;
    }
    size = size.wrapping_add(4); // number of entries saved
    let mut i = 0;
    while i < (*this).total {
        if (*item(this, i)).last_access > 0 {
            size = size.wrapping_add(2 + 4 + 1);
        }
        i += 1;
    }
    size
}

unsafe fn crc_man_ptr() -> *mut crc_manager {
    &raw mut crc_man
}

/// `void cache_list::prof_write(bFILE *fp)` (cache.c:253)
#[export_name = "_ZN10cache_list10prof_writeEP5bFILE"]
pub unsafe extern "C" fn cache_list_prof_write(this: *mut cache_list, fp: *mut bFILE) {
    if (*this).prof_data.is_null() {
        dprintf(c!("Cache profiling was not initialized\n"));
        return;
    }
    let ordered_ids = jmalloc((*this).total.wrapping_mul(4), c!("profile order")) as *mut i32;
    let mut i = 0;
    while i < (*this).total {
        *ordered_ids.offset(i as isize) = i;
        i += 1;
    }
    qsort(ordered_ids as *mut c_void, (*this).total as u32, 4, c_sorter);

    if !fp.is_null() {
        bf_write_short(fp, crc_manager_total_filenames() as u16);
        let mut i = 0;
        while i < crc_manager_total_filenames() {
            let l = strlen(crc_manager_get_filename(crc_man_ptr(), i)) as i32 + 1;
            bf_write_byte(fp, l as u8);
            bf_write(fp, crc_manager_get_filename(crc_man_ptr(), i) as *const c_void, l as u32);
            i += 1;
        }

        let mut tsaved: i32 = 0;
        let mut i = 0;
        while i < (*this).total {
            if (*item(this, i)).last_access > 0 {
                tsaved += 1;
            }
            i += 1;
        }
        bf_write_long(fp, tsaved as u32);

        let mut i = 0;
        while i < (*this).total {
            let id = *ordered_ids.offset(i as isize);
            if (*item(this, id)).last_access > 0 {
                let me = item(this, id);
                bf_write_byte(fp, (*me).type_); // type, so a changed type on reload is not cached in
                bf_write_short(fp, (*me).file_number as u16);
                bf_write_long(fp, (*me).offset as u32);
            }
            i += 1;
        }
    }
    jfree(ordered_ids as *mut c_void);
}

unsafe fn crc_manager_total_filenames() -> i32 {
    (*crc_man_ptr()).total_files
}

/// `void cache_list::prof_uninit()` (cache.c:306)
#[export_name = "_ZN10cache_list11prof_uninitEv"]
pub unsafe extern "C" fn cache_list_prof_uninit(this: *mut cache_list) {
    if !(*this).prof_data.is_null() {
        jfree((*this).prof_data as *mut c_void);
        (*this).prof_data = null_mut();
    }
}

unsafe extern "C" fn s_offset_compare(a: *const c_void, b: *const c_void) -> i32 {
    cache_list_offset_compare(&raw mut cash, *(a as *const i32), *(b as *const i32))
}

/// `int cache_list::offset_compare(int a, int b)` (cache.c:320)
#[export_name = "_ZN10cache_list14offset_compareEii"]
pub unsafe extern "C" fn cache_list_offset_compare(this: *mut cache_list, a: i32, b: i32) -> i32 {
    let la = item(this, a);
    let lb = item(this, b);
    if (*la).offset < (*lb).offset {
        -1
    } else if (*la).offset > (*lb).offset {
        1
    } else if (*la).file_number < (*lb).file_number {
        -1
    } else if (*la).file_number > (*lb).file_number {
        1
    } else {
        0
    }
}

/// `int cache_list::search(int *sarray, ushort filenum, long offset)` (cache.c:338)
#[export_name = "_ZN10cache_list6searchEPitl"]
pub unsafe extern "C" fn cache_list_search(this: *mut cache_list, sarray: *mut i32, filenum: u16, offset: i32) -> i32 {
    let mut x1: i32 = 0;
    let mut x2: i32 = (*this).total - 1;
    loop {
        let split = (x1 + x2) / 2;
        let e = item(this, *sarray.offset(split as isize));
        if (*e).offset < offset {
            x1 = split + 1;
        } else if (*e).offset > offset {
            x2 = split - 1;
        } else if ((*e).file_number as i32) < (filenum as i32) {
            x1 = split + 1;
        } else if ((*e).file_number as i32) > (filenum as i32) {
            x2 = split - 1;
        } else {
            return *sarray.offset(split as isize);
        }
        if x1 > x2 {
            break;
        }
    }
    -1
}

/// `static int load_chars()` (cache.c:362): returns 1 (the return value is unused)
unsafe fn load_chars() -> i32 {
    let mut i = 0;
    while i < total_objects {
        let c = *figures.offset(i as isize);
        if get_cflag(c, CFLAG_NEED_CACHE_IN) != 0 {
            set_cflag(c, CFLAG_CACHED_IN, 0);
            character_cache_in(c);
            set_cflag(c, CFLAG_NEED_CACHE_IN, 0);
        }
        i += 1;
    }
    1
}

/// `void cache_list::note_need(int id)` (cache.c:378)
#[export_name = "_ZN10cache_list9note_needEi"]
pub unsafe extern "C" fn cache_list_note_need(this: *mut cache_list, id: i32) {
    if (*item(this, id)).last_access < 0 {
        (*item(this, id)).last_access = -2;
    } else {
        (*item(this, id)).last_access = 2;
    }
}

/// `void cache_list::preload_cache_object(int type)` (cache.c:385)
#[export_name = "_ZN10cache_list20preload_cache_objectEi"]
pub unsafe extern "C" fn cache_list_preload_cache_object(this: *mut cache_list, ty: i32) {
    if ty >= 0xffff {
        return;
    }
    let c = *figures.offset(ty as isize);
    if get_cflag(c, CFLAG_NEED_CACHE_IN) != 0 {
        return; // already marked
    }
    set_cflag(c, CFLAG_NEED_CACHE_IN, 1);
    let cache_fun = (*c).fun_table[OFUN_GET_CACHE_LIST];
    if cache_fun.is_null() {
        return;
    }
    let sp = current_space;
    current_space = PERM_SPACE;

    let mut call_with: *mut c_void = null_mut();
    push_onto_list(new_lisp_number(ty), &raw mut call_with);
    let mut cache_list_v: *mut c_void = eval_function(cache_fun, call_with);
    push_ref(&raw mut cache_list_v); // p_ref r1(cache_list)

    if !cache_list_v.is_null() && !lcar(cache_list_v).is_null() {
        let mut obj_list = lcar(cache_list_v);
        while !obj_list.is_null() {
            let t = lnumber_value(car(obj_list)) as i32;
            if t < 0 || t >= total_objects {
                lbreak(c!("Get cache list returned a bad object number %d\n"), t);
            } else {
                cache_list_preload_cache_object(this, t);
            }
            obj_list = cdr(obj_list);
        }
    }
    if !cache_list_v.is_null() && !lcdr(cache_list_v).is_null() {
        let mut id_list = lcar(lcdr(cache_list_v));
        while !id_list.is_null() {
            let id = lnumber_value(car(id_list)) as i32;
            if id < 0 || id >= (*this).total {
                lbreak(c!("Get cache list returned a bad id number %d\n"), id);
            } else if (*item(this, id)).last_access < 0 {
                (*item(this, id)).last_access = -2;
            } else {
                (*item(this, id)).last_access = 2;
            }
            id_list = cdr(id_list);
        }
    }
    current_space = sp;
    pop_ref();
}

/// `void cache_list::preload_cache(level *lev)` (cache.c:431)
#[export_name = "_ZN10cache_list13preload_cacheEP5level"]
pub unsafe extern "C" fn cache_list_preload_cache(this: *mut cache_list, lev: *mut level) {
    let mut i = 0;
    while i < total_objects {
        set_cflag(*figures.offset(i as isize), CFLAG_NEED_CACHE_IN, 0); // mark all types as not needing loading
        i += 1;
    }
    let mut f: *mut level_go = (*lev).first;
    while !f.is_null() {
        // go through each object and get requested items to cache in
        cache_list_preload_cache_object(this, (*f).base.otype as i32);
        f = (*f).next;
    }

    let fg_height = (*lev).fg_height as i32;
    let fg_width = (*lev).fg_width as i32;
    let mut j = 0;
    while j < fg_height {
        // lev->get_fgline(j), CHECK() is compiled out (NO_CHECK)
        let mut fg_line: *mut u16 = (*lev).map_fg.offset((j * fg_width) as isize);
        let mut i = 0;
        while i < fg_width {
            let id = *foretiles.offset(((*fg_line) & 0x3fff) as isize);
            if id >= 0 && id < nforetiles {
                let me = item(this, id);
                if (*me).last_access < 0 {
                    (*me).last_access = -2;
                } else {
                    (*me).last_access = 2;
                }
            }
            i += 1;
            fg_line = fg_line.add(1);
        }
        j += 1;
    }

    let bg_height = (*lev).bg_height as i32;
    let bg_width = (*lev).bg_width as i32;
    let mut j = 0;
    while j < bg_height {
        let mut bg_line: *mut u16 = (*lev).map_bg.offset((j * bg_width) as isize);
        let mut i = 0;
        while i < bg_width {
            let id = *backtiles.offset((*bg_line) as isize);
            if id >= 0 && id < nbacktiles {
                let me = item(this, id);
                if (*me).last_access < 0 {
                    (*me).last_access = -2;
                } else {
                    (*me).last_access = 2;
                }
            }
            i += 1;
            bg_line = bg_line.add(1);
        }
        j += 1;
    }

    load_chars();
}

/// `long cache_list::alloc_id()` (cache.c:487)
#[export_name = "_ZN10cache_list8alloc_idEv"]
pub unsafe extern "C" fn cache_list_alloc_id(this: *mut cache_list) -> i32 {
    let id: i32;
    if !(*this).prof_data.is_null() {
        game_show_help(the_game, c!("new id allocated, cache profiling turned off\n"));
        cache_list_prof_uninit(this);
    }

    // see if we previously allocated an id, if so check the next spot in the array
    // otherwise we will have to scan the whole list for a free id and possible
    // grow the list.
    if (*this).last_registered + 1 < (*this).total && (*item(this, (*this).last_registered + 1)).file_number < 0 {
        id = (*this).last_registered + 1;
    } else {
        let mut i: i32 = 0;
        let mut found: i32 = -1;
        let mut ci = (*this).list;
        while i < (*this).total && found < 0 {
            // scan list for a free id
            if (*ci).file_number < 0 {
                found = i;
            }
            i += 1;
            ci = ci.add(1);
        }
        id = found;
        if id < 0 {
            // if no free id's then make list bigger
            let add_size: i32 = 20;
            (*this).list = jrealloc(
                (*this).list as *mut c_void,
                (core::mem::size_of::<cache_item>() as i32).wrapping_mul((*this).total.wrapping_add(add_size)),
                c!("Cache list"),
            ) as *mut cache_item;
            let mut i: i32 = 0;
            while i < add_size {
                let e = item(this, (*this).total + i);
                (*e).file_number = -1; // mark new entries as new
                (*e).last_access = -1;
                (*e).data = null_mut();
                i += 1;
            }
            let id2 = (*this).total;
            if !(*this).prof_data.is_null() {
                // new id's have been added old prof_data size won't work
                jfree((*this).prof_data as *mut c_void);
                (*this).prof_data = null_mut();
            }
            (*this).total += add_size;
            (*this).last_registered = id2;
            return id2;
        }
    }
    (*this).last_registered = id;
    id
}

/// `long cache_list::reg_lisp_block(Cell *block)` (cache.c:537), can_cache_lisp() is 1
#[export_name = "_ZN10cache_list14reg_lisp_blockEPv"]
pub unsafe extern "C" fn cache_list_reg_lisp_block(this: *mut cache_list, block: *mut c_void) -> i32 {
    if (*this).lcache_number == -1 {
        (*this).lcache_number = crc_manager_get_filenumber(&raw mut crc_man, lfname_ptr()) as i16;
    }

    if CAN_CACHE_LISP {
        if (*this).cache_file.is_null() {
            if !(*this).cache_read_file.is_null() {
                delete_bfile((*this).cache_read_file);
                (*this).cache_read_file = null_mut();
                (*this).cache_file = abuse_cache_new_jfile(lfname_ptr(), c!("ab"));
            } else {
                (*this).cache_file = abuse_cache_new_jfile(lfname_ptr(), c!("wb")); // first time we opened
            }
        }
        if abuse_cache_open_failure((*this).cache_file) != 0 {
            delete_bfile((*this).cache_file);
            lprint(block);
            fprintf(stderr, c!("Unable to open lisp cache file name %s\n"), lfname_ptr());
            exit(0);
        }
    }
    let id = cache_list_alloc_id(this);
    let fn_ = crc_manager_get_filenumber(&raw mut crc_man, lfname_ptr());
    let ci = item(this, id);
    (*ci).file_number = fn_ as i16;
    (*ci).last_access = -1;
    (*ci).type_ = SPEC_EXTERNAL_LCACHE as u8;
    (*ci).data = null_mut(); // assume that it is in tmp memory, need to cache in on access
    (*ci).offset = bf_tell((*this).cache_file);

    let s = block_size(block);
    bf_write_long((*this).cache_file, s as u32);
    write_level((*this).cache_file, block);
    id
}

/// `long cache_list::reg_object(char *filename, void *object, int type, int rm_dups)` (cache.c:579)
#[export_name = "_ZN10cache_list10reg_objectEPcPvii"]
pub unsafe extern "C" fn cache_list_reg_object(
    this: *mut cache_list,
    filename: *mut i8,
    object: *mut c_void,
    ty: i32,
    rm_dups: i32,
) -> i32 {
    let mut filename = filename;
    let name: *mut i8;
    if item_type(object) == L_CONS_CELL {
        // see if we got a object with a filename included
        filename = lstring_value(lcar(object));
        name = lstring_value(lcdr(object));
    } else {
        name = lstring_value(object); // otherwise should be a string
    }
    cache_list_reg(this, filename, name, ty, rm_dups)
}

/// `long cache_list::reg(char *filename, char *name, int type, int rm_dups)` (cache.c:594)
#[export_name = "_ZN10cache_list3regEPcS0_ii"]
pub unsafe extern "C" fn cache_list_reg(
    this: *mut cache_list,
    filename: *mut i8,
    name: *mut i8,
    ty: i32,
    rm_dups: i32,
) -> i32 {
    let id = cache_list_alloc_id(this);
    let fn_ = crc_manager_get_filenumber(&raw mut crc_man, filename);
    let ci = item(this, id);

    if ty == SPEC_EXTERN_SFX {
        // if a extern sound effect then just make sure it's there
        let check = open_file(filename, c!("rb"));
        if abuse_cache_open_failure(check) != 0 {
            delete_bfile(check);
            printf(c!("Unable to open file '%s' for reading\n"), filename);
            exit(0);
        }
        let mut buf = [0i8; 4];
        bf_read(check, buf.as_mut_ptr() as *mut c_void, 4);
        delete_bfile(check);
        if memcmp(buf.as_ptr() as *const c_void, c!("RIFF") as *const c_void, 4) != 0 {
            printf(c!("File %s is not a WAV file\n"), filename);
            exit(0);
        }
        (*ci).file_number = fn_ as i16;
        (*ci).last_access = -1;
        (*ci).data = null_mut();
        (*ci).offset = 0;
        (*ci).type_ = ty as u8;
        return id;
    }

    let sd = sdc_get_spec_directory(&raw mut sd_cache, filename, null_mut());
    if sd.is_null() {
        printf(c!("Unable to open filename %s for requested item %s\n"), filename, name);
        exit(0);
    }

    let mut se: *mut spec_entry;
    if ty != -1 {
        se = sd_find_type(sd, name, ty);
        if se.is_null() {
            se = sd_find(sd, name);
        }
    } else {
        se = sd_find(sd, name);
    }

    if se.is_null() {
        printf(c!("No such item %s in file %s\n"), name, filename);
        exit(0);
    } else if ty >= 0
        && (ty != (*se).type_ as i32
            && ((ty != SPEC_CHARACTER2 && ty != SPEC_CHARACTER)
                || ((*se).type_ as i32 != SPEC_CHARACTER && (*se).type_ as i32 != SPEC_CHARACTER2)))
    {
        printf(c!("Item %s of file %s should be type %s\n"), name, filename, spec_type_name(ty));
        exit(0);
    }

    if rm_dups != 0 {
        let mut i = 0;
        while i < (*this).total {
            if (*item(this, i)).file_number as i32 == fn_ && (*item(this, i)).offset == (*se).offset as i32 {
                return i;
            }
            i += 1;
        }
    }

    (*ci).file_number = fn_ as i16;
    (*ci).last_access = -1;
    (*ci).data = null_mut();
    (*ci).offset = (*se).offset as i32;
    (*ci).type_ = (*se).type_;
    id
}

/// `void cache_list::normalize()` (cache.c:683)
#[export_name = "_ZN10cache_list9normalizeEv"]
pub unsafe extern "C" fn cache_list_normalize(this: *mut cache_list) {
    (*this).last_access = -1;
    let mut j = 0;
    while j < (*this).total {
        let ci = item(this, j);
        if (*ci).last_access >= 0 {
            (*ci).last_access >>= 16; // shift everything over by 16
        }
        if (*ci).last_access > (*this).last_access {
            // and find new largest timestamp
            (*this).last_access = (*ci).last_access;
        }
        j += 1;
    }
    (*this).last_access = (*this).last_access.wrapping_add(1);
}

/// `backtile *cache_list::backt(int id)` (cache.c:703)
#[export_name = "_ZN10cache_list5backtEi"]
pub unsafe extern "C" fn cache_list_backt(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    touch(this, me);
    cache_list_locate(this, me, 0);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    (*me).data = abuse_cache_new_backtile((*this).fp);
    alloc_space = sp;
    (*this).last_offset = bf_tell((*this).fp);
    (*me).data
}

/// `foretile *cache_list::foret(int id)` (cache.c:723)
#[export_name = "_ZN10cache_list5foretEi"]
pub unsafe extern "C" fn cache_list_foret(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    touch(this, me);
    cache_list_locate(this, me, 0);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    (*me).data = abuse_cache_new_foretile((*this).fp);
    alloc_space = sp;
    (*this).last_offset = bf_tell((*this).fp);
    (*me).data
}

/// `figure *cache_list::fig(int id)` (cache.c:742)
#[export_name = "_ZN10cache_list3figEi"]
pub unsafe extern "C" fn cache_list_fig(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    touch(this, me);
    cache_list_locate(this, me, 0);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    (*me).data = abuse_cache_new_figure((*this).fp, (*me).type_ as i32);
    alloc_space = sp;
    (*this).last_offset = bf_tell((*this).fp);
    (*me).data
}

/// `image *cache_list::img(int id)` (cache.c:761)
#[export_name = "_ZN10cache_list3imgEi"]
pub unsafe extern "C" fn cache_list_img(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    touch(this, me); // hold me, feel me, be me!
    cache_list_locate(this, me, 0);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    let im = abuse_cache_new_image((*this).fp);
    alloc_space = sp;
    (*me).data = im;
    (*this).last_offset = bf_tell((*this).fp);
    (*me).data
}

/// `sound_effect *cache_list::sfx(int id)` (cache.c:780)
#[export_name = "_ZN10cache_list3sfxEi"]
pub unsafe extern "C" fn cache_list_sfx(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me); // hold me, feel me, be me!
        return (*me).data;
    }
    touch(this, me);
    let fn_ = crc_manager_get_filename(&raw mut crc_man, (*me).file_number as i32);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    (*me).data = abuse_cache_new_sfx(fn_);
    alloc_space = sp;
    (*me).data
}

/// `part_frame *cache_list::part(int id)` (cache.c:799)
#[export_name = "_ZN10cache_list4partEi"]
pub unsafe extern "C" fn cache_list_part(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    touch(this, me);
    cache_list_locate(this, me, 0);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    (*me).data = abuse_cache_new_part((*this).fp);
    alloc_space = sp;
    (*this).last_offset = bf_tell((*this).fp);
    (*me).data
}

/// `Cell *cache_list::lblock(int id)` (cache.c:818), can_cache_lisp() is 1
#[export_name = "_ZN10cache_list6lblockEi"]
pub unsafe extern "C" fn cache_list_lblock(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    if !(*this).cache_file.is_null() {
        delete_bfile((*this).cache_file);
        (*this).cache_file = null_mut();
    }
    touch(this, me);

    if (*this).cache_read_file.is_null() {
        (*this).cache_read_file = abuse_cache_new_jfile(crc_manager_get_filename(&raw mut crc_man, (*me).file_number as i32), c!("rb"));
        let cache_size: i32 = 80 * 1024; // 80K
        bf_set_read_buffer_size((*this).cache_read_file, cache_size);
        let mut mini_buf: u8 = 0; // uninitialised in C++; the read below fills it
        bf_read((*this).cache_read_file, &raw mut mini_buf as *mut c_void, 1); // prime the buffer
    }

    bf_seek((*this).cache_read_file, (*me).offset, 0);

    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;

    let size = bf_read_long((*this).cache_read_file) as i32;
    let space: *mut c_void = if size != 0 { jmalloc(size, c!("cached lisp block")) } else { null_mut() };

    let cs = current_space;
    use_user_space(space, size);
    load_block((*this).cache_read_file);
    current_space = cs;

    alloc_space = sp;
    (*me).data = if size != 0 { space } else { null_mut() };
    (*me).data
}

/// `void cache_list::free_oldest()` (cache.c:876)
#[export_name = "_ZN10cache_list11free_oldestEv"]
pub unsafe extern "C" fn cache_list_free_oldest(this: *mut cache_list) {
    let mut old_time = (*this).last_access;
    let mut oldest: *mut cache_item = null_mut();
    (*this).ful = 1;

    let mut i = 0;
    while i < (*this).total {
        let ci = item(this, i);
        if !(*ci).data.is_null() && (*ci).last_access < old_time {
            oldest = ci;
            old_time = (*ci).last_access;
        }
        i += 1;
    }
    if !oldest.is_null() {
        dprintf(c!("mem_maker : freeing %s\n"), spec_type_name((*oldest).type_ as i32));
        cache_list_unmalloc(this, oldest);
    } else {
        close_graphics();
        printf(c!("Out of memory, please remove any TSR's device drivers you can\n"));
        mem_report(c!("out_of_mem"));
        exit(0);
    }
}

/// `free_up_memory()` (cache.c:903)
#[export_name = "_Z14free_up_memoryv"]
pub unsafe extern "C" fn free_up_memory() {
    cache_list_free_oldest(&raw mut cash);
}

/// `void cache_list::show_accessed()` (cache.c:912)
#[export_name = "_ZN10cache_list13show_accessedEv"]
pub unsafe extern "C" fn cache_list_show_accessed(this: *mut cache_list) {
    let mut old = (*this).last_access;
    loop {
        let mut new_old_accessed: i32 = -1;
        let mut new_old: *mut cache_item = null_mut();
        let mut ci = (*this).list;
        let mut i = 0;
        while i < (*this).total {
            if (*ci).last_access < old && (*ci).last_access > 0 && (*ci).last_access > new_old_accessed {
                new_old_accessed = (*ci).last_access;
                new_old = ci;
            }
            i += 1;
            ci = ci.add(1);
        }
        if !new_old.is_null() {
            ci = new_old;
            old = (*ci).last_access;
            printf(
                c!("type=(%20s) file=(%20s) access=(%6d)\n"),
                spec_type_name((*ci).type_ as i32),
                crc_manager_get_filename(&raw mut crc_man, (*ci).file_number as i32),
                (*ci).last_access,
            );
        }
        if new_old.is_null() {
            break;
        }
    }
}

/// `int cache_list::loaded(int id)` (cache.c:947)
#[export_name = "_ZN10cache_list6loadedEi"]
pub unsafe extern "C" fn cache_list_loaded(this: *mut cache_list, id: i32) -> i32 {
    if (*item(this, id)).last_access >= 0 {
        1
    } else {
        0
    }
}

/// `char_tint *cache_list::ctint(int id)` (cache.c:960)
#[export_name = "_ZN10cache_list5ctintEi"]
pub unsafe extern "C" fn cache_list_ctint(this: *mut cache_list, id: i32) -> *mut c_void {
    let me = item(this, id);
    if (*me).last_access >= 0 {
        touch(this, me);
        return (*me).data;
    }
    touch(this, me);
    cache_list_locate(this, me, 0);
    let sp = alloc_space;
    alloc_space = ALLOC_SPACE_CACHE;
    (*me).data = abuse_cache_new_ctint((*this).fp);
    alloc_space = sp;
    (*this).last_offset = bf_tell((*this).fp);
    (*me).data
}

/// `void cache_list::locate(cache_item *i, int local_only)` (cache.c:666)
#[export_name = "_ZN10cache_list6locateEP10cache_itemi"]
pub unsafe extern "C" fn cache_list_locate(this: *mut cache_list, i: *mut cache_item, local_only: i32) {
    if (*i).file_number as i32 != (*this).last_file as i32 {
        if !(*this).fp.is_null() {
            delete_bfile((*this).fp);
        }
        if !(*this).last_dir.is_null() {
            abuse_cache_delete_sd((*this).last_dir);
        }
        let name = crc_manager_get_filename(&raw mut crc_man, (*i).file_number as i32);
        if local_only != 0 {
            (*this).fp = abuse_cache_new_jfile(name, c!("rb"));
        } else {
            (*this).fp = open_file(name, c!("rb"));
        }

        if abuse_cache_open_failure((*this).fp) != 0 {
            printf(c!("Ooch. Could not open file %s\n"), crc_manager_get_filename(&raw mut crc_man, (*i).file_number as i32));
            delete_bfile((*this).fp);
            exit(0);
        }

        (*this).last_offset = -1;
        (*this).last_dir = abuse_cache_new_sd((*this).fp);
        (*this).last_file = (*i).file_number;
    }
    if (*i).offset != (*this).last_offset {
        bf_seek((*this).fp, (*i).offset, SEEK_SET);
        (*this).last_offset = (*i).offset;
    }
    (*this).used = 1;
}

/// `void cache_list::prof_poll_start()` (cache.c:1002)
#[export_name = "_ZN10cache_list15prof_poll_startEv"]
pub unsafe extern "C" fn cache_list_prof_poll_start(this: *mut cache_list) {
    (*this).poll_start_access = (*this).last_access;
}

/// `void cache_list::prof_poll_end()` (cache.c:1008)
#[export_name = "_ZN10cache_list13prof_poll_endEv"]
pub unsafe extern "C" fn cache_list_prof_poll_end(this: *mut cache_list) {
    if !(*this).prof_data.is_null() {
        let mut i = 0;
        while i < (*this).total {
            if (*item(this, i)).last_access >= (*this).poll_start_access {
                *(*this).prof_data.offset(i as isize) += 1;
            }
            i += 1;
        }
    }
}

/// `void cache_list::unreg(int id)` (cache.c:1041)
#[export_name = "_ZN10cache_list5unregEi"]
pub unsafe extern "C" fn cache_list_unreg(this: *mut cache_list, id: i32) {
    if (*item(this, id)).file_number != 0 {
        cache_list_unmalloc(this, item(this, id));
        (*item(this, id)).file_number = -1;
    } else {
        printf(c!("Error : trying to unregister free object\n"));
    }
}

/// `void cache_cleanup2()` / `void cache_cleanup(int, void*)` (cache.c:1057, 1061)
#[export_name = "_Z14cache_cleanup2v"]
pub unsafe extern "C" fn cache_cleanup2() {
    unlink(lfname_ptr());
}

#[export_name = "_Z13cache_cleanupiPv"]
pub unsafe extern "C" fn cache_cleanup(_ret: i32, _arg: *mut c_void) {
    unlink(lfname_ptr());
}

/// `void cache_list::create_lcache()` (cache.c:1073). The HEADLESS build honours ABUSE_TMP_PATH.
#[export_name = "_ZN10cache_list13create_lcacheEv"]
pub unsafe extern "C" fn cache_list_create_lcache(this: *mut cache_list) {
    let mut prefix: *mut i8 = c!("/tmp/"); // for UNIX store lisp cache in tmp dir
    // concurrent oracle runs must not share one scratch file
    if !getenv(c!("ABUSE_TMP_PATH")).is_null() {
        prefix = getenv(c!("ABUSE_TMP_PATH"));
    }
    let flags = O_CREAT | O_RDWR;

    let mut cfail: i32 = 1;
    let mut num: i32 = 0;
    loop {
        sprintf(lfname_ptr(), c!("%slcache%02d.tmp"), prefix, num);

        // can we get exclusive rights to this file?
        let fd = open(lfname_ptr(), flags, 0o777u32);
        if fd < 0 {
            close(fd);
        } else {
            cfail = 0;
        }

        if cfail != 0 {
            num += 1;
        }
        if !(cfail != 0 && num < 15) {
            break;
        }
    }
    if cfail != 0 {
        fprintf(
            stderr,
            concat!(
                "Error : Unable to open cache file for compiled code.\n",
                "        Please delete all files named lcacheXX.tmp\n",
                "        and make sure you have write permission to\n",
                "        directory (%s)\n",
                "\0"
            )
            .as_ptr() as *const i8,
            prefix,
        );
        exit(0);
    } else {
        // exit_proc(cache_cleanup,cache_cleanup2) with HAVE_ATEXIT: make sure this file gets deleted on exit
        atexit(cache_cleanup2);
    }
    (*this).lcache_number = -1;
}

/// `cache_list::cache_list()` body (shim/cache.cc forwards here) (cache.c:1106)
#[no_mangle]
pub unsafe extern "C" fn abuse_cache_list_init(this: *mut cache_list) {
    // start out with a decent sized cache buffer because it's going to get allocated anyway.
    (*this).total = 0;
    (*this).list = null_mut();
    (*this).last_registered = -1;
    (*this).cache_file = null_mut();
    (*this).fp = null_mut();
    (*this).last_access = 1;
    (*this).used = 0;
    (*this).ful = 0;
    (*this).last_dir = null_mut();
    (*this).last_file = -1;
    (*this).prof_data = null_mut();
    (*this).cache_read_file = null_mut();
    cache_list_create_lcache(this);
}

/// `void cache_list::empty()` (cache.c:745 in the source order of the file)
#[export_name = "_ZN10cache_list5emptyEv"]
pub unsafe extern "C" fn cache_list_empty(this: *mut cache_list) {
    let mut i = 0;
    while i < (*this).total {
        if (*item(this, i)).file_number >= 0 && (*item(this, i)).last_access != -1 {
            cache_list_unmalloc(this, item(this, i));
        }
        i += 1;
    }
    jfree((*this).list as *mut c_void);
    if !(*this).fp.is_null() {
        delete_bfile((*this).fp);
    }
    if !(*this).last_dir.is_null() {
        abuse_cache_delete_sd((*this).last_dir);
    }
    if !(*this).cache_file.is_null() {
        delete_bfile((*this).cache_file);
        (*this).cache_file = null_mut();
    }
    unlink(lfname_ptr());

    if !(*this).prof_data.is_null() {
        op_delete((*this).prof_data as *mut c_void); // C++ `delete prof_data` on an int*
        (*this).prof_data = null_mut();
    }

    (*this).total = 0; // reinitalize
    (*this).list = null_mut();
    (*this).last_registered = -1;
    (*this).cache_file = null_mut();
    (*this).fp = null_mut();
    if !(*this).cache_read_file.is_null() {
        delete_bfile((*this).cache_read_file);
        (*this).cache_read_file = null_mut();
    }

    (*this).last_access = 1;
    (*this).used = 0;
    (*this).ful = 0;
    (*this).last_dir = null_mut();
    (*this).last_file = -1;
    (*this).prof_data = null_mut();
}

/// `int cache_list::full()` (chars/cache.hpp inline): returns and clears `ful`
unsafe fn full(this: *mut cache_list) -> i32 {
    if (*this).ful != 0 {
        (*this).ful = 0;
        1
    } else {
        0
    }
}

/// `void cache_list::load_cache_prof_info(char *filename, level *lev)` (cache.c:1134)
#[export_name = "_ZN10cache_list20load_cache_prof_infoEPcP5level"]
pub unsafe extern "C" fn cache_list_load_cache_prof_info(this: *mut cache_list, filename: *mut i8, lev: *mut level) {
    let mut j = 0;
    while j < (*this).total {
        if (*item(this, j)).last_access >= 0 {
            // reset all loaded cache items to 0, all non-load to -1
            (*item(this, j)).last_access = 0;
        }
        j += 1;
    }

    cache_list_preload_cache(this, lev); // preliminary guesses at stuff to load

    let mut load_fail: i32 = 1;
    let fp = open_file(filename, c!("rb"));
    if abuse_cache_open_failure(fp) == 0 {
        let sd = abuse_cache_new_sd(fp); // spec_directory sd(fp), a stack object in C++
        let se = sd_find(sd, c!("cache profile info")); // see if the cache profile info is in the file
        if !se.is_null() {
            bf_seek(fp, (*se).offset as i32, 0);

            let mut name = [0i8; 255];
            let mut tnames: i32 = 0;
            let mut fnum_remap: *mut i32;

            tnames = bf_read_short(fp) as i32;
            if tnames != 0 {
                // make sure there isn't bad info in the file
                fnum_remap = jmalloc(tnames.wrapping_mul(4), c!("pfname remap")) as *mut i32;

                let mut i = 0;
                while i < tnames {
                    let len = bf_read_byte(fp);
                    bf_read(fp, name.as_mut_ptr() as *mut c_void, len as u32);
                    *fnum_remap.offset(i as isize) = -1; // initialize the map to no-map

                    let mut j = 0;
                    while j < (*crc_man_ptr()).total_files {
                        if strcmp(crc_manager_get_filename(crc_man_ptr(), j), name.as_ptr()) == 0 {
                            *fnum_remap.offset(i as isize) = j;
                        }
                        j += 1;
                    }
                    i += 1;
                }

                let tsaved = bf_read_long(fp) as i32;

                let priority = jmalloc(tsaved.wrapping_mul(4), c!("priorities")) as *mut i32;
                memset(priority as *mut c_void, 0xff, (tsaved as u32).wrapping_mul(4)); // initialize to -1
                let mut tmatches: i32 = 0;

                sorted_id_list = jmalloc((*this).total.wrapping_mul(4), c!("sorted ids")) as *mut i32;
                let mut j = 0;
                while j < (*this).total {
                    *sorted_id_list.offset(j as isize) = j;
                    j += 1;
                }
                qsort(
                    sorted_id_list as *mut c_void,
                    (*this).total as u32,
                    4,
                    s_offset_compare,
                );

                let mut i: i32 = 0;
                while i < tsaved {
                    let _type = bf_read_byte(fp);
                    let mut file_num = bf_read_short(fp) as i16;
                    if (file_num as i32) >= tnames {
                        // bad data?
                        file_num = -1;
                    } else {
                        file_num = *fnum_remap.offset(file_num as isize) as i16;
                    }

                    let offset = bf_read_long(fp) as i32;

                    // search for a match
                    let j = cache_list_search(this, sorted_id_list, file_num as u16, offset);
                    if j != -1 {
                        if (*item(this, j)).last_access < 0 {
                            // if not loaded
                            (*item(this, j)).last_access = -2; // mark as needing loading
                        } else {
                            (*item(this, j)).last_access = 2; // mark as loaded and needing to stay that way
                        }
                        *priority.offset(i as isize) = j;
                        tmatches += 1;
                    }
                    i += 1;
                }

                jfree(sorted_id_list as *mut c_void); // was used for searching, no longer needed

                let mut j = 0;
                while j < (*this).total {
                    if (*item(this, j)).last_access == 0 {
                        // free any cache entries that are not accessed at all in the level
                        cache_list_unmalloc(this, item(this, j));
                    }
                    j += 1;
                }

                (*this).ful = 0;
                let mut tcached = 0;
                let mut j = 0;
                while j < (*this).total {
                    // now load all of the objects until full
                    let me = item(this, j);
                    if (*me).file_number >= 0 && (*me).last_access == -2 {
                        (*me).last_access = -1;
                        if (*this).ful == 0 {
                            cache_list_load_one(this, j, (*me).type_ as i32);
                            tcached += 1;
                        }
                    }
                    j += 1;
                }
                let _ = tcached;
                load_fail = 0;

                if tsaved > tmatches {
                    tmatches = tsaved.wrapping_add(1);
                }

                (*this).last_access = tmatches.wrapping_add(1);
                let mut i: i32 = 0;
                while i < tsaved {
                    // reorder the last access of each cache to reflect prioirties
                    if *priority.offset(i as isize) != -1 {
                        let p = *priority.offset(i as isize);
                        if (*item(this, p)).last_access != -1 {
                            // make sure this wasn't the last item
                            (*item(this, p)).last_access = tmatches;
                            tmatches -= 1;
                        }
                    }
                    i += 1;
                }

                jfree(priority as *mut c_void);
                jfree(fnum_remap as *mut c_void);
            }
        }
        abuse_cache_delete_sd(sd);
    }

    if load_fail != 0 {
        // no cache file, go solely on above gueses
        // now load all of the objects until full, don't free old stuff
        let mut j = 0;
        while j < (*this).total {
            let me = item(this, j);
            if (*me).file_number >= 0 && (*me).last_access == -2 {
                (*me).last_access = -1;
                if (*this).ful == 0 {
                    cache_list_load_one(this, j, (*me).type_ as i32);
                }
            }
            j += 1;
        }
        if full(this) != 0 {
            dprintf(c!("Cache filled while loading\n"));
        }
    }
    delete_bfile(fp);
}

/// The `switch (list[j].type)` of load_cache_prof_info (cache.c:1205 and 1260).
unsafe fn cache_list_load_one(this: *mut cache_list, j: i32, ty: i32) {
    match ty {
        SPEC_BACKTILE => {
            cache_list_backt(this, j);
        }
        SPEC_FORETILE => {
            cache_list_foret(this, j);
        }
        SPEC_CHARACTER | SPEC_CHARACTER2 => {
            cache_list_fig(this, j);
        }
        SPEC_IMAGE => {
            cache_list_img(this, j);
        }
        SPEC_PARTICLE => {
            cache_list_part(this, j);
        }
        SPEC_EXTERN_SFX => {
            cache_list_sfx(this, j);
        }
        SPEC_EXTERNAL_LCACHE => {
            cache_list_lblock(this, j);
        }
        SPEC_PALETTE => {
            cache_list_ctint(this, j);
        }
        _ => {}
    }
}

// ---- accessors (cache.cc: ptr stack moved from shim/common/tramp_cache.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_cache_pop_ref() { crate::ports::lisp_gc::ptr_pop1() }

#[no_mangle]
pub unsafe extern "C" fn abuse_cache_push_ref(r: *mut *mut c_void) { crate::ports::lisp_gc::ptr_push(r) }

// ---- Itanium entry points and globals for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN11crc_managerC2Ev"]
pub unsafe extern "C" fn crc_manager_ctor_c2(this: *mut crc_manager) {
    abuse_crc_manager_init(this)
}
#[export_name = "_ZN11crc_managerC1Ev"]
pub unsafe extern "C" fn crc_manager_ctor_c1(this: *mut crc_manager) {
    abuse_crc_manager_init(this)
}
#[export_name = "_ZN10cache_listC2Ev"]
pub unsafe extern "C" fn cache_list_ctor_c2(this: *mut cache_list) {
    abuse_cache_list_init(this)
}
#[export_name = "_ZN10cache_listC1Ev"]
pub unsafe extern "C" fn cache_list_ctor_c1(this: *mut cache_list) {
    abuse_cache_list_init(this)
}
/// `cache_list::~cache_list() { }`
#[export_name = "_ZN10cache_listD2Ev"]
pub unsafe extern "C" fn cache_list_dtor_d2(_this: *mut cache_list) {}
#[export_name = "_ZN10cache_listD1Ev"]
pub unsafe extern "C" fn cache_list_dtor_d1(_this: *mut cache_list) {}
#[export_name = "_ZN10crced_fileC2EPc"]
pub unsafe extern "C" fn crced_file_ctor_c2(this: *mut crced_file, name: *mut i8) {
    abuse_crced_file_init(this, name)
}
#[export_name = "_ZN10crced_fileC1EPc"]
pub unsafe extern "C" fn crced_file_ctor_c1(this: *mut crced_file, name: *mut i8) {
    abuse_crced_file_init(this, name)
}
#[export_name = "_ZN10crced_fileD2Ev"]
pub unsafe extern "C" fn crced_file_dtor_d2(this: *mut crced_file) {
    abuse_crced_file_fini(this)
}
#[export_name = "_ZN10crced_fileD1Ev"]
pub unsafe extern "C" fn crced_file_dtor_d1(this: *mut crced_file) {
    abuse_crced_file_fini(this)
}

/// The C++ globals `cache_list cash` and `crc_manager crc_man` (were shim/cache.cc). Built by `static_init` in
/// game_main: crc_man first, as the C++ declaration order ran them.
#[no_mangle]
pub static mut crc_man: crc_manager = unsafe { core::mem::zeroed() };
#[no_mangle]
pub static mut cash: cache_list = unsafe { core::mem::zeroed() };

pub unsafe fn static_init() {
    abuse_crc_manager_init(&raw mut crc_man);
    abuse_cache_list_init(&raw mut cash);
}

// ---- new/delete of the classes the cache creates (formerly shim/common/tramp_cache.cc). `new X` is operator new
// followed by the exported constructor. `delete` of a class with a virtual destructor goes through its vtable
// (slot 2 for backtile and image, the deleting destructor; slot 9 for bFILE, slot 6 is open_failure), the others
// call D1 then operator delete, and char_tint has a trivial destructor.
use crate::ports::fileman::vfn;
use crate::ports::jmalloc::{operator_delete, operator_new};

/// bFILE::open_failure is virtual (slot 6).
unsafe fn abuse_cache_new_figure(fp: *mut bFILE, t: i32) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::figure::figure>() as u32);
    figure_ctor_c1(p, fp as *mut c_void, t);
    p
}
unsafe fn abuse_cache_new_backtile(fp: *mut bFILE) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::backtile::backtile>() as u32);
    backtile_ctor_c1(p, fp as *mut c_void);
    p
}
/// ~backtile() { delete im; }: backtile has no vptr; im is an image (virtual delete, slot 2), then operator delete.
unsafe fn abuse_cache_delete_backtile(p: *mut c_void) {
    if p.is_null() { return }
    let im = *((p as *mut u8).add(4) as *mut *mut c_void);
    if !im.is_null() { vfn::<unsafe extern "C" fn(*mut c_void)>(im, 2)(im) }
    operator_delete(p)
}
unsafe fn abuse_cache_new_foretile(fp: *mut bFILE) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::foretile::foretile>() as u32);
    foretile_ctor_c1(p, fp as *mut c_void);
    p
}
unsafe fn abuse_cache_new_image(fp: *mut bFILE) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::image::image>() as u32);
    image_ctor_c1(p, fp as *mut c_void);
    p
}
unsafe fn abuse_cache_delete_image(p: *mut c_void) {
    if !p.is_null() { vfn::<unsafe extern "C" fn(*mut c_void)>(p, 2)(p) }
}
unsafe fn abuse_cache_new_part(fp: *mut bFILE) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::particle::part_frame>() as u32);
    part_ctor_c1(p, fp as *mut c_void);
    p
}
unsafe fn abuse_cache_delete_part(p: *mut c_void) {
    if !p.is_null() { part_dtor_d1(p); operator_delete(p) }
}
unsafe fn abuse_cache_new_ctint(fp: *mut bFILE) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::char_tint::char_tint>() as u32);
    ctint_ctor_c1(p, fp as *mut c_void);
    p
}
unsafe fn abuse_cache_delete_ctint(p: *mut c_void) {
    if !p.is_null() { operator_delete(p) }
}
unsafe fn abuse_cache_new_sfx(fn_: *mut i8) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::sound::sound_effect>() as u32);
    sfx_ctor_c1(p, fn_);
    p
}
unsafe fn abuse_cache_delete_sfx(p: *mut c_void) {
    if !p.is_null() { sfx_dtor_d1(p); operator_delete(p) }
}
unsafe fn abuse_cache_new_crced(fn_: *mut i8) -> *mut crced_file {
    let p = operator_new(size_of::<crced_file>() as u32);
    crced_ctor_c1(p, fn_);
    p as *mut crced_file
}
unsafe fn abuse_cache_delete_crced(p: *mut crced_file) {
    if !p.is_null() { crced_dtor_d1(p as *mut c_void); operator_delete(p as *mut c_void) }
}

/// status_manager's virtuals in StatusVt order: push (0), update (1), pop (2).
unsafe fn abuse_cache_stat_push(msg: *mut i8) {
    vfn::<unsafe extern "C" fn(*mut c_void, *mut i8, *mut c_void)>(stat_man, 0)(stat_man, msg, null_mut())
}
unsafe fn abuse_cache_stat_update(pct: i32) {
    vfn::<unsafe extern "C" fn(*mut c_void, i32)>(stat_man, 1)(stat_man, pct)
}
unsafe fn abuse_cache_stat_pop() {
    vfn::<unsafe extern "C" fn(*mut c_void)>(stat_man, 2)(stat_man)
}

unsafe fn abuse_cache_new_jfile(name: *mut i8, mode: *mut i8) -> *mut bFILE {
    let p = operator_new(size_of::<crate::types::specs::jFILE>() as u32);
    jfile_ctor_c1(p, name, mode);
    p as *mut bFILE
}
unsafe fn abuse_cache_delete_bfile(f: *mut bFILE) {
    if !f.is_null() { vfn::<unsafe extern "C" fn(*mut c_void)>(f as *mut c_void, 9)(f as *mut c_void) }
}
/// bFILE::open_failure is virtual (slot 6).
pub(crate) unsafe fn abuse_cache_open_failure(f: *mut bFILE) -> i32 {
    vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 6)(f as *mut c_void)
}
unsafe fn abuse_cache_new_sd(fp: *mut bFILE) -> *mut spec_directory {
    let p = operator_new(size_of::<spec_directory>() as u32);
    sd_ctor_c1(p, fp as *mut c_void);
    p as *mut spec_directory
}
unsafe fn abuse_cache_delete_sd(sd: *mut spec_directory) {
    if !sd.is_null() { sd_dtor_d1(sd as *mut c_void); operator_delete(sd as *mut c_void) }
}
