//! lisp_gc.c -- literal port (copy/free collector for the Lisp spaces; objects move).
//! Globals keep their C++ names (lisp_gc.c:19-24, lisp_gc.hpp): l_user_stack and l_ptr_stack are
//! grow_stack; reg_ptr_list/total/size. Constructors of the two stacks run from shim/lisp_gc.cc
//! through abuse_lisp_gc_init_stacks (they were C++ static initialisers).
//! lisp_gc.hpp `class p_ref` is `PRef`: its constructor pushes &ref, its destructor pops one entry.
use crate::types::cons_cell::cons_cell;
use crate::types::grow_stack::grow_stack;
use crate::types::lisp_objects::*;
use crate::types::lisp_symbol::lisp_symbol;
use core::ffi::c_void;
use core::ptr::null_mut;

const L_BAD_CELL: i32 = 0;
const L_CONS_CELL: i32 = 1;
const L_NUMBER: i32 = 2;
const L_SYS_FUNCTION: i32 = 4;
const L_USER_FUNCTION: i32 = 5;
const L_STRING: i32 = 6;
const L_CHARACTER: i32 = 7;
const L_C_FUNCTION: i32 = 8;
const L_C_BOOL: i32 = 9;
const L_L_FUNCTION: i32 = 10;
const L_POINTER: i32 = 11;
const L_OBJECT_VAR: i32 = 12;
const L_1D_ARRAY: i32 = 13;
const L_FIXED_POINT: i32 = 14;
const L_COLLECTED_OBJECT: i32 = 15;

const GC_SPACE: usize = 3;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what_for: *const u8) -> *mut c_void;
    fn memset(s: *mut c_void, c: i32, n: usize) -> *mut c_void;
    fn fprintf(f: *mut c_void, fmt: *const u8, ...) -> i32;
    static stderr: *mut c_void;
    fn exit(code: i32) -> !;
    // lisp.c (variadic: shim/lisp.cc defines it, the interactive loop is in ports/lisp.rs)
    fn lbreak(fmt: *const u8, ...);

    // lisp.c globals and constructors
    static mut current_space: i32;
    static mut space: [*mut u8; 4];
    static mut free_space: [*mut u8; 4];
    static mut space_size: [i32; 4];
    static mut lsym_root: *mut lisp_symbol;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(l: *mut c_void) -> *mut u8;
    #[link_name = "_Z16lcharacter_valuePv"]
    fn lcharacter_value(c: *mut c_void) -> u16;
    #[link_name = "_Z14lpointer_valuePv"]
    fn lpointer_value(l: *mut c_void) -> *mut c_void;
    #[link_name = "_Z18lfixed_point_valuePv"]
    fn lfixed_point_value(c: *mut c_void) -> i32;
    #[link_name = "_Z13new_cons_cellv"]
    fn new_cons_cell() -> *mut cons_cell;
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(num: i32) -> *mut c_void;
    #[link_name = "_Z15new_lisp_stringPc"]
    fn new_lisp_string(s: *const u8) -> *mut c_void;
    #[link_name = "_Z18new_lisp_charactert"]
    fn new_lisp_character(ch: u16) -> *mut c_void;
    #[link_name = "_Z21new_lisp_sys_functioniii"]
    fn new_lisp_sys_function(min: i32, max: i32, fun: i32) -> *mut c_void;
    #[link_name = "_Z19new_lisp_c_functioniii"]
    fn new_lisp_c_function(min: i32, max: i32, fun: i32) -> *mut c_void;
    #[link_name = "_Z15new_lisp_c_booliii"]
    fn new_lisp_c_bool(min: i32, max: i32, fun: i32) -> *mut c_void;
    #[link_name = "_Z22new_user_lisp_functioniii"]
    fn new_user_lisp_function(min: i32, max: i32, fun: i32) -> *mut c_void;
    #[link_name = "_Z22new_lisp_user_functionll"]
    fn new_lisp_user_function(alist: i32, blist: i32) -> *mut c_void;
    #[link_name = "_Z16new_lisp_pointerPv"]
    fn new_lisp_pointer(addr: *mut c_void) -> *mut c_void;
    #[link_name = "_Z17new_lisp_1d_arraytPv"]
    fn new_lisp_1d_array(size: u16, rest: *mut c_void) -> *mut c_void;
    #[link_name = "_Z20new_lisp_fixed_pointl"]
    fn new_lisp_fixed_point(x: i32) -> *mut c_void;
    #[link_name = "_Z19new_lisp_object_vars"]
    fn new_lisp_object_var(number: i16) -> *mut c_void;
}

// lisp_gc.c:19-24
#[no_mangle]
pub static mut l_user_stack: grow_stack = grow_stack { sdata: null_mut(), son: 0 };
#[no_mangle]
pub static mut l_ptr_stack: grow_stack = grow_stack { sdata: null_mut(), son: 0 };
#[no_mangle]
pub static mut reg_ptr_total: i32 = 0;
#[no_mangle]
pub static mut reg_ptr_list_size: i32 = 0;
#[no_mangle]
pub static mut reg_ptr_list: *mut *mut *mut c_void = null_mut();

// lisp_gc.c:111-114 (file-scope statics)
static mut cstart: usize = 0;
static mut cend: usize = 0;
static mut collected_start: usize = 0;
static mut collected_end: usize = 0;

/// grow_stack(int max_size) constructors (stack.hpp) for the two GC stacks: same sizes as the C++.
#[export_name = "abuse_lisp_gc_init_stacks"]
pub unsafe extern "C" fn abuse_lisp_gc_init_stacks() {
    (*(&raw mut l_user_stack)).sdata = jmalloc(600, b"pointer stack\0".as_ptr()) as *mut *mut c_void;
    (*(&raw mut l_user_stack)).son = 0;
    (*(&raw mut l_ptr_stack)).sdata = jmalloc(6000, b"pointer stack\0".as_ptr()) as *mut *mut c_void;
    (*(&raw mut l_ptr_stack)).son = 0;
}

// stack.hpp grow_stack::push / pop on the two stacks.
#[inline(always)]
pub unsafe fn stack_push(s: *mut grow_stack, data: *mut c_void) {
    *(*s).sdata.add((*s).son as usize) = data;
    (*s).son = (*s).son.wrapping_add(1);
}

#[inline(always)]
pub unsafe fn stack_pop(s: *mut grow_stack, total: i32) -> *mut c_void {
    if total > (*s).son {
        lbreak(b"stack underflow\n\0".as_ptr());
        exit(0);
    }
    (*s).son = (*s).son.wrapping_sub(total);
    *(*s).sdata.add((*s).son as usize)
}

/// `l_user_stack.push(x)`
#[inline(always)]
pub unsafe fn user_push(x: *mut c_void) {
    stack_push(&raw mut l_user_stack, x);
}

/// `l_user_stack.pop(1)`
#[inline(always)]
pub unsafe fn user_pop() -> *mut c_void {
    stack_pop(&raw mut l_user_stack, 1)
}

/// `l_ptr_stack.push(&ref)`
#[inline(always)]
pub unsafe fn ptr_push(r: *mut *mut c_void) {
    stack_push(&raw mut l_ptr_stack, r as *mut c_void);
}

/// `l_ptr_stack.pop(1)` (the body of ~p_ref)
#[inline(always)]
pub unsafe fn ptr_pop1() {
    stack_pop(&raw mut l_ptr_stack, 1);
}

/// lisp_gc.hpp `class p_ref`: a GC root for one local. Scope exit (including early return)
/// runs Drop, exactly where the C++ destructor runs.
pub struct PRef;

impl PRef {
    #[inline(always)]
    pub unsafe fn new(r: *mut *mut c_void) -> PRef {
        ptr_push(r);
        PRef
    }
}

impl Drop for PRef {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { ptr_pop1() }
    }
}

#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() {
        L_CONS_CELL
    } else {
        *(c as *const i32)
    }
}

#[inline(always)]
unsafe fn cdr_of(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).cdr
}

/// lisp_gc.c:116-120 (static)
unsafe fn collect_array(x: *mut c_void) -> *mut c_void {
    let s = (*(x as *mut lisp_1d_array)).size as i32;
    let a = new_lisp_1d_array(s as u16, null_mut());
    let src = (x as *mut lisp_1d_array).add(1) as *mut *mut c_void;
    let dst = (a as *mut lisp_1d_array).add(1) as *mut *mut c_void;
    for i in 0..s {
        *dst.add(i as usize) = collect_object(*src.add(i as usize));
    }
    a
}

/// lisp_gc.c:129-150 (inline, file-local)
unsafe fn collect_cons_cell(mut x: *mut c_void) -> *mut c_void {
    let mut last: *mut cons_cell = null_mut();
    let mut first: *mut cons_cell = null_mut();
    if x.is_null() {
        return x;
    }
    while !x.is_null() && item_type(x) == L_CONS_CELL {
        let p = new_cons_cell();
        let old_car = (*(x as *mut cons_cell)).car;
        let old_cdr = (*(x as *mut cons_cell)).cdr;
        let old_x = x;
        x = cdr_of(x);
        (*(old_x as *mut lisp_collected_object)).ty = L_COLLECTED_OBJECT;
        (*(old_x as *mut lisp_collected_object)).new_reference = p as *mut c_void;

        (*p).car = collect_object(old_car);
        (*p).cdr = collect_object(old_cdr);

        if !last.is_null() {
            (*last).cdr = p as *mut c_void;
        } else {
            first = p;
        }
        last = p;
    }
    if !x.is_null() {
        (*last).cdr = collect_object(x);
    }
    first as *mut c_void // we already set the collection pointers
}

/// lisp_gc.c:152-224 (static)
unsafe fn collect_object(x: *mut c_void) -> *mut c_void {
    let mut ret = x;
    let xa = x as usize;

    if xa >= cstart && xa < cend {
        match item_type(x) {
            L_BAD_CELL => {
                lbreak(b"error : GC corrupted cell\n\0".as_ptr());
            }
            L_NUMBER => {
                ret = new_lisp_number((*(x as *mut lisp_number)).num);
            }
            L_SYS_FUNCTION => {
                let f = x as *mut lisp_sys_function;
                ret = new_lisp_sys_function((*f).min_args as i32, (*f).max_args as i32, (*f).fun_number as i32);
            }
            L_USER_FUNCTION => {
                let f = x as *mut lisp_user_function;
                ret = new_lisp_user_function((*f).alist, (*f).blist);
            }
            L_STRING => {
                ret = new_lisp_string(lstring_value(x));
            }
            L_CHARACTER => {
                ret = new_lisp_character(lcharacter_value(x));
            }
            L_C_FUNCTION => {
                let f = x as *mut lisp_sys_function;
                ret = new_lisp_c_function((*f).min_args as i32, (*f).max_args as i32, (*f).fun_number as i32);
            }
            L_C_BOOL => {
                let f = x as *mut lisp_sys_function;
                ret = new_lisp_c_bool((*f).min_args as i32, (*f).max_args as i32, (*f).fun_number as i32);
            }
            L_L_FUNCTION => {
                let f = x as *mut lisp_sys_function;
                ret = new_user_lisp_function((*f).min_args as i32, (*f).max_args as i32, (*f).fun_number as i32);
            }
            L_POINTER => {
                ret = new_lisp_pointer(lpointer_value(x));
            }
            L_1D_ARRAY => {
                ret = collect_array(x);
            }
            L_FIXED_POINT => {
                ret = new_lisp_fixed_point(lfixed_point_value(x));
            }
            L_CONS_CELL => {
                ret = collect_cons_cell(x);
            }
            L_OBJECT_VAR => {
                ret = new_lisp_object_var((*(x as *mut lisp_object_var)).number as i16);
            }
            L_COLLECTED_OBJECT => {
                ret = (*(x as *mut lisp_collected_object)).new_reference;
            }
            _ => {
                lbreak(b"shouldn't happen. collecting bad object\n\0".as_ptr());
            }
        }
        (*(x as *mut lisp_collected_object)).ty = L_COLLECTED_OBJECT;
        (*(x as *mut lisp_collected_object)).new_reference = ret;
    } else if xa < collected_start || xa >= collected_end {
        if item_type(x) == L_CONS_CELL {
            // still need to remap cons_cells outside of space
            let mut x = x;
            while !x.is_null() && item_type(x) == L_CONS_CELL {
                (*(x as *mut cons_cell)).car = collect_object((*(x as *mut cons_cell)).car);
                x = cdr_of(x);
            }
            if !x.is_null() {
                // literal: lisp_gc.c writes ->cdr of the first non-cons tail (preserved)
                (*(x as *mut cons_cell)).cdr = collect_object((*(x as *mut cons_cell)).cdr);
            }
        }
    }

    ret
}

/// lisp_gc.c:226-236 (static)
unsafe fn collect_symbols(root: *mut lisp_symbol) {
    if !root.is_null() {
        (*root).value = collect_object((*root).value);
        (*root).function = collect_object((*root).function);
        (*root).name = collect_object((*root).name);
        collect_symbols((*root).left);
        collect_symbols((*root).right);
    }
}

/// lisp_gc.c:238-258 (static)
unsafe fn collect_stacks() {
    let mut t = (*(&raw mut l_user_stack)).son;
    let mut d = (*(&raw mut l_user_stack)).sdata;
    let mut i = 0;
    while i < t {
        *d.add(i as usize) = collect_object(*d.add(i as usize));
        i += 1;
    }

    t = (*(&raw mut l_ptr_stack)).son;
    let d2 = (*(&raw mut l_ptr_stack)).sdata as *mut *mut *mut c_void;
    i = 0;
    while i < t {
        let ptr = *d2.add(i as usize);
        *ptr = collect_object(*ptr);
        i += 1;
    }

    let d3 = reg_ptr_list;
    t = 0;
    while t < reg_ptr_total {
        let ptr = *d3.add(t as usize);
        *ptr = collect_object(*ptr);
        t += 1;
    }
}

/// `void register_pointer(void *&addr)`  (lisp_gc.c:50)
#[export_name = "_Z16register_pointerPPv"]
pub unsafe extern "C" fn register_pointer(addr: *mut *mut c_void) {
    if reg_ptr_total >= reg_ptr_list_size {
        reg_ptr_list_size = reg_ptr_list_size.wrapping_add(0x100);
        reg_ptr_list = jrealloc(
            reg_ptr_list as *mut c_void,
            (core::mem::size_of::<*mut c_void>() as i32).wrapping_mul(reg_ptr_list_size),
            b"registered ptr list\0".as_ptr(),
        ) as *mut *mut *mut c_void;
    }
    *reg_ptr_list.add(reg_ptr_total as usize) = addr;
    reg_ptr_total = reg_ptr_total.wrapping_add(1);
}

/// `void unregister_pointer(void *&addr)`  (lisp_gc.c:64)
#[export_name = "_Z18unregister_pointerPPv"]
pub unsafe extern "C" fn unregister_pointer(addr: *mut *mut c_void) {
    let mut i = 0;
    while i < reg_ptr_total {
        if *reg_ptr_list.add(i as usize) == addr {
            reg_ptr_total -= 1;
            let mut j = i;
            while j < reg_ptr_total {
                *reg_ptr_list.add(j as usize) = *reg_ptr_list.add(j as usize + 1);
                j += 1;
            }
            return;
        }
        i += 1;
    }
    fprintf(stderr, b"Unable to locate ptr to unregister\0".as_ptr());
}

/// `void collect_space(int which_space)`  (lisp_gc.c:264)
#[export_name = "_Z13collect_spacei"]
pub unsafe extern "C" fn collect_space(which_space: i32) {
    let w = which_space as usize;
    let old_space = current_space;
    cstart = space[w] as usize;
    cend = free_space[w] as usize;

    space_size[GC_SPACE] = space_size[w];
    let new_space = jmalloc(space_size[GC_SPACE], b"collect lisp space\0".as_ptr()) as *mut u8;
    current_space = GC_SPACE as i32;
    free_space[GC_SPACE] = new_space;
    space[GC_SPACE] = new_space;

    collected_start = new_space as usize;
    collected_end = new_space as usize + space_size[GC_SPACE] as usize;

    collect_symbols(lsym_root);
    collect_stacks();

    memset(space[w] as *mut c_void, 0, space_size[w] as usize); // for debuging clear it out
    jfree(space[w] as *mut c_void);

    space[w] = new_space;
    free_space[w] = new_space.add(free_space[GC_SPACE] as usize - space[GC_SPACE] as usize);
    current_space = old_space;
}
