//! imlib/loader.c -- literal port.
//!
//! Dispatch from file sniffing to the image readers. The C++ reads the first 12 bytes with
//! glibc's fortified `fread` into a 10-byte array (`__fread_chk(header, 10, 1, 12, fp)`): on any
//! file that opens, glibc aborts with "buffer overflow detected" before the header is looked at.
//! The port makes the same call, so it aborts the same way (verified by the selftest group `loader`).
//! The header is kept at 12 bytes here so that the Rust code itself stays in bounds when the call
//! is interposed (the selftest does this to exercise the header decoding).
use crate::types::image::{image, palette};
use crate::types::image24::image24;
use core::ffi::c_void;

extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    #[link_name = "__fread_chk"]
    fn fread_chk(ptr: *mut u8, ptrlen: u32, size: u32, n: u32, fp: *mut c_void) -> u32;
    #[link_name = "_Z8bmp_bitsPc"]
    fn bmp_bits(filename: *mut i8) -> i32;
    #[link_name = "_Z10read_bmp24Pc"]
    fn read_bmp24(filename: *mut i8) -> *mut image24;
    #[link_name = "_Z10read_PCX24Pc"]
    fn read_pcx24(filename: *mut i8) -> *mut image24;
    #[link_name = "_Z13PCX_file_typePc"]
    fn pcx_file_type(filename: *mut i8) -> i32;
    #[link_name = "_Z12clear_errorsv"]
    fn clear_errors();
    #[link_name = "_Z13current_errorv"]
    fn current_error() -> i16;
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const u8) -> *mut c_void;
    #[link_name = "_Z10load_targaPcP7palette"]
    fn load_targa(filename: *mut i8, pal: *mut palette) -> *mut image;
    #[link_name = "_Z16mdl_total_imagesPc"]
    fn mdl_total_images(filename: *mut i8) -> i16;
    #[link_name = "_Z8read_mdlPcRP7palettessRs"]
    fn read_mdl(filename: *mut i8, pal: *mut *mut palette, startn: i16, endn: i16, total: *mut i16) -> *mut *mut image;
    #[link_name = "_Z7readxwdPcRP7palette"]
    fn readxwd(filename: *mut i8, pal: *mut *mut palette) -> *mut image;
    #[link_name = "_Z8read_ppmPcRP7palettei"]
    fn read_ppm(filename: *mut i8, pal: *mut *mut palette, pal_type: i32) -> *mut image;
    #[link_name = "_Z8read_picPcRP7palette"]
    fn read_pic(filename: *mut i8, pal: *mut *mut palette) -> *mut image;
    #[link_name = "_Z8read_bmpRP7palettePc"]
    fn read_bmp(pal: *mut *mut palette, filename: *mut i8) -> *mut image;
    #[link_name = "_Z8read_PCXPcRP7palette"]
    fn read_pcx(filename: *mut i8, pal: *mut *mut palette) -> *mut image;
    #[link_name = "_Z8read_lbmPcRP7palette"]
    fn read_lbm(filename: *mut i8, pal: *mut *mut palette) -> *mut image;
    /// tramp: `new palette(n)`
    fn abuse_palette_new(n: i32) -> *mut palette;
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(this: *mut palette) -> *mut palette;
}

// enum graphics_type (loader.hpp)
const LOADER_NOT_SUPPORTED: i32 = 0;
const LOADER_MDL: i32 = 1;
const LOADER_SPE: i32 = 2;
const LOADER_PPM: i32 = 3;
const LOADER_BMP8: i32 = 4;
const LOADER_BMP24: i32 = 5;
const LOADER_PCX8: i32 = 6;
const LOADER_PCX24: i32 = 7;
const LOADER_XWD: i32 = 8;
const LOADER_PIC: i32 = 9;
const LOADER_LBM: i32 = 10;
const LOADER_TARGA: i32 = 11;

// enum PCX_type (pcxread.hpp)
const PCX_24: i32 = 2;

const IM_NOT_SUPPORTED: i16 = 6; // image.hpp imNOT_SUPPORTED
const PPM_REG: i32 = 3; // ppmread.hpp

/// `int tell_color_size(char *filename)`  // loader.c:12
#[export_name = "_Z15tell_color_sizePc"]
pub unsafe extern "C" fn tell_color_size(filename: *mut i8) -> i32 {
    if bmp_bits(filename) == 24 {
        return 24;
    }
    if pcx_file_type(filename) == PCX_24 {
        return 24;
    }
    clear_errors();
    8
}

/// `image24 *load_any24(char *filename)`  // loader.c:20
#[export_name = "_Z10load_any24Pc"]
pub unsafe extern "C" fn load_any24(filename: *mut i8) -> *mut image24 {
    if bmp_bits(filename) == 24 {
        return read_bmp24(filename);
    } else if pcx_file_type(filename) == PCX_24 {
        return read_pcx24(filename);
    } else {
        core::ptr::null_mut()
    }
}

/// `short load_any(char *filename, image **&images, palette *&pal, short &total_read, palette *ref_pal)`
/// // loader.c:32. If total_read returned<0 then, this function returns a error message number.
#[export_name = "_Z8load_anyPcRPP5imageRP7paletteRsS5_"]
pub unsafe extern "C" fn load_any(
    filename: *mut i8,
    images: *mut *mut *mut image,
    pal: *mut *mut palette,
    total_read: *mut i16,
    ref_pal: *mut palette,
) -> i16 {
    *pal = core::ptr::null_mut();
    *images = core::ptr::null_mut();
    *total_read = 0;
    match tell_file_type(filename) {
        LOADER_NOT_SUPPORTED => {}
        LOADER_MDL => {
            *total_read = mdl_total_images(filename);
            if current_error() == 0 {
                *images = read_mdl(filename, pal, 1, *total_read, total_read);
            }
        }
        LOADER_XWD => {
            *images = jmalloc(4, b"loader::xwd image * array\0".as_ptr()) as *mut *mut image;
            *total_read = 1;
            *(*images) = readxwd(filename, pal);
        }
        LOADER_PPM => {
            *images = jmalloc(4, b"loader::ppm image * array\0".as_ptr()) as *mut *mut image;
            *total_read = 1;
            *pal = abuse_palette_new(256); // pal=new palette;
            *(*images) = read_ppm(filename, pal, PPM_REG);
        }
        LOADER_PIC => {
            *images = jmalloc(4, b"loader::pic image * array\0".as_ptr()) as *mut *mut image;
            *total_read = 1;
            *pal = core::ptr::null_mut();
            *(*images) = read_pic(filename, pal);
        }
        LOADER_BMP8 => {
            *images = jmalloc(4, b"loader::bmp image * array\0".as_ptr()) as *mut *mut image;
            *total_read = 1;
            *pal = core::ptr::null_mut();
            *(*images) = read_bmp(pal, filename);
        }
        LOADER_PCX8 => {
            *images = jmalloc(4, b"loader::pcx image * array\0".as_ptr()) as *mut *mut image;
            *total_read = 1;
            *pal = core::ptr::null_mut();
            *(*images) = read_pcx(filename, pal);
        }
        LOADER_LBM => {
            // the C++ names this allocation "loader::pcx image * array" (copy-paste; kept)
            *images = jmalloc(4, b"loader::pcx image * array\0".as_ptr()) as *mut *mut image;
            *total_read = 1;
            *pal = core::ptr::null_mut();
            *(*images) = read_lbm(filename, pal);
        }
        LOADER_TARGA => {
            if !ref_pal.is_null() {
                *images = jmalloc(4, b"loader::targa image * array\0".as_ptr()) as *mut *mut image;
                *total_read = 1;
                *(*images) = load_targa(filename, ref_pal);
                *pal = palette_copy(ref_pal);
            }
        }
        _ => {
            // LOADER_BMP24, LOADER_PCX24, LOADER_SPE
            set_error(IM_NOT_SUPPORTED);
        }
    }
    if current_error() != 0 {
        let i = current_error();
        set_error(0);
        return i;
    }
    0
}

/// `graphics_type tell_file_type(char *filename)`  // loader.c:103
#[export_name = "_Z14tell_file_typePc"]
pub unsafe extern "C" fn tell_file_type(filename: *mut i8) -> i32 {
    // C++: unsigned char header[10]; read with 12 bytes (see the module comment)
    let mut header = [0u8; 12];
    let fp = fopen(filename as *const u8, b"rb\0".as_ptr());
    if fp.is_null() {
        return LOADER_NOT_SUPPORTED;
    } else if fread_chk(header.as_mut_ptr(), 10, 1, 12, fp) != 12 {
        fclose(fp);
        return LOADER_NOT_SUPPORTED;
    }
    fclose(fp);

    let h = &header;
    if h[0] == b'J' && h[1] == b'C' && h[2] == b'2' && h[3] == b'0' {
        LOADER_MDL
    } else if h[4] == 0 && h[5] == 0 && h[6] == 0 && h[7] == 7 {
        LOADER_XWD
    } else if h[0] == b'P' && h[1] == b'6' {
        LOADER_PPM
    } else if h[10] == 8 && h[11] == 0xff {
        LOADER_PIC
    } else if h[0] == b'F' && h[1] == b'O' && h[2] == b'R' && h[3] == b'M' {
        LOADER_LBM
    } else if h[0] == b'B' && h[1] == b'M' {
        match tell_color_size(filename) {
            24 => LOADER_BMP24,
            8 => LOADER_BMP8,
            _ => LOADER_NOT_SUPPORTED,
        }
    } else if h[0] == 10 {
        match tell_color_size(filename) {
            24 => LOADER_PCX24,
            8 => LOADER_PCX8,
            _ => LOADER_NOT_SUPPORTED,
        }
    } else if h[0] == 0 && h[1] == 0 && h[2] == 10 && h[3] == 0 && h[4] == 0 {
        LOADER_TARGA
    } else {
        LOADER_NOT_SUPPORTED
    }
}
