//! imlib/mdlread.c -- literal port of write_mdl, mdl_total_images and read_mdl (Moving DeLight files).
//! Build flags: -DNO_CHECK, so CONDITION/CHECK expand to nothing (no exit paths in this file).
//! Trampolines: `new image` = abuse_new_image (tramp_image24.cc), `new palette` = abuse_palette_new
//! (tramp_palette.cc), `delete np` on a palette = abuse_palette_delete (tramp_mdlread.cc, virtual dtor).
//! Quirks preserved: `image::scan_line(short)` takes the loop counter as a short; `endn==-1` makes
//! jmalloc(-4) (see report); `start==0` wraps (CHECK is compiled out).
use crate::types::image::{image, palette};
use crate::ports::image::abuse_new_image;
use core::ffi::c_void;
use crate::ports::palette::abuse_palette_new;

extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn feof(fp: *mut c_void) -> i32;
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fwrite(p: *const u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fseek(fp: *mut c_void, off: i32, whence: i32) -> i32;
    fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    fn memset(p: *mut u8, c: i32, n: usize) -> *mut u8;
    #[link_name = "_Z12clear_errorsv"]
    fn clear_errors();
    #[link_name = "_Z13current_errorv"]
    fn current_error() -> i16;
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_Z10make_blockj"]
    fn make_block(size: u32);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(this: *mut palette) -> *mut palette;
    #[link_name = "_ZN7palette5shiftEi"]
    fn palette_shift(this: *mut palette, amount: i32);
    #[link_name = "_ZN7palette12set_all_usedEv"]
    fn palette_set_all_used(this: *mut palette);
}

// image.hpp:13-19
const IM_INCORRECT_FILETYPE: i16 = 2;
const IM_FILE_CORRUPTED: i16 = 3;
const IM_FILE_NOT_FOUND: i16 = 4;
const IM_MEMORY_ERROR: i16 = 5;
const IM_NOT_SUPPORTED: i16 = 6;
const IM_WRITE_ERROR: i16 = 7;

const COLOR_SHIFT: i32 = 2; // palette.hpp: 8 - COLOR_BITS (6)
const SEEK_CUR: i32 = 1;    // glibc
const SIZEOF_FILE: u32 = 148; // sizeof(FILE) on i386 glibc (push $0x94 in read_mdl)

// Image/palette field access (inline in the C++ headers): image::width()/height() return the short
// fields, scan_line(y) is data+y*w with the int product, palette::addr() is the pal field.
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.wrapping_offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

/// `void write_mdl(image **images, short total_images, palette *pal, char *fn, short firstpage, short images_per_page)`  // mdlread.c:13
#[export_name = "_Z9write_mdlPP5imagesP7palettePcss"]
pub unsafe extern "C" fn write_mdl(
    images: *mut *mut image,
    total_images: i16,
    pal: *mut palette,
    fname: *mut i8,
    firstpage: i16,
    images_per_page: i16,
) {
    let mut buf = [0u8; 18];
    let mut xy = [0u16; 2];
    let mut name = [0u8; 13];
    let mut page: i8;
    clear_errors();
    let fp = fopen(fname as *const u8, b"wb\0".as_ptr());
    if fp.is_null() {
        set_error(IM_WRITE_ERROR);
    } else {
        buf[0] = b'J';
        buf[1] = b'C';
        buf[2] = b'2';
        buf[3] = b'0';
        buf[4] = 255;                   // graph driver 320x200x256
        buf[5] = 0;
        buf[6] = 19;                    // BIOS mode 19
        fwrite(buf.as_ptr(), 7, 1, fp);
        let np = palette_copy(pal);
        palette_shift(np, -COLOR_SHIFT);
        fwrite((*np).pal as *const u8, 1, 768, fp);
        abuse_palette_delete(np);
        memset(buf.as_mut_ptr(), 0, 11);
        fwrite(buf.as_ptr(), 11, 1, fp);
        let mut i: i16 = 0;
        while i < total_images {
            memset(buf.as_mut_ptr(), 0, 6);
            fwrite(buf.as_ptr(), 6, 1, fp);
            xy[0] = (i as i32 % 100 + 20) as u16;
            xy[1] = 30;
            fwrite(xy.as_ptr() as *const u8, 4, 1, fp);
            sprintf(name.as_mut_ptr(), b"JC%-10d\0".as_ptr(), i as i32);
            fwrite(name.as_ptr(), 12, 1, fp);

            page = (firstpage as i32 + i as i32 / images_per_page as i32) as i8;

            fwrite(&raw const page as *const u8, 1, 1, fp);
            let im = *images.offset(i as isize);
            xy[0] = ((*im).w as i32 * (*im).h as i32 + 4) as u16;
            fwrite(xy.as_ptr() as *const u8, 2, 1, fp);
            xy[0] = (*im).w as u16;
            fwrite(xy.as_ptr() as *const u8, 2, 1, fp);
            xy[0] = (*im).h as u16;
            fwrite(xy.as_ptr() as *const u8, 2, 1, fp);
            let mut x: u16 = 0;
            while (x as i32) < ((*im).h as u16 as i32) {
                let c = scan_line(im, x as i16);
                fwrite(c, (*im).w as i32 as u32, 1, fp);
                x = x.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        fclose(fp);
    }
}

/// `short mdl_total_images(char *fn)`  // mdlread.c:69
#[export_name = "_Z16mdl_total_imagesPc"]
pub unsafe extern "C" fn mdl_total_images(fname: *mut i8) -> i16 {
    let mut buf = [0u8; 800];
    // C++ leaves xy uninitialised when the 2-byte size read fails (a truncated file); zeroed here.
    let mut xy = [0u16; 2];
    let mut t: u16;
    let fp = fopen(fname as *const u8, b"rb\0".as_ptr());
    if fp.is_null() {
        set_error(IM_FILE_NOT_FOUND);
        return 0;
    }
    if fread(buf.as_mut_ptr(), 2, 1, fp) != 1 {
        set_error(IM_FILE_CORRUPTED);
    } else if buf[0] != b'J' || buf[1] != b'C' {
        set_error(IM_INCORRECT_FILETYPE);
    } else if fread(buf.as_mut_ptr(), 5, 1, fp) != 1 {
        set_error(IM_FILE_CORRUPTED);
    } else if buf[4] != 0x13 {
        set_error(IM_NOT_SUPPORTED);
    }
    if current_error() != 0 {
        fclose(fp);
        return 0;
    }
    fread(buf.as_mut_ptr(), 1, 768 + 11, fp);
    t = 0;
    while feof(fp) == 0 {
        if fread(buf.as_mut_ptr(), 1, 23, fp) == 23 {
            fread(xy.as_mut_ptr() as *mut u8, 2, 1, fp);
            // int_to_local is the identity on little-endian (system.h)
            fseek(fp, xy[0] as i32, SEEK_CUR);
            t = t.wrapping_add(1);
        }
    }
    fclose(fp);
    t as i16
}

/// `image **read_mdl(char *fn, palette *&pal, short startn, short endn, short &total)`  // mdlread.c:106
#[export_name = "_Z8read_mdlPcRP7palettessRs"]
pub unsafe extern "C" fn read_mdl(
    fname: *mut i8,
    pal: *mut *mut palette,
    startn_: i16,
    endn_: i16,
    total: *mut i16,
) -> *mut *mut image {
    let mut buf = [0u8; 50];
    // C++ leaves xy uninitialised when a read in the skip loop fails; zeroed here (result unaffected).
    let mut xy = [0u16; 2];
    let mut i: u16;
    let mut j: u16 = 0;
    let mut startn: i16 = startn_;
    let mut endn: i16 = endn_;
    let mut im: *mut *mut image = core::ptr::null_mut();
    clear_errors();
    make_block(SIZEOF_FILE);
    *total = 0;
    startn = startn.wrapping_sub(1);
    // CHECK(fn && (startn<=endn || endn==-1) && startn>=0) is compiled out (-DNO_CHECK)
    let fp = fopen(fname as *const u8, b"rb\0".as_ptr());
    if fp.is_null() {
        set_error(IM_FILE_NOT_FOUND);
        return core::ptr::null_mut();
    }
    if fread(buf.as_mut_ptr(), 2, 1, fp) != 1 {
        set_error(IM_FILE_CORRUPTED);
    } else if buf[0] != b'J' || buf[1] != b'C' {
        set_error(IM_INCORRECT_FILETYPE);
    } else if fread(buf.as_mut_ptr(), 5, 1, fp) != 1 {
        set_error(IM_FILE_CORRUPTED);
    } else if buf[4] != 0x13 {
        set_error(IM_NOT_SUPPORTED);
    } else {
        make_block(core::mem::size_of::<palette>() as u32);
        *pal = abuse_palette_new(256);
        let p = *pal;
        if p.is_null() {
            set_error(IM_MEMORY_ERROR);
            return core::ptr::null_mut();
        }
        if fread((*p).pal as *mut u8, 1, 768, fp) != 768 {
            set_error(IM_FILE_CORRUPTED);
        } else if fread(buf.as_mut_ptr(), 1, 11, fp) != 11 {
            set_error(IM_FILE_CORRUPTED);
        } else {
            palette_shift(p, 2);
            palette_set_all_used(p);
            while startn != 0 && current_error() == 0 {
                if fread(buf.as_mut_ptr(), 1, 23, fp) != 23 {
                    set_error(IM_FILE_CORRUPTED);
                }
                fread(xy.as_mut_ptr() as *mut u8, 2, 1, fp);
                // int_to_local is the identity on little-endian
                fseek(fp, xy[0] as i32, SEEK_CUR);
                startn = startn.wrapping_sub(1);
                if endn > 0 {
                    endn = endn.wrapping_sub(1);
                }
            }
            if current_error() == 0 {
                // sizeof(image*)*endn: unsigned int arithmetic, then the long argument (i32)
                let size = (4u32.wrapping_mul(endn as i32 as u32)) as i32;
                im = jmalloc(size, b"mdl_read::image * array\0".as_ptr()) as *mut *mut image;
            }

            while (startn < endn || endn == -1) && feof(fp) == 0 && current_error() == 0 {
                if fread(buf.as_mut_ptr(), 1, 23, fp) == 23 {
                    if fread(&raw mut j as *mut u8, 1, 2, fp) != 2 {
                        set_error(IM_FILE_CORRUPTED);
                    } else {
                        // int_to_local(j) is the identity
                        j = j.wrapping_sub(4);
                        xy[0] = 5;
                        xy[1] = 5;
                        if fread(xy.as_mut_ptr() as *mut u8, 1, 4, fp) != 4 {
                            set_error(IM_FILE_CORRUPTED);
                        }
                        make_block(core::mem::size_of::<image>() as u32);
                        // int_to_local is the identity
                        let slot = im.offset(startn as isize);
                        *slot = abuse_new_image(xy[0] as i16, xy[1] as i16);
                        *total = (*total).wrapping_add(1);
                        i = 0;
                        while i < xy[1] {
                            // scan_line(short): the ushort loop counter is truncated to short
                            if fread(scan_line(*slot, i as i16), xy[0] as u32, 1, fp) != 1 {
                                set_error(IM_FILE_CORRUPTED);
                            } else {
                                j = j.wrapping_sub(xy[0]);
                            }
                            i = i.wrapping_add(1);
                        }
                        if j != 0 {
                            fseek(fp, j as i32, SEEK_CUR);
                        }
                    }
                    startn = startn.wrapping_add(1);
                }
            }
        }
    }
    fclose(fp);
    im
}

/// `delete np` on a palette: the palette's deleting destructor (formerly shim/common/tramp_mdlread.cc).
unsafe fn abuse_palette_delete(p: *mut palette) {
    if !p.is_null() { crate::ports::palette::palette_d0(p as *mut core::ffi::c_void) }
}
