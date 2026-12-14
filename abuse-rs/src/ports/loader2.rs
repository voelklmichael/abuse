//! abuse/src/loader2.c -- literal port of the asset loaders (load_image x2, use_file, done_file,
//! insert_tiles, load_tiles, load_data, load_script) and the globals this file defines.
//! `new`/`delete` of image, spec_directory and JCFont are written here (formerly shim/common/tramp_loader2.cc)
//! (or tramp_specs.cc / tramp_image.cc). Non-virtual C++ methods are called by their mangled names
//! (nm of the baseline loader2.o). `spec_directory sd(fp)` on the stack is built in place with its
//! C1 ctor and destroyed with D1, as g++ does.
//! Notes:
//! - No floating point (checked: no x87 instruction in the baseline loader2.o).
//! - Argument order: no call has two arguments with side effects (checked against the disassembly:
//!   every side-effecting call is the only one in its argument list), so right-to-left does not matter.
//! - Calls to `sprintf`/`strcpy` on fixed buffers use the `__*_chk` forms, as the baseline does.
//! - Preserved C++ bugs: insert_tiles prints the foreground range with `nbacktiles+bt-1`; insert_tiles
//!   registers background tiles with the name "foretile id array ptrs"; insert_tiles calls
//!   `printf("Warning : file %s has no ...")` with no argument (UB, prints whatever is on the stack);
//!   insert_tiles leaks fp when the file cannot be opened; load_tiles indexes backtiles/foretiles with
//!   a negative number if a tile name is "-N" (out of bounds, as in C++); load_data's `-lsf`/`-a`
//!   handling reads argv[i+1] without a bounds check.
//! - Known deviation: the fatal ERROR() message prints `__FILE__`, which is the path of this Rust file
//!   (the baseline prints the path of loader2.c). Only the text of a process-ending message differs.
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::backtile::backtile;
use crate::types::bfile::bFILE;
use crate::types::cons_cell::cons_cell;
use crate::types::foretile::foretile;
use crate::types::image::image;
use crate::types::spec_entry::spec_entry;
use crate::types::specs::spec_directory;
use crate::ports::specs::{abuse_bfile_open_failure, abuse_bfile_file_size, abuse_bfile_delete};

type P = *mut c_void;

// C string literal as *mut i8 (the C++ side takes char*).
macro_rules! c {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *mut i8
    };
}

// specs.hpp
const SPEC_IMAGE: i32 = 4;
const SPEC_FORETILE: u8 = 5;
const SPEC_BACKTILE: u8 = 6;

// ERROR(x,st) from macs.hpp: prints "Error on line %d of %s : %s" and exits.
const SRC_FILE: *const i8 = concat!(file!(), "\0").as_ptr() as *const i8;
macro_rules! error_check {
    ($cond:expr, $line:expr, $msg:expr) => {
        if !($cond) {
            printf(c!("Error on line %d of %s : %s\n"), $line, SRC_FILE, $msg);
            exit(1);
        }
    };
}

// ---------------------------------------------------------------- globals defined in loader2.c
// loader2.c:9..
#[no_mangle]
pub static mut prop: P = null_mut();
#[no_mangle]
pub static mut backtiles: *mut i32 = null_mut();
#[no_mangle]
pub static mut foretiles: *mut i32 = null_mut();
#[no_mangle]
pub static mut big_font: P = null_mut();
#[no_mangle]
pub static mut console_font: P = null_mut();
#[no_mangle]
pub static mut nforetiles: i32 = 0;
#[no_mangle]
pub static mut nbacktiles: i32 = 0;
#[no_mangle]
pub static mut f_wid: i32 = 0;
#[no_mangle]
pub static mut f_hi: i32 = 0;
#[no_mangle]
pub static mut b_wid: i32 = 0;
#[no_mangle]
pub static mut b_hi: i32 = 0;
#[no_mangle]
pub static mut total_songs: i32 = 0;
#[no_mangle]
pub static mut sfx_volume: i32 = 0;
#[no_mangle]
pub static mut music_volume: i32 = 0;
#[no_mangle]
pub static mut sound_avail: i32 = 0;
#[no_mangle]
pub static mut current_song: P = null_mut();
#[no_mangle]
pub static mut current_start_type: u16 = 0;
#[no_mangle]
pub static mut start_position_type: u16 = 0;
#[no_mangle]
pub static mut last_start_number: u16 = 0;
#[no_mangle]
pub static mut light_buttons: [i32; 13] = [0; 13];
#[no_mangle]
pub static mut joy_picts: [i32; 18] = [0; 18];
#[no_mangle]
pub static mut pal: P = null_mut();
#[no_mangle]
pub static mut big_font_pict: i32 = -1;
#[no_mangle]
pub static mut small_font_pict: i32 = -1;
#[no_mangle]
pub static mut console_font_pict: i32 = -1;
#[no_mangle]
pub static mut cdc_logo: i32 = 0;
#[no_mangle]
pub static mut title_screen: i32 = 0;
#[no_mangle]
pub static mut color_table: P = null_mut();
#[no_mangle]
pub static mut border_tile: i32 = 0;
#[no_mangle]
pub static mut window_texture: i32 = 0;
#[no_mangle]
pub static mut raise_volume: i32 = 0;
#[no_mangle]
pub static mut lower_volume: i32 = 0;
#[no_mangle]
pub static mut record_button: i32 = 0;
#[no_mangle]
pub static mut play_button: i32 = 0;
#[no_mangle]
pub static mut music_button: i32 = 0;
#[no_mangle]
pub static mut sfx_button: i32 = 0;
#[no_mangle]
pub static mut window_colors: i32 = 0;
#[no_mangle]
pub static mut pause_image: i32 = 0;
#[no_mangle]
pub static mut damage_pict: i32 = 0;
#[no_mangle]
pub static mut block_pict: i32 = 0;
#[no_mangle]
pub static mut vmm_image: i32 = 0;
#[no_mangle]
pub static mut earth: i32 = 0;
#[no_mangle]
pub static mut earth_mask: i32 = 0;
#[no_mangle]
pub static mut clouds: i32 = 0;
#[no_mangle]
pub static mut numbers: [i32; 10] = [0; 10];
#[no_mangle]
pub static mut ok_button: i32 = 0;
#[no_mangle]
pub static mut cancel_button: i32 = 0;
#[no_mangle]
pub static mut start_running: i32 = 0;
#[no_mangle]
pub static mut c_mouse1: i32 = 0;
#[no_mangle]
pub static mut c_mouse2: i32 = 0;
#[no_mangle]
pub static mut c_normal: i32 = 0;
#[no_mangle]
pub static mut c_target: i32 = 0;
#[no_mangle]
pub static mut bg_xmul: i32 = 0;
#[no_mangle]
pub static mut bg_xdiv: i32 = 0;
#[no_mangle]
pub static mut bg_ymul: i32 = 0;
#[no_mangle]
pub static mut bg_ydiv: i32 = 0;
#[no_mangle]
pub static mut mouse_scrolling: i8 = 0;
#[no_mangle]
pub static mut palettes_locked: i8 = 1;
#[no_mangle]
pub static mut view_shift_disabled: i8 = 0;
#[no_mangle]
pub static mut light_connection_color: i32 = 0;
#[no_mangle]
pub static mut lsf: [i8; 256] = {
    let mut a = [0i8; 256];
    let s = b"abuse.lsp";
    let mut i = 0;
    while i < s.len() {
        a[i] = s[i] as i8;
        i += 1;
    }
    a
};

// ---------------------------------------------------------------- C++ symbols used
extern "C" {
    static mut cash: u8; // cache_list cash: only its address is used as `this`
    static mut sd_cache: u8; // spec_directory_cache sd_cache (specache.rs): only its address is used
    static mut sbar: u8; // status_bar sbar: only its address is used
    static mut scale_mult: i32;
    static mut scale_div: i32;
    static mut past_startup: i32;
    static mut total_objects: i32;
    static mut total_weapons: i32;
    static mut weapon_types: *mut i32;
    static mut object_names: *mut *mut i8;
    static mut figures: P;
    static mut net_server: P;
    static mut true_symbol: P;
    static mut l_undefined: P;
    static mut l_empty_cache: P;
    static mut l_title_screen: P;
    static mut l_cdc_logo: P;
    static mut l_help_screens: P;
    static mut fnt6x13: u8; // unsigned char fnt6x13[192*104]: only its address is used
    static mut help_screens: *mut i32;
    static mut total_help_screens: i32;

    #[link_name = "_Z10resize_tmpi"]
    fn resize_tmp(n: i32);
    #[link_name = "_Z9clear_tmpv"]
    fn clear_tmp();
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: P) -> P;
    #[link_name = "_Z13compiled_initv"]
    fn compiled_init();
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(x: P) -> *mut i8;
    #[link_name = "_Z14get_remote_lsfP11net_addressPc"]
    fn get_remote_lsf(addr: P, filename: *mut i8) -> i32;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut i8) -> P;
    #[link_name = "_Z16set_symbol_valuePvS_"]
    fn set_symbol_value(sym: P, v: P);
    #[link_name = "_Z17load_number_iconsv"]
    fn load_number_icons();
    #[link_name = "_Z4evalPv"]
    fn eval(x: P) -> P;
    #[link_name = "_Z4lcarPv"]
    fn lcar(x: P) -> P;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(x: P) -> P;
    #[link_name = "_Z7compileRPc"]
    fn compile(cs: *mut *mut i8) -> P;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const i8, ...);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *mut i8) -> P;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: P, size: i32, what: *mut i8) -> P;
    #[link_name = "_Z9net_startv"]
    fn net_start() -> i32;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *mut i8, mode: *mut i8) -> *mut bFILE;

    // cache.hpp: cache_list (non-inline methods)
    #[link_name = "_ZN10cache_list10reg_objectEPcPvii"]
    fn cache_reg_object(this: P, filename: *mut i8, object: P, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: P, filename: *mut i8, name: *mut i8, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list5unregEi"]
    fn cache_unreg(this: P, id: i32);
    #[link_name = "_ZN10cache_list5foretEi"]
    fn cache_foret(this: P, id: i32) -> *mut foretile;
    #[link_name = "_ZN10cache_list5backtEi"]
    fn cache_backt(this: P, id: i32) -> *mut backtile;

    // status_bar, spec_directory, spec_directory_cache, bFILE, image: non-inline methods
    #[link_name = "_ZN10status_bar4loadEv"]
    fn sbar_load(this: P);
    #[link_name = "_ZN14spec_directoryC1EP5bFILE"]
    fn spec_directory_ctor(this: *mut spec_directory, fp: *mut bFILE);
    #[link_name = "_ZN14spec_directoryD1Ev"]
    fn spec_directory_dtor(this: *mut spec_directory);
    #[link_name = "_ZN20spec_directory_cache4loadEP5bFILE"]
    fn sd_cache_load(this: P, fp: *mut bFILE);
    #[link_name = "_ZN20spec_directory_cache4saveEP5bFILE"]
    fn sd_cache_save(this: P, fp: *mut bFILE);
    #[link_name = "_ZN20spec_directory_cache5clearEv"]
    fn sd_cache_clear(this: P);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: P, n: u32) -> i32;
    #[link_name = "_ZN5image6resizeEss"]
    fn image_resize(this: *mut image, w: i16, h: i16);


    // libc
    fn printf(fmt: *const i8, ...) -> i32;
    fn sscanf(s: *const i8, fmt: *const i8, ...) -> i32;
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn memset(p: P, c: i32, n: usize) -> P;
    fn exit(code: i32) -> !;
    fn __sprintf_chk(s: *mut i8, flag: i32, slen: usize, fmt: *const i8, ...) -> i32;
    fn __strcpy_chk(dst: *mut i8, src: *const i8, dlen: usize) -> *mut i8;
}

#[inline]
unsafe fn cash_p() -> P {
    addr_of_mut!(cash) as P
}

#[inline]
unsafe fn sd_cache_p() -> P {
    addr_of_mut!(sd_cache) as P
}

// cash.reg(filename, name, type=-1, rm_dups=0) with the header defaults made explicit
#[inline]
unsafe fn reg(filename: *mut i8, name: *mut i8, ty: i32, rm_dups: i32) -> i32 {
    cache_reg(cash_p(), filename, name, ty, rm_dups)
}

// CAR(x)/CDR(x) of lisp.hpp: ((cons_cell *)x)->car / cdr
#[inline]
unsafe fn car(x: P) -> P {
    (*(x as *mut cons_cell)).car
}

#[inline]
unsafe fn cdr(x: P) -> P {
    (*(x as *mut cons_cell)).cdr
}

// loader2.c:23
#[export_name = "_Z10load_imageP10spec_entryP5bFILE"]
pub unsafe extern "C" fn load_image_spec(e: *mut spec_entry, fp: *mut bFILE) -> *mut image {
    let im = abuse_loader2_new_image_spec(e, fp);
    if scale_mult != 1 || scale_div != 1 {
        let w = ((*im).w as i32).wrapping_mul(scale_mult).wrapping_div(scale_div) as i16;
        let h = ((*im).h as i32).wrapping_mul(scale_mult).wrapping_div(scale_div) as i16;
        image_resize(im, w, h);
    }
    im
}

// loader2.c:30
#[export_name = "_Z10load_imageP5bFILE"]
pub unsafe extern "C" fn load_image(fp: *mut bFILE) -> *mut image {
    let im = abuse_loader2_new_image_fp(fp);
    if scale_mult != 1 || scale_div != 1 {
        let w = ((*im).w as i32).wrapping_mul(scale_mult).wrapping_div(scale_div) as i16;
        let h = ((*im).h as i32).wrapping_mul(scale_mult).wrapping_div(scale_div) as i16;
        image_resize(im, w, h);
    }
    im
}

// loader2.c:39
#[export_name = "_Z8use_filePcRP5bFILERP14spec_directory"]
pub unsafe extern "C" fn use_file(filename: *mut i8, fp: *mut *mut bFILE, sd: *mut *mut spec_directory) {
    let mut fn_buf = [0i8; 100];
    *fp = open_file(filename, c!("rb"));
    if abuse_bfile_open_failure(*fp) != 0 {
        abuse_bfile_delete(*fp);
        __sprintf_chk(fn_buf.as_mut_ptr(), 1, 100, c!("art/%s"), filename);
        *fp = open_file(fn_buf.as_mut_ptr(), c!("rb"));
        if abuse_bfile_open_failure(*fp) != 0 {
            printf(c!("Unable to open file %s\n"), filename);
            abuse_bfile_delete(*fp);
            exit(1);
        }
    }
    *sd = abuse_loader2_new_spec_directory(*fp);
}

// loader2.c:58
#[export_name = "_Z9done_fileRP5bFILERP14spec_directory"]
pub unsafe extern "C" fn done_file(fp: *mut *mut bFILE, sd: *mut *mut spec_directory) {
    abuse_bfile_delete(*fp);
    abuse_loader2_delete_spec_directory(*sd);
}

// loader2.c:65
#[export_name = "_Z12insert_tilesPc"]
pub unsafe extern "C" fn insert_tiles(filename: *mut i8) {
    let fp = open_file(filename, c!("rb"));
    if abuse_bfile_open_failure(fp) == 0 {
        let mut ft: i32 = 0;
        let mut bt: i32 = 0;
        let mut sd_mem = MaybeUninit::<spec_directory>::uninit();
        let sd = sd_mem.as_mut_ptr();
        spec_directory_ctor(sd, fp); // spec_directory sd(fp);
        abuse_bfile_delete(fp);
        let mut i: i32 = 0;
        while i < (*sd).total {
            let se = *(*sd).entries.offset(i as isize);
            if (*se).type_ == SPEC_FORETILE {
                ft += 1;
            } else if (*se).type_ == SPEC_BACKTILE {
                bt += 1;
            }
            i += 1;
        }
        if bt != 0 {
            printf(
                c!("%s : adding %d background tiles (range %d-%d)\n"),
                filename,
                bt,
                nbacktiles,
                nbacktiles.wrapping_add(bt).wrapping_sub(1),
            );
        }
        if ft != 0 {
            // C++ bug kept: the foreground range uses bt
            printf(
                c!("%s : adding %d foreground tiles (range %d-%d)\n"),
                filename,
                ft,
                nforetiles,
                nforetiles.wrapping_add(bt).wrapping_sub(1),
            );
        }
        if ft == 0 && bt == 0 {
            // C++ bug kept: %s has no argument
            printf(c!("Warning : file %s has no background or foreground tiles\n"));
        } else {
            let mut fon = nforetiles;
            let mut bon = nbacktiles;
            if ft != 0 {
                foretiles = jrealloc(
                    foretiles as P,
                    4i32.wrapping_mul(nforetiles.wrapping_add(ft)),
                    c!("foretile id array ptrs"),
                ) as *mut i32;
            }
            if bt != 0 {
                backtiles = jrealloc(
                    backtiles as P,
                    4i32.wrapping_mul(nbacktiles.wrapping_add(bt)),
                    c!("foretile id array ptrs"),
                ) as *mut i32;
            }
            i = 0;
            while i < (*sd).total {
                let se = *(*sd).entries.offset(i as isize);
                if (*se).type_ == SPEC_FORETILE {
                    *foretiles.offset(fon as isize) = reg(filename, (*se).name, -1, 0);
                    fon += 1;
                    nforetiles += 1;
                }
                if (*se).type_ == SPEC_BACKTILE {
                    *backtiles.offset(bon as isize) = reg(filename, (*se).name, -1, 0);
                    bon += 1;
                    nbacktiles += 1;
                }
                i += 1;
            }
        }
        spec_directory_dtor(sd);
    } else {
        printf(c!("Warning : insert_tiles -> file %s could not be read from\n"), filename);
    }
}

// loader2.c:125
#[export_name = "_Z10load_tilesPv"]
pub unsafe extern "C" fn load_tiles(file_list: P) {
    let mut num: i32 = 0;
    let old_fsize = nforetiles;
    let old_bsize = nbacktiles;

    let mut fl = file_list;
    while !fl.is_null() {
        let fp = open_file(lstring_value(lcar(fl)), c!("rb"));
        if abuse_bfile_open_failure(fp) != 0 {
            printf(c!("Warning : open %s for reading\n"), lstring_value(lcar(fl)));
            abuse_bfile_delete(fp);
        } else {
            let sd = abuse_loader2_new_spec_directory(fp);
            abuse_bfile_delete(fp);
            let mut i: i32 = 0;
            while i < (*sd).total {
                let spe = *(*sd).entries.offset(i as isize);
                match (*spe).type_ {
                    SPEC_BACKTILE => {
                        if sscanf((*spe).name, c!("%d"), &mut num as *mut i32) == 0 {
                            printf(c!("Warning : background tile %s has no number\n"), (*spe).name);
                        } else if nbacktiles <= num {
                            nbacktiles = num.wrapping_add(1);
                        }
                    }
                    SPEC_FORETILE => {
                        if sscanf((*spe).name, c!("%d"), &mut num as *mut i32) == 0 {
                            printf(c!("Warning : foreground tile %s has no number\n"), (*spe).name);
                        } else if nforetiles <= num {
                            nforetiles = num.wrapping_add(1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            abuse_loader2_delete_spec_directory(sd);
        }
        fl = lcdr(fl);
    }

    // enlarge the arrays if needed.
    if nbacktiles > old_bsize {
        backtiles = jrealloc(backtiles as P, 4i32.wrapping_mul(nbacktiles), c!("backtile id array ptrs")) as *mut i32;
        memset(
            backtiles.offset(old_bsize as isize) as P,
            -1,
            (nbacktiles.wrapping_sub(old_bsize) as usize).wrapping_mul(4),
        );
    }
    if nforetiles > old_fsize {
        foretiles = jrealloc(foretiles as P, 4i32.wrapping_mul(nforetiles), c!("foretile id array ptrs")) as *mut i32;
        memset(
            foretiles.offset(old_fsize as isize) as P,
            -1,
            (nforetiles.wrapping_sub(old_fsize) as usize).wrapping_mul(4),
        );
    }

    // now load them up
    let mut fl = file_list;
    while !fl.is_null() {
        let fname = lstring_value(lcar(fl));
        let fp = open_file(fname, c!("rb"));
        if abuse_bfile_open_failure(fp) == 0 {
            let sd = abuse_loader2_new_spec_directory(fp);
            abuse_bfile_delete(fp);
            let mut i: i32 = 0;
            while i < (*sd).total {
                let spe = *(*sd).entries.offset(i as isize);
                match (*spe).type_ {
                    SPEC_BACKTILE => {
                        if sscanf((*spe).name, c!("%d"), &mut num as *mut i32) != 0 {
                            if *backtiles.offset(num as isize) >= 0 {
                                dprintf(c!("Warning : background tile %d redefined\n"), num);
                                cache_unreg(cash_p(), *backtiles.offset(num as isize));
                            }
                            *backtiles.offset(num as isize) = reg(fname, (*spe).name, SPEC_BACKTILE as i32, 0);
                        }
                    }
                    SPEC_FORETILE => {
                        if sscanf((*spe).name, c!("%d"), &mut num as *mut i32) != 0 {
                            if *foretiles.offset(num as isize) >= 0 {
                                dprintf(c!("Warning : foreground tile %d redefined\n"), num);
                                cache_unreg(cash_p(), *foretiles.offset(num as isize));
                            }
                            *foretiles.offset(num as isize) = reg(fname, (*spe).name, SPEC_FORETILE as i32, 0);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            abuse_loader2_delete_spec_directory(sd);
        } else {
            abuse_bfile_delete(fp);
        }
        fl = lcdr(fl);
    }
}

// loader2.c:264
#[export_name = "_Z9load_dataiPPc"]
pub unsafe extern "C" fn load_data(argc: i32, argv: *mut *mut i8) {
    total_objects = 0;
    total_weapons = 0;
    weapon_types = null_mut();

    figures = null_mut();
    nforetiles = 0;
    nbacktiles = 0;
    foretiles = null_mut();
    backtiles = null_mut();
    pal = null_mut();
    color_table = null_mut();

    let mut should_save_sd_cache: i32 = 0;

    {
        let load = open_file(c!("sd_cache.tmp"), c!("rb"));
        if abuse_bfile_open_failure(load) == 0 {
            sd_cache_load(sd_cache_p(), load);
        } else {
            should_save_sd_cache = 1;
        }
        abuse_bfile_delete(load);
    }

    if net_start() == 0 {
        // don't let them specify a startup file we are connect elsewhere
        let mut i: i32 = 1;
        while i < argc {
            if strcmp(*argv.offset(i as isize), c!("-lsf")) == 0 {
                i += 1;
                __strcpy_chk(addr_of_mut!(lsf) as *mut i8, *argv.offset(i as isize), 256);
            }
            if strcmp(*argv.offset(i as isize), c!("-a")) == 0 {
                i += 1;
                __sprintf_chk(
                    addr_of_mut!(lsf) as *mut i8,
                    1,
                    256,
                    c!("addon/%s/%s.lsp"),
                    *argv.offset(i as isize),
                    *argv.offset(i as isize),
                );
            }
            i += 1;
        }
    } else if get_remote_lsf(net_server, addr_of_mut!(lsf) as *mut i8) == 0 {
        dprintf(c!("Unable to get remote lsf from %s\n"), net_server);
        exit(0);
    }
    let mut prog = [0i8; 100];
    let mut cs: *mut i8;

    c_mouse1 = reg(c!("art/dev.spe"), c!("c_mouse1"), SPEC_IMAGE, 0);
    c_mouse2 = reg(c!("art/dev.spe"), c!("c_mouse2"), SPEC_IMAGE, 0);
    c_normal = reg(c!("art/dev.spe"), c!("c_normal"), SPEC_IMAGE, 0);
    c_target = reg(c!("art/dev.spe"), c!("c_target"), SPEC_IMAGE, 0);

    __sprintf_chk(prog.as_mut_ptr(), 1, 100, c!("(load \"%s\")\n"), addr_of_mut!(lsf) as *mut i8);

    cs = prog.as_mut_ptr();
    if eval(compile(&mut cs as *mut *mut i8)) == null_mut() {
        printf(c!("unable to open file '%s'\n"), addr_of_mut!(lsf) as *mut i8);
        exit(0);
    }
    compiled_init();
    clear_tmp();
    resize_tmp(0x4000);

    dprintf(c!("engine : registering base graphics\n"));
    for z in 0..=11i32 {
        let mut nm = [0i8; 10];
        __sprintf_chk(nm.as_mut_ptr(), 1, 10, c!("l%d"), z);
        light_buttons[z as usize] = reg(c!("art/dev.spe"), nm.as_mut_ptr(), SPEC_IMAGE, 0);
    }

    let tmp_image = abuse_loader2_new_image_wh(192, 104, addr_of_mut!(fnt6x13) as *mut u8, 0);
    big_font = abuse_loader2_new_jcfont(tmp_image);
    abuse_loader2_delete_image(tmp_image);

    // char *ff; if (DEFINEDP(symbol_value(make_find_symbol("frame_file")))) ... else ff="art/frame.spe";
    let ff: *mut i8 = if symbol_value(make_find_symbol(c!("frame_file"))) != l_undefined {
        lstring_value(symbol_value(make_find_symbol(c!("frame_file"))))
    } else {
        c!("art/frame.spe")
    };

    ok_button = reg(ff, c!("dev_ok"), SPEC_IMAGE, 0);
    cancel_button = reg(ff, c!("cancel"), SPEC_IMAGE, 0);

    lower_volume = reg(ff, c!("lower_volume"), SPEC_IMAGE, 0);
    raise_volume = reg(ff, c!("raise_volume"), SPEC_IMAGE, 0);
    music_button = reg(ff, c!("music"), SPEC_IMAGE, 0);
    sfx_button = reg(ff, c!("sound_fx"), SPEC_IMAGE, 0);
    record_button = reg(ff, c!("record"), SPEC_IMAGE, 0);
    play_button = reg(ff, c!("play"), SPEC_IMAGE, 0);
    window_colors = reg(ff, c!("window_colors"), SPEC_IMAGE, 0);
    pause_image = reg(ff, c!("pause_image"), SPEC_IMAGE, 0);
    vmm_image = reg(ff, c!("vmm"), SPEC_IMAGE, 0);
    border_tile = reg(ff, c!("border_tile"), SPEC_IMAGE, 0);
    window_texture = reg(ff, c!("window_texture"), SPEC_IMAGE, 0);

    help_screens = null_mut();
    total_help_screens = 0;

    if symbol_value(l_help_screens) != l_undefined {
        let mut v = symbol_value(l_help_screens);
        let hff = lstring_value(car(v));
        v = cdr(v);
        total_help_screens = 0;
        while !v.is_null() {
            total_help_screens += 1;
            v = cdr(v);
        }
        if total_help_screens != 0 {
            help_screens = jmalloc(4i32.wrapping_mul(total_help_screens), c!("help image ids")) as *mut i32;
            v = cdr(symbol_value(l_help_screens));
            let mut i: i32 = 0;
            while !v.is_null() {
                *help_screens.offset(i as isize) = reg(hff, lstring_value(car(v)), SPEC_IMAGE, 0);
                v = cdr(v);
                i += 1;
            }
        } else {
            dprintf(c!("Warning no help images following filename\n"));
        }
    }

    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), c!("-ec")) == 0 {
            set_symbol_value(l_empty_cache, true_symbol);
        }
        if strcmp(*argv.offset(i as isize), c!("-t")) == 0 {
            i += 1;
            insert_tiles(*argv.offset(i as isize));
        }
        i += 1;
    }

    if symbol_value(l_title_screen) != l_undefined {
        title_screen = cache_reg_object(cash_p(), null_mut(), symbol_value(l_title_screen), SPEC_IMAGE, 1);
    } else {
        title_screen = -1;
    }

    if symbol_value(l_cdc_logo) != l_undefined {
        cdc_logo = cache_reg_object(cash_p(), null_mut(), symbol_value(l_cdc_logo), SPEC_IMAGE, 1);
    } else {
        cdc_logo = -1;
    }

    start_position_type = 0xffff;
    i = 0;
    while i < total_objects {
        if strcmp(*object_names.offset(i as isize), c!("START")) == 0 {
            start_position_type = i as u16;
        }
        i += 1;
    }
    if start_position_type == 0xffff {
        printf(c!("No object named START, cannot start game.\n"));
        exit(0);
    }

    sbar_load(addr_of_mut!(sbar) as P);

    load_number_icons();

    error_check!(nbacktiles != 0, 433, c!("No background tiles defined!"));
    error_check!(nforetiles != 0, 434, c!("No foreground tiles defined!"));
    error_check!(*foretiles.offset(0) >= 0, 435, c!("No black (0) foreground tile defined!"));
    error_check!(*backtiles.offset(0) >= 0, 436, c!("No black (0) background tile defined!"));
    error_check!(
        big_font_pict != -1 || small_font_pict != -1,
        437,
        c!("No font loaded (use load_big_font or load_small_font)!")
    );
    let ft = cache_foret(cash_p(), *foretiles.offset(0));
    f_wid = (*(*ft).im).w as i32;
    f_hi = (*(*ft).im).h as i32;
    let bt = cache_backt(cash_p(), *backtiles.offset(0));
    b_wid = (*(*bt).im).w as i32;
    b_hi = (*(*bt).im).h as i32;

    if should_save_sd_cache != 0 {
        let save = open_file(c!("sd_cache.tmp"), c!("wb"));
        if abuse_bfile_open_failure(save) == 0 {
            sd_cache_save(sd_cache_p(), save);
        }
        abuse_bfile_delete(save);
    }

    sd_cache_clear(sd_cache_p());

    past_startup = 1;
}

// loader2.c:483
#[export_name = "_Z11load_scriptPc"]
pub unsafe extern "C" fn load_script(name: *mut i8) -> *mut i8 {
    let mut fn_buf = [0i8; 100];
    __sprintf_chk(fn_buf.as_mut_ptr(), 1, 100, c!("%s"), name);
    let fp = open_file(fn_buf.as_mut_ptr(), c!("rb"));
    if abuse_bfile_open_failure(fp) != 0 {
        abuse_bfile_delete(fp);
        return null_mut();
    }

    let l = abuse_bfile_file_size(fp);
    let s = jmalloc(l.wrapping_add(1), c!("loaded script")) as *mut i8;
    error_check!(!s.is_null(), 479, c!("Malloc error in load_script"));

    bfile_read(fp, s as P, l as u32);
    *s.offset(l as isize) = 0;
    abuse_bfile_delete(fp);
    s
}

// ---- new/delete of image, spec_directory and JCFont (formerly shim/common/tramp_loader2.cc).
extern "C" {
    #[link_name = "_ZN5imageC1EP10spec_entryP5bFILE"]
    fn loader2_image_ctor_spec(this: *mut c_void, e: *mut spec_entry, fp: *mut bFILE);
    #[link_name = "_ZN5imageC1EP5bFILE"]
    fn loader2_image_ctor_fp(this: *mut c_void, fp: *mut bFILE);
    #[link_name = "_ZN6JCFontC1EP5image"]
    fn loader2_jcfont_ctor(this: *mut c_void, im: *mut image);
}
/// `new spec_directory(fp)`: the constructor is the one specache.rs calls.
unsafe fn abuse_loader2_new_spec_directory(fp: *mut bFILE) -> *mut spec_directory {
    crate::ports::specache::abuse_specache_new_sd(fp)
}
/// `delete sd`: spec_directory's destructor (D1) then operator delete.
unsafe fn abuse_loader2_delete_spec_directory(sd: *mut spec_directory) {
    if sd.is_null() { return; }
    spec_directory_dtor(sd);
    crate::ports::jmalloc::operator_delete(sd as *mut c_void);
}
/// `new image(e, fp)`.
unsafe fn abuse_loader2_new_image_spec(e: *mut spec_entry, fp: *mut bFILE) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32);
    loader2_image_ctor_spec(p, e, fp);
    p as *mut image
}
/// `new image(fp)`.
unsafe fn abuse_loader2_new_image_fp(fp: *mut bFILE) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32);
    loader2_image_ctor_fp(p, fp);
    p as *mut image
}
/// `new image(w, h, page, create)`.
unsafe fn abuse_loader2_new_image_wh(w: i16, h: i16, page: *mut u8, create: i16) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32) as *mut image;
    crate::ports::image::image_ctor_wh_c1(p, w, h, page, create);
    p
}
/// `delete im`: the image's deleting destructor (vtable slot 2).
unsafe fn abuse_loader2_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im as *mut c_void, 2)(im as *mut c_void) }
}
/// `new JCFont(im)`.
unsafe fn abuse_loader2_new_jcfont(im: *mut image) -> P {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::fonts::JCFont>() as u32);
    loader2_jcfont_ctor(p, im);
    p
}
