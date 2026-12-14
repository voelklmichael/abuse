//! imlib/image.c -- literal port (ctors/dtors/image_list forwarded from shim/image.cc).
//! Float: image::resize uses `double` accumulators that g++ -O2 keeps in x87 registers (80 bit);
//! reproduced with inline x87 asm (see F80 below).
use core::arch::asm;
use core::ffi::{c_int, c_void};
use crate::types::bfile::bFILE;
use crate::types::image::{dirty_rect, image, image_descriptor, palette};
use crate::types::linked::{linked_base_init, linked_compare_default, linked_list, linked_node, LinkedVt};
use crate::types::spec_entry::spec_entry;
use crate::ports::linked::abuse_linked_node_delete;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(this: *mut bFILE, offset: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN11linked_list6unlinkEP11linked_node"]
    fn linked_list_unlink(this: *mut linked_list, p: *mut linked_node) -> i32;
    #[link_name = "_ZN11linked_list7add_endEP11linked_node"]
    fn linked_list_add_end(this: *mut linked_list, p: *mut linked_node);
    #[link_name = "_ZN11linked_list9add_frontEP11linked_node"]
    fn linked_list_add_front(this: *mut linked_list, p: *mut linked_node);
    #[link_name = "_ZN7palette3getEiRhS0_S0_"]
    fn palette_get(this: *mut palette, x: i32, r: *mut u8, g: *mut u8, b: *mut u8);
    #[link_name = "_Z11last_loadedv"]
    fn last_loaded() -> *mut palette;
    #[link_name = "_ZN5image9make_pageEssPh"]
    fn image_make_page(this: *mut image, width: i16, height: i16, page_buffer: *mut u8);
    #[link_name = "_ZN5image11delete_pageEv"]
    fn image_delete_page(this: *mut image);
    /// dprint.hpp dprintf (variadic; the C shim tramp_dprint.c carries the C++ name)
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const u8, ...) -> c_int;
    static current_background: u8;
    fn memcpy(d: *mut c_void, s: *const c_void, n: u32) -> *mut c_void;
    fn memset(d: *mut c_void, c: i32, n: u32) -> *mut c_void;
    fn malloc(n: u32) -> *mut c_void;
    fn free(p: *mut c_void);
    fn printf(fmt: *const u8, ...) -> i32;
    fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    fn exit(c: i32) -> !;
}

const MAX_DIRTY: i32 = 200;

#[inline(always)]
fn abs(x: i32) -> i32 { if x < 0 { x.wrapping_neg() } else { x } }

// ---------------------------------------------------------------- globals
#[no_mangle]
pub static mut imerr_messages: [*const u8; 8] = [
    b"No error\0".as_ptr(),
    b"Error occured while reading\0".as_ptr(),
    b"Incorrect file type\0".as_ptr(),
    b"File is corrupted\0".as_ptr(),
    b"File not found\0".as_ptr(),
    b"Memory allocation trouble\0".as_ptr(),
    b"Operation/file type not supported\0".as_ptr(),
    b"Error occured while writing, (disk full?)\0".as_ptr(),
];
#[no_mangle]
pub static mut imerror: i16 = 0;
#[no_mangle]
pub static mut swpfile_num: i16 = 0;
#[no_mangle]
pub static mut dither_matrix: [u8; 16] = [0, 136, 24, 170, 68, 204, 102, 238, 51, 187, 17, 153, 119, 255, 85, 221];

// image.c:25
#[export_name = "_Z13current_errorv"]
pub unsafe extern "C" fn current_error() -> i16 { imerror }

// image.c:28
#[export_name = "_Z12clear_errorsv"]
pub unsafe extern "C" fn clear_errors() {
    if imerror != 0 {
        printf(b"Program stopped, error : \0".as_ptr());
        if imerror <= 7 {
            printf(b"%s\n\0".as_ptr(), imerr_messages[imerror as usize]);
        } else {
            printf(b"Unsonsponsered error code, you got trouble\n\0".as_ptr());
        }
        printf(b"%c%c\n\0".as_ptr(), 7i32, 8i32);
        exit(1);
    }
}

// image.c:45
#[export_name = "_Z9set_errors"]
pub unsafe extern "C" fn set_error(x: i16) { imerror = x; }

// image.c:48
#[export_name = "_Z10last_errorv"]
pub unsafe extern "C" fn last_error() -> i16 {
    let ec = imerror;
    imerror = 0;
    ec
}

// ---------------------------------------------------------------- helpers
#[inline(always)]
unsafe fn scan_line(t: *mut image, y: i16) -> *mut u8 {
    (*t).data.offset((y as i32).wrapping_mul((*t).w as i32) as isize)
}
#[inline(always)]
unsafe fn next_line(t: *mut image, last_scan: *mut u8) -> *mut u8 {
    last_scan.offset((*t).w as isize)
}
#[inline(always)]
unsafe fn im_add_dirty(t: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*t).special.is_null() {
        image_descriptor_add_dirty((*t).special, x1, y1, x2, y2);
    }
}
#[inline(always)]
unsafe fn bound_x1(d: *mut image_descriptor, x1: i16) -> i16 { if x1 < (*d).clipx1 { (*d).clipx1 } else { x1 } }
#[inline(always)]
unsafe fn bound_y1(d: *mut image_descriptor, y1: i16) -> i16 { if y1 < (*d).clipy1 { (*d).clipy1 } else { y1 } }
#[inline(always)]
unsafe fn bound_x2(d: *mut image_descriptor, x2: i16) -> i16 { if x2 > (*d).clipx2 { (*d).clipx2 } else { x2 } }
#[inline(always)]
unsafe fn bound_y2(d: *mut image_descriptor, y2: i16) -> i16 { if y2 > (*d).clipy2 { (*d).clipy2 } else { y2 } }
#[inline(always)]
unsafe fn desc_get_clip(d: *mut image_descriptor, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16) {
    *x1 = (*d).clipx1;
    *y1 = (*d).clipy1;
    *x2 = (*d).clipx2;
    *y2 = (*d).clipy2;
}
#[inline(always)]
unsafe fn desc_set_clip(d: *mut image_descriptor, x1: i16, y1: i16, mut x2: i16, mut y2: i16) {
    if x2 < x1 { x2 = x1; }
    if y2 < y1 { y2 = y1; }
    if x1 < 0 { (*d).clipx1 = 0; } else { (*d).clipx1 = x1; }
    if y1 < 0 { (*d).clipy1 = 0; } else { (*d).clipy1 = y1; }
    if x2 >= (*d).l { (*d).clipx2 = ((*d).l as i32 - 1) as i16; } else { (*d).clipx2 = x2; }
    if y2 >= (*d).h { (*d).clipy2 = ((*d).h as i32 - 1) as i16; } else { (*d).clipy2 = y2; }
}
#[inline(always)]
unsafe fn desc_resize(d: *mut image_descriptor, length: i16, height: i16) {
    (*d).l = length;
    (*d).h = height;
    (*d).clipx1 = 0;
    (*d).clipy1 = 0;
    (*d).clipx2 = (length as i32 - 1) as i16;
    (*d).clipy2 = (height as i32 - 1) as i16;
}
// ---- new/delete of dirty_rect and image_descriptor (formerly shim/common/tramp_image.cc) ----
// dirty_rect: base linked_node has the virtual compare (slot 0), ~linked_node (slots 1 D1, 2 D0); dirty_rect adds
// compare(void*, short) as a new virtual (slot 3), so it does not override the base compare.
#[repr(C)]
pub struct DirtyRectVt {
    off_to_top: isize,
    typeinfo: *const c_void,
    base_compare: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int) -> c_int,
    d1: unsafe extern "C" fn(*mut c_void),
    d0: unsafe extern "C" fn(*mut c_void),
    compare: unsafe extern "C" fn(*mut c_void, *mut c_void, i16) -> i16,
}
unsafe impl Sync for DirtyRectVt {}
unsafe extern "C" fn dr_base_compare(_this: *mut c_void, _n1: *mut c_void, _field: c_int) -> c_int { 0 }
unsafe extern "C" fn dr_d1(_this: *mut c_void) {}
unsafe extern "C" fn dr_d0(this: *mut c_void) { crate::ports::jmalloc::operator_delete(this) }
unsafe extern "C" fn dr_compare(this: *mut c_void, n1: *mut c_void, _field: i16) -> i16 {
    ((*(n1 as *mut dirty_rect)).dy1 > (*(this as *mut dirty_rect)).dy1) as i16
}
static DIRTY_RECT_VT: DirtyRectVt = DirtyRectVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    base_compare: dr_base_compare,
    d1: dr_d1,
    d0: dr_d0,
    compare: dr_compare,
};

/// `new dirty_rect(x1, y1, x2, y2)`: linked_node() (nextp = lastp = NULL), the fields, then the vptr.
unsafe fn abuse_new_dirty_rect(x1: i16, y1: i16, x2: i16, y2: i16) -> *mut dirty_rect {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<dirty_rect>() as u32) as *mut dirty_rect;
    (*p).node.nextp = core::ptr::null_mut();
    (*p).node.lastp = core::ptr::null_mut();
    (*p).dx1 = x1;
    (*p).dy1 = y1;
    (*p).dx2 = x2;
    (*p).dy2 = y2;
    if x2 < x1 || y2 < y1 {
        dprintf(b"add incorrect dirty\n\0".as_ptr());
    }
    (*p).node.vptr = (&DIRTY_RECT_VT as *const DirtyRectVt as *const u8).add(8) as *const c_void;
    p
}

/// `new image_descriptor(l, h, keep, stat)`.
unsafe fn abuse_new_image_descriptor(l: i16, h: i16, keep: i32, stat: i32) -> *mut image_descriptor {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image_descriptor>() as u32) as *mut image_descriptor;
    abuse_image_descriptor_ctor(p, l, h, keep, stat);
    p
}

/// `delete d` on an image_descriptor: the implicit destructor (its dirties list), then operator delete.
unsafe fn abuse_delete_image_descriptor(d: *mut image_descriptor) {
    if d.is_null() {
        return;
    }
    crate::ports::linked::abuse_linked_list_dtor(&raw mut (*d).dirties);
    crate::ports::jmalloc::operator_delete(d as *mut c_void);
}

#[inline(always)]
unsafe fn dirty_next(p: *mut dirty_rect) -> *mut dirty_rect { (*p).node.nextp as *mut dirty_rect }
#[inline(always)]
unsafe fn new_dirty(x1: i32, y1: i32, x2: i32, y2: i32) -> *mut linked_node {
    abuse_new_dirty_rect(x1 as i16, y1 as i16, x2 as i16, y2 as i16) as *mut linked_node
}
#[inline(always)]
unsafe fn dirties_add_front(d: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32) {
    linked_list_add_front(&mut (*d).dirties, new_dirty(x1, y1, x2, y2));
}
#[inline(always)]
fn imax(a: i32, b: i32) -> i32 { if a > b { a } else { b } }
#[inline(always)]
fn imin(a: i32, b: i32) -> i32 { if a < b { a } else { b } }

// ---------------------------------------------------------------- image_descriptor
// image.c:61  image_descriptor::image_descriptor(short, short, int, int)
#[export_name = "_ZN16image_descriptorC2Essii"]
pub unsafe extern "C" fn abuse_image_descriptor_ctor(this: *mut image_descriptor, length: i16, height: i16, keep_dirties: i32, static_memory: i32) {
    crate::ports::linked::abuse_linked_list_ctor(&raw mut (*this).dirties, core::ptr::null_mut()); // member ctor first
    (*this).clipx1 = 0;
    (*this).clipy1 = 0;
    (*this).l = length;
    (*this).h = height;
    (*this).clipx2 = (length as i32 - 1) as i16;
    (*this).clipy2 = (height as i32 - 1) as i16;
    (*this).keep_dirt = keep_dirties as u8;
    (*this).static_mem = static_memory as u8;
}

// image.c:72  image::change_size
#[export_name = "_ZN5image11change_sizeEssPh"]
pub unsafe extern "C" fn image_change_size(this: *mut image, new_width: i16, new_height: i16, page: *mut u8) {
    image_delete_page(this);
    (*this).w = new_width;
    (*this).h = new_height;
    image_make_page(this, new_width, new_height, page);
}

// image.c:82  image::~image() body
#[export_name = "_ZN5imageD2Ev"]
pub unsafe extern "C" fn abuse_image_dtor(this: *mut image) {
    linked_list_unlink(&mut image_list, this as *mut linked_node);
    image_delete_page(this);
    if !(*this).special.is_null() {
        abuse_delete_image_descriptor((*this).special);
    }
}

// image.c:92
#[export_name = "_Z10make_blockj"]
pub unsafe extern "C" fn make_block(size: u32) {
    let dat = jmalloc(size as i32, b"make_block : tmp\0".as_ptr());
    if !dat.is_null() {
        jfree(dat);
    }
}

// image.c:99
#[export_name = "_ZN5image5pixelEss"]
pub unsafe extern "C" fn image_pixel(this: *mut image, x: i16, y: i16) -> u8 {
    *scan_line(this, y).offset(x as isize)
}

// image.c:106
#[export_name = "_ZN5image8putpixelEssc"]
pub unsafe extern "C" fn image_putpixel(this: *mut image, x: i16, y: i16, color: i8) {
    if !(*this).special.is_null() {
        let s = (*this).special;
        if x >= (*s).clipx1 && x <= (*s).clipx2 && y >= (*s).clipy1 && y <= (*s).clipy2 {
            *scan_line(this, y).offset(x as isize) = color as u8;
        }
    } else {
        *scan_line(this, y).offset(x as isize) = color as u8;
    }
}

// image.c:119  image::image(short, short, uchar*, short)
#[export_name = "_ZN5imageC2EssPhs"]
pub unsafe extern "C" fn abuse_image_ctor_wh(this: *mut image, width: i16, height: i16, page_buffer: *mut u8, create_descriptor: i16) {
    linked_base_init(&raw mut (*this).node, &IMAGE_VT);
    (*this).w = width;
    (*this).h = height;
    if create_descriptor != 0 || !page_buffer.is_null() {
        if create_descriptor == 2 {
            (*this).special = abuse_new_image_descriptor(width, height, 1, (!page_buffer.is_null()) as i32);
        } else {
            (*this).special = abuse_new_image_descriptor(width, height, 0, (!page_buffer.is_null()) as i32);
        }
    } else {
        (*this).special = core::ptr::null_mut();
    }
    image_make_page(this, width, height, page_buffer);
    linked_list_add_end(&mut image_list, this as *mut linked_node);
}

// image.c:133  image::image(spec_entry*, bFILE*)
#[export_name = "_ZN5imageC2EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn abuse_image_ctor_spec(this: *mut image, e: *mut spec_entry, fp: *mut bFILE) {
    linked_base_init(&raw mut (*this).node, &IMAGE_VT);
    bfile_seek(fp, (*e).offset as i32, 0);
    (*this).w = bfile_read_short(fp) as i16;
    (*this).h = bfile_read_short(fp) as i16;
    (*this).special = core::ptr::null_mut();
    image_make_page(this, (*this).w, (*this).h, core::ptr::null_mut());
    let mut i: i16 = 0;
    while i < (*this).h {
        bfile_read(fp, scan_line(this, i) as *mut c_void, (*this).w as i32 as u32);
        i += 1;
    }
    linked_list_add_end(&mut image_list, this as *mut linked_node);
}

// image.c:146  image::image(bFILE*)
#[export_name = "_ZN5imageC2EP5bFILE"]
pub unsafe extern "C" fn abuse_image_ctor_fp(this: *mut image, fp: *mut bFILE) {
    linked_base_init(&raw mut (*this).node, &IMAGE_VT);
    (*this).w = bfile_read_short(fp) as i16;
    (*this).h = bfile_read_short(fp) as i16;
    (*this).special = core::ptr::null_mut();
    image_make_page(this, (*this).w, (*this).h, core::ptr::null_mut());
    let mut i: i16 = 0;
    while i < (*this).h {
        bfile_read(fp, scan_line(this, i) as *mut c_void, (*this).w as i32 as u32);
        i += 1;
    }
    linked_list_add_end(&mut image_list, this as *mut linked_node);
}

// image.c:158
#[export_name = "_Z12image_uninitv"]
pub unsafe extern "C" fn image_uninit() {}

// image.c:170
#[export_name = "_Z13image_cleanupiPv"]
pub unsafe extern "C" fn image_cleanup(_ret: i32, _arg: *mut c_void) { image_uninit(); }

// image.c:174
#[export_name = "_Z10image_initv"]
pub unsafe extern "C" fn image_init() {
    let bt: [u8; 2] = [1, 0];
    let up = bt.as_ptr() as *const u16;
    let wrd: u16 = core::ptr::read_unaligned(up);
    if wrd != 0x01 {
        printf(b"Compiled under wrong ENDING-nes, edit system.h and try again\n\0".as_ptr());
        printf(b"1 (intel) = %d\n\0".as_ptr(), wrd as i32);
        exit(1);
    }
    imerror = 0;
}

// image.c:190
#[export_name = "_ZN5image12total_pixelsEh"]
pub unsafe extern "C" fn image_total_pixels(this: *mut image, background: u8) -> i32 {
    let mut co: i32 = 0;
    let mut i: i16 = (*this).h - 1;
    while i >= 0 {
        let mut c = scan_line(this, i);
        let mut j: i16 = (*this).w - 1;
        while j >= 0 {
            if *c != background { co = co.wrapping_add(1); }
            j -= 1;
            c = c.add(1);
        }
        i -= 1;
    }
    co
}

// image.c:202
#[export_name = "_ZN5image5clearEs"]
pub unsafe extern "C" fn image_clear(this: *mut image, mut color: i16) {
    if color == -1 { color = current_background as i16; }
    if !(*this).special.is_null() {
        let s = (*this).special;
        if (*s).clipx1 <= (*s).clipx2 {
            let mut i: i16 = (*s).clipy2;
            while i >= (*s).clipy1 {
                memset(scan_line(this, i).offset((*s).clipx1 as isize) as *mut c_void, color as i32,
                    ((*s).clipx2 as i32 - (*s).clipx1 as i32 + 1) as u32);
                i -= 1;
            }
        }
    } else {
        let mut i: i16 = (*this).h - 1;
        while i >= 0 {
            memset(scan_line(this, i) as *mut c_void, color as i32, (*this).w as i32 as u32);
            i -= 1;
        }
    }
    im_add_dirty(this, 0, 0, (*this).w as i32 - 1, (*this).h as i32 - 1);
}

// image.c:221
#[export_name = "_ZN5image4copyEv"]
pub unsafe extern "C" fn image_copy(this: *mut image) -> *mut image {
    let dat = jmalloc((*this).w as i32, b"image copy\0".as_ptr()) as *mut u8;
    let im = abuse_image_new_wh((*this).w, (*this).h);
    let mut i: i32 = (*this).h as i32 - 1;
    while i >= 0 {
        let c = scan_line(this, i as i16);
        memcpy(dat as *mut c_void, c as *const c_void, (*this).w as i32 as u32);
        let c = scan_line(im, i as i16);
        memcpy(c as *mut c_void, dat as *const c_void, (*this).w as i32 as u32);
        i -= 1;
    }
    jfree(dat as *mut c_void);
    im
}

// image.c:238
#[export_name = "_ZN5image4lineEssssh"]
pub unsafe extern "C" fn image_line(this: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, color: u8) {
    let mut i: i16;
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    image_get_clip(this, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if (x1 < cx1 && x2 < cx1) || (x1 > cx2 && x2 > cx2) || (y1 < cy1 && y2 < cy1) || (y1 > cy2 && y2 > cy2) {
        return;
    }
    if x1 > x2 {
        i = x1; x1 = x2; x2 = i;
        i = y1; y1 = y2; y2 = i;
    }
    // clip the left side
    if x1 < cx1 {
        let my: i32 = y2 as i32 - y1 as i32;
        let mx: i32 = x2 as i32 - x1 as i32;
        if mx == 0 { return; }
        if my != 0 {
            let b: i32 = (y1 as i32).wrapping_sub((y2 as i32 - y1 as i32).wrapping_mul(x1 as i32) / mx);
            y1 = (my.wrapping_mul(cx1 as i32) / mx).wrapping_add(b) as i16;
            x1 = cx1;
        } else {
            x1 = cx1;
        }
    }
    // clip the right side
    if x2 > cx2 {
        let my: i32 = y2 as i32 - y1 as i32;
        let mx: i32 = x2 as i32 - x1 as i32;
        if mx == 0 { return; }
        if my != 0 {
            let b: i32 = (y1 as i32).wrapping_sub((y2 as i32 - y1 as i32).wrapping_mul(x1 as i32) / mx);
            y2 = (my.wrapping_mul(cx2 as i32) / mx).wrapping_add(b) as i16;
            x2 = cx2;
        } else {
            x2 = cx2;
        }
    }
    if y1 > y2 {
        i = x1; x1 = x2; x2 = i;
        i = y1; y1 = y2; y2 = i;
    }
    // clip the bottom
    if y2 > cy2 {
        let mx: i32 = x2 as i32 - x1 as i32;
        let my: i32 = y2 as i32 - y1 as i32;
        if my == 0 { return; }
        if mx != 0 {
            let b: i32 = (y1 as i32).wrapping_sub((y2 as i32 - y1 as i32).wrapping_mul(x1 as i32) / mx);
            x2 = ((cy2 as i32).wrapping_sub(b).wrapping_mul(mx) / my) as i16;
            y2 = cy2;
        } else {
            y2 = cy2;
        }
    }
    // clip the top
    if y1 < cy1 {
        let mx: i32 = x2 as i32 - x1 as i32;
        let my: i32 = y2 as i32 - y1 as i32;
        if my == 0 { return; }
        if mx != 0 {
            let b: i32 = (y1 as i32).wrapping_sub((y2 as i32 - y1 as i32).wrapping_mul(x1 as i32) / mx);
            x1 = ((cy1 as i32).wrapping_sub(b).wrapping_mul(mx) / my) as i16;
            y1 = cy1;
        } else {
            y1 = cy1;
        }
    }
    if x1 < cx1 || x2 < cx1 || x1 > cx2 || x2 > cx2 || y1 < cy1 || y2 < cy1 || y1 > cy2 || y2 > cy2 {
        return;
    }
    let mut xc: i16;
    let mut xi: i16;
    let mut yc: i16;
    let mut yi: i16;
    if x1 > x2 { xc = x2; xi = x1; } else { xi = x2; xc = x1; }
    yi = y2; yc = y1;
    im_add_dirty(this, xc as i32, yc as i32, xi as i32, yi as i32);
    let mut dcx: u32 = x1 as i32 as u32;
    let mut dcy: u32 = y1 as i32 as u32;
    xc = (x2 as i32 - x1 as i32) as i16;
    yc = (y2 as i32 - y1 as i32) as i16;
    if xc < 0 { xi = -1; } else { xi = 1; }
    if yc < 0 { yi = -1; } else { yi = 1; }
    let n: i16 = abs(xc as i32) as i16;
    let m: i16 = abs(yc as i32) as i16;
    let ycyi: i16 = abs(2i32.wrapping_mul(yc as i32).wrapping_mul(xi as i32)) as i16;
    let mut er: i16 = 0;
    if n > m {
        let xcxi: i16 = abs(2i32.wrapping_mul(xc as i32).wrapping_mul(xi as i32)) as i16;
        i = 0;
        while i <= n {
            *scan_line(this, dcy as i16).wrapping_add(dcx as usize) = color;
            if er > 0 {
                dcy = dcy.wrapping_add(yi as i32 as u32);
                er = (er as i32 - xcxi as i32) as i16;
            }
            er = (er as i32 + ycyi as i32) as i16;
            dcx = dcx.wrapping_add(xi as i32 as u32);
            i = (i as i32 + 1) as i16;
        }
    } else {
        let xcyi: i16 = abs(2i32.wrapping_mul(xc as i32).wrapping_mul(yi as i32)) as i16;
        i = 0;
        while i <= m {
            *scan_line(this, dcy as i16).wrapping_add(dcx as usize) = color;
            if er > 0 {
                dcx = dcx.wrapping_add(xi as i32 as u32);
                er = (er as i32 - ycyi as i32) as i16;
            }
            er = (er as i32 + xcyi as i32) as i16;
            dcy = dcy.wrapping_add(yi as i32 as u32);
            i = (i as i32 + 1) as i16;
        }
    }
}

// image.c:391
#[export_name = "_ZN5image9put_imageEPS_ssc"]
pub unsafe extern "C" fn image_put_image(this: *mut image, screen: *mut image, mut x: i16, mut y: i16, transparent: i8) {
    if !(*screen).special.is_null() {
        image_put_part(this, screen, x, y, 0, 0, ((*this).w as i32 - 1) as i16, ((*this).h as i32 - 1) as i16, transparent);
    } else if x < (*screen).w && y < (*screen).h {
        let mut xl: i16 = (*this).w;
        if x as i32 + xl as i32 > (*screen).w as i32 {
            xl = ((*screen).w as i32 - x as i32) as i16;
        }
        let mut yl: i16 = (*this).h;
        if y as i32 + yl as i32 > (*screen).h as i32 {
            yl = ((*screen).h as i32 - y as i32) as i16;
        }
        let mut startx: i32 = 0;
        let mut starty: i32 = 0;
        if x < 0 { startx = -(x as i32); x = 0; }
        if y < 0 { starty = -(y as i32); y = 0; }
        if xl < 0 || yl < 0 { return; }
        im_add_dirty(screen, x as i32, y as i32, x as i32 + xl as i32 - 1, y as i32 + yl as i32 - 1);
        let mut j: i16 = starty as i16;
        while j < yl {
            let pg1 = scan_line(screen, y);
            let pg2 = scan_line(this, j);
            if transparent != 0 {
                let mut i: i16 = startx as i16;
                let mut source = pg2.offset(startx as isize);
                let mut dest = pg1.offset(x as isize);
                while i < xl {
                    if *source != current_background { *dest = *source; }
                    i = (i as i32 + 1) as i16;
                    source = source.add(1);
                    dest = dest.add(1);
                }
            } else {
                memcpy(pg1.offset(x as isize) as *mut c_void, pg2 as *const c_void, xl as i32 as u32);
            }
            j = (j as i32 + 1) as i16;
            y = (y as i32 + 1) as i16;
        }
    }
}

// image.c:438
#[export_name = "_ZN5image10fill_imageEPS_sssss"]
pub unsafe extern "C" fn image_fill_image(this: *mut image, screen: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, allign: i16) {
    if !(*screen).special.is_null() {
        let s = (*screen).special;
        x1 = bound_x1(s, x1);
        y1 = bound_y1(s, y1);
        x2 = bound_x2(s, x2);
        y2 = bound_y2(s, y2);
    } else {
        if x1 < 0 { x1 = 0; }
        if y2 < 0 { y1 = 0; }
        if x2 >= (*screen).w { x2 = ((*screen).w as i32 - 1) as i16; }
        if y2 >= (*screen).h { y2 = ((*screen).h as i32 - 1) as i16; }
    }
    if x2 < 0 || y2 < 0 || x1 >= (*screen).w || y1 >= (*screen).h { return; }
    im_add_dirty(screen, x1 as i32, y1 as i32, x2 as i32, y2 as i32);
    let w: i16 = (*this).w;
    let start: i16;
    let mut starty: i16;
    if allign != 0 {
        start = (x1 as i32 % w as i32) as i16;
        starty = (y1 as i32 % (*this).h as i32) as i16;
    } else {
        start = 0;
        starty = 0;
    }
    let mut j: i16 = y1;
    while j <= y2 {
        let pg1 = scan_line(screen, j);
        let pg2 = scan_line(this, starty);
        starty = (starty as i32 + 1) as i16;
        if starty >= (*this).h { starty = 0; }
        let mut i: i16 = x1;
        let mut xx: i16 = start;
        while i <= x2 {
            let xl: i16 = imin(w as i32 - xx as i32, x2 as i32 - i as i32 + 1) as i16;
            memcpy(pg1.offset(i as isize) as *mut c_void, pg2.offset(xx as isize) as *const c_void, xl as i32 as u32);
            xx = 0;
            i = (i as i32 + xl as i32) as i16;
        }
        j = (j as i32 + 1) as i16;
    }
}

// image.c:488
#[export_name = "_ZN5image8put_partEPS_ssssssc"]
pub unsafe extern "C" fn image_put_part(this: *mut image, screen: *mut image, mut x: i16, mut y: i16,
    mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, transparent: i8) {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if x1 < 0 { x = (x as i32 + -(x1 as i32)) as i16; x1 = 0; }
    if y1 < 0 { y = (y as i32 + -(y1 as i32)) as i16; y1 = 0; }
    if x2 >= (*this).w { x2 = ((*this).w as i32 - 1) as i16; }
    if y2 >= (*this).h { y2 = ((*this).h as i32 - 1) as i16; }
    if x1 > x2 || y1 > y2 { return; }
    if x > cx2 || y > cy2 || (x as i32 + (x2 as i32 - x1 as i32)) < cx1 as i32 || (y as i32 + (y2 as i32 - y1 as i32)) < cy1 as i32 {
        return;
    }
    if x < cx1 { x1 = (x1 as i32 + (cx1 as i32 - x as i32)) as i16; x = cx1; }
    if y < cy1 { y1 = (y1 as i32 + (cy1 as i32 - y as i32)) as i16; y = cy1; }
    if x as i32 + x2 as i32 - x1 as i32 + 1 > cx2 as i32 { x2 = (cx2 as i32 - x as i32 + x1 as i32) as i16; }
    if y as i32 + y2 as i32 - y1 as i32 + 1 > cy2 as i32 { y2 = (cy2 as i32 - y as i32 + y1 as i32) as i16; }
    if x1 > x2 || y1 > y2 { return; }
    let xl: i16 = (x2 as i32 - x1 as i32 + 1) as i16;
    let yl: i16 = (y2 as i32 - y1 as i32 + 1) as i16;
    im_add_dirty(screen, x as i32, y as i32, x as i32 + xl as i32 - 1, y as i32 + yl as i32 - 1);
    let mut pg1 = scan_line(screen, y);
    let mut pg2 = scan_line(this, y1);
    let mut j: i16 = 0;
    if transparent != 0 {
        while j < yl {
            let mut i: i16 = 0;
            let mut source = pg2.offset(x1 as isize);
            let mut dest = pg1.offset(x as isize);
            while i < xl {
                if *source != current_background { *dest = *source; }
                i = (i as i32 + 1) as i16;
                source = source.add(1);
                dest = dest.add(1);
            }
            pg1 = next_line(screen, pg1);
            pg2 = next_line(this, pg2);
            j = (j as i32 + 1) as i16;
        }
    } else {
        while j < yl {
            memcpy(pg1.offset(x as isize) as *mut c_void, pg2.offset(x1 as isize) as *const c_void, xl as i32 as u32);
            pg1 = next_line(screen, pg1);
            pg2 = next_line(this, pg2);
            j = (j as i32 + 1) as i16;
        }
    }
}

// image.c:561
#[export_name = "_ZN5image13put_part_xrevEPS_ssssssc"]
pub unsafe extern "C" fn image_put_part_xrev(this: *mut image, screen: *mut image, mut x: i16, mut y: i16,
    mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, transparent: i8) {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    let i: i16 = x1;
    x1 = ((*this).w as i32 - x2 as i32 - 1) as i16;
    x2 = ((*this).w as i32 - i as i32 - 1) as i16;
    if x1 < 0 { x = (x as i32 - x1 as i32) as i16; x1 = 0; }
    if y1 < 0 { y = (y as i32 - y1 as i32) as i16; y1 = 0; }
    if !(*screen).special.is_null() {
        desc_get_clip((*screen).special, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
        if x > cx2 || y > cy2 || (x as i32 + (x2 as i32 - x1 as i32)) < 0 || (y as i32 + (y2 as i32 - y1 as i32)) < 0 {
            return;
        }
        if x < cx1 { x1 = (x1 as i32 + (cx1 as i32 - x as i32)) as i16; x = cx1; }
        if y < cy1 { y1 = (y1 as i32 + (cy1 as i32 - y as i32)) as i16; y = cy1; }
        if x as i32 + x2 as i32 - x1 as i32 + 1 > cx2 as i32 { x2 = (cx2 as i32 - x as i32 + x1 as i32) as i16; }
        if y as i32 + y2 as i32 - y1 as i32 + 1 > cy2 as i32 { y2 = (cy2 as i32 - y as i32 + y1 as i32) as i16; }
    } else if x > (*screen).w || y > (*screen).h || (x as i32 + x2 as i32) < 0 || (y as i32 + y2 as i32) < 0 {
        return;
    }
    if x < (*screen).w && y < (*screen).h && x1 < (*this).w && y1 < (*this).h && x1 <= x2 && y1 <= y2 {
        if x2 >= (*this).w { x2 = ((*this).w as i32 - 1) as i16; }
        if y2 >= (*this).h { y2 = ((*this).h as i32 - 1) as i16; }
        let mut xl: i16 = (x2 as i32 - x1 as i32 + 1) as i16;
        if x as i32 + xl as i32 > (*screen).w as i32 { xl = ((*screen).w as i32 - x as i32) as i16; }
        let mut yl: i16 = (y2 as i32 - y1 as i32 + 1) as i16;
        if y as i32 + yl as i32 > (*screen).h as i32 { yl = ((*screen).h as i32 - y as i32) as i16; }
        im_add_dirty(screen, x as i32, y as i32, x as i32 + xl as i32 - 1, y as i32 + yl as i32 - 1);
        let mut j: i16 = 0;
        while j < yl {
            let pg1 = scan_line(screen, (y as i32 + j as i32) as i16);
            let pg2 = scan_line(this, (y1 as i32 + j as i32) as i16);
            let mut i: i16 = 0;
            let mut source = pg2.offset(x1 as isize);
            let mut dest = pg1.offset((x as i32 + xl as i32 - 1) as isize);
            if transparent != 0 {
                while i < xl {
                    if *source != current_background { *dest = *source; }
                    i = (i as i32 + 1) as i16;
                    source = source.add(1);
                    dest = dest.wrapping_sub(1);
                }
            } else {
                while i < xl {
                    *dest = *source;
                    i = (i as i32 + 1) as i16;
                    source = source.add(1);
                    dest = dest.add(1);
                }
            }
            j = (j as i32 + 1) as i16;
        }
    }
}

// image.c:630
#[export_name = "_ZN5image15put_part_maskedEPS_S0_ssssssss"]
pub unsafe extern "C" fn image_put_part_masked(this: *mut image, screen: *mut image, mask: *mut image, mut x: i16, mut y: i16,
    mut maskx: i16, mut masky: i16, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16) {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    if !(*screen).special.is_null() {
        desc_get_clip((*screen).special, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
        if x > cx2 || y > cy2 || (x as i32 + (x2 as i32 - x1 as i32)) < 0 || (y as i32 + (y2 as i32 - y1 as i32)) < 0 {
            return;
        }
        if x < cx1 { x1 = (x1 as i32 + (cx1 as i32 - x as i32)) as i16; x = cx1; }
        if y < cy1 { y1 = (y1 as i32 + (cy1 as i32 - y as i32)) as i16; y = cy1; }
        if x as i32 + x2 as i32 - x1 as i32 > cx2 as i32 { x2 = (cx2 as i32 + x1 as i32 - x as i32) as i16; }
        if y as i32 + y2 as i32 - y1 as i32 > cy2 as i32 { y2 = (cy2 as i32 + y1 as i32 - y as i32) as i16; }
    } else if x > (*screen).w || y > (*screen).h || (x as i32 + x1 as i32) < 0 || (y as i32 + y1 as i32) < 0 {
        return;
    }
    let ml: i16 = (*mask).w;
    let mh: i16 = (*mask).h;
    if x < (*screen).w && y < (*screen).h && x1 < (*this).w && y1 < (*this).h && maskx < ml && masky < mh && x1 <= x2 && y1 <= y2 {
        if x2 >= (*this).w { x2 = ((*this).w as i32 - 1) as i16; }
        if y2 >= (*this).h { y2 = ((*this).h as i32 - 1) as i16; }
        let mut xl: i16 = (x2 as i32 - x1 as i32 + 1) as i16;
        if x as i32 + xl as i32 > (*screen).w as i32 { xl = ((*screen).w as i32 - x as i32 - 1) as i16; }
        let mut yl: i16 = (y2 as i32 - y1 as i32 + 1) as i16;
        if y as i32 + yl as i32 > (*screen).h as i32 { yl = ((*screen).h as i32 - y as i32 - 1) as i16; }
        im_add_dirty(screen, x as i32, y as i32, x as i32 + xl as i32 - 1, y as i32 + yl as i32 - 1);
        let mut j: i16 = 0;
        while j < yl {
            let pg1 = scan_line(screen, (y as i32 + j as i32) as i16);
            let pg2 = scan_line(this, (y1 as i32 + j as i32) as i16);
            let pg3 = scan_line(mask, masky);
            masky = (masky as i32 + 1) as i16;
            if masky >= mh { masky = 0; }
            let mut i: i16 = 0;
            while i < xl {
                if *pg3.offset((maskx as i32 + i as i32) as isize) != 0 {
                    *pg1.offset((x as i32 + i as i32) as isize) = *pg2.offset((x1 as i32 + i as i32) as isize);
                }
                if maskx >= ml { maskx = 0; }
                i = (i as i32 + 1) as i16;
            }
            j = (j as i32 + 1) as i16;
        }
    }
}

// image.c:688
#[export_name = "_ZN5image15brightest_colorEP7palette"]
pub unsafe extern "C" fn image_brightest_color(this: *mut image, pal: *mut palette) -> u8 {
    let (mut r, mut g, mut b): (u8, u8, u8) = (0, 0, 0);
    let mut brv: i32 = 0;
    let mut bri: u8 = 0;
    let mut j: i16 = 0;
    while j < (*this).h {
        let p = scan_line(this, j);
        let mut i: i16 = 0;
        while i < (*this).w {
            palette_get(pal, *p.offset(i as isize) as i32, &mut r, &mut g, &mut b);
            if (r as i32).wrapping_mul(g as i32).wrapping_mul(b as i32) > brv {
                brv = (r as i32).wrapping_mul(g as i32).wrapping_mul(b as i32);
                bri = *p.offset(i as isize);
            }
            i = (i as i32 + 1) as i16;
        }
        j = (j as i32 + 1) as i16;
    }
    bri
}

// image.c:706
#[export_name = "_ZN5image13darkest_colorEP7palettes"]
pub unsafe extern "C" fn image_darkest_color(this: *mut image, pal: *mut palette, noblack: i16) -> u8 {
    let (mut r, mut g, mut b): (u8, u8, u8) = (0, 0, 0);
    let mut brv: i32 = 258i32.wrapping_mul(258).wrapping_mul(258);
    let mut bri: u8 = 0;
    let mut j: i16 = 0;
    while j < (*this).h {
        let p = scan_line(this, j);
        let mut i: i16 = 0;
        while i < (*this).w {
            palette_get(pal, *p.offset(i as isize) as i32, &mut r, &mut g, &mut b);
            let x: i32 = (r as i32).wrapping_mul(g as i32).wrapping_mul(b as i32);
            if x < brv && (x != 0 || noblack == 0) {
                brv = x;
                bri = *p.offset(i as isize);
            }
            i = (i as i32 + 1) as i16;
        }
        j = (j as i32 + 1) as i16;
    }
    bri
}

// image.c:724
#[export_name = "_ZN5image9rectangleEssssh"]
pub unsafe extern "C" fn image_rectangle(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8) {
    image_line(this, x1, y1, x2, y1, color);
    image_line(this, x2, y1, x2, y2, color);
    image_line(this, x1, y2, x2, y2, color);
    image_line(this, x1, y1, x1, y2, color);
}

// image.c:732
#[export_name = "_ZN5image8set_clipEssss"]
pub unsafe extern "C" fn image_set_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16) {
    if (*this).special.is_null() {
        (*this).special = abuse_new_image_descriptor((*this).w, (*this).h, 0, 0);
    }
    desc_set_clip((*this).special, x1, y1, x2, y2);
}

// image.c:743
#[export_name = "_ZN5image8get_clipERsS0_S0_S0_"]
pub unsafe extern "C" fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16) {
    if !(*this).special.is_null() {
        desc_get_clip((*this).special, x1, y1, x2, y2);
    } else {
        *x1 = 0;
        *y1 = 0;
        *x2 = ((*this).w as i32 - 1) as i16;
        *y2 = ((*this).h as i32 - 1) as i16;
    }
}

// image.c:751
#[export_name = "_ZN5image7in_clipEssss"]
pub unsafe extern "C" fn image_in_clip(this: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16) {
    if !(*this).special.is_null() {
        let s = (*this).special;
        if x1 < (*s).clipx1 { x1 = (*s).clipx1; }
        if y1 < (*s).clipy1 { y1 = (*s).clipy1; }
        if x2 > (*s).clipx2 { x2 = (*s).clipx2; }
        if y2 > (*s).clipy2 { y2 = (*s).clipy2; }
    }
    image_set_clip(this, x1, y1, x2, y2);
}

// image.c:770
#[export_name = "_ZN16image_descriptor14reduce_dirtiesEv"]
pub unsafe extern "C" fn image_descriptor_reduce_dirties(this: *mut image_descriptor) {
    let mut x1: i16 = 6000;
    let mut y1: i16 = 6000;
    let mut x2: i16 = 0;
    let mut y2: i16 = 0;
    let mut p = (*this).dirties.fn_ as *mut dirty_rect;
    let mut nn: i16 = (*this).dirties.nn as i16;
    while nn > 0 {
        if (*p).dx1 < x1 { x1 = (*p).dx1; }
        if (*p).dy1 < y1 { y1 = (*p).dy1; }
        if (*p).dx2 > x2 { x2 = (*p).dx2; }
        if (*p).dy2 > y2 { y2 = (*p).dy2; }
        let q = p;
        p = dirty_next(p);
        linked_list_unlink(&mut (*this).dirties, q as *mut linked_node);
        abuse_linked_node_delete(q as *mut linked_node);
        nn = (nn as i32 - 1) as i16;
    }
    dirties_add_front(this, x1 as i32, y1 as i32, x2 as i32, y2 as i32);
}

// image.c:793
#[export_name = "_ZN16image_descriptor12delete_dirtyEiiii"]
pub unsafe extern "C" fn image_descriptor_delete_dirty(this: *mut image_descriptor, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    let (mut ax1, mut ay1, mut ax2, mut ay2): (i16, i16, i16, i16);
    if (*this).keep_dirt != 0 {
        if x1 < 0 { x1 = 0; }
        if y1 < 0 { y1 = 0; }
        if x2 >= (*this).l as i32 { x2 = (*this).l as i32 - 1; }
        if y2 >= (*this).h as i32 { y2 = (*this).h as i32 - 1; }
        if x1 > x2 { return; }
        if y1 > y2 { return; }
        let mut i: i16 = (*this).dirties.nn as i16;
        if i == 0 {
            return;
        } else {
            let mut p = (*this).dirties.fn_ as *mut dirty_rect;
            while i != 0 {
                let next = dirty_next(p);
                let (pdx1, pdy1, pdx2, pdy2) = ((*p).dx1 as i32, (*p).dy1 as i32, (*p).dx2 as i32, (*p).dy2 as i32);
                // are the two touching?
                if !(x2 < pdx1 || y2 < pdy1 || x1 > pdx2 || y1 > pdy2) {
                    // does it take a x slice off? (across)
                    if x2 >= (*p).dx2 as i32 && x1 <= (*p).dx1 as i32 {
                        if y2 >= (*p).dy2 as i32 && y1 <= (*p).dy1 as i32 {
                            linked_list_unlink(&mut (*this).dirties, p as *mut linked_node);
                            abuse_linked_node_delete(p as *mut linked_node);
                        } else if y2 >= (*p).dy2 as i32 {
                            (*p).dy2 = (y1 - 1) as i16;
                        } else if y1 <= (*p).dy1 as i32 {
                            (*p).dy1 = (y2 + 1) as i16;
                        } else {
                            dirties_add_front(this, (*p).dx1 as i32, (*p).dy1 as i32, (*p).dx2 as i32, y1 - 1);
                            (*p).dy1 = (y2 + 1) as i16;
                        }
                    }
                    // does it take a y slice off (down)
                    else if y2 >= (*p).dy2 as i32 && y1 <= (*p).dy1 as i32 {
                        if x2 >= (*p).dx2 as i32 {
                            (*p).dx2 = (x1 - 1) as i16;
                        } else if x1 <= (*p).dx1 as i32 {
                            (*p).dx1 = (x2 + 1) as i16;
                        } else {
                            dirties_add_front(this, (*p).dx1 as i32, (*p).dy1 as i32, x1 - 1, (*p).dy2 as i32);
                            (*p).dx1 = (x2 + 1) as i16;
                        }
                    }
                    // otherwise it just takes a little chunk off
                    else {
                        if x2 >= (*p).dx2 as i32 { ax1 = (*p).dx1; ax2 = (x1 - 1) as i16; }
                        else if x1 <= (*p).dx1 as i32 { ax1 = (x2 + 1) as i16; ax2 = (*p).dx2; }
                        else { ax1 = (*p).dx1; ax2 = (x1 - 1) as i16; }
                        if y2 >= (*p).dy2 as i32 { ay1 = y1 as i16; ay2 = (*p).dy2; }
                        else if y1 <= (*p).dy1 as i32 { ay1 = (*p).dy1; ay2 = y2 as i16; }
                        else { ay1 = y1 as i16; ay2 = y2 as i16; }
                        dirties_add_front(this, ax1 as i32, ay1 as i32, ax2 as i32, ay2 as i32);

                        if x2 >= (*p).dx2 as i32 || x1 <= (*p).dx1 as i32 { ax1 = (*p).dx1; ax2 = (*p).dx2; }
                        else { ax1 = (x2 + 1) as i16; ax2 = (*p).dx2; }

                        if y2 >= (*p).dy2 as i32 {
                            if ax1 == (*p).dx1 { ay1 = (*p).dy1; ay2 = (y1 - 1) as i16; }
                            else { ay1 = y1 as i16; ay2 = (*p).dy2; }
                        } else if y1 <= (*p).dy1 as i32 {
                            if ax1 == (*p).dx1 { ay1 = (y2 + 1) as i16; ay2 = (*p).dy2; }
                            else { ay1 = (*p).dy1; ay2 = y2 as i16; }
                        } else {
                            if ax1 == (*p).dx1 { ay1 = (*p).dy1; ay2 = (y1 - 1) as i16; }
                            else { ay1 = y1 as i16; ay2 = y2 as i16; }
                        }
                        dirties_add_front(this, ax1 as i32, ay1 as i32, ax2 as i32, ay2 as i32);

                        if x1 > (*p).dx1 as i32 && x2 < (*p).dx2 as i32 {
                            if y1 > (*p).dy1 as i32 && y2 < (*p).dy2 as i32 {
                                dirties_add_front(this, (*p).dx1 as i32, (*p).dy1 as i32, (*p).dx2 as i32, y1 - 1);
                                dirties_add_front(this, (*p).dx1 as i32, y2 + 1, (*p).dx2 as i32, (*p).dy2 as i32);
                            } else if y1 <= (*p).dy1 as i32 {
                                dirties_add_front(this, (*p).dx1 as i32, y2 + 1, (*p).dx2 as i32, (*p).dy2 as i32);
                            } else {
                                dirties_add_front(this, (*p).dx1 as i32, (*p).dy1 as i32, (*p).dx2 as i32, y1 - 1);
                            }
                        } else if y1 > (*p).dy1 as i32 && y2 < (*p).dy2 as i32 {
                            dirties_add_front(this, (*p).dx1 as i32, y2 + 1, (*p).dx2 as i32, (*p).dy2 as i32);
                        }
                        linked_list_unlink(&mut (*this).dirties, p as *mut linked_node);
                        abuse_linked_node_delete(p as *mut linked_node);
                    }
                }
                i = (i as i32 - 1) as i16;
                p = next;
            }
        }
    }
}

// image.c:880  specifies that an area is a dirty
#[export_name = "_ZN16image_descriptor9add_dirtyEiiii"]
pub unsafe extern "C" fn image_descriptor_add_dirty(this: *mut image_descriptor, mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    if (*this).keep_dirt != 0 {
        if x1 < 0 { x1 = 0; }
        if y1 < 0 { y1 = 0; }
        if x2 >= (*this).l as i32 { x2 = (*this).l as i32 - 1; }
        if y2 >= (*this).h as i32 { y2 = (*this).h as i32 - 1; }
        if x1 > x2 { return; }
        if y1 > y2 { return; }
        let mut i: i16 = (*this).dirties.nn as i16;
        if i == 0 {
            dirties_add_front(this, x1, y1, x2, y2);
        } else if i as i32 >= MAX_DIRTY {
            dirties_add_front(this, x1, y1, x2, y2);
            image_descriptor_reduce_dirties(this);
        } else {
            let mut p = (*this).dirties.fn_ as *mut dirty_rect;
            while i > 0 {
                // does the new rectangle completly enclose the check rectangle
                if x1 <= (*p).dx1 as i32 && y1 <= (*p).dy1 as i32 && x2 >= (*p).dx2 as i32 && y2 >= (*p).dy2 as i32 {
                    let tmp = dirty_next(p);
                    linked_list_unlink(&mut (*this).dirties, p as *mut linked_node);
                    abuse_linked_node_delete(p as *mut linked_node);
                    if (*this).dirties.fn_.is_null() {
                        i = 0;
                    } else {
                        p = tmp;
                    }
                } else if !(x2 < (*p).dx1 as i32 || y2 < (*p).dy1 as i32 || x1 > (*p).dx2 as i32 || y1 > (*p).dy2 as i32) {
                    if x1 < (*p).dx1 as i32 {
                        image_descriptor_add_dirty(this, x1, imax(y1, (*p).dy1 as i32), (*p).dx1 as i32 - 1, imin(y2, (*p).dy2 as i32));
                    }
                    if x2 > (*p).dx2 as i32 {
                        image_descriptor_add_dirty(this, (*p).dx2 as i32 + 1, imax(y1, (*p).dy1 as i32), x2, imin(y2, (*p).dy2 as i32));
                    }
                    if y1 < (*p).dy1 as i32 {
                        image_descriptor_add_dirty(this, x1, y1, x2, (*p).dy1 as i32 - 1);
                    }
                    if y2 > (*p).dy2 as i32 {
                        image_descriptor_add_dirty(this, x1, (*p).dy2 as i32 + 1, x2, y2);
                    }
                    return;
                } else {
                    p = dirty_next(p);
                }
                i = (i as i32 - 1) as i16;
            }
            linked_list_add_end(&mut (*this).dirties, new_dirty(x1, y1, x2, y2));
        }
    }
}

// image.c:955
#[export_name = "_ZN5image3barEssssh"]
pub unsafe extern "C" fn image_bar(this: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, color: u8) {
    if x1 > x2 || y1 > y2 { return; }
    if !(*this).special.is_null() {
        let s = (*this).special;
        x1 = bound_x1(s, x1);
        y1 = bound_y1(s, y1);
        x2 = bound_x2(s, x2);
        y2 = bound_y2(s, y2);
    } else {
        if x1 < 0 { x1 = 0; }
        if y1 < 0 { y1 = 0; }
        if x2 >= (*this).w { x2 = ((*this).w as i32 - 1) as i16; }
        if y2 >= (*this).h { y2 = ((*this).h as i32 - 1) as i16; }
    }
    if x2 < 0 || y2 < 0 || x1 >= (*this).w || y1 >= (*this).h || x2 < x1 || y2 < y1 { return; }
    let mut y: i16 = y1;
    while y <= y2 {
        memset(scan_line(this, y).offset(x1 as isize) as *mut c_void, color as i32, (x2 as i32 - x1 as i32 + 1) as u32);
        y = (y as i32 + 1) as i16;
    }
    im_add_dirty(this, x1 as i32, y1 as i32, x2 as i32, y2 as i32);
}

// image.c:978
#[export_name = "_ZN5image7xor_barEssssh"]
pub unsafe extern "C" fn image_xor_bar(this: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, color: u8) {
    if x1 > x2 || y1 > y2 { return; }
    if !(*this).special.is_null() {
        let s = (*this).special;
        x1 = bound_x1(s, x1);
        y1 = bound_y1(s, y1);
        x2 = bound_x2(s, x2);
        y2 = bound_y2(s, y2);
    } else {
        if x1 < 0 { x1 = 0; }
        if y1 < 0 { y1 = 0; }
        if x2 >= (*this).w { x2 = ((*this).w as i32 - 1) as i16; }
        if y2 >= (*this).h { y2 = ((*this).h as i32 - 1) as i16; }
    }
    if x2 < 0 || y2 < 0 || x1 >= (*this).w || y1 >= (*this).h || x2 < x1 || y2 < y1 { return; }
    let mut sl = scan_line(this, y1).offset(x1 as isize);
    let mut y: i16 = y1;
    while y <= y2 {
        let mut s = sl;
        let mut x: i16 = x1;
        while x <= x2 {
            *s = *s ^ color;
            x = (x as i32 + 1) as i16;
            s = s.add(1);
        }
        sl = sl.offset((*this).w as isize);
        y = (y as i32 + 1) as i16;
    }
    im_add_dirty(this, x1 as i32, y1 as i32, x2 as i32, y2 as i32);
}

// image.c:1006
#[export_name = "_ZN5image15unpack_scanlineEsc"]
pub unsafe extern "C" fn image_unpack_scanline(this: *mut image, line: i16, bitsperpixel: i8) {
    let ex = jmalloc((*this).w as i32, b"image::unpacked scanline\0".as_ptr()) as *mut u8;
    let sl = scan_line(this, line);
    memcpy(ex as *mut c_void, sl as *const c_void, (*this).w as i32 as u32);
    let mask: u8;
    let bt: u8;
    if bitsperpixel == 1 { mask = 128; bt = 8; }
    else if bitsperpixel == 2 { mask = 128 + 64; bt = 4; }
    else { mask = 128 + 64 + 32 + 16; bt = 2; }
    let mut x: i16 = 0;
    while x < (*this).w {
        let sh: u8 = (((x as i32 % bt as i32) as u32).wrapping_shl((bitsperpixel as i32 - 1) as u32)) as u8;
        let v: i32 = (*ex.offset((x as i32 / bt as i32) as isize) as i32 & (mask as i32).wrapping_shr(sh as u32))
            .wrapping_shr((bt as i32 - sh as i32 - 1) as u32);
        *sl.offset(x as isize) = v as u8;
        x = (x as i32 + 1) as i16;
    }
    jfree(ex as *mut c_void);
}

// image.c:1025
#[export_name = "_ZN5image6ditherEP7palette"]
pub unsafe extern "C" fn image_dither(this: *mut image, pal: *mut palette) {
    let dt_matrix: [u8; 16] = [0, 136, 24, 170, 68, 204, 102, 238, 51, 187, 17, 153, 119, 255, 85, 221];
    let mut y: i16 = ((*this).h as i32 - 1) as i16;
    while y >= 0 {
        let sl = scan_line(this, y);
        let mut i: i16 = 0;
        let j: i16 = (y as i32 % 4) as i16;
        let mut x: i16 = ((*this).w as i32 - 1) as i16;
        while x >= 0 {
            let red: u32 = (*(*pal).pal.offset(*sl.offset(x as isize) as isize)).red as u32;
            if red > dt_matrix[(j as i32 * 4 + i as i32) as usize] as u32 {
                *sl.offset(x as isize) = 255;
            } else {
                *sl.offset(x as isize) = 0;
            }
            if i == 3 { i = 0; } else { i = (i as i32 + 1) as i16; }
            x = (x as i32 - 1) as i16;
        }
        y = (y as i32 - 1) as i16;
    }
}

// image.c:1042
#[export_name = "_ZN16image_descriptor13clear_dirtiesEv"]
pub unsafe extern "C" fn image_descriptor_clear_dirties(this: *mut image_descriptor) {
    let mut dr = (*this).dirties.fn_ as *mut dirty_rect;
    while !dr.is_null() {
        linked_list_unlink(&mut (*this).dirties, dr as *mut linked_node);
        abuse_linked_node_delete(dr as *mut linked_node);
        dr = (*this).dirties.fn_ as *mut dirty_rect;
    }
}

/// An x87 80-bit extended value, as g++ -O2 keeps `double` locals in registers on i386.
#[derive(Clone, Copy)]
struct F80([u8; 10]);

#[inline(always)]
unsafe fn f80_zero() -> F80 {
    let mut o = F80([0; 10]);
    asm!("fldz", "fstp tbyte ptr [{o}]", o = in(reg) o.0.as_mut_ptr(),
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _);
    o
}
/// (double)a/(double)b evaluated in extended precision
#[inline(always)]
unsafe fn f80_div(a: i16, b: i16) -> F80 {
    let mut o = F80([0; 10]);
    asm!("fild word ptr [{a}]", "fild word ptr [{b}]", "fdivp st(1), st", "fstp tbyte ptr [{o}]",
        a = in(reg) &a as *const i16, b = in(reg) &b as *const i16, o = in(reg) o.0.as_mut_ptr(),
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _);
    o
}
#[inline(always)]
unsafe fn f80_add(a: F80, b: F80) -> F80 {
    let mut o = F80([0; 10]);
    asm!("fld tbyte ptr [{a}]", "fld tbyte ptr [{b}]", "faddp st(1), st", "fstp tbyte ptr [{o}]",
        a = in(reg) a.0.as_ptr(), b = in(reg) b.0.as_ptr(), o = in(reg) o.0.as_mut_ptr(),
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _);
    o
}
/// (int)a, truncating
#[inline(always)]
unsafe fn f80_trunc(a: F80) -> i32 {
    let mut o: i32 = 0;
    asm!("fld tbyte ptr [{a}]", "fisttp dword ptr [{o}]",
        a = in(reg) a.0.as_ptr(), o = in(reg) &mut o as *mut i32,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _);
    o
}

// image.c:1050
#[export_name = "_ZN5image6resizeEss"]
pub unsafe extern "C" fn image_resize(this: *mut image, new_width: i16, new_height: i16) {
    let old_width: i32 = (*this).w as i32;
    let old_height: i32 = (*this).h as i32;
    let im = jmalloc(((*this).w as i32).wrapping_mul((*this).h as i32), b"image::resized\0".as_ptr()) as *mut u8;
    memcpy(im as *mut c_void, scan_line(this, 0) as *const c_void, ((*this).w as i32).wrapping_mul((*this).h as i32) as u32);

    image_delete_page(this);
    image_make_page(this, new_width, new_height, core::ptr::null_mut());
    (*this).w = new_width;
    (*this).h = new_height;

    let yc = f80_div(old_height as i16, new_height);
    let xc = f80_div(old_width as i16, new_width);
    let mut y2: i16 = 0;
    let mut yd = f80_zero();
    while y2 < new_height {
        let y: i16 = f80_trunc(yd) as i16;
        let sl1 = im.offset((y as i32).wrapping_mul(old_width) as isize);
        let sl2 = scan_line(this, y2);
        let mut xd = f80_zero();
        let mut x2: i16 = 0;
        while x2 < new_width {
            *sl2.offset(x2 as isize) = *sl1.offset(f80_trunc(xd) as isize);
            xd = f80_add(xd, xc);
            x2 = (x2 as i32 + 1) as i16;
        }
        yd = f80_add(yd, yc);
        y2 = (y2 as i32 + 1) as i16;
    }
    jfree(im as *mut c_void);
    if !(*this).special.is_null() {
        desc_resize((*this).special, new_width, new_height);
    }
}

// image.c:1083
#[export_name = "_ZN5image6scrollEssssss"]
pub unsafe extern "C" fn image_scroll(this: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16, xd: i16, yd: i16) {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    if !(*this).special.is_null() {
        desc_get_clip((*this).special, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
        x1 = imax(x1 as i32, cx1 as i32) as i16;
        y1 = imax(cy1 as i32, y1 as i32) as i16;
        x2 = imin(x2 as i32, cx2 as i32) as i16;
        y2 = imin(y2 as i32, cy2 as i32) as i16;
    }
    let xsrc: i16;
    let xdst: i16;
    let mut ysrc: i16;
    let mut ydst: i16;
    let xtot: i16 = (x2 as i32 - x1 as i32 - abs(xd as i32) + 1) as i16;
    if xd < 0 { xsrc = (x1 as i32 - xd as i32) as i16; xdst = x1; } else { xsrc = (x2 as i32 - xd as i32) as i16; xdst = x2; }
    if yd < 0 { ysrc = (y1 as i32 - yd as i32) as i16; ydst = y1; } else { ysrc = (y2 as i32 - yd as i32) as i16; ydst = y2; }
    let mut ytot: i16 = (y2 as i32 - y1 as i32 - abs(yd as i32) + 1) as i16;
    while ytot != 0 {
        let mut src = scan_line(this, ysrc).offset(xsrc as isize);
        let mut dst = scan_line(this, ydst).offset(xdst as isize);
        if xd < 0 {
            let mut xt: i16 = xtot;
            while xt != 0 {
                *dst = *src;
                dst = dst.wrapping_add(1);
                src = src.wrapping_add(1);
                xt = (xt as i32 - 1) as i16;
            }
        } else {
            let mut xt: i16 = xtot;
            while xt != 0 {
                *dst = *src;
                dst = dst.wrapping_sub(1);
                src = src.wrapping_sub(1);
                xt = (xt as i32 - 1) as i16;
            }
        }
        if yd < 0 {
            ysrc = (ysrc as i32 + 1) as i16;
            ydst = (ydst as i32 + 1) as i16;
        } else {
            ysrc = (ysrc as i32 - 1) as i16;
            ydst = (ydst as i32 - 1) as i16;
        }
        ytot = (ytot as i32 - 1) as i16;
    }
    im_add_dirty(this, x1 as i32, y1 as i32, x2 as i32, y2 as i32);
}

// image.c:1109
#[export_name = "_ZN5image13create_smoothEs"]
pub unsafe extern "C" fn image_create_smooth(this: *mut image, smoothness: i16) -> *mut image {
    if smoothness == 0 { return core::ptr::null_mut(); }
    let mut d: i16 = (smoothness as i32 * 2 + 1) as i16;
    d = (d as i32).wrapping_mul(d as i32) as i16;
    let im = abuse_image_new_wh((*this).w, (*this).h);
    let sm = smoothness as i32;
    let mut i: i16 = 0;
    while i < (*this).w {
        let mut j: i16 = 0;
        while j < (*this).h {
            let mut t: i16 = 0;
            let mut k: i16 = -smoothness;
            while k as i32 <= sm {
                let mut l: i16 = -smoothness;
                while l as i32 <= sm {
                    if i as i32 + k as i32 > sm && (i as i32 + k as i32) < (*this).w as i32 - sm
                        && (j as i32 + l as i32) < (*this).h as i32 - sm && j as i32 + l as i32 > sm {
                        t = (t as i32 + image_pixel(this, (i as i32 + k as i32) as i16, (j as i32 + l as i32) as i16) as i32) as i16;
                    } else {
                        t = (t as i32 + image_pixel(this, i, j) as i32) as i16;
                    }
                    l = (l as i32 + 1) as i16;
                }
                k = (k as i32 + 1) as i16;
            }
            image_putpixel(im, i, j, (t as i32 / d as i32) as i8);
            j = (j as i32 + 1) as i16;
        }
        i = (i as i32 + 1) as i16;
    }
    im
}

// image.c:1131
#[export_name = "_ZN5image9wiget_barEsssshhh"]
pub unsafe extern "C" fn image_wiget_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, light: u8, med: u8, dark: u8) {
    image_line(this, x1, y1, x2, y1, light);
    image_line(this, x1, y1, x1, y2, light);
    image_line(this, x2, (y1 as i32 + 1) as i16, x2, y2, dark);
    image_line(this, (x1 as i32 + 1) as i16, y2, (x2 as i32 - 1) as i16, y2, dark);
    image_bar(this, (x1 as i32 + 1) as i16, (y1 as i32 + 1) as i16, (x2 as i32 - 1) as i16, (y2 as i32 - 1) as i16, med);
}

#[repr(C)]
struct fill_rec {
    x: i16,
    y: i16,
    last: *mut fill_rec,
}
#[inline(always)]
unsafe fn new_fill_rec(x: i16, y: i16, last: *mut fill_rec) -> *mut fill_rec {
    let r = malloc(core::mem::size_of::<fill_rec>() as u32) as *mut fill_rec;
    (*r).x = x;
    (*r).y = y;
    (*r).last = last;
    r
}

// image.c:1157
#[export_name = "_ZN5image10flood_fillEssh"]
pub unsafe extern "C" fn image_flood_fill(this: *mut image, mut x: i16, mut y: i16, color: u8) {
    let mut recs: *mut fill_rec = core::ptr::null_mut();
    let mut sl = scan_line(this, y);
    let fcolor: u8 = *sl.offset(x as isize);
    if fcolor == color { return; }
    loop {
        if !recs.is_null() {
            let r = recs;
            recs = (*recs).last;
            x = (*r).x;
            y = (*r).y;
            free(r as *mut c_void);
        }
        sl = scan_line(this, y);
        if *sl.offset(x as isize) == fcolor {
            while *sl.offset(x as isize) == fcolor && x > 0 { x = (x as i32 - 1) as i16; }
            if *sl.offset(x as isize) != fcolor { x = (x as i32 + 1) as i16; }
            if y > 0 {
                let above = scan_line(this, (y as i32 - 1) as i16);
                if *above.offset(x as isize) == fcolor {
                    recs = new_fill_rec(x, (y as i32 - 1) as i16, recs);
                }
            }
            if (y as i32) < (*this).h as i32 - 1 {
                let above = scan_line(this, (y as i32 + 1) as i16);
                if *above.offset(x as isize) == fcolor {
                    recs = new_fill_rec(x, (y as i32 + 1) as i16, recs);
                }
            }
            loop {
                *sl.offset(x as isize) = color;
                if y > 0 {
                    let above = scan_line(this, (y as i32 - 1) as i16);
                    if x > 0 && *above.offset((x as i32 - 1) as isize) != fcolor && *above.offset(x as isize) == fcolor {
                        recs = new_fill_rec(x, (y as i32 - 1) as i16, recs);
                    }
                }
                if (y as i32) < (*this).h as i32 - 1 {
                    let below = scan_line(this, (y as i32 + 1) as i16);
                    if x > 0 && *below.offset((x as i32 - 1) as isize) != fcolor && *below.offset(x as isize) == fcolor {
                        recs = new_fill_rec(x, (y as i32 + 1) as i16, recs);
                    }
                }
                x = (x as i32 + 1) as i16;
                if !(*sl.offset(x as isize) == fcolor && x < (*this).w) { break; }
            }
            x = (x as i32 - 1) as i16;
            if y > 0 {
                let above = scan_line(this, (y as i32 - 1) as i16);
                if *above.offset(x as isize) == fcolor {
                    recs = new_fill_rec(x, (y as i32 - 1) as i16, recs);
                }
            }
            if (y as i32) < (*this).h as i32 - 1 {
                let above = scan_line(this, (y as i32 + 1) as i16);
                if *above.offset(x as isize) == fcolor {
                    recs = new_fill_rec(x, (y as i32 + 1) as i16, recs);
                }
            }
        }
        if recs.is_null() { break; }
    }
}

// image.c:1236
#[export_name = "_ZN5image8burn_ledEsslss"]
pub unsafe extern "C" fn image_burn_led(this: *mut image, mut x: i16, y: i16, num: i32, color: i16, scale: i16) {
    let mut st = [0u8; 100];
    let ledx: [i16; 14] = [1, 2, 1, 2, 3, 3, 3, 3, 1, 2, 0, 0, 0, 0];
    let ledy: [i16; 14] = [3, 3, 0, 0, 1, 2, 4, 6, 7, 7, 4, 6, 1, 2];
    let dig: [i16; 11] = [2 + 4 + 8 + 16 + 32 + 64, 4 + 8, 2 + 4 + 1 + 32 + 16, 2 + 4 + 1 + 8 + 16, 64 + 1 + 4 + 8,
        2 + 64 + 1 + 8 + 16, 64 + 32 + 1 + 8 + 16, 2 + 4 + 8, 1 + 2 + 4 + 8 + 16 + 32 + 64, 64 + 2 + 4 + 1 + 8, 1];
    sprintf(st.as_mut_ptr(), b"%8ld\0".as_ptr(), num);
    let sc = scale as i32;
    let mut xx: i16 = 0;
    while xx < 8 {
        if st[xx as usize] != b' ' {
            let zz: i16 = if st[xx as usize] == b'-' { 10 } else { (st[xx as usize] as i8 as i32 - b'0' as i32) as i16 };
            let mut yy: i16 = 0;
            while yy < 7 {
                if ((1i32 << yy) & dig[zz as usize] as i32) != 0 {
                    let yi = yy as usize * 2;
                    image_line(this,
                        (x as i32 + ledx[yi] as i32 * sc) as i16,
                        (y as i32 + ledy[yi] as i32 * sc) as i16,
                        (x as i32 + ledx[yi + 1] as i32 * sc) as i16,
                        (y as i32 + ledy[yi + 1] as i32 * sc) as i16,
                        color as u8);
                }
                yy = (yy as i32 + 1) as i16;
            }
        }
        x = (x as i32 + 6 * sc) as i16;
        xx = (xx as i32 + 1) as i16;
    }
}

// image.c:1264
#[export_name = "_ZN5image18copy_part_ditheredEssss"]
pub unsafe extern "C" fn image_copy_part_dithered(this: *mut image, mut x1: i16, mut y1: i16, mut x2: i16, mut y2: i16) -> *mut image {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    image_get_clip(this, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if y1 < cy1 { y1 = cy1; }
    if x1 < cx1 { x1 = cx1; }
    if y2 > cy2 { y2 = cy2; }
    if x2 > cx2 { x2 = cx2; }
    if x2 < x1 || y2 < y1 { return core::ptr::null_mut(); }
    let ret = abuse_image_new_wh(((x2 as i32 - x1 as i32 + 8) / 8) as i16, (y2 as i32 - y1 as i32 + 1) as i16);
    if last_loaded().is_null() {
        image_clear(ret, -1);
    } else {
        let mut y: i16 = y1;
        let mut ry: i16 = 0;
        let mut dity: i16 = ((y1 as i32 % 4) * 4) as i16;
        while y <= y2 {
            let sl1 = scan_line(ret, ry);
            let sl2 = scan_line(this, y);
            memset(sl1 as *mut c_void, 0, ((x2 as i32 - x1 as i32 + 8) / 8) as u32);
            let mut bo: i16 = 7;
            let mut rx: i16 = 0;
            let mut x: i16 = x1;
            let mut ditx: i16 = (x1 as i32 % 4) as i16;
            while x <= x2 {
                let red: u32 = (*(*last_loaded()).pal.offset(*sl2.offset(x as isize) as isize)).red as u32;
                if red > dither_matrix[(ditx as i32 + dity as i32) as usize] as u32 {
                    let p = sl1.offset(rx as isize);
                    *p = (*p as i32 | (1i32.wrapping_shl(bo as u32))) as u8;
                }
                if bo != 0 {
                    bo = (bo as i32 - 1) as i16;
                } else {
                    rx = (rx as i32 + 1) as i16;
                    bo = 7;
                }
                ditx = (ditx as i32 + 1) as i16;
                if ditx > 3 { ditx = 0; }
                x = (x as i32 + 1) as i16;
            }
            dity = (dity as i32 + 4) as i16;
            if dity > 12 { dity = 0; }
            y = (y as i32 + 1) as i16;
            ry = (ry as i32 + 1) as i16;
        }
    }
    ret
}

// image.c:1302
#[export_name = "_ZN5image6flip_xEv"]
pub unsafe extern "C" fn image_flip_x(this: *mut image) {
    let rev = jmalloc((*this).w as i32, b"image tmp::flipped_x\0".as_ptr()) as *mut u8;
    let mut y: i32 = 0;
    while y < (*this).h as i32 {
        let sl = scan_line(this, y as i16);
        let mut i: i32 = 0;
        let mut x: i32 = (*this).w as i32 - 1;
        while x >= 0 {
            *rev.offset(i as isize) = *sl.offset(x as isize);
            x -= 1;
            i += 1;
        }
        memcpy(sl as *mut c_void, rev as *const c_void, (*this).w as i32 as u32);
        y += 1;
    }
    jfree(rev as *mut c_void);
}

// image.c:1316  (the original never frees `rev`)
#[export_name = "_ZN5image6flip_yEv"]
pub unsafe extern "C" fn image_flip_y(this: *mut image) {
    let rev = jmalloc((*this).w as i32, b"image::flipped_y\0".as_ptr()) as *mut u8;
    let mut y: i32 = 0;
    while y < (*this).h as i32 / 2 {
        let sl = scan_line(this, y as i16);
        memcpy(rev as *mut c_void, sl as *const c_void, (*this).w as i32 as u32);
        memcpy(sl as *mut c_void, scan_line(this, ((*this).h as i32 - y - 1) as i16) as *const c_void, (*this).w as i32 as u32);
        memcpy(scan_line(this, ((*this).h as i32 - y - 1) as i16) as *mut c_void, rev as *const c_void, (*this).w as i32 as u32);
        y += 1;
    }
}

// image.c:1329
#[export_name = "_ZN5image10make_colorEh"]
pub unsafe extern "C" fn image_make_color(this: *mut image, color: u8) {
    let mut y: i32 = 0;
    while y < (*this).h as i32 {
        let mut sl = scan_line(this, y as i16);
        let mut x: i32 = (*this).w as i32;
        while x != 0 {
            if *sl != 0 { *sl = color; }
            x -= 1;
            sl = sl.add(1);
        }
        y += 1;
    }
}

#[export_name = "_ZN16image_descriptorC1Essii"]
pub unsafe extern "C" fn image_descriptor_ctor_c1(this: *mut image_descriptor, length: i16, height: i16, keep_dirties: i32, static_memory: i32) {
    abuse_image_descriptor_ctor(this, length, height, keep_dirties, static_memory)
}

#[export_name = "_ZN5imageC1EssPhs"]
pub unsafe extern "C" fn image_ctor_wh_c1(this: *mut image, width: i16, height: i16, page_buffer: *mut u8, create_descriptor: i16) {
    abuse_image_ctor_wh(this, width, height, page_buffer, create_descriptor)
}

#[export_name = "_ZN5imageC1EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn image_ctor_spec_c1(this: *mut image, e: *mut spec_entry, fp: *mut bFILE) {
    abuse_image_ctor_spec(this, e, fp)
}

#[export_name = "_ZN5imageC1EP5bFILE"]
pub unsafe extern "C" fn image_ctor_fp_c1(this: *mut image, fp: *mut bFILE) {
    abuse_image_ctor_fp(this, fp)
}

#[export_name = "_ZN5imageD1Ev"]
pub unsafe extern "C" fn image_dtor_d1(this: *mut image) {
    abuse_image_dtor(this)
}

// ---- image_list (the C++ global `linked_list image_list`, constructed by static_init from game_main) and the
// image vtable (image derives linked_node; its only own virtual is the destructor).
#[no_mangle]
pub static mut image_list: linked_list = unsafe { core::mem::zeroed() };

/// C++ static initialiser of image.cc (`linked_list image_list;`), called first in game_main.
pub unsafe fn static_init() {
    crate::ports::linked::abuse_linked_list_ctor(&raw mut image_list, core::ptr::null_mut());
}

extern "C" {
    #[link_name = "_ZdlPv"]
    fn op_delete_image(p: *mut c_void);
}

unsafe extern "C" fn image_d1_slot(this: *mut c_void) { abuse_image_dtor(this as *mut image); }
unsafe extern "C" fn image_d0_slot(this: *mut c_void) {
    abuse_image_dtor(this as *mut image);
    op_delete_image(this);
}
#[export_name = "_ZTV5image"]
pub static IMAGE_VT: LinkedVt = LinkedVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    compare: linked_compare_default,
    d1: image_d1_slot,
    d0: image_d0_slot,
};

#[export_name = "_ZN5imageD0Ev"]
pub unsafe extern "C" fn image_dtor_d0(this: *mut image) {
    abuse_image_dtor(this);
    op_delete_image(this as *mut c_void);
}

/// `new image(w, h)`: operator new, then the image constructor with its default arguments (NULL page, 0 descriptor).
/// Formerly shim/common/tramp_image24.cc; the callers in the readers and timage import this function.
pub(crate) unsafe fn abuse_new_image(w: i16, h: i16) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32) as *mut image;
    image_ctor_wh_c1(p, w, h, core::ptr::null_mut(), 0);
    p
}

/// `new image(w, h)` under the name the sprite and layout callers used (formerly shim/common/tramp_sprite.cc).
pub(crate) unsafe fn abuse_image_new_wh(w: i16, h: i16) -> *mut image {
    abuse_new_image(w, h)
}
