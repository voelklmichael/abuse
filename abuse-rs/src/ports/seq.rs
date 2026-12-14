//! seq.c -- literal port.  Ctor/dtor are defined in shim/seq.cc and forward here.
use crate::types::sequence::sequence;
use core::ffi::c_void;

const L_CONS_CELL: i32 = 1;
const L_STRING: i32 = 6;
const SPEC_CHARACTER2: i32 = 21;

extern "C" {
    #[link_name = "cash"]
    static mut CASH: u8; // cache_list cash; only its address is used as `this`
    #[link_name = "_Z11list_lengthPv"]
    fn list_length(i: *mut c_void) -> i32;
    #[link_name = "_Z4lcarPv"]
    fn lcar(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_ZN10cache_list10reg_objectEPcPvii"]
    fn reg_object(this: *mut c_void, filename: *mut u8, object: *mut c_void, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3figEi"]
    fn fig(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_ZN10cache_list6loadedEi"]
    fn loaded(this: *mut c_void, id: i32) -> i32;
    #[link_name = "_ZN10cache_list9note_needEi"]
    fn note_need(this: *mut c_void, id: i32);
    #[link_name = "_ZN6figure4sizeEv"]
    fn figure_size(this: *mut c_void) -> i32;
}

#[inline(always)]
unsafe fn cash() -> *mut c_void {
    &raw mut CASH as *mut c_void
}

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL  (ltype = long = i32)
#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

/// `sequence::sequence(char *filename, void *pict_list, void *advance_list)`  // seq.c:27
/// (advance_list is unused, as in the C++)
#[export_name = "_ZN8sequenceC2EPcPvS1_"]
pub unsafe extern "C" fn abuse_sequence_ctor(this: *mut sequence, filename: *mut u8, mut pict_list: *mut c_void, _advance_list: *mut c_void) {
    let s = &mut *this;
    s.total = if item_type(pict_list) == L_STRING { 1 } else { list_length(pict_list) };
    s.seq = jmalloc((s.total as u32).wrapping_mul(4) as i32, b"sequence ptr array\0".as_ptr()) as *mut i32;
    if item_type(pict_list) == L_STRING {
        *s.seq.add(0) = reg_object(cash(), filename, pict_list, SPEC_CHARACTER2, 1);
    } else {
        let mut i: i32 = 0;
        while i < s.total {
            *s.seq.add(i as usize) = reg_object(cash(), filename, lcar(pict_list), SPEC_CHARACTER2, 1);
            pict_list = lcdr(pict_list);
            i += 1;
        }
    }
}

/// `sequence::~sequence()`  // seq.c:48
#[export_name = "_ZN8sequenceD2Ev"]
pub unsafe extern "C" fn abuse_sequence_dtor(this: *mut sequence) {
    jfree((*this).seq as *mut c_void);
}

/// `int sequence::size()`  // seq.c:6
#[export_name = "_ZN8sequence4sizeEv"]
pub unsafe extern "C" fn size(this: *mut sequence) -> i32 {
    let s = &*this;
    let mut t: i32 = 0;
    let mut i: i32 = 0;
    while i < s.total {
        let id = *s.seq.add(i as usize);
        if loaded(cash(), id) != 0 {
            t = t.wrapping_add(figure_size(fig(cash(), id)));
        }
        i += 1;
    }
    t
}

/// `int sequence::cache_in()`  // seq.c:17
#[export_name = "_ZN8sequence8cache_inEv"]
pub unsafe extern "C" fn cache_in(this: *mut sequence) -> i32 {
    let s = &*this;
    let mut i: i32 = 0;
    while i < s.total {
        note_need(cash(), *s.seq.add(i as usize));
        i += 1;
    }
    1
}

#[export_name = "_ZN8sequenceC1EPcPvS1_"]
pub unsafe extern "C" fn sequence_ctor_c1(this: *mut sequence, filename: *mut u8, pict_list: *mut c_void, advance_list: *mut c_void) {
    abuse_sequence_ctor(this, filename, pict_list, advance_list)
}
#[export_name = "_ZN8sequenceD1Ev"]
pub unsafe extern "C" fn sequence_dtor_c1(this: *mut sequence) {
    abuse_sequence_dtor(this)
}
