//! seq.c -- literal port.  Ctor/dtor are defined in shim/seq.cc and forward here.
use crate::types::sequence::sequence;
use core::ffi::c_void;

const L_CONS_CELL: i32 = 1;
const L_STRING: i32 = 6;
const SPEC_CHARACTER2: i32 = 21;

use crate::ports::jmalloc::jfree;
use crate::ports::jmalloc::jmalloc;
use crate::ports::lisp::lcdr;
use crate::ports::lisp::list_length;
use crate::ports::lisp::lcar;
use crate::ports::items::abuse_figure_size as figure_size;
use crate::ports::cache::cache_list_note_need as note_need;
use crate::ports::cache::cache_list_loaded as loaded;
use crate::ports::cache::cache_list_fig as fig;
use crate::ports::cache::cache_list_reg_object as reg_object;
extern "C" {
    #[link_name = "cash"]
    static mut CASH: u8; // cache_list cash; only its address is used as `this`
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
pub unsafe extern "C" fn abuse_sequence_ctor(this: *mut sequence, filename: *mut u8, mut pict_list: *mut c_void, _advance_list: *mut c_void) {
    let s = &mut *this;
    s.total = if item_type(pict_list) == L_STRING { 1 } else { list_length(pict_list) };
    s.seq = jmalloc((s.total as u32).wrapping_mul(4) as i32, b"sequence ptr array\0".as_ptr()) as *mut i32;
    if item_type(pict_list) == L_STRING {
        *s.seq.add(0) = reg_object((cash()) as _, (filename) as _, pict_list, SPEC_CHARACTER2, 1);
    } else {
        let mut i: i32 = 0;
        while i < s.total {
            *s.seq.add(i as usize) = reg_object((cash()) as _, (filename) as _, lcar(pict_list), SPEC_CHARACTER2, 1);
            pict_list = lcdr(pict_list);
            i += 1;
        }
    }
}

/// `sequence::~sequence()`  // seq.c:48
pub unsafe extern "C" fn abuse_sequence_dtor(this: *mut sequence) {
    jfree((*this).seq as *mut c_void);
}

/// `int sequence::size()`  // seq.c:6
pub unsafe extern "C" fn size(this: *mut sequence) -> i32 {
    let s = &*this;
    let mut t: i32 = 0;
    let mut i: i32 = 0;
    while i < s.total {
        let id = *s.seq.add(i as usize);
        if loaded((cash()) as _, id) != 0 {
            t = t.wrapping_add(figure_size((fig((cash()) as _, id)) as _));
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
        note_need((cash()) as _, *s.seq.add(i as usize));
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
