//! imlib/lbmread.c -- literal port.  NOTE: read_lbm ignores `filename` and always opens
//! "/cam/amur/set/city/city1.lbm" (preserved); a missing file makes fread() dereference NULL (preserved).
use crate::types::image::{image, palette};
use core::ffi::c_void;
use crate::ports::image::abuse_new_image;
use crate::ports::palette::abuse_palette_new;

extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn fgetc(fp: *mut c_void) -> i32;
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fseek(fp: *mut c_void, off: i32, whence: i32) -> i32;
    fn ftell(fp: *mut c_void) -> i32;
    // specs.c: both return the value truncated to their declared width (read_other_long -> unsigned short)
    #[link_name = "_Z15read_other_longP8_IO_FILE"]
    fn read_other_long(fp: *mut c_void) -> u16;
    #[link_name = "_Z16read_other_shortP8_IO_FILE"]
    fn read_other_short(fp: *mut c_void) -> u32;
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
}

const SEEK_CUR: i32 = 1;
const imFILE_CORRUPTED: i16 = 3;
const imNOT_SUPPORTED: i16 = 6;

/// `image *read_lbm(char *filename, palette *&pal)`  // lbmread.c:8
#[export_name = "_Z8read_lbmPcRP7palette"]
#[allow(unused_variables, unused_assignments)]
pub unsafe extern "C" fn read_lbm(filename: *mut i8, pal: *mut *mut palette) -> *mut image {
    let fp = fopen(b"/cam/amur/set/city/city1.lbm\0".as_ptr(), b"rb\0".as_ptr());
    let mut ty = [0u8; 4];
    let mut im: *mut image = core::ptr::null_mut();
    fread(ty.as_mut_ptr(), 1, 4, fp);
    if ty != *b"FORM" {
        set_error(imNOT_SUPPORTED);
        fclose(fp);
        return core::ptr::null_mut();
    }
    let size: i32 = read_other_long(fp) as i32;
    fread(ty.as_mut_ptr(), 1, 4, fp);
    if ty != *b"PBM " {
        set_error(imNOT_SUPPORTED);
        fclose(fp);
        return core::ptr::null_mut();
    }
    let mut offset: i32 = 12;
    let mut ssize: i32;
    let mut stype = [0u8; 4];
    let mut w: i16 = 0;
    let mut h: i16 = 0;
    let mut x: i16;
    let mut y: i16;
    let mut tcolor: i16;
    let mut pagew: i16;
    let mut pageh: i16;
    let mut planes: i8;
    let mut masking: i8;
    let mut compr: i8 = 0;
    let mut padl: i8;
    let mut xa: i8;
    let mut ya: i8;
    while ftell(fp).wrapping_add(4) < size {
        fread(stype.as_mut_ptr(), 1, 4, fp);
        ssize = read_other_long(fp) as i32;
        if ssize & 1 != 0 {
            ssize = ssize.wrapping_add(1); // specs say all chunks are padded by 2
        }
        if stype == *b"BMHD" {
            w = read_other_short(fp) as i16;
            h = read_other_short(fp) as i16;
            x = read_other_short(fp) as i16;
            y = read_other_short(fp) as i16;
            planes = fgetc(fp) as i8;
            masking = fgetc(fp) as i8;
            compr = fgetc(fp) as i8;
            padl = fgetc(fp) as i8;
            tcolor = read_other_short(fp) as i16;
            xa = fgetc(fp) as i8;
            ya = fgetc(fp) as i8;
            pagew = read_other_short(fp) as i16;
            pageh = read_other_short(fp) as i16;
        } else if stype == *b"CMAP" {
            let p = abuse_palette_new(256);
            *pal = p;
            fread((*p).pal as *mut u8, 1, 768, fp);
        } else if stype == *b"BODY" && w != 0 && h != 0 {
            // make sure we read a BMHD before
            if !im.is_null() {
                abuse_lbm_delete_image(im); // shouldn't be two BODY's but just in case...
            }
            im = abuse_new_image(w, h);
            let mut y: i32;
            if compr == 0 {
                // BUG preserved: `h++` instead of `y++`; h is a short, so the loop only ends when h wraps
                // to a non-positive value. Every iteration writes row 0.
                y = 0;
                while y < h as i32 {
                    fread((*im).data.offset((0i32 as i16 as i32).wrapping_mul(w as i32) as isize), 1, w as u32, fp);
                    h = h.wrapping_add(1);
                }
            } else {
                y = 0;
                while y < h as i32 {
                    let mut n: i32 = 0;
                    let sl = (*im).data.offset((y as i16 as i32).wrapping_mul(w as i32) as isize);
                    loop {
                        let mut c: i32 = fgetc(fp) & 0xff;
                        if c & 0x80 != 0 {
                            if c != 0x80 {
                                let mut i: i32 = ((!c) & 0xff).wrapping_add(2);
                                c = fgetc(fp);
                                while i != 0 {
                                    i = i.wrapping_sub(1);
                                    *sl.offset(n as isize) = c as u8;
                                    n = n.wrapping_add(1);
                                }
                            }
                        } else {
                            let mut i: i32 = c.wrapping_add(1);
                            while i != 0 {
                                i = i.wrapping_sub(1);
                                *sl.offset(n as isize) = fgetc(fp) as u8;
                                n = n.wrapping_add(1);
                            }
                        }
                        if n >= w as i32 {
                            break;
                        }
                    }
                    y = y.wrapping_add(1);
                }
            }
        } else {
            fseek(fp, ssize, SEEK_CUR);
        }
    }
    fclose(fp);
    if im.is_null() {
        set_error(imFILE_CORRUPTED);
    }
    im
}

/// `delete im` on an image: the image's deleting destructor (vtable slot 2). Formerly shim/common/tramp_lbmread.cc.
unsafe fn abuse_lbm_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void)>(im as *mut core::ffi::c_void, 2)(im as *mut core::ffi::c_void) }
}
