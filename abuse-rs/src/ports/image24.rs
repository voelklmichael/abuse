//! imlib/image24.c -- literal port.  NOTE: oracle coverage of this file is 0%.
use core::ffi::c_void;
use crate::ports::image::abuse_new_image;
use crate::types::image::{image, palette};
use crate::types::image24::image24;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_ZN5image8putpixelEssc"]
    fn image_putpixel(this: *mut image, x: i16, y: i16, color: i8);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN7palette3getEiRhS0_S0_"]
    fn palette_get(this: *mut palette, x: i32, r: *mut u8, g: *mut u8, b: *mut u8);
}

// image24.c:4  image24::image24(ushort, ushort, uchar*)
#[export_name = "_ZN7image24C2EttPh"]
pub unsafe extern "C" fn abuse_image24_ctor(this: *mut image24, width: u16, height: u16, _buffer: *mut u8) {
    (*this).w = width as i32;
    (*this).h = height as i32;
    (*this).data = jmalloc((width as i32).wrapping_mul(height as i32).wrapping_mul(3), b"image24\0".as_ptr()) as *mut u8;
}

// image24.c:15  image24::clear(uchar r, g, b)
#[export_name = "_ZN7image245clearEhhh"]
pub unsafe extern "C" fn image24_clear(this: *mut image24, r: u8, g: u8, b: u8) {
    let mut p = (*this).data;
    let mut y: i32 = 0;
    while y < (*this).h {
        let mut x: i32 = 0;
        while x < (*this).w {
            *p = r;
            p = p.add(1);
            *p = g;
            p = p.add(1);
            *p = b;
            p = p.add(1);
            x += 1;
        }
        y += 1;
    }
}

unsafe fn channel(pix: *mut u8, error: i32, error_mult: i32) {
    let result: i32 = (*pix as i32).wrapping_add(error.wrapping_mul(error_mult) / 32);
    if result > 255 {
        *pix = 255;
    } else if result < 0 {
        *pix = 0;
    } else {
        *pix = result as u8;
    }
}

// image24.c:32  image24::add_error(int x, y, r_error, g_error, b_error, error_mult)
#[export_name = "_ZN7image249add_errorEiiiiii"]
pub unsafe extern "C" fn image24_add_error(this: *mut image24, x: i32, y: i32, r_error: i32, g_error: i32, b_error: i32, error_mult: i32) {
    if x >= (*this).w || x < 0 || y >= (*this).h || y < 0 {
        return;
    }
    let mut pix = (*this).data.offset(
        y.wrapping_mul((*this).w).wrapping_mul(3).wrapping_add(x.wrapping_mul(3)) as isize,
    );
    channel(pix, r_error, error_mult);
    pix = pix.add(1);
    channel(pix, g_error, error_mult);
    pix = pix.add(1);
    channel(pix, b_error, error_mult);
}

// image24.c:62  image24::dither(palette*)
#[export_name = "_ZN7image246ditherEP7palette"]
pub unsafe extern "C" fn image24_dither(this: *mut image24, pal: *mut palette) -> *mut image {
    let mut cur_pixel = (*this).data;
    let (mut ar, mut ag, mut ab): (u8, u8, u8) = (0, 0, 0);
    let dest = abuse_new_image((*this).w as i16, (*this).h as i16);
    let mut j: i32 = 0;
    while j < (*this).h {
        let mut i: i32 = 0;
        while i < (*this).w {
            let r = *cur_pixel;
            cur_pixel = cur_pixel.add(1);
            let g = *cur_pixel;
            cur_pixel = cur_pixel.add(1);
            let b = *cur_pixel;
            cur_pixel = cur_pixel.add(1);
            let closest = palette_find_closest(pal, r, g, b);
            image_putpixel(dest, i as i16, j as i16, closest as i8);
            palette_get(pal, closest, &mut ar, &mut ag, &mut ab);
            let er = (ar as i32).wrapping_sub(r as i32);
            let eg = (ag as i32).wrapping_sub(g as i32);
            let eb = (ab as i32).wrapping_sub(b as i32);
            image24_add_error(this, i + 1, j, er, eg, eb, 8);
            image24_add_error(this, i + 2, j, er, eg, eb, 4);
            image24_add_error(this, i - 2, j + 1, er, eg, eb, 2);
            image24_add_error(this, i - 1, j + 1, er, eg, eb, 4);
            image24_add_error(this, i, j + 1, er, eg, eb, 8);
            image24_add_error(this, i + 1, j + 1, er, eg, eb, 4);
            image24_add_error(this, i + 2, j + 1, er, eg, eb, 2);
            i += 1;
        }
        j += 1;
    }
    dest
}

#[export_name = "_ZN7image24C1EttPh"]
pub unsafe extern "C" fn image24_ctor_c1(this: *mut image24, width: u16, height: u16, buffer: *mut u8) {
    abuse_image24_ctor(this, width, height, buffer)
}

/// `new image24(w, h)` (buffer NULL). Formerly shim/common/tramp_pcxread.cc.
pub(crate) unsafe fn abuse_new_image24(w: u16, h: u16) -> *mut image24 {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image24>() as u32);
    image24_ctor_c1(p as *mut image24, w, h, core::ptr::null_mut());
    p as *mut image24
}
