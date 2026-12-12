//! imlib/pcxread.c -- literal port.  NOTE: oracle coverage of this file is 0%.
use crate::types::image::{image, palette};
use crate::types::image24::image24;
use core::ffi::c_void;

extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn fgetc(fp: *mut c_void) -> i32;
    fn fputc(c: i32, fp: *mut c_void) -> i32;
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn fwrite(p: *const u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
    fn memset(p: *mut u8, c: i32, n: u32) -> *mut u8;
    #[link_name = "_Z10read_shortP8_IO_FILE"]
    fn read_short(fp: *mut c_void) -> u16;
    #[link_name = "_Z11write_shortP8_IO_FILEt"]
    fn write_short(fp: *mut c_void, x: u16);
    #[link_name = "_Z9set_errors"]
    fn set_error(x: i16);
    #[link_name = "_ZN7palette8defaultsEv"]
    fn palette_defaults(this: *mut palette);
    fn abuse_new_image(w: i16, h: i16) -> *mut image;
    fn abuse_new_image24(w: u16, h: u16) -> *mut image24;
    fn abuse_palette_new(n: i32) -> *mut palette;
}

const IM_READ_ERROR: i16 = 1;
const IM_WRITE_ERROR: i16 = 7;
const NOT_PCX: i32 = 0;
const PCX_8: i32 = 1;
const PCX_24: i32 = 2;

// pcxread.c:5  (struct only used inside this file)
#[repr(C)]
pub struct PCX_header_type {
    pub manufactururer: i8,
    pub version: i8,
    pub encoding: i8,
    pub bits_per_pixel: i8,
    pub xmin: i16,
    pub ymin: i16,
    pub xmax: i16,
    pub ymax: i16,
    pub hres: i16,
    pub vres: i16,
    pub palette: [i8; 48],
    pub reserved: i8,
    pub color_planes: i8,
    pub bytes_per_line: i16,
    pub palette_type: i16,
    pub filter: [i8; 58],
}

#[no_mangle]
pub static mut PCX_header: PCX_header_type = PCX_header_type {
    manufactururer: 0, version: 0, encoding: 0, bits_per_pixel: 0,
    xmin: 0, ymin: 0, xmax: 0, ymax: 0, hres: 0, vres: 0,
    palette: [0; 48], reserved: 0, color_planes: 0,
    bytes_per_line: 0, palette_type: 0, filter: [0; 58],
};

const _: () = assert!(core::mem::size_of::<PCX_header_type>() == 128);

#[inline(always)]
unsafe fn rd1(p: *mut i8, fp: *mut c_void) -> bool {
    fread(p as *mut u8, 1, 1, fp) != 0
}
#[inline(always)]
unsafe fn wr1(p: *const i8, fp: *mut c_void) -> bool {
    fwrite(p as *const u8, 1, 1, fp) != 0
}

/// `int read_PCX_header(FILE *fp)`  // pcxread.c:16
#[export_name = "_Z15read_PCX_headerP8_IO_FILE"]
pub unsafe extern "C" fn read_PCX_header(fp: *mut c_void) -> i32 {
    let h = &raw mut PCX_header;
    if !rd1(&raw mut (*h).manufactururer, fp) { return 0; }
    if !rd1(&raw mut (*h).version, fp) { return 0; }
    if !rd1(&raw mut (*h).encoding, fp) { return 0; }
    if !rd1(&raw mut (*h).bits_per_pixel, fp) { return 0; }
    (*h).xmin = read_short(fp) as i16;
    (*h).ymin = read_short(fp) as i16;
    (*h).xmax = read_short(fp) as i16;
    (*h).ymax = read_short(fp) as i16;
    (*h).hres = read_short(fp) as i16;
    (*h).vres = read_short(fp) as i16;
    if fread((*h).palette.as_mut_ptr() as *mut u8, 1, 48, fp) == 0 { return 0; }
    if !rd1(&raw mut (*h).reserved, fp) { return 0; }
    if !rd1(&raw mut (*h).color_planes, fp) { return 0; }
    (*h).bytes_per_line = read_short(fp) as i16;
    (*h).palette_type = read_short(fp) as i16;
    if fread((*h).filter.as_mut_ptr() as *mut u8, 1, 58, fp) == 0 { return 0; }
    1
}

/// `int write_PCX_header(FILE *fp)`  // pcxread.c:42
#[export_name = "_Z16write_PCX_headerP8_IO_FILE"]
pub unsafe extern "C" fn write_PCX_header(fp: *mut c_void) -> i32 {
    let h = &raw mut PCX_header;
    if !wr1(&raw const (*h).manufactururer, fp) { return 0; }
    if !wr1(&raw const (*h).version, fp) { return 0; }
    if !wr1(&raw const (*h).encoding, fp) { return 0; }
    if !wr1(&raw const (*h).bits_per_pixel, fp) { return 0; }
    write_short(fp, (*h).xmin as u16);
    write_short(fp, (*h).ymin as u16);
    write_short(fp, (*h).xmax as u16);
    write_short(fp, (*h).ymax as u16);
    write_short(fp, (*h).hres as u16);
    write_short(fp, (*h).vres as u16);
    if fwrite((*h).palette.as_ptr() as *const u8, 1, 48, fp) == 0 { return 0; }
    if !wr1(&raw const (*h).reserved, fp) { return 0; }
    if !wr1(&raw const (*h).color_planes, fp) { return 0; }
    write_short(fp, (*h).bytes_per_line as u16);
    write_short(fp, (*h).palette_type as u16);
    if fwrite((*h).filter.as_ptr() as *const u8, 1, 58, fp) == 0 { return 0; }
    1
}

/// `PCX_type PCX_file_type(char *filename)`  // pcxread.c:68
#[export_name = "_Z13PCX_file_typePc"]
pub unsafe extern "C" fn PCX_file_type(filename: *mut i8) -> i32 {
    let fp = fopen(filename as *const u8, b"rb\0".as_ptr());
    if fp.is_null() {
        set_error(IM_READ_ERROR);
        return NOT_PCX;
    }
    if read_PCX_header(fp) == 0 {
        fclose(fp);
        set_error(IM_READ_ERROR);
        return NOT_PCX;
    }
    fclose(fp);
    let h = &raw const PCX_header;
    if (*h).manufactururer != 10 {
        return NOT_PCX;
    }
    if (*h).color_planes == 3 && (*h).bits_per_pixel == 8 {
        PCX_24
    } else if (*h).color_planes == 1 && (*h).bits_per_pixel == 8 {
        PCX_8
    } else {
        NOT_PCX
    }
}

/// `void read_PCX_line(FILE *fp, unsigned char *start, short skip, int width)`  // pcxread.c:92
#[export_name = "_Z13read_PCX_lineP8_IO_FILEPhsi"]
pub unsafe extern "C" fn read_PCX_line(fp: *mut c_void, mut start: *mut u8, skip: i16, width: i32) {
    let mut n: i32 = 0;
    loop {
        let mut c = fgetc(fp) & 0xff;
        if (c & 0xc0) == 0xc0 {
            let mut i = c & 0x3f;
            c = fgetc(fp);
            // while (i--)
            loop {
                let t = i;
                i = i.wrapping_sub(1);
                if t == 0 {
                    break;
                }
                *start = c as u8;
                start = start.offset(skip as isize);
                n = n.wrapping_add(1);
            }
        } else {
            *start = c as u8;
            start = start.offset(skip as isize);
            n = n.wrapping_add(1);
        }
        if !(n < width) {
            break;
        }
    }
}

/// `image24 *read_PCX24(char *filename)`  // pcxread.c:117
#[export_name = "_Z10read_PCX24Pc"]
pub unsafe extern "C" fn read_PCX24(filename: *mut i8) -> *mut image24 {
    if PCX_file_type(filename) != PCX_24 {
        return core::ptr::null_mut();
    }
    let fp = fopen(filename as *const u8, b"rb\0".as_ptr());
    read_PCX_header(fp);
    let h = &raw const PCX_header;
    let im = abuse_new_image24(
        ((*h).xmax as i32).wrapping_sub((*h).xmin as i32).wrapping_add(1) as u16,
        ((*h).ymax as i32).wrapping_sub((*h).ymin as i32).wrapping_add(1) as u16,
    );
    let mut y: i32 = 0;
    while y < (*im).h {
        // scan_line(short y) = data + y*w*3
        let sl = (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w).wrapping_mul(3)) as isize);
        let bpl = (*h).bytes_per_line as i32;
        read_PCX_line(fp, sl, 3, bpl);
        read_PCX_line(fp, sl.add(1), 3, bpl);
        read_PCX_line(fp, sl.add(2), 3, bpl);
        y += 1;
    }
    fclose(fp);
    im
}

/// `image *read_PCX(char *filename, palette *&pal)`  // pcxread.c:135
#[export_name = "_Z8read_PCXPcRP7palette"]
pub unsafe extern "C" fn read_PCX(filename: *mut i8, pal: *mut *mut palette) -> *mut image {
    if PCX_file_type(filename) != PCX_8 {
        return core::ptr::null_mut();
    }
    let fp = fopen(filename as *const u8, b"rb\0".as_ptr());
    read_PCX_header(fp);
    let h = &raw const PCX_header;
    let im = abuse_new_image(
        ((*h).xmax as i32).wrapping_sub((*h).xmin as i32).wrapping_add(1) as i16,
        ((*h).ymax as i32).wrapping_sub((*h).ymin as i32).wrapping_add(1) as i16,
    );
    let mut y: i32 = 0;
    while y < (*im).h as i32 {
        let sl = (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w as i32)) as isize);
        read_PCX_line(fp, sl, 1, (*h).bytes_per_line as i32);
        y += 1;
    }
    let mut palette_confirm: u8 = 0;
    if fread(&mut palette_confirm, 1, 1, fp) == 0 || palette_confirm != 12 {
        *pal = abuse_palette_new(256);
        palette_defaults(*pal);
    } else {
        *pal = abuse_palette_new(256);
        fread((**pal).pal as *mut u8, 1, 256 * 3, fp);
    }
    fclose(fp);
    im
}

/// `void write_PCX(image *im, palette *pal, char *filename)`  // pcxread.c:165
#[export_name = "_Z9write_PCXP5imageP7palettePc"]
pub unsafe extern "C" fn write_PCX(im: *mut image, pal: *mut palette, filename: *mut i8) {
    let fp = fopen(filename as *const u8, b"wb\0".as_ptr());
    if fp.is_null() {
        set_error(IM_WRITE_ERROR);
        return;
    }
    let h = &raw mut PCX_header;
    (*h).manufactururer = 10;
    (*h).version = 5;
    (*h).encoding = 1;
    (*h).bits_per_pixel = 8;
    (*h).xmin = 0;
    (*h).ymin = 0;
    (*h).xmax = ((*im).w as i32).wrapping_sub(1) as i16;
    (*h).ymax = ((*im).h as i32).wrapping_sub(1) as i16;
    (*h).hres = 320;
    (*h).vres = 200;
    (*h).reserved = 0;
    (*h).color_planes = 1;
    (*h).bytes_per_line = (*im).w;
    (*h).palette_type = 0;
    memset((*h).filter.as_mut_ptr() as *mut u8, 0, 58);

    if write_PCX_header(fp) == 0 {
        set_error(IM_WRITE_ERROR);
        return;
    }

    let w = (*im).w as i32;
    let mut y: i32 = 0;
    while y < (*im).h as i32 {
        let sl = (*im).data.offset(((y as i16 as i32).wrapping_mul(w)) as isize);
        let mut x: i32 = 0;
        while x < w {
            let mut run_length: i32 = 1;
            while x.wrapping_add(run_length) < w
                && *sl.offset(x as isize) == *sl.offset(x.wrapping_add(run_length) as isize)
            {
                run_length += 1;
            }
            if run_length == 1 && *sl.offset(x as isize) < 64 {
                fputc(*sl.offset(x as isize) as i32, fp);
            } else {
                if run_length >= 64 {
                    run_length = 63;
                }
                let code: u8 = (0xc0 | run_length) as u8;
                fputc(code as i32, fp);
                fputc(*sl.offset(x as isize) as i32, fp);
            }
            x = x.wrapping_add(run_length);
        }
        y += 1;
    }
    fputc(12, fp);
    fwrite((*pal).pal as *const u8, 1, 256 * 3, fp);
    fclose(fp);
}
