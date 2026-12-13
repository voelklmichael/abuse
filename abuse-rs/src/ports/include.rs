//! imlib/include.c -- literal port.
use core::ffi::c_void;
use crate::types::image::{image, palette};

extern "C" {
    fn fopen(path: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn fprintf(fp: *mut c_void, fmt: *const u8, ...) -> i32;
    fn strlen(s: *const u8) -> u32;
    fn toupper(c: i32) -> i32;
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_ZN5image5pixelEss"]
    fn image_pixel(this: *mut image, x: i16, y: i16) -> u8;
}

// include.c:4
#[export_name = "_Z13write_includeP5imageP7palettePcS3_"]
pub unsafe extern "C" fn write_include(im: *mut image, pal: *mut palette, filename: *mut u8, name: *mut u8) {
    let mut tmp_name = [0u8; 200];
    // strcpy(tmp_name,name)
    let mut k = 0usize;
    loop {
        let c = *name.add(k);
        tmp_name[k] = c;
        if c == 0 { break; }
        k += 1;
    }
    let mut append = 0;
    let mut j: i32 = 0;
    while (j as u32) < strlen(name) {
        let u = toupper(tmp_name[j as usize] as i8 as i32);
        if u < 'A' as i32 || u > 'Z' as i32 {
            tmp_name[j as usize] = b'_';
        }
        j += 1;
    }
    let tn = tmp_name.as_ptr();

    let mut fp = fopen(filename as *const u8, b"rb\0".as_ptr());
    if !fp.is_null() {
        fclose(fp);
        fp = fopen(filename as *const u8, b"ab\0".as_ptr());
        append = 1;
    } else {
        fp = fopen(filename as *const u8, b"wb\0".as_ptr());
    }

    if fp.is_null() {
        set_error(7);
    } else {
        fprintf(fp, b"/* File produced by Satan Paint (c) 1994 Jonathan Clark */\n\n\0".as_ptr());
        if append == 0 {
            fprintf(fp, b"unsigned char %s_palette[256*3] = {\n    \0".as_ptr(), tn);
            let mut p = (*pal).pal as *mut u8;
            let mut i: i32 = 0;
            while i < 768 {
                fprintf(fp, b"%d\0".as_ptr(), *p as i32);
                if i == 767 {
                    fprintf(fp, b"};\n\n\0".as_ptr());
                } else if i % 15 == 14 {
                    fprintf(fp, b",\n    \0".as_ptr());
                } else {
                    fprintf(fp, b", \0".as_ptr());
                }
                i += 1;
                p = p.add(1);
            }
        }
        let w = (*im).w as i32;
        let h = (*im).h as i32;
        fprintf(fp, b"unsigned char %s[%d*%d]={\n    \0".as_ptr(), tn, w, h);
        let max = w.wrapping_mul(h).wrapping_sub(1);
        let mut i: i32 = 0;
        let mut y: i32 = 0;
        while y < ((*im).h as i32) {
            let mut x: i32 = 0;
            while x < ((*im).w as i32) {
                fprintf(fp, b"%d\0".as_ptr(), image_pixel(im, x as i16, y as i16) as i32);
                if i == max {
                    fprintf(fp, b"};\n\n\0".as_ptr());
                } else if i % 15 == 14 {
                    fprintf(fp, b",\n    \0".as_ptr());
                } else {
                    fprintf(fp, b", \0".as_ptr());
                }
                x += 1;
                i += 1;
            }
            y += 1;
        }
    }
    fclose(fp);
}
