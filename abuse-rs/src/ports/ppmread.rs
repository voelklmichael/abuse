//! imlib/ppmread.c -- literal port.
use crate::types::image::{image, palette};
use core::ffi::c_void;

extern "C" {
    fn fscanf(fp: *mut c_void, fmt: *const u8, ...) -> i32;
    fn sscanf(s: *const u8, fmt: *const u8, ...) -> i32;
    fn fgets(s: *mut u8, n: i32, fp: *mut c_void) -> *mut u8;
    fn feof(fp: *mut c_void) -> i32;
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fwrite(p: *const u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fprintf(fp: *mut c_void, fmt: *const u8, ...) -> i32;
    fn printf(fmt: *const u8, ...) -> i32;
    fn strcmp(a: *const u8, b: *const u8) -> i32;
    fn exit(c: i32) -> !;
    #[link_name = "_Z12clear_errorsv"]
    fn clear_errors();
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_ZN7palette10find_colorEhhh"]
    fn palette_find_color(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN7palette9add_colorEjjji"]
    fn palette_add_color(this: *mut palette, r: u32, g: u32, b: u32, closest_only: i32) -> i32;
    /// tramp: `new image(w,h)`
    fn abuse_new_image(w: i16, h: i16) -> *mut image;
    /// tramp: `new palette(n)`
    fn abuse_palette_new(n: i32) -> *mut palette;
}

const IM_WRITE_ERROR: i16 = 7;
const IM_FILE_CORRUPTED: i16 = 3;
const IM_FILE_NOT_FOUND: i16 = 4;
const PPM_R3G3B2: i32 = 1;
const PPM_BW: i32 = 2;

#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i32) -> *mut u8 {
    (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w as i32)) as isize)
}

// CONDITION(x,st): prints and exits when x is false
unsafe fn condition(ok: bool, line: i32) {
    if !ok {
        printf(b"Error on line %d of %s : %s\n\0".as_ptr(), line, b"ppmread.c\0".as_ptr(), b"Check stop\0".as_ptr());
        exit(1);
    }
}

/// `int read_ppm_header(FILE *fp, int *parm)`  // ppmread.c:7
#[export_name = "_Z15read_ppm_headerP8_IO_FILEPi"]
pub unsafe extern "C" fn read_ppm_header(fp: *mut c_void, mut parm: *mut i32) -> i32 {
    let mut nr: i32 = 0;
    let mut st = [0u8; 100];
    let mut sig = [0u8; 50];
    fscanf(fp, b"%s\0".as_ptr(), sig.as_mut_ptr());
    if strcmp(sig.as_ptr(), b"P6\0".as_ptr()) == 0 {
        loop {
            fscanf(fp, b"%s\0".as_ptr(), sig.as_mut_ptr());
            if sig[0] == b'#' {
                fgets(st.as_mut_ptr(), 100, fp);
            } else if sscanf(sig.as_ptr(), b"%d\0".as_ptr(), parm) != 0 {
                nr += 1;
                parm = parm.add(1);
            } else {
                return 0;
            }
            if !(nr < 3 && feof(fp) == 0) {
                break;
            }
        }
    } else {
        return 0;
    }
    1
}

/// `void write_ppm(image *im, palette *pal, char *fn)`  // ppmread.c:30
#[export_name = "_Z9write_ppmP5imageP7palettePc"]
pub unsafe extern "C" fn write_ppm(im: *mut image, pal: *mut palette, fn_: *mut u8) {
    condition(!im.is_null() && !pal.is_null() && !fn_.is_null(), 37);
    let mut r = [0u8; 3];
    clear_errors();
    let fp = fopen(fn_, b"wb\0".as_ptr());
    if fp.is_null() {
        set_error(IM_WRITE_ERROR);
    } else {
        fprintf(fp, b"%s %d %d %d\n\0".as_ptr(), b"P6\0".as_ptr(), (*im).w as i32, (*im).h as i32, 256i32);
        let mut y: i32 = 0;
        while y < (*im).h as i32 {
            let c = scan_line(im, y);
            let mut x: i32 = 0;
            while x < (*im).w as i32 {
                let ci = *c.offset(x as isize) as isize;
                r[0] = (*(*pal).pal.offset(ci)).red;
                r[1] = (*(*pal).pal.offset(ci)).green;
                r[2] = (*(*pal).pal.offset(ci)).blue;
                fwrite(&r[0], 1, 1, fp);
                fwrite(&r[1], 1, 1, fp);
                fwrite(&r[2], 1, 1, fp);
                x += 1;
            }
            y += 1;
        }
        fclose(fp);
    }
}

/// `image *read_ppm(char *fn, palette *&pal, int pal_type)`  // ppmread.c:61
#[export_name = "_Z8read_ppmPcRP7palettei"]
pub unsafe extern "C" fn read_ppm(fn_: *mut u8, pal: *mut *mut palette, pal_type: i32) -> *mut image {
    let mut col = [0u8; 3];
    let mut buf = [0u8; 30];
    let mut parm = [0i32; 3];
    condition(!fn_.is_null(), 71);
    clear_errors();
    let fp = fopen(fn_, b"rb\0".as_ptr());
    let mut im: *mut image = core::ptr::null_mut();
    condition(!fp.is_null(), 75);
    if fp.is_null() {
        set_error(IM_FILE_NOT_FOUND);
        return core::ptr::null_mut();
    }

    if read_ppm_header(fp, parm.as_mut_ptr()) == 0 {
        set_error(IM_FILE_CORRUPTED);
    } else {
        let l = parm[0];
        let h = parm[1];
        if (*pal).is_null() {
            *pal = abuse_palette_new(256);
        }
        fgets(buf.as_mut_ptr(), 30, fp);
        im = abuse_new_image(l as i16, h as i16);
        printf(b"Created image %d,%d\n\0".as_ptr(), l, h);
        let mut i: i32 = 0;
        while i < h {
            let c = scan_line(im, i);
            let mut j: i32 = 0;
            while j < l {
                if fread(col.as_mut_ptr(), 1, 3, fp) != 3 {
                    set_error(IM_FILE_CORRUPTED);
                }
                let c0 = col[0] as i32;
                let c1 = col[1] as i32;
                let c2 = col[2] as i32;
                if pal_type == PPM_R3G3B2 {
                    *c.offset(j as isize) = ((c0 * 7 / 255) | ((c1 * 7 / 255) << 3) | ((c2 * 3 / 255) << 6)) as u8;
                } else if pal_type == PPM_BW {
                    *c.offset(j as isize) = (c0 * 255 / parm[2]) as u8;
                } else {
                    let find_color = palette_find_color(*pal, col[0], col[1], col[2]);
                    if find_color >= 0 {
                        *c.offset(j as isize) = find_color as u8;
                    } else {
                        *c.offset(j as isize) =
                            palette_add_color(*pal, col[0] as u32, col[1] as u32, col[2] as u32, 0) as u8;
                    }
                }
                j += 1;
            }
            i += 1;
        }
    }
    fclose(fp);
    im
}
