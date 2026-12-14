//! imlib/xwdread.c -- literal port (X11 XWD reader, BMP reader/writer, 8/16/32-bit bit unpacker).
//! Quirks preserved (C++ behaviour, not fixed):
//! - getinit swaps the colormap pixel/red/green/blue unconditionally (not only when byte_swap is set).
//! - getinit's byte-swap path swaps file_version twice (ends up as the raw, unswapped value).
//! - getinit/read_bmp24/read_bmp/bmp_bits leak FILE* on some failure returns (no fclose).
//! - readxwd never fcloses its file on success.
//! - read_bmp24 trailer padding is dead code: the image width is always a multiple of 4.
//! - getpixnum's "can't happen" default leaves p uninitialised (C++); here p = 0.
//! - write_bmp's failure printf passes no argument for %s (C++ UB, exit path, not testable).
//! Exit paths (fopen failure in readxwd/write_bmp, fread failure in getinit, pixel >= 256) call exit(), review only.
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]

use crate::types::image::{image, palette};
use crate::ports::image::abuse_new_image;
use crate::types::image24::image24;
use core::ffi::c_void;
use crate::ports::image24::abuse_new_image24;
use crate::ports::palette::abuse_palette_new;

type FILE = c_void;

extern "C" {
    fn fopen(name: *const i8, mode: *const i8) -> *mut FILE;
    fn fclose(fp: *mut FILE) -> i32;
    fn fread(p: *mut c_void, size: usize, n: usize, fp: *mut FILE) -> usize;
    fn fwrite(p: *const c_void, size: usize, n: usize, fp: *mut FILE) -> usize;
    fn fprintf(fp: *mut FILE, fmt: *const i8, ...) -> i32;
    fn printf(fmt: *const i8, ...) -> i32;
    fn puts(s: *const i8) -> i32;
    fn exit(code: i32) -> !;
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    static mut stderr: *mut FILE;
    static mut stdin: *mut FILE;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, tag: *const i8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_ZN7palette3setEihhh"]
    fn palette_set(this: *mut palette, x: i32, r: u8, g: u8, b: u8);
    #[link_name = "_ZN7palette3getEiRhS0_S0_"]
    fn palette_get(this: *mut palette, x: i32, r: *mut u8, g: *mut u8, b: *mut u8);
    #[link_name = "_Z9read_longP8_IO_FILE"]
    fn read_long(fp: *mut FILE) -> u32;
    #[link_name = "_Z10read_shortP8_IO_FILE"]
    fn read_short(fp: *mut FILE) -> u16;
    #[link_name = "_Z10write_longP8_IO_FILEm"]
    fn write_long(fp: *mut FILE, x: u32);
    #[link_name = "_Z11write_shortP8_IO_FILEt"]
    fn write_short(fp: *mut FILE, x: u16);
}

// xwdread.c:20  (RGB2C/RGB2Y/RGB2M macros are unused in this file)
#[no_mangle]
pub static mut ca: [i32; 8] = [1, 1, 1, 1, 0, 0, 0, 0];
#[no_mangle]
pub static mut ma: [i32; 8] = [1, 0, 1, 0, 1, 0, 1, 0];
#[no_mangle]
pub static mut ya: [i32; 8] = [1, 1, 0, 0, 1, 1, 0, 0];

// xwdread.c:122-127  globals of the bit unpacker
#[no_mangle]
pub static mut bits_per_item: i32 = 0;
#[no_mangle]
pub static mut bits_used: i32 = 0;
#[no_mangle]
pub static mut bit_shift: i32 = 0;
#[no_mangle]
pub static mut bits_per_pixel: i32 = 0;
#[no_mangle]
pub static mut pixel_mask: i32 = 0;
#[no_mangle]
pub static mut bit_order: i32 = 0;
#[no_mangle]
pub static mut byte_swap: i32 = 0;
#[no_mangle]
pub static mut buf: [i8; 4] = [0; 4];
#[no_mangle]
pub static mut byteP: *mut u8 = core::ptr::null_mut();
#[no_mangle]
pub static mut shortP: *mut u16 = core::ptr::null_mut();
#[no_mangle]
pub static mut longP: *mut u32 = core::ptr::null_mut();

// xwdread.c:44  X11WDFileHeader (xwdval = unsigned long = 32 bit)
#[repr(C)]
pub struct X11WDFileHeader {
    header_size: u32,
    file_version: u32,
    pixmap_format: u32,
    pixmap_depth: u32,
    pixmap_width: u32,
    pixmap_height: u32,
    xoffset: u32,
    byte_order: u32,
    bitmap_unit: u32,
    bitmap_bit_order: u32,
    bitmap_pad: u32,
    bits_per_pixel: u32,
    bytes_per_line: u32,
    visual_class: u32,
    red_mask: u32,
    green_mask: u32,
    blue_mask: u32,
    bits_per_rgb: u32,
    colormap_entries: u32,
    ncolors: u32,
    window_width: u32,
    window_height: u32,
    window_x: i32,
    window_y: i32,
    window_bdrwidth: u32,
}
const _: () = assert!(core::mem::size_of::<X11WDFileHeader>() == 100);

// xwdread.c:72  X11XColor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct X11XColor {
    pixel: u32,
    red: u16,
    green: u16,
    blue: u16,
    flags: i8,
    pad: i8,
}
const _: () = assert!(core::mem::size_of::<X11XColor>() == 12);

// xwdread.c:392  struct BMP_header (global `bmp`)
#[repr(C)]
pub struct BMP_header {
    id: [i8; 2],
    filesize: i32,
    reserved: [i16; 2],
    headersize: i32,
    infosize: i32,
    width: i32,
    height: i32,
    biplanes: i16,
    bits: i16,
    bicompression: i32,
    bisizeimage: i32,
    bixpelspermeter: i32,
    biypelspermeter: i32,
    biclrused: i32,
    biclrimportant: i32,
}
const _: () = assert!(core::mem::size_of::<BMP_header>() == 56);

#[no_mangle]
pub static mut bmp: BMP_header = BMP_header {
    id: [0; 2],
    filesize: 0,
    reserved: [0; 2],
    headersize: 0,
    infosize: 0,
    width: 0,
    height: 0,
    biplanes: 0,
    bits: 0,
    bicompression: 0,
    bisizeimage: 0,
    bixpelspermeter: 0,
    biypelspermeter: 0,
    biclrused: 0,
    biclrimportant: 0,
};

const LSB_FIRST: i32 = 0;
const MSB_FIRST: i32 = 1;
const ZPIXMAP: u32 = 2;
const X11WD_FILE_VERSION: u32 = 7;
const MAXCOLORS: u32 = 256;
const IM_INCORRECT_FILETYPE: i16 = 2;
const IM_FILE_CORRUPTED: i16 = 3;
const IM_NOT_SUPPORTED: i16 = 6;

// macs.hpp / system.h: bltl = long_swap (little-endian build), bstl = short_swap
#[inline(always)]
fn bltl(x: u32) -> u32 {
    x.swap_bytes()
}
#[inline(always)]
fn bstl(x: u16) -> u16 {
    x.swap_bytes()
}

// image::scan_line(short y) = data + y*w ; image24::scan_line(short y) = data + y*w*3
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i32) -> *mut u8 {
    (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w as i32)) as isize)
}
#[inline(always)]
unsafe fn scan_line24(im: *mut image24, y: i32) -> *mut u8 {
    (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w).wrapping_mul(3)) as isize)
}

/// `image *readxwd(char *input_file, palette *&pal)`  // xwdread.c:84
#[export_name = "_Z7readxwdPcRP7palette"]
pub unsafe extern "C" fn readxwd(input_file: *mut i8, pal: *mut *mut palette) -> *mut image {
    let ifd: *mut FILE = if strcmp(input_file, b"-\0".as_ptr() as *const i8) == 0 {
        stdin
    } else {
        fopen(input_file, b"rb\0".as_ptr() as *const i8)
    };
    if ifd.is_null() {
        printf(
            b"Unable to open %s\nGet your story strait and try again.\n\0".as_ptr() as *const i8,
            input_file,
        );
        exit(0);
    }
    let mut padright: i32 = 0;
    let im = getinit(ifd, pal, &mut padright);
    getimage(ifd, im, padright);
    im
}

/// `image *getinit(FILE *file, palette *&pal, int *padrightP)`  // xwdread.c:135
#[export_name = "_Z7getinitP8_IO_FILERP7palettePi"]
pub unsafe extern "C" fn getinit(file: *mut FILE, pal: *mut *mut palette, padright_p: *mut i32) -> *mut image {
    let mut header = [0u8; 100];
    let h11p = header.as_mut_ptr() as *mut X11WDFileHeader;
    let mut junk = [0u8; 800];
    let mut x11col = X11XColor { pixel: 0, red: 0, green: 0, blue: 0, flags: 0, pad: 0 };
    let im: *mut image;

    if fread(header.as_mut_ptr() as *mut c_void, 100, 1, file) != 1 {
        fprintf(stderr, b"couldn't read X11 XWD file header\0".as_ptr() as *const i8);
        exit(-1);
    }
    let h = &mut *h11p;
    if h.file_version != X11WD_FILE_VERSION {
        byte_swap = 1;
        h.file_version = bltl(h.file_version);
        if h.file_version != X11WD_FILE_VERSION {
            set_error(IM_INCORRECT_FILETYPE);
            return core::ptr::null_mut();
        }
        h.header_size = bltl(h.header_size);
        h.file_version = bltl(h.file_version); // C++ swaps file_version twice (preserved)
        h.pixmap_format = bltl(h.pixmap_format);
        h.pixmap_depth = bltl(h.pixmap_depth);
        h.pixmap_width = bltl(h.pixmap_width);
        h.pixmap_height = bltl(h.pixmap_height);
        h.xoffset = bltl(h.xoffset);
        h.byte_order = bltl(h.byte_order);
        h.bitmap_unit = bltl(h.bitmap_unit);
        h.bitmap_bit_order = bltl(h.bitmap_bit_order);
        h.bitmap_pad = bltl(h.bitmap_pad);
        h.bits_per_pixel = bltl(h.bits_per_pixel);
        h.bytes_per_line = bltl(h.bytes_per_line);
        h.visual_class = bltl(h.visual_class);
        h.red_mask = bltl(h.red_mask);
        h.green_mask = bltl(h.green_mask);
        h.blue_mask = bltl(h.blue_mask);
        h.bits_per_rgb = bltl(h.bits_per_rgb);
        h.colormap_entries = bltl(h.colormap_entries);
        h.ncolors = bltl(h.ncolors);
        h.window_width = bltl(h.window_width);
        h.window_height = bltl(h.window_height);
        h.window_x = bltl(h.window_x as u32) as i32;
        h.window_y = bltl(h.window_y as u32) as i32;
        h.window_bdrwidth = bltl(h.window_bdrwidth);
    }

    let junk_len = h.header_size.wrapping_sub(100);
    if fread(junk.as_mut_ptr() as *mut c_void, 1, junk_len as usize, file) != junk_len as usize {
        fclose(file);
        set_error(IM_FILE_CORRUPTED);
        return core::ptr::null_mut();
    }

    // Check whether we can handle this dump.
    if h.pixmap_depth > 8 {
        fclose(file);
        set_error(IM_NOT_SUPPORTED);
        return core::ptr::null_mut();
    }
    if h.bits_per_rgb > 8 {
        fclose(file);
        set_error(IM_NOT_SUPPORTED);
        return core::ptr::null_mut();
    }
    if h.ncolors > MAXCOLORS {
        fclose(file);
        set_error(IM_NOT_SUPPORTED);
        return core::ptr::null_mut();
    }
    if h.pixmap_format != ZPIXMAP {
        fclose(file);
        set_error(IM_NOT_SUPPORTED);
        return core::ptr::null_mut();
    }
    if h.bitmap_unit != 8 && h.bitmap_unit != 16 && h.bitmap_unit != 32 {
        fclose(file);
        set_error(IM_NOT_SUPPORTED);
        return core::ptr::null_mut();
    }
    im = abuse_new_image(h.pixmap_width as i16, h.pixmap_height as i16);
    *pal = abuse_palette_new(h.colormap_entries as i32);
    // bytes_per_line*8/bits_per_pixel - im->width(), all unsigned long (32 bit)
    *padright_p = (h.bytes_per_line.wrapping_mul(8) / h.bits_per_pixel)
        .wrapping_sub((*im).w as i32 as u32) as i32;

    // Read X11 colormap. (xwdread.c:189)
    let mut minred: u16 = 65535;
    let mut maxred: u16 = 0;
    let mut i: i32 = 0;
    while (i as u32) < h.colormap_entries {
        if fread(&mut x11col as *mut X11XColor as *mut c_void, 12, 1, file) != 1 {
            fclose(file);
            set_error(IM_FILE_CORRUPTED);
            abuse_xwdread_delete_palette(*pal);
            return core::ptr::null_mut();
        } else {
            // unconditional swap, even on little-endian files with byte_swap == 0 (C++ behaviour)
            x11col.pixel = bltl(x11col.pixel);
            x11col.red = bstl(x11col.red);
            x11col.green = bstl(x11col.green);
            x11col.blue = bstl(x11col.blue);
        }
        if x11col.pixel < 256 {
            if minred > x11col.red {
                minred = x11col.red;
            }
            if maxred < x11col.red {
                maxred = x11col.red;
            }
            let dummy1 = (x11col.red as u32 >> 8) as i32;
            let dummy2 = (x11col.green as u32 >> 8) as i32;
            let dummy3 = (x11col.blue as u32 >> 8) as i32;
            palette_set(*pal, i, dummy1 as u8, dummy2 as u8, dummy3 as u8);
        } else {
            fprintf(stderr, b"pixel value outside of valid HDF palette\n\0".as_ptr() as *const i8);
            exit(-1);
        }
        i += 1;
    }
    let _ = (minred, maxred, x11col.flags, x11col.pad);

    // rest of stuff for getpixnum
    bits_per_item = h.bitmap_unit as i32;
    bits_used = bits_per_item;
    bits_per_pixel = h.bits_per_pixel as i32;
    bit_order = h.bitmap_bit_order as i32;
    pixel_mask = (1i32.wrapping_shl(bits_per_pixel as u32)).wrapping_sub(1);

    byteP = core::ptr::addr_of_mut!(buf) as *mut u8;
    shortP = core::ptr::addr_of_mut!(buf) as *mut u16;
    longP = core::ptr::addr_of_mut!(buf) as *mut u32;
    im
}

/// `void getimage(FILE *file, image *im, int pad)`  // xwdread.c:282
#[export_name = "_Z8getimageP8_IO_FILEP5imagei"]
pub unsafe extern "C" fn getimage(file: *mut FILE, im: *mut image, pad: i32) {
    puts(b"little guys\0".as_ptr() as *const i8); // printf("little guys\n") on a little-endian build
    printf(
        b"getting image, bits_per_item = %d %d %d\n\0".as_ptr() as *const i8,
        bits_per_item,
        bits_used,
        (bit_order == MSB_FIRST) as i32,
    );
    let mut i: i32 = 0;
    while i < (*im).h as i32 {
        let sl = scan_line(im, i);
        let mut j: i32 = 0;
        while j < (*im).w as i32 {
            *sl.offset(j as isize) = getpixnum(file) as u8;
            j += 1;
        }
        j = 0;
        while j < pad {
            getpixnum(file);
            j += 1;
        }
        i += 1;
    }
}

/// `int getpixnum(FILE *file)`  // xwdread.c:302
#[export_name = "_Z9getpixnumP8_IO_FILE"]
pub unsafe extern "C" fn getpixnum(file: *mut FILE) -> i32 {
    let mut p: i32 = 0; // C++ leaves p uninitialised in the "can't happen" default arm
    if bits_used == bits_per_item {
        if fread(core::ptr::addr_of_mut!(buf) as *mut c_void, (bits_per_item / 8) as usize, 1, file) != 1 {
            fprintf(stderr, b"couldn't read bits\0".as_ptr() as *const i8);
        }
        if byte_swap != 0 {
            match bits_per_item {
                8 => {}
                16 => *shortP = bstl(*shortP),
                32 => *longP = bltl(*longP),
                _ => {
                    fprintf(stderr, b"can't happen\0".as_ptr() as *const i8);
                }
            }
        }
        bits_used = 0;
        bit_shift = bits_per_item.wrapping_sub(bits_per_pixel);
    }

    match bits_per_item {
        8 => {
            p = (((*byteP) as i32).wrapping_shr(bit_shift as u32)) & pixel_mask;
        }
        16 => {
            p = (((*shortP) as i32).wrapping_shr(bit_shift as u32)) & pixel_mask;
        }
        32 => {
            p = (((*longP).wrapping_shr(bit_shift as u32)) & (pixel_mask as u32)) as i32;
        }
        _ => {
            fprintf(stderr, b"can't happen\0".as_ptr() as *const i8);
        }
    }

    bit_shift = bit_shift.wrapping_sub(bits_per_pixel);
    bits_used = bits_used.wrapping_add(bits_per_pixel);
    p
}

/// `short bs_short(short s)`  // xwdread.c:358
#[export_name = "_Z8bs_shorts"]
pub unsafe extern "C" fn bs_short(s: i16) -> i16 {
    let mut ss = s;
    let bp = &mut ss as *mut i16 as *mut u8;
    let t = *bp;
    *bp = *bp.add(1);
    *bp.add(1) = t;
    ss
}

/// `int bs_int(int i)`  // xwdread.c:371
#[export_name = "_Z6bs_inti"]
pub unsafe extern "C" fn bs_int(i: i32) -> i32 {
    let mut ii = i;
    let bp = &mut ii as *mut i32 as *mut u8;
    let mut t = *bp;
    *bp = *bp.add(3);
    *bp.add(3) = t;
    t = *bp.add(1);
    *bp.add(1) = *bp.add(2);
    *bp.add(2) = t;
    ii
}

/// `long bs_long(long l)`  // xwdread.c:387
#[export_name = "_Z7bs_longl"]
pub unsafe extern "C" fn bs_long(l: i32) -> i32 {
    bs_int(l)
}

/// `int read_BMP_header(FILE *fp)`  // xwdread.c:403
#[export_name = "_Z15read_BMP_headerP8_IO_FILE"]
pub unsafe extern "C" fn read_BMP_header(fp: *mut FILE) -> i32 {
    let b = core::ptr::addr_of_mut!(bmp);
    if fread((*b).id.as_mut_ptr() as *mut c_void, 1, 2, fp) == 0 {
        return 0;
    }
    (*b).filesize = read_long(fp) as i32;
    if fread((*b).reserved.as_mut_ptr() as *mut c_void, 1, 4, fp) == 0 {
        return 0;
    }
    (*b).headersize = read_long(fp) as i32;
    (*b).infosize = read_long(fp) as i32;
    (*b).width = read_long(fp) as i32;
    (*b).height = read_long(fp) as i32;
    (*b).biplanes = read_short(fp) as i16;
    (*b).bits = read_short(fp) as i16;
    (*b).bicompression = read_long(fp) as i32;
    (*b).bisizeimage = read_long(fp) as i32;
    (*b).bixpelspermeter = read_long(fp) as i32;
    (*b).biypelspermeter = read_long(fp) as i32;
    (*b).biclrused = read_long(fp) as i32;
    (*b).biclrimportant = read_long(fp) as i32;
    1
}

/// `int bmp_bits(char *filename)`  // xwdread.c:427
#[export_name = "_Z8bmp_bitsPc"]
pub unsafe extern "C" fn bmp_bits(filename: *mut i8) -> i32 {
    let fp = fopen(filename, b"rb\0".as_ptr() as *const i8);
    if fp.is_null() {
        return 0;
    }
    if read_BMP_header(fp) == 0 {
        return 0;
    }
    fclose(fp);
    let b = core::ptr::addr_of_mut!(bmp);
    if (*b).id[0] != b'B' as i8 || (*b).id[1] != b'M' as i8 {
        0
    } else {
        (*b).bits as i32
    }
}

/// `image24 *read_bmp24(char *filename)`  // xwdread.c:440
#[export_name = "_Z10read_bmp24Pc"]
pub unsafe extern "C" fn read_bmp24(filename: *mut i8) -> *mut image24 {
    let b = core::ptr::addr_of_mut!(bmp);
    let fp = fopen(filename, b"rb\0".as_ptr() as *const i8);
    if fp.is_null() {
        return core::ptr::null_mut();
    }
    if read_BMP_header(fp) == 0 {
        return core::ptr::null_mut();
    }
    if (*b).id[0] != b'B' as i8 || (*b).id[1] != b'M' as i8 {
        return core::ptr::null_mut();
    }
    if (*b).bits != 24 {
        return core::ptr::null_mut();
    }
    // (bmp.width+3)&(0xffffffff-3): unsigned int, then truncated to unsigned short
    let w = (((*b).width.wrapping_add(3)) as u32 & 0xffff_fffc) as u16;
    let h = (((*b).height.wrapping_add(3)) as u32 & 0xffff_fffc) as u16;
    let im = abuse_new_image24(w, h);
    if im.is_null() {
        return core::ptr::null_mut();
    }

    let mut trailer = (*im).w % 4;
    if trailer == 1 {
        trailer = 3;
    } else if trailer == 3 {
        trailer = 1;
    }
    let mut buf9 = [0u8; 9];
    let mut i = (*im).h;
    while i != 0 {
        let mut sl = scan_line24(im, i - 1);
        let mut j: i32 = 0;
        while j < (*im).w {
            fread(sl.add(2) as *mut c_void, 1, 1, fp);
            fread(sl.add(1) as *mut c_void, 1, 1, fp);
            fread(sl as *mut c_void, 1, 1, fp);
            sl = sl.add(3);
            j += 1;
        }
        if trailer != 0 {
            fread(buf9.as_mut_ptr() as *mut c_void, (trailer * 3) as usize, 1, fp);
        }
        i -= 1;
    }
    fclose(fp);
    im
}

/// `image *read_bmp(palette *&pal, char *filename)`  // xwdread.c:484
#[export_name = "_Z8read_bmpRP7palettePc"]
pub unsafe extern "C" fn read_bmp(pal: *mut *mut palette, filename: *mut i8) -> *mut image {
    let b = core::ptr::addr_of_mut!(bmp);
    let fp = fopen(filename, b"rb\0".as_ptr() as *const i8);
    if fp.is_null() {
        return core::ptr::null_mut();
    }
    if read_BMP_header(fp) == 0 {
        return core::ptr::null_mut();
    }
    if (*b).id[0] != b'B' as i8 || (*b).id[1] != b'M' as i8 {
        return core::ptr::null_mut();
    }
    if (*b).bits != 8 {
        return core::ptr::null_mut();
    }
    let w = (((*b).width.wrapping_add(3)) as u32 & 0xffff_fffc) as u16;
    let h = (((*b).height.wrapping_add(3)) as u32 & 0xffff_fffc) as u16;
    let im = abuse_new_image(w as i16, h as i16);
    if im.is_null() {
        return core::ptr::null_mut();
    }

    *pal = abuse_palette_new(256);
    let mut pal_quad = [0u8; 4];
    for i in 0..256 {
        fread(pal_quad.as_mut_ptr() as *mut c_void, 1, 4, fp);
        palette_set(*pal, i, pal_quad[2], pal_quad[1], pal_quad[0]);
    }
    let mut bytes = ((*im).w as i32 + 3) / 4;
    bytes = bytes.wrapping_mul(4);
    let scrap = jmalloc(bytes, b"xwd_read scrap\0".as_ptr() as *const i8) as *mut u8;
    let mut i = (*im).h as i32;
    while i != 0 {
        fread(scrap as *mut c_void, 1, bytes as usize, fp);
        memcpy(scan_line(im, i - 1) as *mut c_void, scrap as *const c_void, (*im).w as i32 as usize);
        i -= 1;
    }
    jfree(scrap as *mut c_void);
    fclose(fp);
    im
}

/// `int write_BMP_header(FILE *fp)`  // xwdread.c:528
#[export_name = "_Z16write_BMP_headerP8_IO_FILE"]
pub unsafe extern "C" fn write_BMP_header(fp: *mut FILE) -> i32 {
    let b = core::ptr::addr_of_mut!(bmp);
    if fwrite((*b).id.as_ptr() as *const c_void, 1, 2, fp) == 0 {
        return 0;
    }
    write_long(fp, (*b).filesize as u32);
    if fwrite((*b).reserved.as_ptr() as *const c_void, 1, 4, fp) == 0 {
        return 0;
    }
    write_long(fp, (*b).headersize as u32);
    write_long(fp, (*b).infosize as u32);
    write_long(fp, (*b).width as u32);
    write_long(fp, (*b).height as u32);
    write_short(fp, (*b).biplanes as u16);
    write_short(fp, (*b).bits as u16);
    write_long(fp, (*b).bicompression as u32);
    write_long(fp, (*b).bisizeimage as u32);
    write_long(fp, (*b).bixpelspermeter as u32);
    write_long(fp, (*b).biypelspermeter as u32);
    write_long(fp, (*b).biclrused as u32);
    write_long(fp, (*b).biclrimportant as u32);
    1
}

/// `void write_bmp(image *im, palette *pal, char *filename)`  // xwdread.c:549
#[export_name = "_Z9write_bmpP5imageP7palettePc"]
pub unsafe extern "C" fn write_bmp(im: *mut image, pal: *mut palette, filename: *mut i8) {
    let fp = fopen(filename, b"wb\0".as_ptr() as *const i8);
    if fp.is_null() {
        printf(b"Error : unable to open %s for writing!\n\0".as_ptr() as *const i8);
        exit(0);
    }
    let bytes = ((*im).w as i32 + 3) / 4;
    let b = core::ptr::addr_of_mut!(bmp);
    core::ptr::write_bytes(b, 0, 1);
    (*b).id = [b'B' as i8, b'M' as i8];
    (*b).width = (*im).w as i32;
    (*b).height = (*im).h as i32;
    (*b).bits = 8;
    (*b).infosize = 0x28;
    (*b).biplanes = 1;
    (*b).headersize = 1078;
    (*b).filesize = 1078i32.wrapping_add(bytes.wrapping_mul((*im).h as i32).wrapping_mul(4));
    (*b).bisizeimage = ((*im).w as i32).wrapping_mul((*im).h as i32);
    (*b).biclrused = 256;
    (*b).biclrimportant = 256;
    write_BMP_header(fp);

    let mut pal_quad = [0u8; 4];
    pal_quad[3] = 0;
    let q = pal_quad.as_mut_ptr();
    for i in 0..256 {
        palette_get(pal, i, q.add(2), q.add(1), q);
        fwrite(q as *const c_void, 1, 4, fp);
    }
    let mut i = (*im).h as i32;
    while i != 0 {
        fwrite(scan_line(im, i - 1) as *const c_void, 1, (bytes.wrapping_mul(4)) as usize, fp);
        i -= 1;
    }
    fclose(fp);
}

/// `delete pal` on a palette: the palette's deleting destructor (formerly shim/common/tramp_xwdread.cc).
unsafe fn abuse_xwdread_delete_palette(p: *mut palette) {
    if !p.is_null() { crate::ports::palette::palette_d0(p as *mut core::ffi::c_void) }
}
