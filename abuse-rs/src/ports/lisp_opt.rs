//! lisp_opt.c -- literal port.  p_ref RAII guards become explicit push/pop pairs on l_ptr_stack
//! (via shim/lisp_opt.cc), popped at the same scope exits as the C++ destructors.
use crate::ports::lisp_gc::{l_ptr_stack, stack_pop, stack_push};
use crate::types::cons_cell::cons_cell;
use crate::types::lisp_symbol::lisp_symbol;
use core::ffi::c_void;
use core::ptr::null_mut;

const L_CONS_CELL: i32 = 1;

extern "C" {
    #[link_name = "_Z4lcarPv"]
    fn lcar(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z14push_onto_listPvRS_"]
    fn push_onto_list(object: *mut c_void, list: *mut *mut c_void);
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut u8) -> *mut c_void;
}

// lisp_opt.c:9-20 globals (all NULL until l_comp_init)
#[no_mangle] pub static mut true_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut l_undefined: *mut c_void = null_mut();
#[no_mangle] pub static mut list_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut string_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut quote_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut backquote_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut comma_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut do_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut in_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut aref_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut colon_initial_contents: *mut c_void = null_mut();
#[no_mangle] pub static mut colon_initial_element: *mut c_void = null_mut();
#[no_mangle] pub static mut if_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut progn_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut eq_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut zero_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut eq0_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut car_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut cdr_symbol: *mut c_void = null_mut();
#[no_mangle] pub static mut load_warning: *mut c_void = null_mut();
// lisp_opt.c:23
#[no_mangle] pub static mut if_1progn: *mut c_void = null_mut();
#[no_mangle] pub static mut if_2progn: *mut c_void = null_mut();
#[no_mangle] pub static mut if_12progn: *mut c_void = null_mut();
#[no_mangle] pub static mut not_symbol: *mut c_void = null_mut();

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL
#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

// lisp.hpp: CAR(x) / CDR(x) macros
#[inline(always)]
unsafe fn cons_car(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).car
}

#[inline(always)]
unsafe fn push_ref(r: *mut *mut c_void) {
    stack_push(&raw mut l_ptr_stack, r as *mut c_void);
}

#[inline(always)]
unsafe fn pop_ref() {
    stack_pop(&raw mut l_ptr_stack, 1);
}

/// `void *comp_optimize(void *list)`  // lisp_opt.c:24
#[export_name = "_Z13comp_optimizePv"]
pub unsafe extern "C" fn comp_optimize(mut list: *mut c_void) -> *mut c_void {
    let mut return_val = list;
    push_ref(&raw mut list); // p_ref r1(list)
    if !list.is_null() {
        if cons_car(list) == if_symbol {
            let mut eval1 = lcar(lcdr(lcdr(list)));
            push_ref(&raw mut eval1); // p_ref r2(eval1)
            let mut eval2 = lcar(lcdr(lcdr(lcdr(list))));
            push_ref(&raw mut eval2); // p_ref r3(eval2)

            let mut ret: *mut c_void = null_mut();
            push_ref(&raw mut ret); // p_ref r1(ret) (shadowing)

            // NOTE: lcar(list) is the `if` symbol here, so the two `eq` branches below are dead in the C++.
            if lcar(list) == eq_symbol && (lcar(lcdr(list)) == zero_symbol) {
                // simplify (eq 0 x) -> (eq0 x)
                push_onto_list(lcar(lcdr(lcdr(list))), &raw mut ret);
                push_onto_list(eq0_symbol, &raw mut ret);
                return_val = comp_optimize(ret);
            } else if lcar(list) == eq_symbol && (lcar(lcdr(lcdr(list))) == zero_symbol) {
                // simplify (eq x 0)-> (eq0 x)
                push_onto_list(lcar(lcdr(list)), &raw mut ret);
                push_onto_list(eq0_symbol, &raw mut ret);
                return_val = comp_optimize(ret);
            } else if lcar(lcar(lcdr(list))) == not_symbol {
                // simplify (if (not y) x z) -> (if y z x)
                push_onto_list(lcar(lcdr(lcdr(list))), &raw mut ret);
                push_onto_list(lcar(lcdr(lcdr(lcdr(list)))), &raw mut ret);
                push_onto_list(lcar(lcdr(lcar(lcdr(list)))), &raw mut ret);
                push_onto_list(if_symbol, &raw mut ret);
                return_val = comp_optimize(ret);
            } else if lcar(eval1) == progn_symbol && (eval2.is_null() || item_type(eval2) != L_CONS_CELL) {
                push_onto_list(eval2, &raw mut ret);
                push_onto_list(lcdr(eval1), &raw mut ret);
                push_onto_list(lcar(lcdr(list)), &raw mut ret);
                push_onto_list(if_1progn, &raw mut ret);
                return_val = comp_optimize(ret);
            } else if lcar(eval1) == progn_symbol && lcar(eval2) == progn_symbol {
                push_onto_list(lcdr(eval2), &raw mut ret);
                push_onto_list(lcdr(eval1), &raw mut ret);
                push_onto_list(lcar(lcdr(list)), &raw mut ret);
                push_onto_list(if_12progn, &raw mut ret);
                return_val = comp_optimize(ret);
            } else if lcar(eval2) == progn_symbol {
                push_onto_list(lcdr(eval2), &raw mut ret);
                push_onto_list(eval1, &raw mut ret);
                push_onto_list(lcar(lcdr(list)), &raw mut ret);
                push_onto_list(if_2progn, &raw mut ret);
                return_val = comp_optimize(ret);
            }

            pop_ref(); // ret
            pop_ref(); // eval2
            pop_ref(); // eval1
        }
    }
    pop_ref(); // list
    return_val
}

/// `void l_comp_init()`  // lisp_opt.c:105
#[export_name = "_Z11l_comp_initv"]
pub unsafe extern "C" fn l_comp_init() {
    l_undefined = make_find_symbol(b":UNDEFINED\0".as_ptr() as *mut u8); // this needs to be defined first
    (*(l_undefined as *mut lisp_symbol)).function = null_mut(); // collection problems result if we don't do this
    (*(l_undefined as *mut lisp_symbol)).value = null_mut();

    true_symbol = make_find_symbol(b"T\0".as_ptr() as *mut u8);

    list_symbol = make_find_symbol(b"list\0".as_ptr() as *mut u8);
    string_symbol = make_find_symbol(b"string\0".as_ptr() as *mut u8);
    quote_symbol = make_find_symbol(b"quote\0".as_ptr() as *mut u8);
    backquote_symbol = make_find_symbol(b"backquote\0".as_ptr() as *mut u8);
    comma_symbol = make_find_symbol(b"comma\0".as_ptr() as *mut u8);
    in_symbol = make_find_symbol(b"in\0".as_ptr() as *mut u8);
    do_symbol = make_find_symbol(b"do\0".as_ptr() as *mut u8);
    aref_symbol = make_find_symbol(b"aref\0".as_ptr() as *mut u8);
    colon_initial_contents = make_find_symbol(b":initial-contents\0".as_ptr() as *mut u8);
    colon_initial_element = make_find_symbol(b":initial-element\0".as_ptr() as *mut u8);

    if_1progn = make_find_symbol(b"if-1progn\0".as_ptr() as *mut u8);
    if_2progn = make_find_symbol(b"if-2progn\0".as_ptr() as *mut u8);
    if_12progn = make_find_symbol(b"if-12progn\0".as_ptr() as *mut u8);
    if_symbol = make_find_symbol(b"if\0".as_ptr() as *mut u8);
    progn_symbol = make_find_symbol(b"progn\0".as_ptr() as *mut u8);
    not_symbol = make_find_symbol(b"not\0".as_ptr() as *mut u8);
    eq_symbol = make_find_symbol(b"eq\0".as_ptr() as *mut u8);
    zero_symbol = make_find_symbol(b"0\0".as_ptr() as *mut u8);
    eq0_symbol = make_find_symbol(b"eq0\0".as_ptr() as *mut u8);
    car_symbol = make_find_symbol(b"car\0".as_ptr() as *mut u8);
    cdr_symbol = make_find_symbol(b"cdr\0".as_ptr() as *mut u8);
    load_warning = make_find_symbol(b"load_warning\0".as_ptr() as *mut u8);
}
