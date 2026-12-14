//! abuse/src/particle.c -- literal port. The classes part_frame, part_sequence and part_animation keep
//! their ctors/dtors and C++ new/delete in shim/particle.cc, which forwards to the *_init/_fini functions here.
//! NO_CHECK is defined in this build, so CONDITION() in add_panim expands to nothing (not ported).
//! No floating point in this file. jrand() (jrand.hpp, inline) is reproduced on rtable/rand_on.
use crate::types::bfile::bFILE;
use crate::types::image::image;
use crate::types::particle::{part, part_animation, part_frame, part_sequence};
use crate::types::specs::spec_directory;
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{addr_of, addr_of_mut, null_mut};

extern "C" {
    static mut total_files_open: i32;       // particle.c: extern int total_files_open (file.c)
    static mut current_space: i32;
    #[link_name = "cash"]
    static mut CASH: u8;                    // cache_list cash: only its address is used
    #[link_name = "screen"]
    static mut SCREEN: *mut image;          // video.hpp
    static stderr: *mut c_void;
    static mut rtable: [u16; 1024];         // jrand.hpp
    static mut rand_on: u16;

    fn printf(fmt: *const u8, ...) -> i32;
    fn fprintf(fp: *mut c_void, fmt: *const u8, ...) -> i32;
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn exit(code: i32) -> !;

    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *const u8, mode: *const u8) -> *mut bFILE;
    #[link_name = "_Z4lcarPv"]
    fn lcar(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(s: *mut c_void) -> *mut u8;
    #[link_name = "_Z6lprintPv"]
    fn lprint(x: *mut c_void);
    #[link_name = "_Z17set_symbol_numberPvl"]
    fn set_symbol_number(sym: *mut c_void, num: i32) -> *mut c_void;

    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: *mut c_void, filename: *mut u8, name: *mut u8, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list4partEi"]
    fn cache_part(this: *mut c_void, id: i32) -> *mut part_frame;

    #[link_name = "_ZN14spec_directoryC1EP5bFILE"]
    fn spec_directory_ctor(this: *mut spec_directory, fp: *mut bFILE);
    #[link_name = "_ZN14spec_directoryD1Ev"]
    fn spec_directory_dtor(this: *mut spec_directory);

    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_longEv"]
    fn bfile_read_long(this: *mut bFILE) -> u32;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bfile_read_byte(this: *mut bFILE) -> u8;

    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);

    // shim/common/tramp_specs.cc (virtual calls on bFILE)
    fn abuse_bfile_open_failure(f: *mut bFILE) -> i32;
    fn abuse_bfile_delete(f: *mut bFILE);
}

// lisp.hpp enum: L_BAD_CELL, L_CONS_CELL, L_NUMBER, L_SYMBOL, ...
const L_CONS_CELL: i32 = 1;
const L_SYMBOL: i32 = 3;
const PERM_SPACE: i32 = 0;
const SPEC_PARTICLE: i32 = 22;   // specs.hpp

// particle.c:9-11
static mut total_pseqs: i32 = 0;
static mut pseqs: *mut *mut part_sequence = null_mut();
static mut first_anim: *mut part_animation = null_mut();
static mut last_anim: *mut part_animation = null_mut();

#[inline(always)]
unsafe fn cash() -> *mut c_void {
    addr_of_mut!(CASH) as *mut c_void
}

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL  (ltype = long = i32)
#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

// jrand.hpp: inline unsigned short jrand() { return rtable[(rand_on++)&(RAND_TABLE_SIZE-1)]; }
#[inline(always)]
unsafe fn jrand() -> i32 {
    let r = *addr_of!(rand_on);
    *addr_of_mut!(rand_on) = r.wrapping_add(1);
    (addr_of!(rtable) as *const u16).add((r & 1023) as usize).read() as i32
}

// image.hpp: unsigned char *scan_line(short y) { return data+y*w; }  (y and w are short, product is int)
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

// particle.c:49
/// `int defun_pseq(void *args)`
#[export_name = "_Z10defun_pseqPv"]
pub unsafe extern "C" fn defun_pseq(args: *mut c_void) -> i32 {
    let sym = lcar(args);
    if item_type(sym) != L_SYMBOL {
        lprint(args);
        printf(b"expecting first arg to def-particle to be a symbol!\n\0".as_ptr());
        exit(0);
    }
    let sp = current_space;
    current_space = PERM_SPACE;
    set_symbol_number(sym, total_pseqs);   // set the symbol value to the object number
    current_space = sp;
    pseqs = jrealloc(pseqs as *mut c_void, 4i32.wrapping_mul(total_pseqs.wrapping_add(1)),
                     b"particle seq array\0".as_ptr()) as *mut *mut part_sequence;

    let args = lcdr(args);
    *pseqs.add(total_pseqs as usize) = abuse_new_part_sequence(args);
    total_pseqs += 1;
    total_pseqs
}

/// `part_sequence::part_sequence(void *args)` body (particle.c:73); the ctor itself is in shim/particle.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_part_sequence_init(this: *mut part_sequence, args: *mut c_void) {
    let fname = lstring_value(lcar(args));
    let fp = open_file(fname, b"rb\0".as_ptr());
    if abuse_bfile_open_failure(fp) != 0 {
        abuse_bfile_delete(fp);
        lprint(args);
        fprintf(stderr, b"\nparticle sequence : Unable to open %s for reading\n\0".as_ptr(), fname);
        fprintf(stderr, b"total files open=%d\n\0".as_ptr(), total_files_open);

        let fp2 = fopen(fname, b"rb\0".as_ptr());
        printf(b"convet = %d\n\0".as_ptr(), (!fp2.is_null()) as i32);
        exit(1);
    }

    // count how many frames are in the file
    let mut sd = MaybeUninit::<spec_directory>::uninit();
    spec_directory_ctor(sd.as_mut_ptr(), fp);
    let sdp = sd.as_mut_ptr();
    abuse_bfile_delete(fp);
    (*this).tframes = 0;
    let mut i: i32 = 0;
    while i < (*sdp).total {
        if (**(*sdp).entries.add(i as usize)).type_ as i32 == SPEC_PARTICLE {
            (*this).tframes += 1;
        }
        i += 1;
    }
    (*this).frames = jmalloc((*this).tframes.wrapping_mul(4), b"part_frame id list\n\0".as_ptr()) as *mut i32;

    let mut on: i32 = 0;
    i = 0;
    while i < (*sdp).total {
        let e = *(*sdp).entries.add(i as usize);
        if (*e).type_ as i32 == SPEC_PARTICLE {
            *(*this).frames.add(on as usize) =
                cache_reg(cash(), fname, (*e).name as *mut u8, SPEC_PARTICLE, 1);
            on += 1;
        }
        i += 1;
    }
    spec_directory_dtor(sdp);
}

/// `part_frame::part_frame(bFILE *fp)` body (particle.c:105); the ctor itself is in shim/particle.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_part_frame_init(this: *mut part_frame, fp: *mut bFILE) {
    (*this).t = bfile_read_long(fp) as i32;
    let t = (*this).t;
    (*this).data = jmalloc(6i32.wrapping_mul(t), b"particle frame\0".as_ptr()) as *mut part;
    (*this).x1 = 100000;
    (*this).y1 = 100000;
    (*this).x2 = -100000;
    (*this).y2 = -100000;
    let mut i: i32 = 0;
    while i < t {
        let x = bfile_read_short(fp) as i16;
        let y = bfile_read_short(fp) as i16;
        if (x as i32) < (*this).x1 { (*this).x1 = x as i32; }
        if (y as i32) < (*this).y1 { (*this).y1 = y as i32; }
        if (x as i32) > (*this).x2 { (*this).x2 = x as i32; }
        // BUG (preserved): particle.c:118 compares y but assigns x to y2
        if (y as i32) > (*this).y2 { (*this).y2 = x as i32; }
        let p = (*this).data.add(i as usize);
        (*p).x = x;
        (*p).y = y;
        (*p).color = bfile_read_byte(fp);
        i += 1;
    }
}

/// `part_frame::~part_frame()` body (particle.c:21)
#[no_mangle]
pub unsafe extern "C" fn abuse_part_frame_fini(this: *mut part_frame) {
    jfree((*this).data as *mut c_void);
}

/// `void free_pframes()`  (particle.c:13) -- pseqs and total_pseqs are left as they are, as in the C++
#[export_name = "_Z12free_pframesv"]
pub unsafe extern "C" fn free_pframes() {
    let mut i: i32 = 0;
    while i < total_pseqs {
        abuse_delete_part_sequence(*pseqs.add(i as usize));
        i += 1;
    }
    if total_pseqs != 0 {
        jfree(pseqs as *mut c_void);
    }
}

/// `void add_panim(int id, long x, long y, int dir)`  (particle.c:26; CONDITION is compiled out by NO_CHECK)
#[export_name = "_Z9add_panimilli"]
pub unsafe extern "C" fn add_panim(id: i32, x: i32, y: i32, dir: i32) {
    let pan = abuse_new_part_animation(*pseqs.add(id as usize), x, y, dir);
    if first_anim.is_null() {
        first_anim = pan;
        last_anim = pan;
    } else {
        (*last_anim).next = pan;
        last_anim = pan;
    }
}

/// `void delete_panims()`  (particle.c:39)
#[export_name = "_Z13delete_panimsv"]
pub unsafe extern "C" fn delete_panims() {
    while !first_anim.is_null() {
        last_anim = first_anim;
        first_anim = (*first_anim).next;
        abuse_delete_part_animation(last_anim);
    }
    last_anim = null_mut();
}

/// `void tick_panims()`  (particle.c:124)
#[export_name = "_Z11tick_panimsv"]
pub unsafe extern "C" fn tick_panims() {
    let mut last: *mut part_animation = null_mut();
    let mut p = first_anim;
    while !p.is_null() {
        (*p).frame += 1;
        if (*p).frame >= (*(*p).seq).tframes {
            if !last.is_null() {
                (*last).next = (*p).next;
            } else {
                first_anim = (*first_anim).next;
            }
            if last_anim == p {
                last_anim = last;
            }
            let d = p;
            p = (*p).next;
            abuse_delete_part_animation(d);
        } else {
            last = p;
            p = (*p).next;
        }
    }
}

/// `void draw_panims(view *v)`  (particle.c:148)
#[export_name = "_Z11draw_panimsP4view"]
pub unsafe extern "C" fn draw_panims(v: *mut c_void) {
    let mut p = first_anim;
    while !p.is_null() {
        let id = *(*(*p).seq).frames.add((*p).frame as usize);
        let fr = cache_part(cash(), id);
        part_frame_draw(
            fr,
            *addr_of!(SCREEN),
            (*p).x.wrapping_sub(abuse_view_xoff(v)).wrapping_add(abuse_view_cx1(v)),
            (*p).y.wrapping_sub(abuse_view_yoff(v)).wrapping_add(abuse_view_cy1(v)),
            (*p).dir,
        );
        p = (*p).next;
    }
}

/// `void part_frame::draw(image *screen, int x, int y, int dir)`  (particle.c:156)
#[export_name = "_ZN10part_frame4drawEP5imageiii"]
pub unsafe extern "C" fn part_frame_draw(this: *mut part_frame, screen: *mut image, x: i32, y: i32, dir: i32) {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if x.wrapping_add((*this).x1) > cx2 as i32
        || x.wrapping_add((*this).x2) < cx1 as i32
        || y.wrapping_add((*this).y1) > cy2 as i32
        || y.wrapping_add((*this).y2) < cy1 as i32
    {
        return;
    }

    let mut pon = (*this).data;
    cy1 = (cy1 as i32).wrapping_sub(y) as i16;   // short -= int, stored as short
    cy2 = (cy2 as i32).wrapping_sub(y) as i16;

    let mut i = (*this).t;
    while i != 0 && ((*pon).y as i32) < cy1 as i32 {
        pon = pon.add(1);
        i -= 1;
    }
    if i == 0 {
        return;
    }
    if dir > 0 {
        while i != 0 && ((*pon).y as i32) <= cy2 as i32 {
            let dx = x.wrapping_sub((*pon).x as i32);
            if dx >= cx1 as i32 && dx <= cx2 as i32 {
                *scan_line(screen, ((*pon).y as i32).wrapping_add(y) as i16).offset(dx as isize) = (*pon).color;
            }
            i -= 1;
            pon = pon.add(1);
        }
    } else {
        while i != 0 && ((*pon).y as i32) <= cy2 as i32 {
            let dx = ((*pon).x as i32).wrapping_add(x);
            if dx >= cx1 as i32 && dx <= cx2 as i32 {
                *scan_line(screen, ((*pon).y as i32).wrapping_add(y) as i16).offset(dx as isize) = (*pon).color;
            }
            i -= 1;
            pon = pon.add(1);
        }
    }
}

/// `void scatter_line(int x1, int y1, int x2, int y2, int c, int s)`  (particle.c:196)
#[export_name = "_Z12scatter_lineiiiiii"]
pub unsafe extern "C" fn scatter_line(x1: i32, y1: i32, x2: i32, y2: i32, c: i32, s: i32) {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    let scr = *addr_of!(SCREEN);
    image_get_clip(scr, &mut cx1, &mut cy1, &mut cx2, &mut cy2);

    let mut t: i32 = if (x2.wrapping_sub(x1)).wrapping_abs() > (y2.wrapping_sub(y1)).wrapping_abs() {
        (x2.wrapping_sub(x1)).wrapping_abs().wrapping_add(1)
    } else {
        (y2.wrapping_sub(y1)).wrapping_abs().wrapping_add(1)
    };
    let mut xo: i32 = x1.wrapping_shl(16);
    let mut yo: i32 = y1.wrapping_shl(16);
    let dx: i32 = (x2.wrapping_sub(x1)).wrapping_shl(16) / t;
    let dy: i32 = (y2.wrapping_sub(y1)).wrapping_shl(16) / t;

    let xm: i32 = 1i32.wrapping_shl(s as u32);
    let ym: i32 = 1i32.wrapping_shl(s as u32);
    let s: i32 = 15i32.wrapping_sub(s);

    while t != 0 {
        t = t.wrapping_sub(1);
        let x: i32 = (xo >> 16).wrapping_add(jrand().wrapping_shr(s as u32)).wrapping_sub(xm);
        let y: i32 = (yo >> 16).wrapping_add(jrand().wrapping_shr(s as u32)).wrapping_sub(ym);
        if !(x < cx1 as i32 || y < cy1 as i32 || x > cx2 as i32 || y > cy2 as i32) {
            *scan_line(scr, y as i16).offset(x as isize) = c as u8;
        }
        xo = xo.wrapping_add(dx);
        yo = yo.wrapping_add(dy);
    }
}

/// `void ascatter_line(int x1, int y1, int x2, int y2, int c1, int c2, int s)`  (particle.c:223)
#[export_name = "_Z13ascatter_lineiiiiiii"]
pub unsafe extern "C" fn ascatter_line(x1: i32, y1: i32, x2: i32, y2: i32, c1: i32, c2: i32, s: i32) {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    let scr = *addr_of!(SCREEN);
    image_get_clip(scr, &mut cx1, &mut cy1, &mut cx2, &mut cy2);

    let mut t: i32 = if (x2.wrapping_sub(x1)).wrapping_abs() > (y2.wrapping_sub(y1)).wrapping_abs() {
        (x2.wrapping_sub(x1)).wrapping_abs().wrapping_add(1)
    } else {
        (y2.wrapping_sub(y1)).wrapping_abs().wrapping_add(1)
    };
    let mut xo: i32 = x1.wrapping_shl(16);
    let mut yo: i32 = y1.wrapping_shl(16);
    let dx: i32 = (x2.wrapping_sub(x1)).wrapping_shl(16) / t;
    let dy: i32 = (y2.wrapping_sub(y1)).wrapping_shl(16) / t;

    let xm: i32 = 1i32.wrapping_shl(s as u32);
    let ym: i32 = 1i32.wrapping_shl(s as u32);
    let s: i32 = 15i32.wrapping_sub(s);

    let w: i32 = (*scr).w as i32;   // image::width()

    while t != 0 {
        t = t.wrapping_sub(1);
        let x: i32 = (xo >> 16).wrapping_add(jrand().wrapping_shr(s as u32)).wrapping_sub(xm);
        let y: i32 = (yo >> 16).wrapping_add(jrand().wrapping_shr(s as u32)).wrapping_sub(ym);
        if !(x <= cx1 as i32 || y <= cy1 as i32 || x >= cx2 as i32 || y >= cy2 as i32) {
            let addr = scan_line(scr, y as i16).offset(x as isize);
            *addr = c1 as u8;
            *addr.offset(w as isize) = c2 as u8;
            *addr.offset(-(w as isize)) = c2 as u8;
            *addr.offset(-1) = c2 as u8;
            *addr.offset(1) = c2 as u8;
        }
        xo = xo.wrapping_add(dx);
        yo = yo.wrapping_add(dy);
    }
}

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN10part_frameC2EP5bFILE"]
pub unsafe extern "C" fn part_frame_ctor_c2(this: *mut part_frame, fp: *mut bFILE) {
    abuse_part_frame_init(this, fp)
}
#[export_name = "_ZN10part_frameC1EP5bFILE"]
pub unsafe extern "C" fn part_frame_ctor_c1(this: *mut part_frame, fp: *mut bFILE) {
    abuse_part_frame_init(this, fp)
}
#[export_name = "_ZN10part_frameD2Ev"]
pub unsafe extern "C" fn part_frame_dtor_d2(this: *mut part_frame) {
    abuse_part_frame_fini(this)
}
#[export_name = "_ZN10part_frameD1Ev"]
pub unsafe extern "C" fn part_frame_dtor_d1(this: *mut part_frame) {
    abuse_part_frame_fini(this)
}
#[export_name = "_ZN13part_sequenceC2EPv"]
pub unsafe extern "C" fn part_sequence_ctor_c2(this: *mut part_sequence, args: *mut c_void) {
    abuse_part_sequence_init(this, args)
}
#[export_name = "_ZN13part_sequenceC1EPv"]
pub unsafe extern "C" fn part_sequence_ctor_c1(this: *mut part_sequence, args: *mut c_void) {
    abuse_part_sequence_init(this, args)
}

extern "C" {
    /// part_sequence(void *args): exported from this file as _ZN13part_sequenceC1EPv.
    #[link_name = "_ZN13part_sequenceC1EPv"]
    fn part_sequence_ctor_link(this: *mut c_void, args: *mut c_void);
    #[link_name = "_ZN4view4xoffEv"]
    fn view_xoff_link(this: *mut c_void) -> i32;
    #[link_name = "_ZN4view4yoffEv"]
    fn view_yoff_link(this: *mut c_void) -> i32;
}

/// `new part_sequence(args)` (formerly shim/common/tramp_particle.cc).
unsafe fn abuse_new_part_sequence(args: *mut c_void) -> *mut part_sequence {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<part_sequence>() as u32);
    part_sequence_ctor_link(p, args);
    p as *mut part_sequence
}
/// `delete s`: ~part_sequence() frees the frame list when tframes is set (inline in particle.hpp), then operator delete.
unsafe fn abuse_delete_part_sequence(s: *mut part_sequence) {
    if s.is_null() { return; }
    if (*s).tframes != 0 { crate::ports::jmalloc::jfree((*s).frames as *mut c_void); }
    crate::ports::jmalloc::operator_delete(s as *mut c_void);
}
/// `new part_animation(s, x, y, dir, NULL)`: the inline constructor of particle.hpp.
unsafe fn abuse_new_part_animation(seq: *mut part_sequence, x: i32, y: i32, dir: i32) -> *mut part_animation {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<part_animation>() as u32) as *mut part_animation;
    (*p).x = x;
    (*p).y = y;
    (*p).seq = seq;
    (*p).next = core::ptr::null_mut();
    (*p).frame = 0;
    (*p).dir = dir;
    p
}
/// `delete p` on a part_animation: trivial destructor, operator delete.
unsafe fn abuse_delete_part_animation(p: *mut part_animation) {
    if !p.is_null() { crate::ports::jmalloc::operator_delete(p as *mut c_void) }
}
unsafe fn abuse_view_xoff(v: *mut c_void) -> i32 { view_xoff_link(v) }
unsafe fn abuse_view_yoff(v: *mut c_void) -> i32 { view_yoff_link(v) }
unsafe fn abuse_view_cx1(v: *mut c_void) -> i32 { (*(v as *mut crate::types::view::view)).cx1 as i32 }
unsafe fn abuse_view_cy1(v: *mut c_void) -> i32 { (*(v as *mut crate::types::view::view)).cy1 as i32 }
