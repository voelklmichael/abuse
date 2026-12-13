//! imlib/gifread.c -- literal port.  NOTE: oracle coverage of this file is 0%; selftest `gifread` is the check.
//! Quirks preserved: only "GIF87a" accepted; the image is (w+1) x h; the decoder is C++ (decoder.c);
//! on the success path the C++ calls fclose(fp) twice (use after free); the global palette leaks when a
//! local one follows.
use crate::types::image::{image, palette};
use core::ffi::c_void;

extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn strcmp(a: *const u8, b: *const u8) -> i32;
    #[link_name = "_Z12clear_errorsv"]
    fn clear_errors();
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_Z10make_blockj"]
    fn make_block(size: u32);
    #[link_name = "_Z15decode_gif_dataP5imageP8_IO_FILE"]
    fn decode_gif_data(im: *mut image, fp: *mut c_void) -> i16;
    fn abuse_new_image(w: i16, h: i16) -> *mut image;
    fn abuse_palette_new(n: i32) -> *mut palette;
}

const IM_READ_ERROR: i8 = 1;
const IM_INCORRECT_FILETYPE: i8 = 2;
const IM_FILE_NOT_FOUND: i8 = 4;
const IM_MEMORY_ERROR: i8 = 5;

// gifread.c:22
#[repr(C)]
struct GifScreenT {
    width: u16,
    height: u16,
    color_map: [[u8; 256]; 3],
    bit_pixel: u16,
    color_resolution: u16,
    background: u16,
    aspect_ratio: u16,
}
#[allow(dead_code)]
static mut GIF_SCREEN_UNUSED: GifScreenT = GifScreenT {
    width: 0, height: 0, color_map: [[0; 256]; 3], bit_pixel: 0,
    color_resolution: 0, background: 0, aspect_ratio: 0,
};

// gifread.c:31
#[repr(C)]
struct GifScreen2 {
    w: u16,
    h: u16,
    color_info: u8,
    background: u8,
    reserved: u8,
}
static mut GIF_SCREEN: GifScreen2 = GifScreen2 { w: 0, h: 0, color_info: 0, background: 0, reserved: 0 };

// gifread.c:36
#[repr(C)]
struct GifImage {
    xoff: u16,
    yoff: u16,
    w: u16,
    h: u16,
    color_info: u8,
}
static mut GIF_IMAGE: GifImage = GifImage { xoff: 0, yoff: 0, w: 0, h: 0, color_info: 0 };

/// `image *read_gif(char *fn, palette *&pal)`  // gifread.c:41
#[export_name = "_Z8read_gifPcRP7palette"]
pub unsafe extern "C" fn read_gif(fn_: *mut i8, pal: *mut *mut palette) -> *mut image {
    let mut buf = [0u8; 100];
    let mut er: i8;
    let mut sep: u8 = 0;
    let mut ncolors: i32;
    let mut im: *mut image;
    clear_errors();
    let fp = fopen(fn_ as *const u8, b"rb\0".as_ptr());
    er = 0;
    im = core::ptr::null_mut();
    let gs = &raw mut GIF_SCREEN;
    let gi = &raw mut GIF_IMAGE;
    if fp.is_null() {
        er = IM_FILE_NOT_FOUND;
    } else {
        if fread(buf.as_mut_ptr(), 1, 6, fp) == 6 {
            buf[6] = 0;
            if strcmp(b"GIF87a\0".as_ptr(), buf.as_ptr()) == 0 {
                fread(&raw mut (*gs).w as *mut u8, 2, 1, fp);
                fread(&raw mut (*gs).h as *mut u8, 2, 1, fp);
                fread(&raw mut (*gs).color_info, 1, 1, fp);
                fread(&raw mut (*gs).background, 1, 1, fp);
                if fread(&raw mut (*gs).reserved, 1, 1, fp) == 1 {
                    if (*gs).color_info & 128 != 0 {
                        ncolors = 2i32 << ((*gs).color_info & 0x0f);
                        make_block(core::mem::size_of::<palette>() as u32);
                        *pal = abuse_palette_new(256);
                        if !(*pal).is_null() {
                            if fread((**pal).pal as *mut u8, 1, ncolors.wrapping_mul(3) as u32, fp)
                                != ncolors.wrapping_mul(3) as u32
                            {
                                er = IM_READ_ERROR;
                            }
                        } else {
                            er = IM_MEMORY_ERROR;
                        }
                    }
                    if er == 0 {
                        loop {
                            if fread(&mut sep, 1, 1, fp) != 1 {
                                er = IM_READ_ERROR;
                            }
                            if !(er == 0 && sep != b',') {
                                break;
                            }
                        }
                        fread(&raw mut (*gi).xoff as *mut u8, 2, 1, fp);
                        fread(&raw mut (*gi).yoff as *mut u8, 2, 1, fp);
                        fread(&raw mut (*gi).w as *mut u8, 2, 1, fp);
                        fread(&raw mut (*gi).h as *mut u8, 2, 1, fp);
                        if er == 0 && fread(&raw mut (*gi).color_info, 1, 1, fp) == 1 {
                            if (*gi).color_info & 128 != 0 {
                                ncolors = 2i32 << ((*gi).color_info & 0x0f);
                                make_block(core::mem::size_of::<palette>() as u32);
                                *pal = abuse_palette_new(ncolors);
                                if !(*pal).is_null() {
                                    if fread((**pal).pal as *mut u8, 1, ncolors.wrapping_mul(3) as u32, fp)
                                        != ncolors.wrapping_mul(3) as u32
                                    {
                                        er = IM_READ_ERROR;
                                    }
                                } else {
                                    er = IM_MEMORY_ERROR;
                                }
                            }
                            if er == 0 {
                                make_block(core::mem::size_of::<image>() as u32);
                                im = abuse_new_image((*gi).w.wrapping_add(1) as i16, (*gi).h as i16);
                                decode_gif_data(im, fp);
                                fclose(fp);
                            }
                        } else {
                            er = IM_READ_ERROR;
                        }
                    }
                } else {
                    er = IM_READ_ERROR;
                }
            } else {
                er = IM_INCORRECT_FILETYPE;
            }
        } else {
            er = IM_READ_ERROR;
        }
        fclose(fp);
    }
    set_error(er as i16);
    im
}
