//! lcache.c -- literal port (block_size, write_level, load_block). No classes are defined here, so no shim.
//! WORD_ALLIGN is not defined for this (linux) build, so block_size does no rounding.
use crate::types::bfile::bFILE;
use crate::types::cons_cell::cons_cell;
use core::ffi::c_void;

// lisp.hpp enum (checked against the C++ build): L_CONS_CELL=1 ... L_POINTER=11
const L_CONS_CELL: i32 = 1;
const L_NUMBER: i32 = 2;
const L_SYMBOL: i32 = 3;
const L_STRING: i32 = 6;
const L_CHARACTER: i32 = 7;
const L_POINTER: i32 = 11;
// sizeof(cons_cell)=12, sizeof(lisp_number)=8, sizeof(lisp_character)=8, sizeof(lisp_string)=4, sizeof(lisp_pointer)=8
const SZ_CONS: i32 = 12;
const SZ_NUMBER: i32 = 8;
const SZ_CHARACTER: i32 = 8;
const SZ_STRING_HDR: u32 = 4;
const SZ_POINTER: i32 = 8;

extern "C" {
    fn strlen(s: *const i8) -> usize;
    #[link_name = "_Z13new_cons_cellv"]
    fn new_cons_cell() -> *mut cons_cell;
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(num: i32) -> *mut c_void;
    #[link_name = "_Z18new_lisp_charactert"]
    fn new_lisp_character(ch: u16) -> *mut c_void;
    #[link_name = "_Z15new_lisp_stringl"]
    fn new_lisp_string(length: i32) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(p: *mut c_void) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(p: *mut c_void) -> *mut i8;
    #[link_name = "_Z16lcharacter_valuePv"]
    fn lcharacter_value(p: *mut c_void) -> u16;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bfile_read_byte(this: *mut bFILE) -> u8;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_longEv"]
    fn bfile_read_long(this: *mut bFILE) -> u32;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, n: u32) -> i32;
    #[link_name = "_ZN5bFILE10write_byteEh"]
    fn bfile_write_byte(this: *mut bFILE, x: u8);
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bfile_write_short(this: *mut bFILE, x: u16);
    #[link_name = "_ZN5bFILE10write_longEm"]
    fn bfile_write_long(this: *mut bFILE, x: u32);
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut bFILE, buf: *const c_void, n: u32) -> i32;
}

// item_type(c) in lisp.hpp: c ? *(ltype*)c : L_CONS_CELL   (ltype = long = i32)
#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

// CAR(x) / CDR(x) in lisp.hpp
#[inline(always)]
unsafe fn cdr(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).cdr
}

#[inline(always)]
unsafe fn car(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).car
}

/// `long block_size(Cell *level)`  // lcache.c:5  (return size needed to recreate this block)
#[export_name = "_Z10block_sizePv"]
pub unsafe extern "C" fn block_size(level: *mut c_void) -> i32 {
    let ret: i32;
    if level.is_null() {
        ret = 0; // NULL pointers don't need to be stored
    } else {
        let ty = item_type(level);
        if ty == L_CONS_CELL {
            let mut t: i32 = 0;
            let mut b = level;
            while !b.is_null() && item_type(b) == L_CONS_CELL {
                t = t.wrapping_add(SZ_CONS);
                b = cdr(b);
            }
            if !b.is_null() {
                t = t.wrapping_add(block_size(b));
            }
            b = level;
            while !b.is_null() && item_type(b) == L_CONS_CELL {
                t = t.wrapping_add(block_size(car(b)));
                b = cdr(b);
            }
            ret = t;
        } else if ty == L_NUMBER {
            ret = SZ_NUMBER;
        } else if ty == L_CHARACTER {
            ret = SZ_CHARACTER;
        } else if ty == L_STRING {
            let mut r = SZ_STRING_HDR.wrapping_add((strlen(lstring_value(level)) as u32).wrapping_add(1)) as i32;
            if r < 8 {
                r = 8;
            }
            ret = r;
        } else if ty == L_POINTER {
            ret = SZ_POINTER;
        } else {
            ret = 0;
        }
    }
    ret
}

/// `void write_level(bFILE *fp, Cell *level)`  // lcache.c:50
#[export_name = "_Z11write_levelP5bFILEPv"]
pub unsafe extern "C" fn write_level(fp: *mut bFILE, level: *mut c_void) {
    let ty = item_type(level);
    bfile_write_byte(fp, ty as u8);

    match ty {
        L_NUMBER => {
            bfile_write_long(fp, lnumber_value(level) as u32);
        }
        L_CHARACTER => {
            bfile_write_short(fp, lcharacter_value(level));
        }
        L_STRING => {
            let l = (strlen(lstring_value(level)) as u32).wrapping_add(1);
            bfile_write_long(fp, l);
            bfile_write(fp, lstring_value(level) as *const c_void, l);
        }
        L_SYMBOL => {
            bfile_write_long(fp, level as usize as u32);
        }
        L_CONS_CELL => {
            if level.is_null() {
                bfile_write_long(fp, 0);
            } else {
                let mut t: i32 = 0;
                let mut b = level;
                while !b.is_null() && item_type(b) == L_CONS_CELL {
                    t += 1;
                    b = cdr(b);
                }
                if !b.is_null() {
                    bfile_write_long(fp, (-t) as u32); // negative number means dotted list
                    write_level(fp, b); // save end of dotted list
                } else {
                    bfile_write_long(fp, t as u32);
                }

                b = level;
                while !b.is_null() && item_type(b) == L_CONS_CELL {
                    write_level(fp, car(b));
                    b = cdr(b);
                }
            }
        }
        _ => {}
    }
}

/// `Cell *load_block(bFILE *fp)`  // lcache.c:99
#[export_name = "_Z10load_blockP5bFILE"]
pub unsafe extern "C" fn load_block(fp: *mut bFILE) -> *mut c_void {
    let ty = bfile_read_byte(fp) as i32;
    match ty {
        L_NUMBER => {
            return new_lisp_number(bfile_read_long(fp) as i32);
        }
        L_CHARACTER => {
            return new_lisp_character(bfile_read_short(fp));
        }
        L_STRING => {
            let l = bfile_read_long(fp) as i32;
            let s = new_lisp_string(l);
            bfile_read(fp, lstring_value(s) as *mut c_void, l as u32);
            return s;
        }
        L_SYMBOL => {
            return bfile_read_long(fp) as usize as *mut c_void;
        }
        L_CONS_CELL => {
            let t = bfile_read_long(fp) as i32;
            if t == 0 {
                return core::ptr::null_mut();
            }
            let mut x = t.wrapping_abs();
            let mut first: *mut cons_cell = core::ptr::null_mut();
            let mut last: *mut cons_cell = core::ptr::null_mut();
            while x != 0 {
                let c = new_cons_cell();
                if !first.is_null() {
                    (*last).cdr = c as *mut c_void;
                } else {
                    first = c;
                }
                last = c;
                x = x.wrapping_sub(1);
            }
            if t < 0 {
                (*last).cdr = load_block(fp);
            } else {
                (*last).cdr = core::ptr::null_mut();
            }

            let n = t.wrapping_abs();
            let mut i: i32 = 0;
            last = first;
            while i < n {
                (*last).car = load_block(fp);
                last = (*last).cdr as *mut cons_cell;
                i += 1;
            }
            return first as *mut c_void;
        }
        _ => {}
    }
    core::ptr::null_mut()
}
