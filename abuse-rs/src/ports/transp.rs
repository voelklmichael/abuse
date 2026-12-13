//! abuse/src/transp.c -- literal port of transp_put (transparent blit with clipping).
//! No C++ class is defined here and no virtual is involved, so no shim/trampoline is needed:
//! image::get_clip and image_descriptor::add_dirty are called directly, the inline image
//! accessors (scan_line, width, height, add_dirty) are reproduced below.
use core::ffi::c_void;
use crate::types::image::image;

extern "C" {
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32);
}

// image.hpp: `unsigned char *scan_line(short y) { return data+y*w; }`
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.wrapping_offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

// image.hpp: `short width() { return (short)w; }`, `short height() { return (short)h; }`
#[inline(always)]
unsafe fn width(im: *mut image) -> i16 { (*im).w }
#[inline(always)]
unsafe fn height(im: *mut image) -> i16 { (*im).h }

// image.hpp: `void add_dirty(int x1,int y1,int x2,int y2) { if (special) special->add_dirty(...); }`
#[inline(always)]
unsafe fn add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*im).special.is_null() {
        image_descriptor_add_dirty((*im).special as *mut c_void, x1, y1, x2, y2);
    }
}

/// `void transp_put(image *im, image *screen, uchar *table, int x, int y)`  // transp.c:3
#[export_name = "_Z10transp_putP5imageS0_Phii"]
pub unsafe extern "C" fn transp_put(im: *mut image, screen: *mut image, table: *mut u8, mut x: i32, mut y: i32) {
    let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let (mut xs, mut ys) = (0i32, 0i32);
    let (mut xl, mut yl) = (width(im) as i32, height(im) as i32);
    if x < cx1 as i32 {
        let chop = (cx1 as i32).wrapping_sub(x);
        xs = xs.wrapping_add(chop);
        xl = xl.wrapping_sub(chop);
        x = x.wrapping_add(chop);
    }
    if y < cy1 as i32 {
        let chop = (cy1 as i32).wrapping_sub(y);
        ys = ys.wrapping_add(chop);
        yl = yl.wrapping_sub(chop);
        y = y.wrapping_add(chop);
    }
    if x.wrapping_add(xl) > cx2 as i32 {
        xl = (cx2 as i32).wrapping_sub(x);
    }
    if y.wrapping_add(yl) > cy2 as i32 {
        yl = (cy2 as i32).wrapping_sub(y);
    }

    if xl < 0 || yl < 0 {
        return;
    }
    add_dirty(screen, x, y, x.wrapping_add(xl).wrapping_sub(1), y.wrapping_add(yl).wrapping_sub(1));

    let ye = ys.wrapping_add(yl);
    let xe = xs.wrapping_add(xl);

    // scan_line takes a `short`: the int arguments are truncated like the C++ call does
    let mut isl = scan_line(im, ys as i16).wrapping_offset(xs as isize);
    let mut ssl = scan_line(screen, y as i16).wrapping_offset(x as isize);
    let iw = width(im) as i32;
    let sw = width(screen) as i32;

    // transp.c increments `y` in the loop header too; it is not read in the body, so it is not tracked here
    let mut iy = ys;
    while iy < ye {
        let mut s = ssl;
        let mut i = isl;
        let mut ix = xs;
        while ix < xe {
            if *i != 0 {
                *s = *i;
            } else {
                *s = *table.wrapping_add(*s as usize);
            }
            ix = ix.wrapping_add(1);
            s = s.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        iy = iy.wrapping_add(1);
        isl = isl.wrapping_offset(iw as isize);
        ssl = ssl.wrapping_offset(sw as isize);
    }
}
