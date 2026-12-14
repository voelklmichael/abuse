//! abuse/src/light.c -- literal port. The light_source constructor stays in C++ (shim/light.cc forwards to
//! `abuse_light_source_init`); `new`/`delete` of the all-public classes light_source / light_patch are
//! `operator new/delete` calls here (light_patch's inline ctor/dtor are expanded by hand).
//! No floating point anywhere in light.c (confirmed: `objdump -d light.o` has no x87 instruction; all
//! arithmetic is int, `mul_div=(1<<16)/(outer-inner)*64` included).
//! Argument-order check: no call in this file has two interacting arguments (all arguments are pure
//! reads of locals/fields); `fp->read_short()!=calc_crc(..)` touches independent state (file vs palette).
use crate::types::bfile::bFILE;
use crate::types::filter::filter;
use crate::types::image::{image, palette, color};
use crate::types::light_patch::light_patch;
use crate::types::light_source::light_source;
use crate::types::spec_entry::spec_entry;
use crate::types::specs::spec_directory;
use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut, null_mut};

#[allow(clashing_extern_declarations)] // same ABI as the declarations in other ports
extern "C" {
    static stderr: *mut c_void;
    static mut disable_autolight: i8;       // dev.hpp
    static mut dev_cont: *mut c_void;       // dev_controll *
    #[link_name = "screen"]
    static mut SCREEN: *mut image;
    static mut stat_man: *mut c_void;       // status_manager *

    fn fwrite(p: *const u8, size: u32, n: u32, f: *mut c_void) -> u32;
    fn memcpy(d: *mut c_void, s: *const c_void, n: u32) -> *mut c_void;
    fn memset(d: *mut c_void, c: i32, n: u32) -> *mut c_void;
    fn strlen(s: *const u8) -> u32;
    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const u8, ...);
    #[link_name = "_Znwj"]
    fn operator_new(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *const u8, mode: *const u8) -> *mut bFILE;
    #[link_name = "_Z8calc_crcPhl"]
    fn calc_crc(buf: *mut u8, len: i32) -> u16;

    #[link_name = "_ZN12dev_controll20notify_deleted_lightEP12light_source"]
    fn dev_notify_deleted_light(this: *mut c_void, l: *mut light_source);
    #[link_name = "_ZN14spec_directory11add_by_handEP10spec_entry"]
    fn spec_directory_add_by_hand(this: *mut spec_directory, e: *mut spec_entry);
    #[link_name = "_ZN14spec_directory4findEPc"]
    fn spec_directory_find(this: *mut spec_directory, name: *const u8) -> *mut spec_entry;

    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_longEv"]
    fn bfile_read_long(this: *mut bFILE) -> u32;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bfile_read_byte(this: *mut bFILE) -> u8;
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bfile_write_short(this: *mut bFILE, x: u16);
    #[link_name = "_ZN5bFILE10write_longEm"]
    fn bfile_write_long(this: *mut bFILE, x: u32);
    #[link_name = "_ZN5bFILE10write_byteEh"]
    fn bfile_write_byte(this: *mut bFILE, x: u8);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(this: *mut bFILE, offset: i32, whence: i32) -> i32;

    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);

    #[link_name = "_ZN7paletteC1Ei"]
    fn palette_ctor(this: *mut palette, n: i32);
    #[link_name = "_ZN7paletteD1Ev"]
    fn palette_dtor(this: *mut palette);
    #[link_name = "_ZN7palette3setEihhh"]
    fn palette_set(this: *mut palette, x: i32, r: u8, g: u8, b: u8);
    #[link_name = "_ZN7palette3getEiRhS0_S0_"]
    fn palette_get(this: *mut palette, x: i32, r: *mut u8, g: *mut u8, b: *mut u8);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN6filterC1EP7paletteS1_"]
    fn filter_ctor_pal(this: *mut filter, from: *mut palette, to: *mut palette);

    // shim/common/tramp_lisp.cc (stat_man virtuals), tramp_specs.cc (bFILE virtuals)
    fn abuse_lisp_stat_push(s: *mut c_void, name: *mut u8, show: *mut c_void);
    fn abuse_lisp_stat_update(s: *mut c_void, percentage: i32);
    fn abuse_lisp_stat_pop(s: *mut c_void);
    fn abuse_bfile_open_failure(f: *mut bFILE) -> i32;
    fn abuse_bfile_delete(f: *mut bFILE);
}

const HIGH_DETAIL: i32 = 0; // config.hpp
const MEDIUM_DETAIL: i32 = 1;
const LOW_DETAIL: i32 = 2;
const POOR_DETAIL: i32 = 3;
const SPEC_LIGHT_LIST: u8 = 17; // specs.hpp
const TTINTS: usize = 9;
const MAX_LP: i32 = 6;
const SEEK_SET: i32 = 0;

// light.c:14-20
#[no_mangle]
pub static mut first_light_source: *mut light_source = null_mut();
#[no_mangle]
pub static mut white_light: *mut u8 = null_mut();
#[no_mangle]
pub static mut white_light_initial: *mut u8 = null_mut();
#[no_mangle]
pub static mut green_light: *mut u8 = null_mut();
#[no_mangle]
pub static mut trans_table: *mut u8 = null_mut();
#[no_mangle]
pub static mut ambient_ramp: i16 = 0;
#[no_mangle]
pub static mut shutdown_lighting_value: i16 = 0;
#[no_mangle]
pub static mut shutdown_lighting: i16 = 0;
#[no_mangle]
pub static mut light_detail: i32 = MEDIUM_DETAIL;
// light.c:169-170, 693
#[no_mangle]
pub static mut tints: [*mut u8; TTINTS] = [null_mut(); TTINTS];
#[no_mangle]
pub static mut bright_tint: [u8; 256] = [0; 256];
#[no_mangle]
pub static mut min_light_level: u16 = 0;

// image.hpp: unsigned char *scan_line(short y) { return data+y*w; }  (y and w are short, product is int)
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

#[inline(always)]
unsafe fn screen() -> *mut image {
    *addr_of!(SCREEN)
}

// light.c:22
#[export_name = "_Z15light_to_numberP12light_source"]
pub unsafe extern "C" fn light_to_number(l: *mut light_source) -> i32 {
    if l.is_null() {
        return 0;
    }
    let mut x: i32 = 1;
    let mut s = first_light_source;
    while !s.is_null() {
        if s == l {
            return x;
        }
        s = (*s).next;
        x = x.wrapping_add(1);
    }
    0
}

// light.c:33
#[export_name = "_Z15number_to_lightl"]
pub unsafe extern "C" fn number_to_light(mut x: i32) -> *mut light_source {
    if x == 0 {
        return null_mut();
    }
    x = x.wrapping_sub(1);
    let mut s = first_light_source;
    while x != 0 && !s.is_null() {
        x = x.wrapping_sub(1);
        s = (*s).next;
    }
    s
}

// `new light_source(...)`: operator new + the constructor (light.c:137)
unsafe fn new_light_source(type_: i8, x: i32, y: i32, inner: i32, outer: i32, xshift: i32, yshift: i32,
                           next: *mut light_source) -> *mut light_source {
    let p = operator_new(size_of::<light_source>() as u32) as *mut light_source;
    abuse_light_source_init(p, type_ as i32, x, y, inner, outer, xshift, yshift, next);
    p
}

// light.c:42
#[export_name = "_ZN12light_source4copyEv"]
pub unsafe extern "C" fn light_source_copy(this: *mut light_source) -> *mut light_source {
    (*this).next = new_light_source((*this).type_ as i8, (*this).x, (*this).y, (*this).inner_radius,
        (*this).outer_radius, (*this).xshift, (*this).yshift, (*this).next);
    (*this).next
}

// light.c:48
#[export_name = "_Z17delete_all_lightsv"]
pub unsafe extern "C" fn delete_all_lights() {
    while !first_light_source.is_null() {
        if !dev_cont.is_null() {
            dev_notify_deleted_light(dev_cont, first_light_source);
        }
        let p = first_light_source;
        first_light_source = (*first_light_source).next;
        operator_delete(p as *mut c_void);
    }
}

// light.c:61
#[export_name = "_Z12delete_lightP12light_source"]
pub unsafe extern "C" fn delete_light(which: *mut light_source) {
    if !dev_cont.is_null() {
        dev_notify_deleted_light(dev_cont, which);
    }
    if which == first_light_source {
        first_light_source = (*first_light_source).next;
        operator_delete(which as *mut c_void);
    } else {
        let mut f = first_light_source;
        // C++ bug kept: f->next is read before the f==NULL test
        while (*f).next != which && !f.is_null() {
            f = (*f).next;
        }
        if !f.is_null() {
            (*f).next = (*which).next;
            operator_delete(which as *mut c_void);
        }
    }
}

// light.c:83
#[export_name = "_ZN12light_source10calc_rangeEv"]
pub unsafe extern "C" fn light_source_calc_range(this: *mut light_source) {
    let s = &mut *this;
    let ox = s.outer_radius.wrapping_shr(s.xshift as u32);
    let oy = s.outer_radius.wrapping_shr(s.yshift as u32);
    match s.type_ {
        0 => {
            s.x1 = s.x.wrapping_sub(ox); s.y1 = s.y.wrapping_sub(oy);
            s.x2 = s.x.wrapping_add(ox); s.y2 = s.y.wrapping_add(oy);
        }
        1 => {
            s.x1 = s.x.wrapping_sub(ox); s.y1 = s.y.wrapping_sub(oy);
            s.x2 = s.x.wrapping_add(ox); s.y2 = s.y;
        }
        2 => {
            s.x1 = s.x.wrapping_sub(ox); s.y1 = s.y;
            s.x2 = s.x.wrapping_add(ox); s.y2 = s.y.wrapping_add(oy);
        }
        3 => {
            s.x1 = s.x; s.y1 = s.y.wrapping_sub(oy);
            s.x2 = s.x.wrapping_add(ox); s.y2 = s.y.wrapping_add(oy);
        }
        4 => {
            s.x1 = s.x.wrapping_sub(ox); s.y1 = s.y.wrapping_sub(oy);
            s.x2 = s.x; s.y2 = s.y.wrapping_add(oy);
        }
        5 => {
            s.x1 = s.x; s.y1 = s.y.wrapping_sub(oy);
            s.x2 = s.x.wrapping_add(ox); s.y2 = s.y;
        }
        6 => {
            s.x1 = s.x.wrapping_sub(ox); s.y1 = s.y.wrapping_sub(oy);
            s.x2 = s.x; s.y2 = s.y;
        }
        7 => {
            s.x1 = s.x.wrapping_sub(ox); s.y1 = s.y;
            s.x2 = s.x; s.y2 = s.y.wrapping_add(oy);
        }
        8 => {
            s.x1 = s.x; s.y1 = s.y;
            s.x2 = s.x.wrapping_add(ox); s.y2 = s.y.wrapping_add(oy);
        }
        9 => {
            s.x1 = s.x;
            s.y1 = s.y;
            s.x2 = s.x.wrapping_add(s.xshift);
            s.y2 = s.y.wrapping_add(s.yshift);
        }
        _ => {}
    }
    s.mul_div = (1i32 << 16).wrapping_div(s.outer_radius.wrapping_sub(s.inner_radius)).wrapping_mul(64);
}

// light.c:137 (called from shim/light.cc; `char Type` arrives as an int)
#[no_mangle]
pub unsafe extern "C" fn abuse_light_source_init(this: *mut light_source, type_: i32, x: i32, y: i32,
        inner_radius: i32, outer_radius: i32, xshift: i32, yshift: i32, next: *mut light_source) {
    let s = &mut *this;
    s.type_ = type_ as i8 as i32;
    s.x = x;
    s.y = y;
    s.inner_radius = inner_radius;
    s.outer_radius = outer_radius;
    s.next = next;
    s.known = 0;
    s.xshift = xshift;
    s.yshift = yshift;
    light_source_calc_range(this);
}

// light.c:152
#[export_name = "_Z12count_lightsv"]
pub unsafe extern "C" fn count_lights() -> i32 {
    let mut t: i32 = 0;
    let mut s = first_light_source;
    while !s.is_null() {
        t = t.wrapping_add(1);
        s = (*s).next;
    }
    t
}

// light.c:160
#[export_name = "_Z16add_light_sourcecllllll"]
pub unsafe extern "C" fn add_light_source(type_: i8, x: i32, y: i32, inner: i32, outer: i32, xshift: i32,
                                          yshift: i32) -> *mut light_source {
    first_light_source = new_light_source(type_, x, y, inner, outer, xshift, yshift, first_light_source);
    first_light_source
}

// light.c:172
#[export_name = "_Z9calc_tintPhiiiiiiP7palette"]
pub unsafe extern "C" fn calc_tint(mut tint: *mut u8, mut rs: i32, mut gs: i32, mut bs: i32, ra: i32, ga: i32,
                                   ba: i32, pal: *mut palette) {
    let mut npal = MaybeUninit::<palette>::uninit();
    let np = npal.as_mut_ptr();
    palette_ctor(np, 256);
    memset((*np).pal as *mut c_void, 0, 256); // npal.addr()
    let mut i: i32 = 0;
    while i < 256 {
        palette_set(np, i, rs as u8, gs as u8, bs as u8);
        rs = rs.wrapping_add(ra); if rs > 255 { rs = 255; } if rs < 0 { rs = 0; }
        gs = gs.wrapping_add(ga); if gs > 255 { gs = 255; } if gs < 0 { gs = 0; }
        bs = bs.wrapping_add(ba); if bs > 255 { bs = 255; } if bs < 0 { bs = 0; }
        i += 1;
    }
    let mut f = MaybeUninit::<filter>::uninit();
    let mut f2 = MaybeUninit::<filter>::uninit();
    filter_ctor_pal(f.as_mut_ptr(), pal, np);
    filter_ctor_pal(f2.as_mut_ptr(), np, pal);

    i = 0;
    while i < 256 {
        // f.get_mapping(i) = fdat[i]
        let m = *(*f.as_ptr()).fdat.offset(i as isize);
        *tint = *(*f2.as_ptr()).fdat.offset(m as isize);
        i += 1;
        tint = tint.add(1);
    }
    // ~filter() { jfree(fdat); } for f2, f, then ~palette() (reverse declaration order)
    jfree((*f2.as_ptr()).fdat as *mut c_void);
    jfree((*f.as_ptr()).fdat as *mut c_void);
    palette_dtor(np);
}

// palette::red/green/blue inline accessors
#[inline(always)]
unsafe fn pal_c(pal: *mut palette, i: i32) -> *mut color {
    (*pal).pal.offset(i as isize)
}

// light.c:192
#[export_name = "_Z16calc_light_tableP7palette"]
pub unsafe extern "C" fn calc_light_table(pal: *mut palette) {
    white_light_initial = jmalloc(256 * 64, b"light table\0".as_ptr()) as *mut u8;
    white_light = white_light_initial;

    let mut i: i32 = 0;
    while i < TTINTS as i32 {
        tints[i as usize] = jmalloc(256, b"color tint\0".as_ptr()) as *mut u8;
        i += 1;
    }

    let fp = open_file(b"light.tbl\0".as_ptr() as *mut u8, b"rb\0".as_ptr() as *mut u8);
    let mut recalc: i32 = 0;
    if abuse_bfile_open_failure(fp) != 0 {
        recalc = 1;
        abuse_bfile_delete(fp);
    } else {
        if bfile_read_short(fp) as i32 != calc_crc((*pal).pal as *mut u8, 768) as i32 {
            recalc = 1;
        } else {
            bfile_read(fp, white_light as *mut c_void, 256 * 64);
            i = 0;
            while i < TTINTS as i32 {
                bfile_read(fp, tints[i as usize] as *mut c_void, 256);
                i += 1;
            }
            bfile_read(fp, addr_of_mut!(bright_tint) as *mut c_void, 256);
        }
        abuse_bfile_delete(fp);
    }

    if recalc != 0 {
        let msg = b"Palette has changed, recalculating light table...\n";
        fwrite(msg.as_ptr(), 1, msg.len() as u32, stderr);
        abuse_lisp_stat_push(stat_man, b"white light\0".as_ptr() as *mut u8, null_mut());
        let mut color_: i32 = 0;
        while color_ < 256 {
            let (mut r, mut g, mut b) = (0u8, 0u8, 0u8);
            palette_get(pal, color_, &mut r, &mut g, &mut b);
            abuse_lisp_stat_update(stat_man, color_.wrapping_mul(100) / 256);
            let mut intensity: i32 = 63;
            while intensity >= 0 {
                if r > 0 || g > 0 || b > 0 {
                    *white_light.offset((intensity * 256 + color_) as isize) = palette_find_closest(pal, r, g, b) as u8;
                } else {
                    *white_light.offset((intensity * 256 + color_) as isize) = 0;
                }
                if r != 0 { r -= 1; }
                if g != 0 { g -= 1; }
                if b != 0 { b -= 1; }
                intensity -= 1;
            }
            color_ += 1;
        }
        abuse_lisp_stat_pop(stat_man);

        abuse_lisp_stat_push(stat_man, b"tints\0".as_ptr() as *mut u8, null_mut());
        let t: [u8; TTINTS * 6] = [
            0, 0, 0, 0, 0, 0, // normal
            0, 0, 0, 1, 0, 0, // red
            0, 0, 0, 1, 1, 0, // yellow
            0, 0, 0, 1, 0, 1, // purple
            0, 0, 0, 1, 1, 1, // gray
            0, 0, 0, 0, 1, 0, // green
            0, 0, 0, 0, 0, 1, // blue
            0, 0, 0, 0, 1, 1, // cyan
            0, 0, 0, 0, 0, 0, // reverse green (night vision effect)
        ];
        let mut ti: *const u8 = t.as_ptr().add(6);
        // make the normal tint (maps everthing to itself)
        i = 0;
        let mut c = tints[0];
        while i < 256 {
            *c = i as u8;
            i += 1;
            c = c.add(1);
        }
        // reverse green: palette::red()/green()/blue() return unsigned int
        i = 0;
        c = tints[TTINTS - 1];
        while i < 256 {
            let pc = pal_c(pal, i);
            let r = ((*pc).red as u32 / 2) as i32;
            let mut g = (255u32.wrapping_sub((*pc).green as u32).wrapping_sub(30)) as i32;
            let mut b = ((*pc).blue as u32 * 3 / 5 + 50) as i32;
            if g < 0 { g = 0; }
            if b > 255 { b = 0; }
            *c = palette_find_closest(pal, r as u8, g as u8, b as u8) as u8;
            i += 1;
            c = c.add(1);
        }
        i = 0;
        while i < 256 {
            let pc = pal_c(pal, i);
            let (pr, pg, pb) = ((*pc).red as u32, (*pc).green as u32, (*pc).blue as u32);
            let r = pr.wrapping_add(255u32.wrapping_sub(pr) / 2) as i32;
            let g = pg.wrapping_add(255u32.wrapping_sub(pg) / 2) as i32;
            let b = pb.wrapping_add(255u32.wrapping_sub(pb) / 2) as i32;
            bright_tint[i as usize] = palette_find_closest(pal, r as u8, g as u8, b as u8) as u8;
            i += 1;
        }

        // make the colored tints
        i = 1;
        while i < TTINTS as i32 - 1 {
            abuse_lisp_stat_update(stat_man, i * 100 / (TTINTS as i32 - 1));
            calc_tint(tints[i as usize], *ti as i32, *ti.add(1) as i32, *ti.add(2) as i32, *ti.add(3) as i32,
                      *ti.add(4) as i32, *ti.add(5) as i32, pal);
            ti = ti.add(6);
            i += 1;
        }
        abuse_lisp_stat_pop(stat_man);

        let f = open_file(b"light.tbl\0".as_ptr() as *mut u8, b"wb\0".as_ptr() as *mut u8);
        if abuse_bfile_open_failure(f) != 0 {
            dprintf(b"Unable to open file light.tbl for writing\n\0".as_ptr());
        } else {
            bfile_write_short(f, calc_crc((*pal).pal as *mut u8, 768));
            bfile_write(f, white_light as *mut c_void, 256 * 64);
            let mut j: i32 = 0;
            while j < TTINTS as i32 {
                bfile_write(f, tints[j as usize] as *mut c_void, 256);
                j += 1;
            }
            // C++ bug kept: writes through `fp`, which was deleted above (use after free)
            bfile_write(fp, addr_of_mut!(bright_tint) as *mut c_void, 256);
        }
        abuse_bfile_delete(f);
    }
}

// light.c:357
#[export_name = "_ZN11light_patch4copyEPS_"]
pub unsafe extern "C" fn light_patch_copy(this: *mut light_patch, next: *mut light_patch) -> *mut light_patch {
    let p = new_light_patch((*this).x1, (*this).y1, (*this).x2, (*this).y2, next);
    (*p).total = (*this).total;
    if (*this).total != 0 {
        (*p).lights = jmalloc((*this).total.wrapping_mul(size_of::<*mut light_source>() as i32),
                              b"light patches\0".as_ptr()) as *mut *mut light_source;
        memcpy((*p).lights as *mut c_void, (*this).lights as *const c_void,
               ((*this).total as u32).wrapping_mul(size_of::<*mut light_source>() as u32));
    } else {
        (*p).lights = null_mut();
    }
    p
}

// light.hpp inline ctor: light_patch(X1,Y1,X2,Y2,Next) with operator new
unsafe fn new_light_patch(x1: i32, y1: i32, x2: i32, y2: i32, next: *mut light_patch) -> *mut light_patch {
    let p = operator_new(size_of::<light_patch>() as u32) as *mut light_patch;
    (*p).x1 = x1;
    (*p).y1 = y1;
    (*p).x2 = x2;
    (*p).y2 = y2;
    (*p).next = next;
    (*p).total = 0;
    (*p).lights = null_mut();
    p
}

// light.hpp inline dtor + operator delete: ~light_patch() { if (total) jfree(lights); }
unsafe fn delete_light_patch(p: *mut light_patch) {
    if (*p).total != 0 {
        jfree((*p).lights as *mut c_void);
    }
    operator_delete(p as *mut c_void);
}

// light.c:374 -- insert light into list make sure the are sorted by y1
#[export_name = "_Z12insert_lightRP11light_patchS0_"]
pub unsafe extern "C" fn insert_light(first: *mut *mut light_patch, l: *mut light_patch) {
    if (*first).is_null() {
        *first = l;
    } else if (*l).y1 < (**first).y1 {
        (*l).next = *first;
        *first = l;
    } else {
        let mut p = *first;
        while !(*p).next.is_null() && (*(*p).next).y1 < (*l).y1 {
            p = (*p).next;
        }
        (*l).next = (*p).next;
        (*p).next = l;
    }
}

// light.c:391
#[export_name = "_Z9add_lightRP11light_patchllllP12light_source"]
pub unsafe extern "C" fn add_light(first: *mut *mut light_patch, x1: i32, y1: i32, x2: i32, y2: i32,
                                   who: *mut light_source) {
    let mut p = *first;
    while !p.is_null() {
        let next = (*p).next;
        // first see if light patch we are adding is enclosed entirely by another patch
        if x1 >= (*p).x1 && y1 >= (*p).y1 && x2 <= (*p).x2 && y2 <= (*p).y2 {
            if (*p).total == MAX_LP {
                return;
            }
            if x1 > (*p).x1 {
                let l = light_patch_copy(p, null_mut());
                (*l).x2 = x1.wrapping_sub(1);
                insert_light(first, l);
            }
            if x2 < (*p).x2 {
                let l = light_patch_copy(p, null_mut());
                (*l).x1 = x2.wrapping_add(1);
                insert_light(first, l);
            }
            if y1 > (*p).y1 {
                let l = light_patch_copy(p, null_mut());
                (*l).x1 = x1;
                (*l).x2 = x2;
                (*l).y2 = y1.wrapping_sub(1);
                insert_light(first, l);
            }
            if y2 < (*p).y2 {
                let l = light_patch_copy(p, null_mut());
                (*l).x1 = x1;
                (*l).x2 = x2;
                (*l).y1 = y2.wrapping_add(1);
                insert_light(first, l);
            }
            (*p).x1 = x1; (*p).y1 = y1; (*p).x2 = x2; (*p).y2 = y2;
            // p has possibly changed it's y1, so we need to move it to it's correct sorted spot in the list
            if *first == p {
                *first = (**first).next;
            } else {
                let mut q = *first;
                while (*q).next != p {
                    q = (*q).next;
                }
                (*q).next = (*p).next;
            }
            insert_light(first, p);

            (*p).total = (*p).total.wrapping_add(1);
            (*p).lights = jrealloc((*p).lights as *mut c_void,
                (size_of::<*mut light_source>() as i32).wrapping_mul((*p).total),
                b"patch_list\0".as_ptr()) as *mut *mut light_source;
            *(*p).lights.offset(((*p).total - 1) as isize) = who;
            return;
        }

        // see if the patch completly covers another patch.
        if x1 <= (*p).x1 && y1 <= (*p).y1 && x2 >= (*p).x2 && y2 >= (*p).y2 {
            if x1 < (*p).x1 {
                add_light(first, x1, y1, (*p).x1.wrapping_sub(1), y2, who);
            }
            if x2 > (*p).x2 {
                add_light(first, (*p).x2.wrapping_add(1), y1, x2, y2, who);
            }
            if y1 < (*p).y1 {
                add_light(first, (*p).x1, y1, (*p).x2, (*p).y1.wrapping_sub(1), who);
            }
            if y2 > (*p).y2 {
                add_light(first, (*p).x1, (*p).y2.wrapping_add(1), (*p).x2, y2, who);
            }
            if (*p).total == MAX_LP {
                return;
            }
            (*p).total = (*p).total.wrapping_add(1);
            (*p).lights = jrealloc((*p).lights as *mut c_void,
                (size_of::<*mut light_source>() as i32).wrapping_mul((*p).total),
                b"patch_list\0".as_ptr()) as *mut *mut light_source;
            *(*p).lights.offset(((*p).total - 1) as isize) = who;
            return;
        }

        // see if we intersect another rect
        if !(x2 < (*p).x1 || y2 < (*p).y1 || x1 > (*p).x2 || y1 > (*p).y2) {
            let (ax1, ax2, ay1, ay2): (i32, i32, i32, i32);
            if x1 < (*p).x1 {
                add_light(first, x1, if y1 > (*p).y1 { y1 } else { (*p).y1 }, (*p).x1.wrapping_sub(1),
                          if y2 < (*p).y2 { y2 } else { (*p).y2 }, who);
                ax1 = (*p).x1;
            } else {
                ax1 = x1;
            }

            if x2 > (*p).x2 {
                add_light(first, (*p).x2.wrapping_add(1), if y1 > (*p).y1 { y1 } else { (*p).y1 }, x2,
                          if y2 < (*p).y2 { y2 } else { (*p).y2 }, who);
                ax2 = (*p).x2;
            } else {
                ax2 = x2;
            }

            if y1 < (*p).y1 {
                add_light(first, x1, y1, x2, (*p).y1.wrapping_sub(1), who);
                ay1 = (*p).y1;
            } else {
                ay1 = y1;
            }

            if y2 > (*p).y2 {
                add_light(first, x1, (*p).y2.wrapping_add(1), x2, y2, who);
                ay2 = (*p).y2;
            } else {
                ay2 = y2;
            }

            add_light(first, ax1, ay1, ax2, ay2, who);
            return;
        }
        p = next;
    }
}

// light.c:511
#[export_name = "_Z10find_patchiiP11light_patch"]
pub unsafe extern "C" fn find_patch(screenx: i32, screeny: i32, mut list: *mut light_patch) -> *mut light_patch {
    while !list.is_null() {
        if screenx >= (*list).x1 && screenx <= (*list).x2 && screeny >= (*list).y1 && screeny <= (*list).y2 {
            return list;
        }
        list = (*list).next;
    }
    null_mut()
}

// light.c:558
#[export_name = "_Z14reduce_patchesP11light_patch"]
pub unsafe extern "C" fn reduce_patches(_f: *mut light_patch) {}

// light.c:563
#[export_name = "_Z15make_patch_listiill"]
pub unsafe extern "C" fn make_patch_list(width: i32, height: i32, screenx: i32, screeny: i32) -> *mut light_patch {
    let mut first = new_light_patch(0, 0, width.wrapping_sub(1), height.wrapping_sub(1), null_mut());

    let mut f = first_light_source;
    while !f.is_null() {
        let mut x1 = (*f).x1.wrapping_sub(screenx);
        let mut y1 = (*f).y1.wrapping_sub(screeny);
        let mut x2 = (*f).x2.wrapping_sub(screenx);
        let mut y2 = (*f).y2.wrapping_sub(screeny);
        if x1 < 0 { x1 = 0; }
        if y1 < 0 { y1 = 0; }
        if x2 >= width { x2 = width.wrapping_sub(1); }
        if y2 >= height { y2 = height.wrapping_sub(1); }

        if x1 <= x2 && y1 <= y2 {
            add_light(&mut first, x1, y1, x2, y2, f);
        }
        f = (*f).next;
    }
    reduce_patches(first);
    first
}

// light.c:585
#[export_name = "_Z17delete_patch_listP11light_patch"]
pub unsafe extern "C" fn delete_patch_list(mut first: *mut light_patch) {
    while !first.is_null() {
        let p = first;
        first = (*first).next;
        delete_light_patch(p);
    }
}

// light.c:602 -- in-place remap of `w` bytes: *di = remap[*di]
#[inline(always)]
unsafe fn map_put(mut di: *mut u8, si: *const u8, mut w: i32) {
    while w != 0 {
        w -= 1;
        let v = *si.offset(*di as isize);
        *di = v;
        di = di.add(1);
    }
}

// light.c:611 -- remap `w` input bytes, each stored twice
#[inline(always)]
unsafe fn map_2put(mut in_addr: *const u8, mut out_addr: *mut u8, remap: *const u8, mut w: i32) {
    while w != 0 {
        w -= 1;
        let x = *remap.offset(*in_addr as isize);
        in_addr = in_addr.add(1);
        *out_addr = x;
        out_addr = out_addr.add(1);
        *out_addr = x;
        out_addr = out_addr.add(1);
    }
}

// light.c:695 -- calculate the light value for this block. sum up all contritors
// (the C++ walks the `long` members of light_source through a long*; same fields, same order)
#[inline(always)]
unsafe fn calc_light_value(lp: *mut light_patch, sx: i32, sy: i32) -> i32 {
    let mut lv: i32 = min_light_level as i32;
    let mut lon_p = (*lp).lights;
    let mut light_count = (*lp).total;
    while light_count > 0 {
        let fn_ = *lon_p;
        if (*fn_).type_ == 9 {
            return (*fn_).inner_radius;
        }
        let mut dx = (*fn_).x.wrapping_sub(sx).wrapping_abs();
        dx = dx.wrapping_shl((*fn_).xshift as u32);
        let mut dy = (*fn_).y.wrapping_sub(sy).wrapping_abs();
        dy = dy.wrapping_shl((*fn_).yshift as u32);
        let r2 = if dx < dy {
            dx.wrapping_add(dy).wrapping_sub(dx >> 1)
        } else {
            dx.wrapping_add(dy).wrapping_sub(dy >> 1)
        };
        if r2 < (*fn_).outer_radius {
            let v = (*fn_).outer_radius.wrapping_sub(r2);
            lv = lv.wrapping_add(v.wrapping_mul((*fn_).mul_div) >> 16);
        }
        lon_p = lon_p.add(1);
        light_count -= 1;
    }
    if lv > 63 { 63 } else { lv }
}

// light.c:749
#[export_name = "_Z15remap_line_asm2PhS_S_i"]
pub unsafe extern "C" fn remap_line_asm2(mut addr: *mut u8, light_lookup: *mut u8, mut remap_line: *mut u8,
                                         mut count: i32) {
    while count != 0 {
        count -= 1;
        let off = light_lookup.offset(((*remap_line as i32) << 8) as isize);
        remap_line = remap_line.add(1);
        *addr = *off.offset(*addr as isize);
        *addr.add(1) = *off.offset(*addr.add(1) as isize);
        *addr.add(2) = *off.offset(*addr.add(2) as isize);
        *addr.add(3) = *off.offset(*addr.add(3) as isize);
        *addr.add(4) = *off.offset(*addr.add(4) as isize);
        *addr.add(5) = *off.offset(*addr.add(5) as isize);
        *addr.add(6) = *off.offset(*addr.add(6) as isize);
        *addr.add(7) = *off.offset(*addr.add(7) as isize);
        addr = addr.add(8);
    }
}

// light.c:773
#[inline(always)]
unsafe fn put_8line(mut in_line: *mut u8, mut out_line: *mut u8, mut remap: *mut u8, light_lookup: *mut u8,
                    count: i32) {
    let mut x: i32 = 0;
    while x < count {
        let off = light_lookup.offset(((*remap as i32) << 8) as isize);
        let mut k = 0;
        while k < 8 {
            let v = *off.offset(*in_line as isize);
            in_line = in_line.add(1);
            *out_line = v;
            out_line = out_line.add(1);
            *out_line = v;
            out_line = out_line.add(1);
            k += 1;
        }
        remap = remap.add(1);
        x += 1;
    }
}

/// the first patch of the list (from `f`) that contains (x, y_rel): light.c's
/// `for (;(lp->y1>y-cy1 || lp->y2<y-cy1 || lp->x1>X || lp->x2<X);lp=lp->next);`
#[inline(always)]
unsafe fn find_lp(mut lp: *mut light_patch, y_rel: i32, x: i32) -> *mut light_patch {
    while (*lp).y1 > y_rel || (*lp).y2 < y_rel || (*lp).x1 > x || (*lp).x2 < x {
        lp = (*lp).next;
    }
    lp
}

/// `switch (todoy) { case 4: A; case 3: A; case 2: A; case 1: A; }` (fall-through): number of A's run
#[inline(always)]
fn fall(todoy: i32) -> i32 {
    match todoy {
        4 => 4,
        3 => 3,
        2 => 2,
        1 => 1,
        _ => 0,
    }
}

// light.c:818
#[export_name = "_Z12light_screenP5imagellPht"]
pub unsafe extern "C" fn light_screen(sc: *mut image, screenx: i32, screeny: i32, light_lookup: *mut u8,
                                      mut ambient: u16) {
    let lx_run: i32;             // light block x & y run size in pixels ==  (1<<lx_run)

    if shutdown_lighting != 0 && disable_autolight == 0 {
        ambient = shutdown_lighting_value as u16;
    }

    match light_detail {
        HIGH_DETAIL => { lx_run = 2; }       // 4 x 2 patches
        MEDIUM_DETAIL => { lx_run = 3; }     // 8 x 4 patches  (default)
        LOW_DETAIL => { lx_run = 4; }        // 16 x 8 patches
        POOR_DETAIL => return,               // poor detail is no lighting
        // uninitialised in C++; light.o gives 2 for light_detail < 0 (the HIGH path), caller garbage above 3
        _ => { lx_run = if light_detail < 0 { 2 } else { 0 }; }
    }
    if (ambient as i32).wrapping_add(ambient_ramp as i32) < 0 {
        min_light_level = 0;
    } else if (ambient as i32).wrapping_add(ambient_ramp as i32) > 63 {
        min_light_level = 63;
    } else {
        min_light_level = (ambient as i32).wrapping_add(ambient_ramp as i32) as u16;
    }

    if ambient == 63 {
        return;
    }
    let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
    image_get_clip(sc, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let (cx1, cy1, cx2, cy2) = (cx1 as i32, cy1 as i32, cx2 as i32, cy2 as i32);

    let mut first = make_patch_list(cx2 - cx1 + 1, cy2 - cy1 + 1, screenx, screeny);

    let scr_w: i32 = (*screen()).w as i32;       // screen->width() (the global screen, not sc)

    let prefix_x = screenx & 7;
    let mut prefix = screenx & 7;
    if prefix != 0 {
        prefix = 8 - prefix;
    }
    let suffix_x = cx2 - cx1 - (screenx & 7);

    let suffix = (cx2 - cx1 - prefix + 1) & 7;

    let remap_size: i32 = (cx2 - cx1 + 1 - prefix - suffix) >> lx_run;

    let remap_line = jmalloc(remap_size, b"light remap line\0".as_ptr()) as *mut u8;

    let f = first;
    let mut screen_line = scan_line(screen(), cy1 as i16).offset(cx1 as isize);

    let mut y = cy1;
    while y <= cy2 {
        let mut count: i32;
        let mut rem = remap_line;

        let mut todoy = 4 - (screeny.wrapping_add(y) & 3);
        if y + todoy > cy2 {
            todoy = cy2 - y + 1;
        }

        let calcy = (y.wrapping_add(screeny) & !3) - cy1;

        if suffix != 0 {
            let lp = find_lp(f, y - cy1, suffix_x);
            let mut caddr = screen_line.offset((cx2 - cx1 + 1 - suffix) as isize);
            let r = light_lookup.offset(((calc_light_value(lp, suffix_x.wrapping_add(screenx), calcy)) << 8) as isize);
            let mut n = fall(todoy);
            while n > 0 {
                map_put(caddr, r, suffix);
                caddr = caddr.offset(scr_w as isize);
                n -= 1;
            }
        }

        if prefix != 0 {
            let lp = find_lp(f, y - cy1, prefix_x);
            let r = light_lookup.offset(((calc_light_value(lp, prefix_x.wrapping_add(screenx), calcy)) << 8) as isize);
            let mut caddr = screen_line;
            let mut n = fall(todoy);
            while n > 0 {
                map_put(caddr, r, prefix);
                caddr = caddr.offset(scr_w as isize);
                n -= 1;
            }
            screen_line = screen_line.offset(prefix as isize);
        }

        let mut x = prefix;
        count = 0;
        while count < remap_size {
            let lp = find_lp(f, y - cy1, x);
            *rem = calc_light_value(lp, x.wrapping_add(screenx), calcy) as u8;
            count += 1;
            x += 8;
            rem = rem.add(1);
        }

        let mut n = fall(todoy);
        while n > 0 {
            remap_line_asm2(screen_line, light_lookup, remap_line, count);
            y += 1;
            todoy -= 1;
            screen_line = screen_line.offset(scr_w as isize);
            n -= 1;
        }

        screen_line = screen_line.offset(-(prefix as isize));
    }

    while !first.is_null() {
        let p = first;
        first = (*first).next;
        delete_light_patch(p);
    }
    jfree(remap_line as *mut c_void);
}

// light.c:981
#[export_name = "_Z19double_light_screenP5imagellPhtS0_ll"]
pub unsafe extern "C" fn double_light_screen(sc: *mut image, screenx: i32, screeny: i32, light_lookup: *mut u8,
        ambient: u16, out: *mut image, out_x: i32, out_y: i32) {
    if ((*sc).w as i32) * 2 + out_x > (*out).w as i32 || ((*sc).h as i32) * 2 + out_y > (*out).h as i32 {
        return; // screen was resized and small_render has not changed size yet
    }

    let lx_run: i32;
    match light_detail {
        HIGH_DETAIL => { lx_run = 2; }
        MEDIUM_DETAIL => { lx_run = 3; }
        LOW_DETAIL => { lx_run = 4; }
        POOR_DETAIL => return,
        _ => { lx_run = if light_detail < 0 { 2 } else { 0 }; }   // see light_screen
    }
    if (ambient as i32).wrapping_add(ambient_ramp as i32) < 0 {
        min_light_level = 0;
    } else if (ambient as i32).wrapping_add(ambient_ramp as i32) > 63 {
        min_light_level = 63;
    } else {
        min_light_level = (ambient as i32).wrapping_add(ambient_ramp as i32) as u16;
    }

    let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
    image_get_clip(sc, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let (cx1, cy1, cx2, cy2) = (cx1 as i32, cy1 as i32, cx2 as i32, cy2 as i32);

    if ambient == 63 {
        // lights off, just double the pixels
        let mut src = scan_line(sc, 0) as *const u8;
        let mut dst = scan_line(out, out_y.wrapping_add(cy1 * 2) as i16).offset((cx1 * 2 + out_x) as isize);
        let d_skip: i32 = (*out).w as i32 - (*sc).w as i32 * 2;
        let mut y: i32 = (*sc).h as i32;
        while y != 0 {
            let mut x: i32 = (*sc).w as i32;
            while x != 0 {
                let v: u16 = *src as u16;
                src = src.add(1);
                *dst = v as u8;
                dst = dst.add(1);
                *dst = v as u8;
                dst = dst.add(1);
                x -= 1;
            }
            dst = dst.offset(d_skip as isize);
            memcpy(dst as *mut c_void, dst.offset(-((*out).w as isize)) as *const c_void,
                   ((*sc).w as i32 * 2) as u32);
            dst = dst.offset((*out).w as isize);
            y -= 1;
        }
        return;
    }

    let mut first = make_patch_list(cx2 - cx1 + 1, cy2 - cy1 + 1, screenx, screeny);

    let scr_w: i32 = (*sc).w as i32;
    let dscr_w: i32 = (*out).w as i32;

    let prefix_x = screenx & 7;
    let mut prefix = screenx & 7;
    if prefix != 0 {
        prefix = 8 - prefix;
    }
    let suffix_x = cx2 - cx1 - (screenx & 7);

    let suffix = (cx2 - cx1 - prefix + 1) & 7;

    let remap_size: i32 = (cx2 - cx1 + 1 - prefix - suffix) >> lx_run;

    let remap_line = jmalloc(remap_size, b"light remap line\0".as_ptr()) as *mut u8;

    let f = first;
    let mut in_line = scan_line(sc, cy1 as i16).offset(cx1 as isize);
    let mut out_line = scan_line(out, (cy1 * 2).wrapping_add(out_y) as i16).offset((cx1 * 2 + out_x) as isize);

    let mut y = cy1;
    while y <= cy2 {
        let mut count: i32;
        let mut rem = remap_line;

        let mut todoy = 4 - (screeny.wrapping_add(y) & 3);
        if y + todoy > cy2 {
            todoy = cy2 - y + 1;
        }

        let calcy = (y.wrapping_add(screeny) & !3) - cy1;

        if suffix != 0 {
            let lp = find_lp(f, y - cy1, suffix_x);
            let mut caddr = in_line.offset((cx2 - cx1 + 1 - suffix) as isize);
            let mut daddr = out_line.offset(((cx2 - cx1 + 1 - suffix) * 2) as isize);

            let r = light_lookup.offset(((calc_light_value(lp, suffix_x.wrapping_add(screenx), calcy)) << 8) as isize);
            let mut n = fall(todoy);
            while n > 0 {
                map_2put(caddr, daddr, r, suffix); daddr = daddr.offset(dscr_w as isize);
                map_2put(caddr, daddr, r, suffix); daddr = daddr.offset(dscr_w as isize);
                caddr = caddr.offset(scr_w as isize);
                n -= 1;
            }
        }

        if prefix != 0 {
            let lp = find_lp(f, y - cy1, prefix_x);

            let r = light_lookup.offset(((calc_light_value(lp, prefix_x.wrapping_add(screenx), calcy)) << 8) as isize);
            let mut caddr = in_line;
            let mut daddr = out_line;
            let mut n = fall(todoy);
            while n > 0 {
                map_2put(caddr, daddr, r, prefix); daddr = daddr.offset(dscr_w as isize);
                map_2put(caddr, daddr, r, prefix); daddr = daddr.offset(dscr_w as isize);
                caddr = caddr.offset(scr_w as isize);
                n -= 1;
            }
            in_line = in_line.offset(prefix as isize);
            out_line = out_line.offset((prefix * 2) as isize);
        }

        let mut x = prefix;
        count = 0;
        while count < remap_size {
            let lp = find_lp(f, y - cy1, x);
            *rem = calc_light_value(lp, x.wrapping_add(screenx), calcy) as u8;
            count += 1;
            x += 8;
            rem = rem.add(1);
        }

        rem = remap_line;

        macro_rules! row {
            () => {
                put_8line(in_line, out_line, rem, light_lookup, count);
                memcpy(out_line.offset(dscr_w as isize) as *mut c_void, out_line as *const c_void,
                       (count.wrapping_mul(16)) as u32);
                out_line = out_line.offset(dscr_w as isize);
                in_line = in_line.offset(scr_w as isize);
                out_line = out_line.offset(dscr_w as isize);
                y += 1;
            };
        }
        row!();
        todoy -= 1;
        if todoy != 0 {
            row!();
            todoy -= 1;
            if todoy != 0 {
                row!();
                todoy -= 1;
                if todoy != 0 {
                    row!();
                }
            }
        }
        in_line = in_line.offset(-(prefix as isize));
        out_line = out_line.offset(-((prefix * 2) as isize));
    }

    while !first.is_null() {
        let p = first;
        first = (*first).next;
        delete_light_patch(p);
    }
    jfree(remap_line as *mut c_void);
}

// light.c:1215
#[export_name = "_Z14add_light_specP14spec_directoryPc"]
pub unsafe extern "C" fn add_light_spec(sd: *mut spec_directory, _level_name: *mut u8) {
    let mut size: u32 = 4 + 4; // number of lights and minimum light levels
    let mut f = first_light_source;
    while !f.is_null() {
        size = size.wrapping_add(6 * 4 + 1);
        f = (*f).next;
    }
    // new spec_entry(SPEC_LIGHT_LIST,"lights",NULL,size,0) (specs.hpp inline ctor)
    let e = operator_new(size_of::<spec_entry>() as u32) as *mut spec_entry;
    let name = b"lights\0".as_ptr();
    (*e).type_ = SPEC_LIGHT_LIST;
    (*e).name = strcpy(jmalloc(strlen(name).wrapping_add(1) as i32, b"spec_entry::name\0".as_ptr()) as *mut u8, name) as *mut i8;
    (*e).size = size;
    (*e).offset = 0;
    spec_directory_add_by_hand(sd, e);
}

// light.c:1223
#[export_name = "_Z12write_lightsP5bFILE"]
pub unsafe extern "C" fn write_lights(fp: *mut bFILE) {
    let mut t: i32 = 0;
    let mut f = first_light_source;
    while !f.is_null() {
        t = t.wrapping_add(1);
        f = (*f).next;
    }
    bfile_write_long(fp, t as u32);
    bfile_write_long(fp, min_light_level as u32);
    f = first_light_source;
    while !f.is_null() {
        bfile_write_long(fp, (*f).x as u32);
        bfile_write_long(fp, (*f).y as u32);
        bfile_write_long(fp, (*f).xshift as u32);
        bfile_write_long(fp, (*f).yshift as u32);
        bfile_write_long(fp, (*f).inner_radius as u32);
        bfile_write_long(fp, (*f).outer_radius as u32);
        bfile_write_byte(fp, (*f).type_ as u8);
        f = (*f).next;
    }
}

// light.c:1243
#[export_name = "_Z11read_lightsP14spec_directoryP5bFILEPc"]
pub unsafe extern "C" fn read_lights(sd: *mut spec_directory, fp: *mut bFILE, _level_name: *mut u8) {
    delete_all_lights();
    let se = spec_directory_find(sd, b"lights\0".as_ptr());
    if !se.is_null() {
        bfile_seek(fp, (*se).offset as i32, SEEK_SET);
        let mut t = bfile_read_long(fp) as i32;
        min_light_level = bfile_read_long(fp) as u16;
        let mut last: *mut light_source = null_mut();
        while t != 0 {
            t = t.wrapping_sub(1);
            let x = bfile_read_long(fp) as i32;
            let y = bfile_read_long(fp) as i32;
            let xshift = bfile_read_long(fp) as i32;
            let yshift = bfile_read_long(fp) as i32;
            let ir = bfile_read_long(fp) as i32;
            let ora = bfile_read_long(fp) as i32;
            let ty = bfile_read_byte(fp) as i32;

            let p = new_light_source(ty as i8, x, y, ir, ora, xshift, yshift, null_mut());

            if !first_light_source.is_null() {
                (*last).next = p;
            } else {
                first_light_source = p;
            }
            last = p;
        }
    }
}

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN12light_sourceC2EcllllllPS_"]
pub unsafe extern "C" fn light_source_ctor_c2(this: *mut light_source, ty: i32, x: i32, y: i32, inner: i32, outer: i32, xshift: i32, yshift: i32, next: *mut light_source) {
    abuse_light_source_init(this, ty, x, y, inner, outer, xshift, yshift, next)
}
#[export_name = "_ZN12light_sourceC1EcllllllPS_"]
pub unsafe extern "C" fn light_source_ctor_c1(this: *mut light_source, ty: i32, x: i32, y: i32, inner: i32, outer: i32, xshift: i32, yshift: i32, next: *mut light_source) {
    abuse_light_source_init(this, ty, x, y, inner, outer, xshift, yshift, next)
}
