//! imlib/filter.c -- literal port. (CONDITION() is a no-op: built with -DNO_CHECK.)
use crate::types::filter::{color_filter, filter};
use crate::types::image::{image, palette};
use core::ffi::c_void;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z10make_blockj"]
    fn make_block(size: u32);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN7palette3getEiRhS0_S0_"]
    fn palette_get(this: *mut palette, x: i32, r: *mut u8, g: *mut u8, b: *mut u8);
    #[link_name = "_ZN7palette7darkestEii"]
    fn palette_darkest(this: *mut palette, all: i32, noblack: i32) -> u8;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut c_void, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(this: *mut c_void, offset: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut c_void, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut c_void) -> u16;
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bfile_write_short(this: *mut c_void, x: u16);
    static current_background: u8;
}

// inline palette helpers (palette.hpp)
unsafe fn pal_size(p: *mut palette) -> i32 { (*p).ncolors as i32 }
unsafe fn pal_addr(p: *mut palette) -> *mut u8 { (*p).pal as *mut u8 }
unsafe fn pal_red(p: *mut palette, x: i32) -> u32 { (*(*p).pal.offset(x as isize)).red as u32 }
unsafe fn pal_green(p: *mut palette, x: i32) -> u32 { (*(*p).pal.offset(x as isize)).green as u32 }
unsafe fn pal_blue(p: *mut palette, x: i32) -> u32 { (*(*p).pal.offset(x as isize)).blue as u32 }
// inline image helpers (image.hpp): scan_line(y)=data+y*w
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset(((y as i32).wrapping_mul((*im).w as i32)) as isize)
}

// filter.c:5
unsafe fn filter_ctor_pal(this: *mut filter, from: *mut palette, to: *mut palette) {
    (*this).nc = if pal_size(from) > pal_size(to) { pal_size(from) } else { pal_size(to) };
    let mut p = jmalloc((*this).nc, b"conversion filter\0".as_ptr()) as *mut u8;
    (*this).fdat = p;
    let mut r = pal_addr(from);
    let mut g = r.add(1);
    let mut b = r.add(2);

    let dk = palette_darkest(to, 1, 1) as i32;
    let mut i = 0;
    while i < (*this).nc {
        let rv = *r;
        let gv = *g;
        let bv = *b;
        *p = palette_find_closest(to, rv, gv, bv) as u8;
        if (*r != 0 || *g != 0 || *b != 0)
            && (pal_red(to, *p as i32) == 0 && pal_green(to, *p as i32) == 0 && pal_blue(to, *p as i32) == 0)
        {
            *p = dk as u8;
        }
        i += 1;
        p = p.add(1);
        r = r.add(3);
        g = g.add(3);
        b = b.add(3);
    }
}

#[export_name = "_ZN6filterC1EP7paletteS1_"]
pub unsafe extern "C" fn filter_c1_pal(this: *mut filter, from: *mut palette, to: *mut palette) {
    filter_ctor_pal(this, from, to)
}
#[export_name = "_ZN6filterC2EP7paletteS1_"]
pub unsafe extern "C" fn filter_c2_pal(this: *mut filter, from: *mut palette, to: *mut palette) {
    filter_ctor_pal(this, from, to)
}

// filter.c:30
#[export_name = "_ZN6filter5clearEv"]
pub unsafe extern "C" fn filter_clear(this: *mut filter) {
    let mut i = 0;
    while i < (*this).nc {
        *(*this).fdat.offset(i as isize) = i as u8;
        i += 1;
    }
}

// filter.c:37
#[export_name = "_ZN6filter13max_thresholdEic"]
pub unsafe extern "C" fn filter_max_threshold(this: *mut filter, minv: i32, blank: i8) {
    let mut i = 0;
    while i < minv {
        *(*this).fdat.offset(i as isize) = blank as u8;
        i += 1;
    }
}

// filter.c:45
#[export_name = "_ZN6filter13min_thresholdEic"]
pub unsafe extern "C" fn filter_min_threshold(this: *mut filter, maxv: i32, blank: i8) {
    let mut i = (*this).nc - 1;
    while i >= maxv {
        *(*this).fdat.offset(i as isize) = blank as u8;
        i -= 1;
    }
}

// filter.c:54
#[export_name = "_ZN6filter3setEic"]
pub unsafe extern "C" fn filter_set(this: *mut filter, color_num: i32, change_to: i8) {
    *(*this).fdat.offset(color_num as isize) = change_to as u8;
}

// filter.c:61
unsafe fn filter_ctor_int(this: *mut filter, colors: i32) {
    (*this).nc = colors;
    make_block((*this).nc as u32);
    (*this).fdat = jmalloc((*this).nc, b"filter\0".as_ptr()) as *mut u8;
    filter_clear(this);
}
#[export_name = "_ZN6filterC1Ei"]
pub unsafe extern "C" fn filter_c1_int(this: *mut filter, colors: i32) { filter_ctor_int(this, colors) }
#[export_name = "_ZN6filterC2Ei"]
pub unsafe extern "C" fn filter_c2_int(this: *mut filter, colors: i32) { filter_ctor_int(this, colors) }

// filter.c:71
#[export_name = "_ZN6filter5applyEP5image"]
pub unsafe extern "C" fn filter_apply(this: *mut filter, im: *mut image) {
    let mut y = (*im).h as i32 - 1;
    while y >= 0 {
        let c = scan_line(im, y as i16);
        let mut x = (*im).w as i32 - 1;
        while x >= 0 {
            *c.offset(x as isize) = *(*this).fdat.offset(*c.offset(x as isize) as isize);
            x -= 1;
        }
        y -= 1;
    }
}

// filter.c:86
#[no_mangle]
pub static mut compare_pal: *mut palette = core::ptr::null_mut();

// filter.c:88
#[export_name = "_Z13color_comparePvS_"]
pub unsafe extern "C" fn color_compare(c1: *mut c_void, c2: *mut c_void) -> i32 {
    let (mut r1, mut g1, mut b1, mut r2, mut g2, mut b2) = (0u8, 0u8, 0u8, 0u8, 0u8, 0u8);
    palette_get(compare_pal, *(c1 as *mut u8) as i32, &mut r1, &mut g1, &mut b1);
    palette_get(compare_pal, *(c2 as *mut u8) as i32, &mut r2, &mut g2, &mut b2);
    let (r1, g1, b1, r2, g2, b2) = (r1 as i32, g1 as i32, b1 as i32, r2 as i32, g2 as i32, b2 as i32);
    let v1 = r1.wrapping_mul(r1).wrapping_add(g1.wrapping_mul(g1)).wrapping_add(b1.wrapping_mul(b1));
    let v2 = r2.wrapping_mul(r2).wrapping_add(g2.wrapping_mul(g2)).wrapping_add(b2.wrapping_mul(b2));
    if v1 < v2 { -1 } else if v1 > v2 { 1 } else { 0 }
}

// filter.c:131 (color_bits forced to 5)
unsafe fn color_filter_ctor_pal(this: *mut color_filter, pal: *mut palette, _color_bits: i32, stat_fun: Option<unsafe extern "C" fn(i32)>) {
    let color_bits = 5;
    let max = pal_size(pal);
    let lshift = 8 - color_bits;
    let colors: i32 = 1 << color_bits;
    let mut c: i32 = 0;
    (*this).color_table = jmalloc(colors * colors * colors, b"color_filter\0".as_ptr()) as *mut u8;
    let mut r = 0;
    while r < colors {
        if let Some(f) = stat_fun {
            f(r);
        }
        let rv = r << lshift;
        let mut g = 0;
        while g < colors {
            let gv = g << lshift;
            let mut b = 0;
            while b < colors {
                let bv = b << lshift;
                let mut best: i32 = 0x7fffffff;
                let mut pp = pal_addr(pal);
                let mut i = 0;
                while i < max {
                    let rd = (*pp as i32).wrapping_sub(rv);
                    pp = pp.add(1);
                    let gd = (*pp as i32).wrapping_sub(gv);
                    pp = pp.add(1);
                    let bd = (*pp as i32).wrapping_sub(bv);
                    pp = pp.add(1);
                    let dist_sqr = rd.wrapping_mul(rd).wrapping_add(bd.wrapping_mul(bd)).wrapping_add(gd.wrapping_mul(gd));
                    if dist_sqr < best {
                        best = dist_sqr;
                        c = i;
                    }
                    i += 1;
                }
                *(*this).color_table.offset((r * colors * colors + g * colors + b) as isize) = c as u8;
                b += 1;
            }
            g += 1;
        }
        r += 1;
    }
}
#[export_name = "_ZN12color_filterC1EP7paletteiPFviE"]
pub unsafe extern "C" fn color_filter_c1_pal(this: *mut color_filter, pal: *mut palette, color_bits: i32, stat_fun: Option<unsafe extern "C" fn(i32)>) {
    color_filter_ctor_pal(this, pal, color_bits, stat_fun)
}
#[export_name = "_ZN12color_filterC2EP7paletteiPFviE"]
pub unsafe extern "C" fn color_filter_c2_pal(this: *mut color_filter, pal: *mut palette, color_bits: i32, stat_fun: Option<unsafe extern "C" fn(i32)>) {
    color_filter_ctor_pal(this, pal, color_bits, stat_fun)
}

// filter.c:175 (spec_entry: name@0, size@4, offset@8)
unsafe fn color_filter_ctor_file(this: *mut color_filter, e: *mut c_void, fp: *mut c_void) {
    bfile_seek(fp, *(e as *mut u32).add(2) as i32, 0);
    bfile_read_short(fp);
    let colors = 32;
    (*this).color_table = jmalloc(colors * colors * colors, b"color_filter : loaded\0".as_ptr()) as *mut u8;
    bfile_read(fp, (*this).color_table as *mut c_void, (colors * colors * colors) as u32);
}
#[export_name = "_ZN12color_filterC1EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn color_filter_c1_file(this: *mut color_filter, e: *mut c_void, fp: *mut c_void) {
    color_filter_ctor_file(this, e, fp)
}
#[export_name = "_ZN12color_filterC2EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn color_filter_c2_file(this: *mut color_filter, e: *mut c_void, fp: *mut c_void) {
    color_filter_ctor_file(this, e, fp)
}

// filter.c:184
#[export_name = "_ZN12color_filter4sizeEv"]
pub unsafe extern "C" fn color_filter_size(_this: *mut color_filter) -> i32 {
    let colors = 32;
    2 + colors * colors * colors
}

// filter.c:190
#[export_name = "_ZN12color_filter5writeEP5bFILE"]
pub unsafe extern "C" fn color_filter_write(this: *mut color_filter, fp: *mut c_void) -> i32 {
    let colors = 32;
    bfile_write_short(fp, colors as u16);
    (bfile_write(fp, (*this).color_table as *mut c_void, (colors * colors * colors) as u32) == colors * colors * colors) as i32
}

// filter.c:198
#[export_name = "_ZN6filter9put_imageEP5imageS1_ssc"]
pub unsafe extern "C" fn filter_put_image(this: *mut filter, screen: *mut image, im: *mut image, x: i16, y: i16, transparent: i8) {
    let (mut x, mut y) = (x, y);
    let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
    let (mut x1, mut y1) = (0i16, 0i16);
    let mut x2 = ((*im).w as i32 - 1) as i16;
    let mut y2 = ((*im).h as i32 - 1) as i16;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);

    if x > cx2 || y > cy2 || (x as i32 + (x2 as i32 - x1 as i32)) < cx1 as i32 || (y as i32 + (y2 as i32 - y1 as i32)) < cy1 as i32 {
        return;
    }

    if x < cx1 {
        x1 = (x1 as i32 + (cx1 as i32 - x as i32)) as i16;
        x = cx1;
    }
    if y < cy1 {
        y1 = (y1 as i32 + (cy1 as i32 - y as i32)) as i16;
        y = cy1;
    }

    if x as i32 + x2 as i32 - x1 as i32 + 1 > cx2 as i32 {
        x2 = (cx2 as i32 - x as i32 + x1 as i32) as i16;
    }
    if y as i32 + y2 as i32 - y1 as i32 + 1 > cy2 as i32 {
        y2 = (cy2 as i32 - y as i32 + y1 as i32) as i16;
    }
    if x1 > x2 || y1 > y2 {
        return;
    }

    let xl = x2 as i32 - x1 as i32 + 1;
    let yl = y2 as i32 - y1 as i32 + 1;

    if !(*screen).special.is_null() {
        image_descriptor_add_dirty((*screen).special as *mut c_void, x as i32, y as i32, x as i32 + xl - 1, y as i32 + yl - 1);
    }

    let mut pg1 = scan_line(screen, y);
    let mut pg2 = scan_line(im, y1);
    let mut j = 0;
    while j < yl {
        let mut i = 0;
        let mut source = pg2.offset(x1 as isize);
        let mut dest = pg1.offset(x as isize);
        while i < xl {
            if transparent == 0 || *source != current_background {
                *dest = *(*this).fdat.offset(*source as isize);
            }
            i += 1;
            source = source.add(1);
            dest = dest.add(1);
        }
        pg1 = pg1.offset((*screen).w as isize);
        pg2 = pg2.offset((*im).w as isize);
        j += 1;
    }
}
