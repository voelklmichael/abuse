//! imlib/glread.c -- literal port: read_glfont, read_pic, read_clp.
//! `delete sub` / `delete pal` go through shim/common/tramp_glread.cc (virtual destructors).
//! No floating point in this file (checked: glread.o has no x87 instructions). Every call argument is
//! side-effect free, so g++'s right-to-left argument order cannot change anything here.
use crate::types::image::{image, palette};
use crate::ports::image::abuse_new_image;
use core::ffi::c_void;

extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fseek(fp: *mut c_void, off: i32, whence: i32) -> i32;
    fn printf(fmt: *const u8, ...) -> i32;
    #[link_name = "_Z10make_blockj"]
    fn make_block(size: u32);
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    fn abuse_palette_new(n: i32) -> *mut palette;
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN5image15unpack_scanlineEsc"]
    fn image_unpack_scanline(this: *mut image, line: i16, bitsperpixel: i8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN7palette5shiftEi"]
    fn palette_shift(this: *mut palette, amount: i32);
}

const IM_FILE_CORRUPTED: i16 = 3;
const SEEK_CUR: i32 = 1;
// sizeof(image) as used by make_block in glread.o (`movl $0x18`)
const SIZEOF_IMAGE: u32 = 0x18;

// image.hpp: unsigned char *scan_line(short y) { return data+y*w; }
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

/// `image *read_glfont(char *fn)`  // glread.c:7
#[export_name = "_Z11read_glfontPc"]
pub unsafe extern "C" fn read_glfont(fname: *mut i8) -> *mut image {
    let fp = fopen(fname as *const u8, b"rb\0".as_ptr());
    if fp.is_null() {
        return core::ptr::null_mut();
    }
    let mut length: u16 = 0;
    let mut size: u8 = 0;
    let mut first: u8 = 0;
    let mut width: u8 = 0;
    let mut height: u8 = 0;
    let mut gsize: u8 = 0;
    let mut last: u8;
    fread(&raw mut length as *mut u8, 1, 2, fp); // int_to_local is the identity here
    fread(&raw mut size, 1, 1, fp);
    fread(&raw mut first, 1, 1, fp);
    if size as i32 + first as i32 > 255 {
        set_error(IM_FILE_CORRUPTED);
        fclose(fp);
        return core::ptr::null_mut();
    }
    fread(&raw mut width, 1, 1, fp);
    fread(&raw mut height, 1, 1, fp);
    fread(&raw mut gsize, 1, 1, fp);
    make_block(SIZEOF_IMAGE);
    let im = abuse_new_image((width as i32).wrapping_mul(32) as i16, (height as i32).wrapping_mul(8) as i16);
    make_block(SIZEOF_IMAGE);
    let sub = abuse_new_image(width as i16, height as i16);
    image_clear(im, -1); // im->clear(): default color -1 = current_background
    last = (first as i32 + size as i32 - 1) as u8;
    while first <= last {
        let mut y: u16 = 0;
        while (y as i32) < (height as i32) {
            fread(scan_line(sub, y as i16), 1, (gsize as u32) / (height as u32), fp);
            image_unpack_scanline(sub, y as i16, 1);
            y = y.wrapping_add(1);
        }
        image_put_image(
            sub,
            im,
            ((first as i32 % 32).wrapping_mul(width as i32)) as i16,
            ((first as i32 / 32).wrapping_mul(height as i32)) as i16,
            0,
        );
        first = first.wrapping_add(1);
    }
    if !sub.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(sub as *mut c_void, 2)(sub as *mut c_void) }
    im
}

/// `image *read_pic(char *fn, palette *&pal)`  // glread.c:44
#[export_name = "_Z8read_picPcRP7palette"]
pub unsafe extern "C" fn read_pic(fname: *mut i8, pal: *mut *mut palette) -> *mut image {
    let mut im: *mut image = core::ptr::null_mut();
    let fp = fopen(fname as *const u8, b"rb\0".as_ptr());
    let mut x = [0u8; 4];
    let mut bpp: i8 = 0;
    let mut esc: u8 = 0;
    let mut c: u8 = 0;
    let mut n: u8 = 0;
    let mut marker: u8 = 0;
    let mut vmode: u8 = 0;
    let mut w: u16 = 0;
    let mut h: u16 = 0;
    let mut len: u16 = 0;
    let mut bufsize: u16 = 0;
    let mut blocks: u16 = 0;
    let mut sn: u16 = 0;
    let mut esize: u16 = 0;
    let mut edesc: u16 = 0;
    let mut xx: i32;
    let mut yy: i32;
    let mut sl: *mut u8 = core::ptr::null_mut(); // uninitialised in C; always set before first use

    fread(x.as_mut_ptr(), 1, 2, fp);
    fread(&raw mut w as *mut u8, 1, 2, fp);
    fread(&raw mut h as *mut u8, 1, 2, fp);
    // int_to_local is the identity on this little-endian build
    fread(x.as_mut_ptr(), 1, 4, fp);
    fread(&raw mut bpp as *mut u8, 1, 1, fp);
    fread(&raw mut marker, 1, 1, fp);
    if marker != 0xff {
        fclose(fp);
        set_error(IM_FILE_CORRUPTED);
        return core::ptr::null_mut();
    }

    im = abuse_new_image(w as i16, h as i16);

    fread(&raw mut vmode, 1, 1, fp);
    fread(&raw mut edesc as *mut u8, 1, 2, fp);
    fread(&raw mut esize as *mut u8, 1, 2, fp);
    if esize == 768 && (*pal).is_null() {
        let ncol = 1i32.wrapping_shl(bpp as i32 as u32);
        *pal = abuse_palette_new(ncol);
        fread((**pal).pal as *mut u8, 1, (ncol as u32).wrapping_mul(3), fp);
        palette_shift(*pal, 2);
    } else if esize != 0 {
        fseek(fp, esize as i32, SEEK_CUR);
    }
    fread(&raw mut blocks as *mut u8, 1, 2, fp);

    yy = h as i32;
    xx = w as i32;

    loop {
        // while (blocks-- && w>=1 && yy>=0)
        let more = blocks != 0;
        blocks = blocks.wrapping_sub(1);
        if !(more && (w as i32) >= 1 && yy >= 0) {
            break;
        }
        fread(&raw mut bufsize as *mut u8, 1, 2, fp);
        fread(&raw mut len as *mut u8, 1, 2, fp);
        fread(&raw mut esc, 1, 1, fp);
        while yy >= 0 && len != 0 {
            fread(&raw mut c, 1, 1, fp);
            if c != esc {
                if xx >= w as i32 {
                    yy = yy.wrapping_sub(1);
                    xx = 0;
                    sl = scan_line(im, yy as i16);
                    if yy == h as i32 {
                        printf(b"bufsize=%d\n\0".as_ptr(), bufsize as i32);
                    }
                }
                *sl.offset(xx as isize) = c;
                xx = xx.wrapping_add(1);
                len = len.wrapping_sub(1);
            } else {
                fread(&raw mut n, 1, 1, fp);
                if n != 0 {
                    fread(&raw mut c, 1, 1, fp);
                    loop {
                        // while (n-- && yy>=0 && len)
                        let t = n;
                        n = n.wrapping_sub(1);
                        if !(t != 0 && yy >= 0 && len != 0) {
                            break;
                        }
                        if xx >= w as i32 {
                            yy = yy.wrapping_sub(1);
                            xx = 0;
                            sl = scan_line(im, yy as i16);
                            if yy == h as i32 {
                                printf(b"bufsize=%d\n\0".as_ptr(), bufsize as i32);
                            }
                        }
                        *sl.offset(xx as isize) = c;
                        xx = xx.wrapping_add(1);
                        len = len.wrapping_sub(1);
                    }
                } else {
                    fread(&raw mut sn as *mut u8, 1, 2, fp);
                    fread(&raw mut c, 1, 1, fp);
                    loop {
                        // while (sn-- && yy>=0 && len)
                        let t = sn;
                        sn = sn.wrapping_sub(1);
                        if !(t != 0 && yy >= 0 && len != 0) {
                            break;
                        }
                        if xx >= w as i32 {
                            yy = yy.wrapping_sub(1);
                            xx = 0;
                            sl = scan_line(im, yy as i16);
                        }
                        *sl.offset(xx as isize) = c;
                        xx = xx.wrapping_add(1);
                        len = len.wrapping_sub(1);
                    }
                }
            }
        }
    }
    fclose(fp);
    im
}

/// `image *read_clp(char *fn)`  // glread.c:132
#[export_name = "_Z8read_clpPc"]
pub unsafe extern "C" fn read_clp(fname: *mut i8) -> *mut image {
    let mut pal: *mut palette = core::ptr::null_mut();
    let im = read_pic(fname, &raw mut pal);
    if !pal.is_null() {
        crate::ports::palette::palette_d0(pal as *mut c_void);
    }
    im
}
