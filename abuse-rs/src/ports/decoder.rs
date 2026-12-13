//! imlib/decoder.c -- literal port of the GIF LZW decoder (get_byte, init_exp, get_next_code,
//! decode_gif_data) and all of its globals. NOTE: the C++ file has no floating point (checked with
//! objdump: no x87 instructions). The C++ image accessors scan_line/width/height are inline in image.hpp,
//! so they are read here from the image mirror directly (data, w, h).
//! Quirks preserved (see the report): `bufcnt` starts at the image HEIGHT, not the width; a 0-length data
//! block makes get_next_code read stale byte_buff bytes; a read error inside decode returns 0 (not an
//! error); a short (w==1) image runs past the last row; the decoder never checks its code range (CONDITION
//! is compiled out by -DNO_CHECK).
use crate::types::image::image;
use core::ffi::c_void;
use core::ptr::addr_of_mut;

extern "C" {
    fn fread(p: *mut u8, sz: u32, n: u32, fp: *mut c_void) -> u32;
}

const MAX_CODES: usize = 4095;
const READ_ERROR: i16 = -1; // errs.h
const BAD_CODE_SIZE: i16 = -20; // errs.h

// decoder.c:57
#[no_mangle]
pub static mut bad_code_count: i32 = 0;

// decoder.c:24
#[no_mangle]
pub static mut ufp: *mut c_void = core::ptr::null_mut();

// decoder.c:62-67
#[no_mangle]
pub static mut curr_size: i16 = 0;
#[no_mangle]
pub static mut clear: i16 = 0;
#[no_mangle]
pub static mut ending: i16 = 0;
#[no_mangle]
pub static mut newcodes: i16 = 0;
#[no_mangle]
pub static mut top_slot: i16 = 0;
#[no_mangle]
pub static mut slot: i16 = 0;

// decoder.c:72-76
#[no_mangle]
pub static mut navail_bytes: i16 = 0;
#[no_mangle]
pub static mut nbits_left: i16 = 0;
#[no_mangle]
pub static mut b1: u8 = 0;
#[no_mangle]
pub static mut byte_buff: [u8; 257] = [0; 257];
#[no_mangle]
pub static mut pbytes: *mut u8 = core::ptr::null_mut();

// decoder.c:78 (long = 32 bit)
#[no_mangle]
pub static mut code_mask: [i32; 13] = [
    0, 0x0001, 0x0003, 0x0007, 0x000F, 0x001F, 0x003F, 0x007F, 0x00FF, 0x01FF, 0x03FF, 0x07FF, 0x0FFF,
];

// decoder.c:184-186
#[no_mangle]
pub static mut stack: [u8; MAX_CODES + 1] = [0; MAX_CODES + 1];
#[no_mangle]
pub static mut suffix: [u8; MAX_CODES + 1] = [0; MAX_CODES + 1];
#[no_mangle]
pub static mut prefix: [u16; MAX_CODES + 1] = [0; MAX_CODES + 1];

/// `short init_exp(short size)`  // decoder.c:91
#[export_name = "_Z8init_exps"]
pub unsafe extern "C" fn init_exp(size: i16) -> i16 {
    curr_size = size.wrapping_add(1);
    top_slot = (1i32.wrapping_shl(curr_size as u32)) as i16;
    clear = (1i32.wrapping_shl(size as u32)) as i16;
    ending = clear.wrapping_add(1);
    newcodes = ending.wrapping_add(1);
    slot = newcodes;
    navail_bytes = 0;
    nbits_left = 0;
    0
}

/// `short int get_byte()`  // decoder.c:107
#[export_name = "_Z8get_bytev"]
pub unsafe extern "C" fn get_byte() -> i16 {
    let mut x: i16 = 0;
    if fread(addr_of_mut!(x) as *mut u8, 1, 1, ufp) != 1 {
        READ_ERROR
    } else {
        x
    }
}

/// Reads the next data block into byte_buff (the inner `if (navail_bytes <= 0)` block of
/// get_next_code, duplicated at decoder.c:122-139 and 148-165). Returns Some(error) to return early.
#[inline(always)]
unsafe fn refill(i: &mut i16) -> Option<i16> {
    // decoder.c:127 / 153
    pbytes = addr_of_mut!(byte_buff) as *mut u8;
    navail_bytes = get_byte();
    if navail_bytes < 0 {
        return Some(navail_bytes); // decoder.c:128-129
    } else if navail_bytes != 0 {
        *i = 0; // decoder.c:132
        while *i < navail_bytes {
            let x = get_byte(); // decoder.c:134
            if x < 0 {
                return Some(x); // decoder.c:135
            }
            byte_buff[*i as usize] = x as u8; // decoder.c:136
            *i = i.wrapping_add(1); // decoder.c:132
        }
    }
    None
}

/// `short get_next_code()`  // decoder.c:115
#[export_name = "_Z13get_next_codev"]
pub unsafe extern "C" fn get_next_code() -> i16 {
    let mut i: i16 = 0;
    let mut ret: u32; // unsigned long

    if nbits_left == 0 {
        if navail_bytes <= 0 {
            // decoder.c:120-126
            if let Some(e) = refill(&mut i) {
                return e;
            }
        }
        b1 = *pbytes; // decoder.c:140
        pbytes = pbytes.add(1);
        nbits_left = 8;
        navail_bytes = navail_bytes.wrapping_sub(1);
    }

    ret = ((b1 as i32).wrapping_shr((8 - nbits_left as i32) as u32)) as u32; // decoder.c:145
    while curr_size > nbits_left {
        // decoder.c:146
        if navail_bytes <= 0 {
            if let Some(e) = refill(&mut i) {
                return e;
            }
        }
        b1 = *pbytes; // decoder.c:166
        pbytes = pbytes.add(1);
        ret |= ((b1 as i32).wrapping_shl(nbits_left as u32)) as u32; // decoder.c:167
        nbits_left = nbits_left.wrapping_add(8); // decoder.c:168
        navail_bytes = navail_bytes.wrapping_sub(1); // decoder.c:169
    }
    nbits_left = nbits_left.wrapping_sub(curr_size); // decoder.c:171
    ret &= code_mask[curr_size as usize] as u32; // decoder.c:172
    ret as i16 // decoder.c:173
}

/// Scan line `y` of `im` (image.hpp: `data+y*w`, inline in the C++ caller).
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

/// `short decode_gif_data(image *im, FILE *fp)`  // decoder.c:207
#[export_name = "_Z15decode_gif_dataP5imageP8_IO_FILE"]
pub unsafe extern "C" fn decode_gif_data(im: *mut image, fp: *mut c_void) -> i16 {
    let mut sp: *mut u8;
    let mut bufptr: *mut u8;
    let mut buf: *mut u8;
    let mut code: i16;
    let mut fc: i16;
    let mut oc: i16;
    let mut bufcnt: i16;
    let mut c: i16;
    let size: i16;
    let mut y: i16;
    let stack_base = addr_of_mut!(stack) as *mut u8;

    ufp = fp; // decoder.c:214
    // Initialize for decoding a new image (decoder.c:217-221)
    size = get_byte();
    if size < 0 {
        return size;
    }
    if size < 2 || 9 < size {
        return BAD_CODE_SIZE;
    }
    init_exp(size); // decoder.c:221

    // decoder.c:226
    oc = 0;
    fc = 0;

    // decoder.c:230
    buf = scan_line(im, 0);
    y = 0;

    // decoder.c:236-238 (note: the row counter starts at the HEIGHT, as in the C++)
    sp = stack_base;
    bufptr = buf;
    bufcnt = (*im).h;

    loop {
        // decoder.c:248
        c = get_next_code();
        if c == ending {
            break;
        }
        // decoder.c:253-257
        if c < 0 {
            return 0;
        }

        if c == clear {
            // decoder.c:261-265
            curr_size = size.wrapping_add(1);
            slot = newcodes;
            top_slot = (1i32.wrapping_shl(curr_size as u32)) as i16;

            // decoder.c:270
            loop {
                c = get_next_code();
                if c != clear {
                    break;
                }
            }

            // decoder.c:276
            if c == ending {
                break;
            }

            // decoder.c:284 CONDITION(c<slot,...) compiled out (-DNO_CHECK)
            // decoder.c:285-286
            if c >= slot {
                c = 0;
            }

            // decoder.c:288
            oc = c;
            fc = c;

            // decoder.c:295-309
            *bufptr = c as u8;
            bufptr = bufptr.add(1);
            bufcnt = bufcnt.wrapping_sub(1);
            if bufcnt == 0 {
                y = y.wrapping_add(1); // decoder.c:304
                if y < (*im).h {
                    buf = scan_line(im, y); // decoder.c:306
                }
                bufptr = buf; // decoder.c:307
                bufcnt = (*im).w.wrapping_sub(1); // decoder.c:308
            }
        } else {
            // decoder.c:318
            code = c;

            // decoder.c:327-333
            if code >= slot {
                if code > slot {
                    bad_code_count = bad_code_count.wrapping_add(1); // decoder.c:330
                }
                code = oc;
                *sp = fc as u8; // decoder.c:332
                sp = sp.add(1);
            }

            // decoder.c:338-342
            while code >= newcodes {
                *sp = suffix[code as usize]; // decoder.c:340
                sp = sp.add(1);
                code = prefix[code as usize] as i16; // decoder.c:341
            }

            // decoder.c:351-357
            *sp = code as u8; // decoder.c:351
            sp = sp.add(1);
            if slot < top_slot {
                fc = code; // decoder.c:354
                suffix[slot as usize] = fc as u8;
                prefix[slot as usize] = oc as u16; // decoder.c:355
                slot = slot.wrapping_add(1);
                oc = c; // decoder.c:356
            }
            // decoder.c:358-363
            if slot >= top_slot && curr_size < 12 {
                top_slot = (top_slot as i32).wrapping_shl(1) as i16;
                curr_size = curr_size.wrapping_add(1);
            }

            // decoder.c:370-387
            while sp > stack_base {
                sp = sp.sub(1);
                *bufptr = *sp; // decoder.c:372
                bufptr = bufptr.add(1);
                bufcnt = bufcnt.wrapping_sub(1);
                if bufcnt == 0 {
                    y = y.wrapping_add(1); // decoder.c:380
                    if y < (*im).h {
                        buf = scan_line(im, y); // decoder.c:381-382
                    }
                    bufptr = buf; // decoder.c:384
                    bufcnt = (*im).w.wrapping_sub(1); // decoder.c:385
                }
            }
        }
    }
    // decoder.c:390-391
    0
}
