//! lisp.c -- literal port of the Lisp core: reader, printer, eval/apply, spaces, symbol table.
//! Objects live in raw spaces (PERM/TMP/USER/GC, see lisp_gc.rs) and move on collection.
//! Every C++ `p_ref` local is a `PRef` guard at the same scope (lisp_gc.hpp), so early returns
//! pop exactly where the destructor ran. lisp.c has TYPE_CHECKING defined (lisp.c:1) and no
//! L_PROFILE / NO_LIBS / WORD_ALLIGN.
//! Evaluation order: C++ (-fstrong-eval-order) evaluates the right operand of `a->f = call()`
//! before `a`, so the port computes the call first and reads `a` afterwards.
use crate::ports::lisp_gc::{collect_space, l_ptr_stack, l_user_stack, user_pop, user_push, PRef};
use crate::types::cons_cell::cons_cell;
use crate::types::lisp_objects::*;
use crate::types::lisp_symbol::lisp_symbol;
use core::ffi::c_void;
use core::ptr::null_mut;
use crate::ports::specs::{abuse_bfile_open_failure, abuse_bfile_file_size, abuse_bfile_delete, abuse_jfile_new};

// lisp.hpp: enum { L_BAD_CELL, L_CONS_CELL, L_NUMBER, L_SYMBOL, L_SYS_FUNCTION, L_USER_FUNCTION,
//                  L_STRING, L_CHARACTER, L_C_FUNCTION, L_C_BOOL, L_L_FUNCTION, L_POINTER,
//                  L_OBJECT_VAR, L_1D_ARRAY, L_FIXED_POINT, L_COLLECTED_OBJECT }
const L_BAD_CELL: i32 = 0;
const L_CONS_CELL: i32 = 1;
const L_NUMBER: i32 = 2;
const L_SYMBOL: i32 = 3;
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

// lisp.hpp: enum { PERM_SPACE, TMP_SPACE, USER_SPACE, GC_SPACE }
const PERM_SPACE: i32 = 0;
const TMP_SPACE: i32 = 1;
const USER_SPACE: i32 = 2;
const GC_SPACE: i32 = 3;

const FIXED_TRIG_SIZE: i32 = 360;
const TBS: i32 = 1662;
const MAX_LISP_TOKEN_LEN: usize = 200;
const TOTAL_SYS_FUNCS: i32 = 99;

extern "C" {
    // dprint.c / jmalloc / libc
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(format: *const u8, ...);
    #[link_name = "_Z5dgetsPci"]
    fn dgets(buf: *mut u8, size: i32);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what_for: *const u8) -> *mut c_void;
    fn lbreak(format: *const u8, ...);
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn memset(s: *mut c_void, c: i32, n: usize) -> *mut c_void;
    fn strcmp(a: *const u8, b: *const u8) -> i32;
    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;
    fn strlen(s: *const u8) -> usize;
    fn strstr(h: *const u8, n: *const u8) -> *mut u8;
    fn sprintf(s: *mut u8, fmt: *const u8, ...) -> i32;
    fn sscanf(s: *const u8, fmt: *const u8, ...) -> i32;
    fn vsprintf(s: *mut u8, fmt: *const u8, ap: *mut c_void) -> i32;
    fn toupper(c: i32) -> i32;
    fn printf(fmt: *const u8, ...) -> i32;
    fn fprintf(f: *mut c_void, fmt: *const u8, ...) -> i32;
    static stderr: *mut c_void;
    fn exit(code: i32) -> !;

    // tables and objects defined elsewhere (trig.c, cache.c, crc.c, status.c, lisp_opt.c)
    static mut sin_table: [i32; 360];
    static mut atan_table: [u16; 1662];
    #[link_name = "cash"]
    static mut CASH: u8;
    #[link_name = "crc_man"]
    static mut CRC_MAN: u8;
    static mut stat_man: *mut c_void;
    #[link_name = "_ZN10cache_list14reg_lisp_blockEPv"]
    fn cache_reg_lisp_block(this: *mut c_void, block: *mut c_void) -> i32;
    #[link_name = "_ZN10cache_list6lblockEi"]
    fn cache_lblock(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_ZN11crc_manager14get_filenumberEPc"]
    fn crc_get_filenumber(this: *mut c_void, name: *mut u8) -> i32;
    #[link_name = "_ZN5bFILE10write_byteEh"]
    fn bfile_write_byte(this: *mut c_void, x: u8);
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut c_void, buf: *mut c_void, n: u32) -> i32;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut c_void, buf: *mut c_void, n: u32) -> i32;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *const u8, mode: *const u8) -> *mut c_void;

    // lisp_opt.c (ported) and clisp.c (C++ until stage 2)
    #[link_name = "_Z11l_comp_initv"]
    fn l_comp_init();
    #[link_name = "_Z13comp_optimizePv"]
    fn comp_optimize(list: *mut c_void) -> *mut c_void;
    #[link_name = "_Z10clisp_initv"]
    fn clisp_init();
    #[link_name = "_Z11l_obj_printl"]
    fn l_obj_print(number: i32);
    #[link_name = "_Z9l_obj_getl"]
    fn l_obj_get(number: i32) -> *mut c_void;
    #[link_name = "_Z9l_obj_setlPv"]
    fn l_obj_set(number: i32, arg: *mut c_void);
    #[link_name = "_Z8l_callerlPv"]
    fn l_caller(number: i32, arg: *mut c_void) -> *mut c_void;
    #[link_name = "_Z8c_callerlPv"]
    fn c_caller(number: i32, arg: *mut c_void) -> i32;

    // lisp_opt.rs globals (lisp_opt.c)
    static mut true_symbol: *mut c_void;
    static mut l_undefined: *mut c_void;
    static mut string_symbol: *mut c_void;
    static mut quote_symbol: *mut c_void;
    static mut backquote_symbol: *mut c_void;
    static mut comma_symbol: *mut c_void;
    static mut do_symbol: *mut c_void;
    static mut in_symbol: *mut c_void;
    static mut aref_symbol: *mut c_void;
    static mut colon_initial_contents: *mut c_void;
    static mut colon_initial_element: *mut c_void;
    static mut car_symbol: *mut c_void;
    static mut cdr_symbol: *mut c_void;
    static mut load_warning: *mut c_void;
}

// lisp.c:30-42 globals
#[no_mangle]
pub static mut current_print_file: *mut c_void = null_mut();
#[no_mangle]
pub static mut lsym_root: *mut lisp_symbol = null_mut();
#[no_mangle]
pub static mut ltotal_syms: i32 = 0;
#[no_mangle]
pub static mut space: [*mut u8; 4] = [null_mut(); 4];
#[no_mangle]
pub static mut free_space: [*mut u8; 4] = [null_mut(); 4];
#[no_mangle]
pub static mut space_size: [i32; 4] = [0; 4];
#[no_mangle]
pub static mut print_level: i32 = 0;
#[no_mangle]
pub static mut trace_level: i32 = 0;
#[no_mangle]
pub static mut trace_print_level: i32 = 1000;
#[no_mangle]
pub static mut total_user_functions: i32 = 0;
#[no_mangle]
pub static mut current_space: i32 = 0;
#[no_mangle]
pub static mut break_level: i32 = 0;
// lisp.c:123 `char n[MAX_LISP_TOKEN_LEN];` (token buffer; the symbol is called `n`)
#[export_name = "n"]
pub static mut LISP_TOKEN: [u8; MAX_LISP_TOKEN_LEN] = [0; MAX_LISP_TOKEN_LEN];

#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() {
        L_CONS_CELL
    } else {
        *(c as *const i32)
    }
}

// C `item_type(eval(form))`: the C macro (lisp.hpp) names its argument twice, so the form is
// evaluated again whenever the first result is not NULL. Kept on purpose (C++ bug, see report).
unsafe fn item_type_of_eval(form: *mut c_void) -> i32 {
    let first = eval(form);
    if first.is_null() {
        L_CONS_CELL
    } else {
        *(eval(form) as *const i32)
    }
}

#[inline(always)]
unsafe fn CAR(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).car
}

#[inline(always)]
unsafe fn CDR(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).cdr
}

#[inline(always)]
fn tok() -> *mut u8 {
    unsafe { (&raw mut LISP_TOKEN) as *mut u8 }
}

#[inline(always)]
unsafe fn streq(mut s1: *const u8, mut s2: *const u8) -> bool {
    while *s1 != 0 {
        let a = *s1;
        s1 = s1.add(1);
        let b = *s2;
        s2 = s2.add(1);
        if a != b {
            return false;
        }
    }
    *s2 == 0
}

#[inline(always)]
fn sizeof_cell<T>() -> i32 {
    core::mem::size_of::<T>() as i32
}

/// `lisp.c:56` l1print
#[export_name = "_Z7l1printPv"]
pub unsafe extern "C" fn l1print(mut block: *mut c_void) {
    if block.is_null() {
        lprint(block);
    } else if item_type(block) == L_CONS_CELL {
        dprintf(b"(\0".as_ptr());
        while !block.is_null() && item_type(block) == L_CONS_CELL {
            let a = CAR(block);
            if item_type(a) == L_CONS_CELL {
                dprintf(b"[...]\0".as_ptr());
            } else {
                lprint(a);
            }
            block = CDR(block);
        }
        if !block.is_null() {
            dprintf(b" . \0".as_ptr());
            lprint(block);
        }
        dprintf(b")\0".as_ptr());
    } else {
        lprint(block);
    }
}

/// `lisp.c:82` where_print
#[export_name = "_Z11where_printi"]
pub unsafe extern "C" fn where_print(mut max_lev: i32) {
    dprintf(b"Main program\n\0".as_ptr());
    let son = (*(&raw const l_ptr_stack)).son;
    if max_lev == -1 {
        max_lev = son;
    } else if max_lev >= son {
        max_lev = son - 1;
    }
    let mut i = 0;
    while i < max_lev {
        dprintf(b"%d> \0".as_ptr(), i);
        let slot = *(*(&raw const l_ptr_stack)).sdata.add(i as usize) as *mut *mut c_void;
        lprint(*slot);
        i += 1;
    }
}

/// `lisp.c:95`
#[export_name = "_Z17print_trace_stacki"]
pub unsafe extern "C" fn print_trace_stack(max_levels: i32) {
    where_print(max_levels);
}

/// `lisp.c:100-151` lbreak. The variadic entry is shim/lisp.cc, which forwards its va_list here.
#[export_name = "abuse_lisp_lbreak_v"]
pub unsafe extern "C" fn abuse_lisp_lbreak_v(format: *const u8, ap: *mut c_void) {
    break_level += 1;
    let old_file = current_print_file;
    current_print_file = null_mut();
    let mut st = [0u8; 300];
    vsprintf(st.as_mut_ptr(), format, ap);
    dprintf(b"%s\n\0".as_ptr(), st.as_ptr());
    let mut cont = 0;
    loop {
        dprintf(b"type q to quit\n\0".as_ptr());
        dprintf(b"%d. Break> \0".as_ptr(), break_level);
        dgets(st.as_mut_ptr(), 300);
        if strcmp(st.as_ptr(), b"c\0".as_ptr()) == 0
            || strcmp(st.as_ptr(), b"cont\0".as_ptr()) == 0
            || strcmp(st.as_ptr(), b"continue\0".as_ptr()) == 0
        {
            cont = 1;
        } else if strcmp(st.as_ptr(), b"w\0".as_ptr()) == 0 || strcmp(st.as_ptr(), b"where\0".as_ptr()) == 0 {
            where_print(-1);
        } else if strcmp(st.as_ptr(), b"q\0".as_ptr()) == 0 || strcmp(st.as_ptr(), b"quit\0".as_ptr()) == 0 {
            exit(1);
        } else if strcmp(st.as_ptr(), b"e\0".as_ptr()) == 0
            || strcmp(st.as_ptr(), b"env\0".as_ptr()) == 0
            || strcmp(st.as_ptr(), b"environment\0".as_ptr()) == 0
        {
            dprintf(b"Enviorment : \nnot supported right now\n\0".as_ptr());
        } else if strcmp(st.as_ptr(), b"h\0".as_ptr()) == 0
            || strcmp(st.as_ptr(), b"help\0".as_ptr()) == 0
            || strcmp(st.as_ptr(), b"?\0".as_ptr()) == 0
        {
            dprintf(b"CLIVE Debugger\n\0".as_ptr());
            dprintf(
                b" w, where : show calling parents\n e, env   : show enviroment\n c, cont  : continue if possible\n q, quit  : quits the program\n h, help  : this\n\0"
                    .as_ptr(),
            );
        } else {
            let mut s: *mut u8 = st.as_mut_ptr();
            loop {
                let mut prog = compile(&raw mut s);
                let _r1 = PRef::new(&raw mut prog);
                while *s == b' ' || *s == b'\t' || *s == b'\r' || *s == b'\n' {
                    s = s.add(1);
                }
                lprint(eval(prog));
                if *s == 0 {
                    break;
                }
            }
        }
        if cont != 0 {
            break;
        }
    }
    current_print_file = old_file;
    break_level -= 1;
}

/// `lisp.c:153`
#[export_name = "_Z15need_perm_spacePc"]
pub unsafe extern "C" fn need_perm_space(why: *mut u8) {
    if current_space != PERM_SPACE && current_space != GC_SPACE {
        lbreak(b"%s : action requires permanant space\n\0".as_ptr(), why);
        exit(0);
    }
}

/// `lisp.c:162`
#[export_name = "_Z9mark_heapi"]
pub unsafe extern "C" fn mark_heap(heap: i32) -> *mut c_void {
    free_space[heap as usize] as *mut c_void
}

/// `lisp.c:167`
#[export_name = "_Z12restore_heapPvi"]
pub unsafe extern "C" fn restore_heap(val: *mut c_void, heap: i32) {
    free_space[heap as usize] = val as *mut u8;
}

/// `lisp.c:172` (WORD_ALLIGN is not defined: no rounding)
#[export_name = "_Z7lmallocii"]
pub unsafe extern "C" fn lmalloc(size: i32, which_space: i32) -> *mut c_void {
    let w = which_space as usize;
    let used = (free_space[w] as isize).wrapping_sub(space[w] as isize);
    if used.wrapping_add(size as isize) > space_size[w] as isize {
        let mut fart = 1;
        if which_space == PERM_SPACE {
            collect_space(PERM_SPACE);
            let used = (free_space[w] as isize).wrapping_sub(space[w] as isize);
            if used.wrapping_add(size as isize) <= space_size[w] as isize {
                fart = 0;
            }
        } else if which_space == TMP_SPACE {
            collect_space(TMP_SPACE);
            let used = (free_space[w] as isize).wrapping_sub(space[w] as isize);
            if used.wrapping_add(size as isize) <= space_size[w] as isize {
                fart = 0;
            }
        }
        if fart != 0 {
            lbreak(b"lisp : cannot malloc %d bytes in space #%d\n\0".as_ptr(), size, which_space);
            exit(0);
        }
    }
    let ret = free_space[w] as *mut c_void;
    free_space[w] = free_space[w].add(size as usize);
    ret
}

/// `lisp.c:203`
#[export_name = "_Z10eval_blockPv"]
pub unsafe extern "C" fn eval_block(mut list: *mut c_void) -> *mut c_void {
    let _r1 = PRef::new(&raw mut list);
    let mut ret: *mut c_void = null_mut();
    while !list.is_null() {
        ret = eval(CAR(list));
        list = CDR(list);
    }
    ret
}

/// `lisp.c:215`
#[export_name = "_Z17new_lisp_1d_arraytPv"]
pub unsafe extern "C" fn new_lisp_1d_array(size: u16, mut rest: *mut c_void) -> *mut c_void {
    let _r11 = PRef::new(&raw mut rest);
    let mut s: i32 = 8 + (size as i32) * 4; // sizeof(lisp_1d_array) + size*sizeof(void *)
    if s < 8 {
        s = 8;
    }
    let mut p = lmalloc(s, current_space);
    (*(p as *mut lisp_1d_array)).ty = L_1D_ARRAY;
    (*(p as *mut lisp_1d_array)).size = size;
    let mut data = (p as *mut lisp_1d_array).add(1) as *mut *mut c_void;
    memset(data as *mut c_void, 0, size as usize * 4);
    let _r1 = PRef::new(&raw mut p);

    if !rest.is_null() {
        let mut x = eval(CAR(rest));
        if x == colon_initial_contents {
            x = eval(CAR(CDR(rest)));
            data = (p as *mut lisp_1d_array).add(1) as *mut *mut c_void;
            let mut i: i32 = 0;
            while i < size as i32 {
                if x.is_null() {
                    lprint(rest);
                    lbreak(b"(make-array) incorrect list length\n\0".as_ptr());
                    exit(0);
                }
                *data.add(i as usize) = CAR(x);
                i += 1;
                x = CDR(x);
            }
            if !x.is_null() {
                lprint(rest);
                lbreak(b"(make-array) incorrect list length\n\0".as_ptr());
                exit(0);
            }
        } else if x == colon_initial_element {
            x = eval(CAR(CDR(rest)));
            data = (p as *mut lisp_1d_array).add(1) as *mut *mut c_void;
            for i in 0..size as usize {
                *data.add(i) = x;
            }
        } else {
            lprint(x);
            lbreak(b"Bad option argument to make-array\n\0".as_ptr());
            exit(0);
        }
    }

    p
}

/// `lisp.c:264`
#[export_name = "_Z20new_lisp_fixed_pointl"]
pub unsafe extern "C" fn new_lisp_fixed_point(x: i32) -> *mut c_void {
    let p = lmalloc(sizeof_cell::<lisp_fixed_point>(), current_space) as *mut lisp_fixed_point;
    (*p).ty = L_FIXED_POINT;
    (*p).x = x;
    p as *mut c_void
}

/// `lisp.c:273`
#[export_name = "_Z19new_lisp_object_vars"]
pub unsafe extern "C" fn new_lisp_object_var(number: i16) -> *mut c_void {
    let p = lmalloc(sizeof_cell::<lisp_object_var>(), current_space) as *mut lisp_object_var;
    (*p).ty = L_OBJECT_VAR;
    (*p).number = number as i32;
    p as *mut c_void
}

/// `lisp.c:282`
#[export_name = "_Z16new_lisp_pointerPv"]
pub unsafe extern "C" fn new_lisp_pointer(addr: *mut c_void) -> *mut c_void {
    if addr.is_null() {
        return null_mut();
    }
    let p = lmalloc(sizeof_cell::<lisp_pointer>(), current_space) as *mut lisp_pointer;
    (*p).ty = L_POINTER;
    (*p).addr = addr;
    p as *mut c_void
}

/// `lisp.c:291`
#[export_name = "_Z18new_lisp_charactert"]
pub unsafe extern "C" fn new_lisp_character(ch: u16) -> *mut c_void {
    let c = lmalloc(sizeof_cell::<lisp_character>(), current_space) as *mut lisp_character;
    (*c).ty = L_CHARACTER;
    (*c).ch = ch;
    c as *mut c_void
}

/// `lisp.c:299`
#[export_name = "_Z15new_lisp_stringPc"]
pub unsafe extern "C" fn new_lisp_string(string: *mut u8) -> *mut c_void {
    let mut size: i32 = 4 + strlen(string) as i32 + 1; // sizeof(lisp_string) = 4
    if size < 8 {
        size = 8;
    }
    let s = lmalloc(size, current_space) as *mut lisp_string;
    (*s).ty = L_STRING;
    let sloc = (s as *mut u8).add(4);
    strcpy(sloc, string);
    s as *mut c_void
}

/// `lisp.c:311`
#[export_name = "_Z15new_lisp_stringPci"]
pub unsafe extern "C" fn new_lisp_string_len(string: *mut u8, length: i32) -> *mut c_void {
    let mut size: i32 = 4 + length + 1;
    if size < 8 {
        size = 8;
    }
    let s = lmalloc(size, current_space) as *mut lisp_string;
    (*s).ty = L_STRING;
    let sloc = (s as *mut u8).add(4);
    memcpy(sloc as *mut c_void, string as *const c_void, length as usize);
    *sloc.add(length as usize) = 0;
    s as *mut c_void
}

/// `lisp.c:323`
#[export_name = "_Z15new_lisp_stringl"]
pub unsafe extern "C" fn new_lisp_string_size(length: i32) -> *mut c_void {
    let mut size: i32 = 4 + length;
    if size < 8 {
        size = 8;
    }
    let s = lmalloc(size, current_space) as *mut lisp_string;
    (*s).ty = L_STRING;
    let sloc = (s as *mut u8).add(4);
    strcpy(sloc, b"\0".as_ptr());
    s as *mut c_void
}

/// `lisp.c:345` (not NO_LIBS: alist/blist are cache ids)
#[export_name = "_Z22new_lisp_user_functionll"]
pub unsafe extern "C" fn new_lisp_user_function(arg_list: i32, block_list: i32) -> *mut c_void {
    let sp = current_space;
    if current_space != GC_SPACE {
        current_space = PERM_SPACE; // make sure all functions get defined in permanant space
    }
    let lu = lmalloc(sizeof_cell::<lisp_user_function>(), current_space) as *mut lisp_user_function;
    (*lu).ty = L_USER_FUNCTION;
    (*lu).alist = arg_list;
    (*lu).blist = block_list;
    current_space = sp;
    lu as *mut c_void
}

#[inline(always)]
unsafe fn sys_space() -> i32 {
    if current_space == GC_SPACE {
        GC_SPACE
    } else {
        PERM_SPACE
    }
}

#[inline(always)]
unsafe fn new_sys_fun(ty: i32, min_args: i32, max_args: i32, fun_number: i32) -> *mut c_void {
    // sys functions should reside in permanant space
    let ls = lmalloc(sizeof_cell::<lisp_sys_function>(), sys_space()) as *mut lisp_sys_function;
    (*ls).ty = ty;
    (*ls).min_args = min_args as i16;
    (*ls).max_args = max_args as i16;
    (*ls).fun_number = fun_number as i16;
    ls as *mut c_void
}

/// `lisp.c:363`
#[export_name = "_Z21new_lisp_sys_functioniii"]
pub unsafe extern "C" fn new_lisp_sys_function(min_args: i32, max_args: i32, fun_number: i32) -> *mut c_void {
    new_sys_fun(L_SYS_FUNCTION, min_args, max_args, fun_number)
}

/// `lisp.c:375`
#[export_name = "_Z19new_lisp_c_functioniii"]
pub unsafe extern "C" fn new_lisp_c_function(min_args: i32, max_args: i32, fun_number: i32) -> *mut c_void {
    new_sys_fun(L_C_FUNCTION, min_args, max_args, fun_number)
}

/// `lisp.c:387`
#[export_name = "_Z15new_lisp_c_booliii"]
pub unsafe extern "C" fn new_lisp_c_bool(min_args: i32, max_args: i32, fun_number: i32) -> *mut c_void {
    new_sys_fun(L_C_BOOL, min_args, max_args, fun_number)
}

/// `lisp.c:399`
#[export_name = "_Z22new_user_lisp_functioniii"]
pub unsafe extern "C" fn new_user_lisp_function(min_args: i32, max_args: i32, fun_number: i32) -> *mut c_void {
    new_sys_fun(L_L_FUNCTION, min_args, max_args, fun_number)
}

/// `lisp.c:411`
#[export_name = "_Z13new_lisp_nodel"]
pub unsafe extern "C" fn new_lisp_node(num: i32) -> *mut c_void {
    let n = lmalloc(sizeof_cell::<lisp_number>(), current_space) as *mut lisp_number;
    (*n).ty = L_NUMBER;
    (*n).num = num;
    n as *mut c_void
}

/// `lisp.c:419`
#[export_name = "_Z15new_lisp_symbolPc"]
pub unsafe extern "C" fn new_lisp_symbol(name: *mut u8) -> *mut lisp_symbol {
    let s = lmalloc(sizeof_cell::<lisp_symbol>(), current_space) as *mut lisp_symbol;
    (*s).ty = L_SYMBOL;
    (*s).name = new_lisp_string(name);
    (*s).value = l_undefined;
    (*s).function = l_undefined;
    s
}

/// `lisp.c:432`
#[export_name = "_Z15new_lisp_numberl"]
pub unsafe extern "C" fn new_lisp_number(num: i32) -> *mut c_void {
    let s = lmalloc(sizeof_cell::<lisp_number>(), current_space) as *mut lisp_number;
    (*s).ty = L_NUMBER;
    (*s).num = num;
    s as *mut c_void
}

/// `lisp.c:441`
#[export_name = "_Z13new_cons_cellv"]
pub unsafe extern "C" fn new_cons_cell() -> *mut cons_cell {
    let c = lmalloc(sizeof_cell::<cons_cell>(), current_space) as *mut cons_cell;
    (*c).ty = L_CONS_CELL;
    (*c).car = null_mut();
    (*c).cdr = null_mut();
    c
}

/// `lisp.c:451`
#[export_name = "_Z6lerrorPcS_"]
pub unsafe extern "C" fn lerror(mut loc: *mut u8, cause: *mut u8) -> *mut u8 {
    if !loc.is_null() {
        let mut lines = 0;
        while *loc != 0 && lines < 10 {
            if *loc == b'\n' {
                lines += 1;
            }
            dprintf(b"%c\0".as_ptr(), *loc as i32);
            loc = loc.add(1);
        }
        dprintf(b"\nPROGRAM LOCATION : \n\0".as_ptr());
    }
    if !cause.is_null() {
        dprintf(b"ERROR MESSAGE : %s\n\0".as_ptr(), cause);
    }
    lbreak(b"\0".as_ptr());
    exit(0);
}

/// `lisp.c:470`
#[export_name = "_Z3nthiPv"]
pub unsafe extern "C" fn nth(mut num: i32, mut list: *mut c_void) -> *mut c_void {
    if num < 0 {
        lbreak(
            b"NTH: %d is not a nonnegative fixnum and therefore not a valid index\n\0".as_ptr(),
            num,
        );
        exit(1);
    }
    while !list.is_null() && num != 0 {
        list = CDR(list);
        num -= 1;
    }
    if list.is_null() {
        null_mut()
    } else {
        CAR(list)
    }
}

/// `lisp.c:487`
#[export_name = "_Z14lpointer_valuePv"]
pub unsafe extern "C" fn lpointer_value(lpointer: *mut c_void) -> *mut c_void {
    if lpointer.is_null() {
        return null_mut();
    } else if item_type(lpointer) != L_POINTER {
        lprint(lpointer);
        lbreak(b" is not a pointer\n\0".as_ptr());
        exit(0);
    }
    (*(lpointer as *mut lisp_pointer)).addr
}

/// `lisp.c:501`
#[export_name = "_Z13lnumber_valuePv"]
pub unsafe extern "C" fn lnumber_value(lnumber: *mut c_void) -> i32 {
    match item_type(lnumber) {
        L_NUMBER => (*(lnumber as *mut lisp_number)).num,
        L_FIXED_POINT => (*(lnumber as *mut lisp_fixed_point)).x >> 16,
        L_STRING => *lstring_value(lnumber) as i32,
        L_CHARACTER => lcharacter_value(lnumber) as i32,
        _ => {
            lprint(lnumber);
            lbreak(b" is not a number\n\0".as_ptr());
            exit(0);
        }
    }
}

/// `lisp.c:523`
#[export_name = "_Z13lstring_valuePv"]
pub unsafe extern "C" fn lstring_value(lstring: *mut c_void) -> *mut u8 {
    if item_type(lstring) != L_STRING {
        lprint(lstring);
        lbreak(b" is not a string\n\0".as_ptr());
        exit(0);
    }
    (lstring as *mut u8).add(4)
}

/// `lisp.c:538`
#[export_name = "_Z9lisp_atomPv"]
pub unsafe extern "C" fn lisp_atom(i: *mut c_void) -> *mut c_void {
    if item_type(i) == L_CONS_CELL {
        null_mut()
    } else {
        true_symbol
    }
}

/// `lisp.c:545`
#[export_name = "_Z4lcdrPv"]
pub unsafe extern "C" fn lcdr(c: *mut c_void) -> *mut c_void {
    if c.is_null() {
        null_mut()
    } else if item_type(c) == L_CONS_CELL {
        CDR(c)
    } else {
        null_mut()
    }
}

/// `lisp.c:554`
#[export_name = "_Z4lcarPv"]
pub unsafe extern "C" fn lcar(c: *mut c_void) -> *mut c_void {
    if c.is_null() {
        null_mut()
    } else if item_type(c) == L_CONS_CELL {
        CAR(c)
    } else {
        null_mut()
    }
}

/// `lisp.c:562`
#[export_name = "_Z16lcharacter_valuePv"]
pub unsafe extern "C" fn lcharacter_value(c: *mut c_void) -> u16 {
    if item_type(c) != L_CHARACTER {
        lprint(c);
        lbreak(b"is not a character\n\0".as_ptr());
        exit(0);
    }
    (*(c as *mut lisp_character)).ch
}

/// `lisp.c:575`
#[export_name = "_Z18lfixed_point_valuePv"]
pub unsafe extern "C" fn lfixed_point_value(c: *mut c_void) -> i32 {
    match item_type(c) {
        L_NUMBER => (*(c as *mut lisp_number)).num.wrapping_shl(16),
        L_FIXED_POINT => (*(c as *mut lisp_fixed_point)).x,
        _ => {
            lprint(c);
            lbreak(b" is not a number\n\0".as_ptr());
            exit(0);
        }
    }
}

/// `lisp.c:593`
#[export_name = "_Z7lisp_eqPvS_"]
pub unsafe extern "C" fn lisp_eq(n1: *mut c_void, n2: *mut c_void) -> *mut c_void {
    if n1.is_null() && n2.is_null() {
        return true_symbol;
    } else if (!n1.is_null() && n2.is_null()) || (!n2.is_null() && n1.is_null()) {
        return null_mut();
    }
    let t1 = *(n1 as *const i32);
    let t2 = *(n2 as *const i32);
    if t1 != t2 {
        return null_mut();
    } else if t1 == L_NUMBER {
        if (*(n1 as *mut lisp_number)).num == (*(n2 as *mut lisp_number)).num {
            return true_symbol;
        } else {
            return null_mut();
        }
    } else if t1 == L_CHARACTER {
        if (*(n1 as *mut lisp_character)).ch == (*(n2 as *mut lisp_character)).ch {
            return true_symbol;
        } else {
            return null_mut();
        }
    } else if n1 == n2 {
        return true_symbol;
    } else if t1 == L_POINTER && n1 == n2 {
        return true_symbol;
    }
    null_mut()
}

/// `lisp.c:618`
#[export_name = "_Z18lget_array_elementPvl"]
pub unsafe extern "C" fn lget_array_element(a: *mut c_void, x: i32) -> *mut c_void {
    if item_type(a) != L_1D_ARRAY {
        lprint(a);
        lbreak(b"is not an array\n\0".as_ptr());
        exit(0);
    }
    if x >= (*(a as *mut lisp_1d_array)).size as i32 || x < 0 {
        lbreak(b"array refrence out of bounds (%d)\n\0".as_ptr(), x);
        exit(0);
    }
    *((a as *mut lisp_1d_array).add(1) as *mut *mut c_void).add(x as usize)
}

/// `lisp.c:636`
#[export_name = "_Z10lisp_equalPvS_"]
pub unsafe extern "C" fn lisp_equal(mut n1: *mut c_void, mut n2: *mut c_void) -> *mut c_void {
    if n1.is_null() && n2.is_null() {
        // if both nil, then equal
        return true_symbol;
    } else if (!n1.is_null() && n2.is_null()) || (!n2.is_null() && n1.is_null()) {
        // one nil, nope
        return null_mut();
    }
    let t1 = item_type(n1);
    let t2 = item_type(n2);
    if t1 != t2 {
        return null_mut();
    }
    match t1 {
        L_STRING => {
            if streq(lstring_value(n1), lstring_value(n2)) {
                true_symbol
            } else {
                null_mut()
            }
        }
        L_CONS_CELL => {
            while !n1.is_null() && !n2.is_null() {
                // loop through the list and compare each element
                if lisp_equal(CAR(n1), CAR(n2)).is_null() {
                    return null_mut();
                }
                n1 = CDR(n1);
                n2 = CDR(n2);
                if !n1.is_null() && *(n1 as *const i32) != L_CONS_CELL {
                    return lisp_equal(n1, n2);
                }
            }
            if !n1.is_null() || !n2.is_null() {
                null_mut() // if one is longer than the other
            } else {
                true_symbol
            }
        }
        _ => lisp_eq(n1, n2),
    }
}

/// `lisp.c:676`
#[export_name = "_Z8lisp_cosl"]
pub unsafe extern "C" fn lisp_cos(x: i32) -> i32 {
    let x = x.wrapping_add(FIXED_TRIG_SIZE / 4) % FIXED_TRIG_SIZE;
    if x < 0 {
        sin_table[(FIXED_TRIG_SIZE + x) as usize]
    } else {
        sin_table[x as usize]
    }
}

/// `lisp.c:683`
#[export_name = "_Z8lisp_sinl"]
pub unsafe extern "C" fn lisp_sin(x: i32) -> i32 {
    let x = x % FIXED_TRIG_SIZE;
    if x < 0 {
        sin_table[(FIXED_TRIG_SIZE + x) as usize]
    } else {
        sin_table[x as usize]
    }
}

/// `lisp.c:690`
#[export_name = "_Z10lisp_atan2ll"]
pub unsafe extern "C" fn lisp_atan2(dy: i32, dx: i32) -> i32 {
    let at = |a: i32| -> i32 { atan_table[a as usize] as i32 };
    if dy == 0 {
        if dx > 0 {
            0
        } else {
            180
        }
    } else if dx == 0 {
        if dy > 0 {
            90
        } else {
            270
        }
    } else if dx > 0 {
        if dy > 0 {
            if dx.wrapping_abs() > dy.wrapping_abs() {
                let a = dx.wrapping_mul(29) / dy;
                if a >= TBS {
                    0
                } else {
                    45 - at(a)
                }
            } else {
                let a = dy.wrapping_mul(29) / dx;
                if a >= TBS {
                    90
                } else {
                    45 + at(a)
                }
            }
        } else if dx.wrapping_abs() > dy.wrapping_abs() {
            let a = dx.wrapping_mul(29) / dy.wrapping_abs();
            if a >= TBS {
                0
            } else {
                315 + at(a)
            }
        } else {
            let a = dy.wrapping_abs().wrapping_mul(29) / dx;
            if a >= TBS {
                260
            } else {
                315 - at(a)
            }
        }
    } else if dy > 0 {
        if dx.wrapping_abs() > dy.wrapping_abs() {
            let a = dx.wrapping_neg().wrapping_mul(29) / dy;
            if a >= TBS {
                135 + 45
            } else {
                135 + at(a)
            }
        } else {
            let a = dy.wrapping_mul(29) / dx.wrapping_neg();
            if a >= TBS {
                135 - 45
            } else {
                135 - at(a)
            }
        }
    } else if dx.wrapping_abs() > dy.wrapping_abs() {
        let a = dx.wrapping_neg().wrapping_mul(29) / dy.wrapping_abs();
        if a >= TBS {
            225 - 45
        } else {
            225 - at(a)
        }
    } else {
        let a = dy.wrapping_abs().wrapping_mul(29) / dx.wrapping_abs();
        if a >= TBS {
            225 + 45
        } else {
            225 + at(a)
        }
    }
}

/// `lisp.c:814`
#[export_name = "_Z11find_symbolPc"]
pub unsafe extern "C" fn find_symbol(name: *mut u8) -> *mut lisp_symbol {
    let mut p = lsym_root;
    while !p.is_null() {
        let cmp = strcmp(name, ((*p).name as *mut u8).add(4));
        if cmp == 0 {
            return p;
        } else if cmp < 0 {
            p = (*p).left;
        } else {
            p = (*p).right;
        }
    }
    null_mut()
}

/// `lisp.c:829`
#[export_name = "_Z16make_find_symbolPc"]
pub unsafe extern "C" fn make_find_symbol(name: *mut u8) -> *mut lisp_symbol {
    let mut p = lsym_root;
    let mut parent: *mut *mut lisp_symbol = &raw mut lsym_root;
    while !p.is_null() {
        let cmp = strcmp(name, ((*p).name as *mut u8).add(4));
        if cmp == 0 {
            return p;
        } else if cmp < 0 {
            parent = &raw mut (*p).left;
            p = (*p).left;
        } else {
            parent = &raw mut (*p).right;
            p = (*p).right;
        }
    }
    let sp = current_space;
    if current_space != GC_SPACE {
        current_space = PERM_SPACE; // make sure all symbols get defined in permanant space
    }

    p = jmalloc(sizeof_cell::<lisp_symbol>(), b"lsymbol\0".as_ptr()) as *mut lisp_symbol;
    (*p).ty = L_SYMBOL;
    (*p).name = new_lisp_string(name);

    if *name == b':' {
        // constant, set the value to ourself
        (*p).value = p as *mut c_void;
    } else {
        (*p).value = l_undefined;
    }
    (*p).function = l_undefined;
    (*p).left = null_mut();
    (*p).right = null_mut();
    *parent = p;
    ltotal_syms += 1;

    current_space = sp;
    p
}

/// `lisp.c:873`
#[export_name = "_Z12ldelete_symsP11lisp_symbol"]
pub unsafe extern "C" fn ldelete_syms(root: *mut lisp_symbol) {
    if !root.is_null() {
        ldelete_syms((*root).left);
        ldelete_syms((*root).right);
        jfree(root as *mut c_void);
    }
}

/// `lisp.c:883`
#[export_name = "_Z5assocPvS_"]
pub unsafe extern "C" fn assoc(item: *mut c_void, mut list: *mut c_void) -> *mut c_void {
    if item_type(list) != L_CONS_CELL {
        return null_mut();
    } else {
        while !list.is_null() {
            if !lisp_eq(CAR(CAR(list)), item).is_null() {
                return lcar(list);
            }
            list = CDR(list);
        }
    }
    null_mut()
}

/// `lisp.c:899`
#[export_name = "_Z11list_lengthPv"]
pub unsafe extern "C" fn list_length(mut i: *mut c_void) -> i32 {
    if !i.is_null() && item_type(i) != L_CONS_CELL {
        lprint(i);
        lbreak(b" is not a sequence\n\0".as_ptr());
        exit(0);
    }
    let mut x: i32 = 0;
    while !i.is_null() {
        x += 1;
        i = CDR(i);
    }
    x
}

/// `lisp.c:918`
#[export_name = "_Z7pairlisPvS_S_"]
pub unsafe extern "C" fn pairlis(mut list1: *mut c_void, mut list2: *mut c_void, list3: *mut c_void) -> *mut c_void {
    if item_type(list1) != L_CONS_CELL || item_type(list1) != item_type(list2) {
        return null_mut();
    }

    let mut ret: *mut c_void;
    let l1 = list_length(list1);
    let l2 = list_length(list2);
    if l1 != l2 {
        lprint(list1);
        lprint(list2);
        lbreak(b"... are not the same length (pairlis)\n\0".as_ptr());
        exit(0);
    }
    if l1 != 0 {
        let mut first: *mut c_void = null_mut();
        let mut last: *mut c_void = null_mut();
        let mut cur: *mut c_void = null_mut();
        let _r1 = PRef::new(&raw mut first);
        let _r2 = PRef::new(&raw mut last);
        let _r3 = PRef::new(&raw mut cur);
        while !list1.is_null() {
            cur = new_cons_cell() as *mut c_void;
            if first.is_null() {
                first = cur;
            }
            if !last.is_null() {
                (*(last as *mut cons_cell)).cdr = cur;
            }
            last = cur;

            let cell = new_cons_cell() as *mut c_void;
            (*(cell as *mut cons_cell)).car = lcar(list1);
            (*(cell as *mut cons_cell)).cdr = lcar(list2);
            (*(cur as *mut cons_cell)).car = cell;

            list1 = CDR(list1);
            list2 = CDR(list2);
        }
        (*(cur as *mut cons_cell)).cdr = list3;
        ret = first;
    } else {
        ret = null_mut();
    }
    ret
}

/// `lisp.c:958`
#[export_name = "_Z22lookup_symbol_functionPv"]
pub unsafe extern "C" fn lookup_symbol_function(symbol: *mut c_void) -> *mut c_void {
    (*(symbol as *mut lisp_symbol)).function
}

/// `lisp.c:963`
#[export_name = "_Z19set_symbol_functionPvS_"]
pub unsafe extern "C" fn set_symbol_function(symbol: *mut c_void, function: *mut c_void) {
    (*(symbol as *mut lisp_symbol)).function = function;
}

/// `lisp.c:968`
#[export_name = "_Z19lookup_symbol_valuePv"]
pub unsafe extern "C" fn lookup_symbol_value(symbol: *mut c_void) -> *mut c_void {
    if (*(symbol as *mut lisp_symbol)).value != l_undefined {
        return (*(symbol as *mut lisp_symbol)).value;
    }
    lprint(symbol);
    lbreak(b" has no value\n\0".as_ptr());
    exit(0);
}

/// `lisp.c:985`
#[export_name = "_Z18set_variable_valuePvS_"]
pub unsafe extern "C" fn set_variable_value(symbol: *mut c_void, value: *mut c_void) {
    (*(symbol as *mut lisp_symbol)).value = value;
}

/// `lisp.c:990`
#[export_name = "_Z16add_sys_functionPcsss"]
pub unsafe extern "C" fn add_sys_function(name: *mut u8, min_args: i16, max_args: i16, number: i16) -> *mut lisp_symbol {
    need_perm_space(b"add_sys_function\0".as_ptr() as *mut u8);
    let s = make_find_symbol(name);
    if (*s).function != l_undefined {
        lbreak(b"add_sys_fucntion -> symbol %s already has a function\n\0".as_ptr(), name);
        exit(0);
    } else {
        (*s).function = new_lisp_sys_function(min_args as i32, max_args as i32, number as i32);
    }
    s
}

/// `lisp.c:1003`
#[export_name = "_Z12add_c_objectPvs"]
pub unsafe extern "C" fn add_c_object(symbol: *mut c_void, number: i16) -> *mut lisp_symbol {
    need_perm_space(b"add_c_object\0".as_ptr() as *mut u8);
    let s = symbol as *mut lisp_symbol;
    if (*s).value != l_undefined {
        lbreak(
            b"add_c_object -> symbol %s already has a value\n\0".as_ptr(),
            lstring_value(symbol_name(s as *mut c_void)),
        );
        exit(0);
    } else {
        (*s).value = new_lisp_object_var(number);
    }
    null_mut()
}

/// `lisp.c:1016`
#[export_name = "_Z14add_c_functionPcsss"]
pub unsafe extern "C" fn add_c_function(name: *mut u8, min_args: i16, max_args: i16, number: i16) -> *mut lisp_symbol {
    total_user_functions += 1;
    need_perm_space(b"add_c_function\0".as_ptr() as *mut u8);
    let s = make_find_symbol(name);
    if (*s).function != l_undefined {
        lbreak(b"add_sys_fucntion -> symbol %s already has a function\n\0".as_ptr(), name);
        exit(0);
    } else {
        (*s).function = new_lisp_c_function(min_args as i32, max_args as i32, number as i32);
    }
    s
}

/// `lisp.c:1030`
#[export_name = "_Z14add_c_bool_funPcsss"]
pub unsafe extern "C" fn add_c_bool_fun(name: *mut u8, min_args: i16, max_args: i16, number: i16) -> *mut lisp_symbol {
    total_user_functions += 1;
    need_perm_space(b"add_c_bool_fun\0".as_ptr() as *mut u8);
    let s = make_find_symbol(name);
    if (*s).function != l_undefined {
        lbreak(b"add_sys_fucntion -> symbol %s already has a function\n\0".as_ptr(), name);
        exit(0);
    } else {
        (*s).function = new_lisp_c_bool(min_args as i32, max_args as i32, number as i32);
    }
    s
}

/// `lisp.c:1045`
#[export_name = "_Z17add_lisp_functionPcsss"]
pub unsafe extern "C" fn add_lisp_function(name: *mut u8, min_args: i16, max_args: i16, number: i16) -> *mut lisp_symbol {
    total_user_functions += 1;
    need_perm_space(b"add_c_bool_fun\0".as_ptr() as *mut u8);
    let s = make_find_symbol(name);
    if (*s).function != l_undefined {
        lbreak(b"add_sys_fucntion -> symbol %s already has a function\n\0".as_ptr(), name);
        exit(0);
    } else {
        (*s).function = new_user_lisp_function(min_args as i32, max_args as i32, number as i32);
    }
    s
}

/// `lisp.c:1059`
#[export_name = "_Z14skip_c_commentRPc"]
pub unsafe extern "C" fn skip_c_comment(s: *mut *mut u8) {
    *s = (*s).add(2);
    while *(*s) != 0 && (*(*s) != b'*' || *(*s).add(1) != b'/') {
        if *(*s) == b'/' && *(*s).add(1) == b'*' {
            skip_c_comment(s);
        } else {
            *s = (*s).add(1);
        }
    }
    if *(*s) != 0 {
        *s = (*s).add(2);
    }
}

/// `lisp.c:1071`
#[export_name = "_Z13str_token_lenPc"]
pub unsafe extern "C" fn str_token_len(mut st: *mut u8) -> i32 {
    let mut x: i32 = 1;
    while *st != 0 && (*st != b'"' || *st.add(1) == b'"') {
        if *st == b'\\' || *st == b'"' {
            st = st.add(1);
        }
        st = st.add(1);
        x += 1;
    }
    x
}

/// `lisp.c:1082`
#[export_name = "_Z11read_ltokenRPcS_"]
pub unsafe extern "C" fn read_ltoken(s: *mut *mut u8, mut buffer: *mut u8) -> i32 {
    // skip space
    while *(*s) == b' ' || *(*s) == b'\t' || *(*s) == b'\n' || *(*s) == b'\r' || *(*s) == 26 {
        *s = (*s).add(1);
    }
    if *(*s) == b';' {
        // comment
        while *(*s) != 0 && *(*s) != b'\n' && *(*s) != b'\r' && *(*s) != 26 {
            *s = (*s).add(1);
        }
        return read_ltoken(s, buffer);
    } else if *(*s) == b'/' && *(*s).add(1) == b'*' {
        // c style comment
        skip_c_comment(s);
        return read_ltoken(s, buffer);
    } else if *(*s) == 0 {
        return 0;
    } else if *(*s) == b')' || *(*s) == b'(' || *(*s) == b'\'' || *(*s) == b'`' || *(*s) == b',' || *(*s) == 26 {
        *buffer = *(*s);
        buffer = buffer.add(1);
        *s = (*s).add(1);
        *buffer = 0;
    } else if *(*s) == b'"' {
        // string: only the '"' is read so the compiler knows to scan the rest
        *buffer = *(*s);
        buffer = buffer.add(1);
        *s = (*s).add(1);
        *buffer = 0;
    } else if *(*s) == b'#' {
        *buffer = *(*s);
        buffer = buffer.add(1);
        *s = (*s).add(1);
        if *(*s) != b'\'' {
            *buffer = *(*s);
            buffer = buffer.add(1);
            *s = (*s).add(1);
        }
        *buffer = 0;
    } else {
        while *(*s) != 0
            && *(*s) != b')'
            && *(*s) != b'('
            && *(*s) != b' '
            && *(*s) != b'\n'
            && *(*s) != b'\r'
            && *(*s) != b'\t'
            && *(*s) != b';'
            && *(*s) != 26
        {
            *buffer = *(*s);
            buffer = buffer.add(1);
            *s = (*s).add(1);
        }
        *buffer = 0;
    }
    1
}

/// `lisp.c:1125`
#[export_name = "_Z14end_of_programPc"]
pub unsafe extern "C" fn end_of_program(s: *mut u8) -> i32 {
    let mut s = s;
    (read_ltoken(&raw mut s, tok()) == 0) as i32
}

/// `lisp.c:1131`
#[export_name = "_Z14push_onto_listPvRS_"]
pub unsafe extern "C" fn push_onto_list(mut object: *mut c_void, list: *mut *mut c_void) {
    let _r1 = PRef::new(&raw mut object);
    let _r2 = PRef::new(list);
    let c = new_cons_cell();
    (*c).car = object;
    (*c).cdr = *list;
    *list = c as *mut c_void;
}

/// `lisp.c:1142`
#[export_name = "_Z7compileRPc"]
pub unsafe extern "C" fn compile(s: *mut *mut u8) -> *mut c_void {
    let mut ret: *mut c_void = null_mut();
    if read_ltoken(s, tok()) == 0 {
        lerror(null_mut(), b"unexpected end of program\0".as_ptr() as *mut u8);
    }
    let n = tok();
    if streq(n, b"nil\0".as_ptr()) {
        return null_mut();
    } else if toupper(*n as i8 as i32) == b'T' as i32 && *n.add(1) == 0 {
        return true_symbol;
    } else if *n == b'\'' {
        // short hand for quote function
        let mut cs: *mut c_void = new_cons_cell() as *mut c_void;
        let mut c2: *mut c_void = null_mut();
        let _r1 = PRef::new(&raw mut cs);
        let _r2 = PRef::new(&raw mut c2);

        (*(cs as *mut cons_cell)).car = quote_symbol;
        c2 = new_cons_cell() as *mut c_void;
        let v = compile(s);
        (*(c2 as *mut cons_cell)).car = v;
        (*(c2 as *mut cons_cell)).cdr = null_mut();
        (*(cs as *mut cons_cell)).cdr = c2;
        ret = cs;
    } else if *n == b'`' {
        // short hand for backquote function
        let mut cs: *mut c_void = new_cons_cell() as *mut c_void;
        let mut c2: *mut c_void = null_mut();
        let _r1 = PRef::new(&raw mut cs);
        let _r2 = PRef::new(&raw mut c2);

        (*(cs as *mut cons_cell)).car = backquote_symbol;
        c2 = new_cons_cell() as *mut c_void;
        let v = compile(s);
        (*(c2 as *mut cons_cell)).car = v;
        (*(c2 as *mut cons_cell)).cdr = null_mut();
        (*(cs as *mut cons_cell)).cdr = c2;
        ret = cs;
    } else if *n == b',' {
        // short hand for comma function
        let mut cs: *mut c_void = new_cons_cell() as *mut c_void;
        let mut c2: *mut c_void = null_mut();
        let _r1 = PRef::new(&raw mut cs);
        let _r2 = PRef::new(&raw mut c2);

        (*(cs as *mut cons_cell)).car = comma_symbol;
        c2 = new_cons_cell() as *mut c_void;
        let v = compile(s);
        (*(c2 as *mut cons_cell)).car = v;
        (*(c2 as *mut cons_cell)).cdr = null_mut();
        (*(cs as *mut cons_cell)).cdr = c2;
        ret = cs;
    } else if *n == b'(' {
        // make a list of everything in ()
        let mut first: *mut c_void = null_mut();
        let mut cur: *mut c_void = null_mut();
        let mut last: *mut c_void = null_mut();
        let _r1 = PRef::new(&raw mut first);
        let _r2 = PRef::new(&raw mut cur);
        let _r3 = PRef::new(&raw mut last);
        let mut done = 0;
        loop {
            let mut tmp = *s;
            if read_ltoken(&raw mut tmp, tok()) == 0 {
                lerror(null_mut(), b"unexpected end of program\0".as_ptr() as *mut u8);
            }
            let n = tok();
            if *n == b')' {
                done = 1;
                read_ltoken(s, tok()); // read off the ')'
            } else {
                if *n == b'.' && *n.add(1) == 0 {
                    if first.is_null() {
                        lerror(*s, b"token '.' not allowed here\n\0".as_ptr() as *mut u8);
                    } else {
                        read_ltoken(s, tok()); // skip the '.'
                        let v = compile(s);
                        (*(last as *mut cons_cell)).cdr = v; // link the last cdr to
                        last = null_mut();
                    }
                } else if last.is_null() && !first.is_null() {
                    lerror(*s, b"illegal end of dotted list\n\0".as_ptr() as *mut u8);
                } else {
                    cur = new_cons_cell() as *mut c_void;
                    let _r1b = PRef::new(&raw mut cur);
                    if first.is_null() {
                        first = cur;
                    }
                    let v = compile(s);
                    (*(cur as *mut cons_cell)).car = v;
                    if !last.is_null() {
                        (*(last as *mut cons_cell)).cdr = cur;
                    }
                    last = cur;
                }
            }
            if done != 0 {
                break;
            }
        }
        ret = comp_optimize(first);
    } else if *n == b')' {
        lerror(*s, b"mismatched )\0".as_ptr() as *mut u8);
    } else if (*n as i8 >= b'0' as i8 && *n as i8 <= b'9' as i8) || (*n == b'-' && (*n.add(1) >= b'0' && *n.add(1) <= b'9')) {
        let num = new_lisp_number(0) as *mut lisp_number;
        sscanf(n, b"%d\0".as_ptr(), &raw mut (*num).num);
        ret = num as *mut c_void;
    } else if *n == b'"' {
        ret = new_lisp_string_size(str_token_len(*s) as i32);
        let mut start = lstring_value(ret);
        while *(*s) != 0 && (*(*s) != b'"' || *(*s).add(1) == b'"') {
            if *(*s) == b'\\' {
                *s = (*s).add(1);
                if *(*s) == b'n' {
                    *start = b'\n';
                }
                if *(*s) == b'r' {
                    *start = b'\r';
                }
                if *(*s) == b't' {
                    *start = b'\t';
                }
                if *(*s) == b'\\' {
                    *start = b'\\';
                }
            } else {
                *start = *(*s);
            }
            if *(*s) == b'"' {
                *s = (*s).add(1);
            }
            *s = (*s).add(1);
            start = start.add(1);
        }
        *start = 0;
        *s = (*s).add(1);
    } else if *n == b'#' {
        if *n.add(1) == b'\\' {
            read_ltoken(s, tok()); // read character name
            let n = tok();
            if streq(n, b"newline\0".as_ptr()) {
                ret = new_lisp_character(b'\n' as u16);
            } else if streq(n, b"space\0".as_ptr()) {
                ret = new_lisp_character(b' ' as u16);
            } else {
                // char is signed: promoted to int, then converted to unsigned short
                ret = new_lisp_character((*n as i8 as i32) as u16);
            }
        } else if *n.add(1) == 0 {
            // short hand for function
            let mut cs: *mut c_void = new_cons_cell() as *mut c_void;
            let mut c2: *mut c_void = null_mut();
            let _r4 = PRef::new(&raw mut cs);
            let _r5 = PRef::new(&raw mut c2);
            (*(cs as *mut cons_cell)).car = make_find_symbol(b"function\0".as_ptr() as *mut u8) as *mut c_void;
            c2 = new_cons_cell() as *mut c_void;
            let v = compile(s);
            (*(c2 as *mut cons_cell)).car = v;
            (*(cs as *mut cons_cell)).cdr = c2;
            ret = cs;
        } else {
            lbreak(b"Unknown #\\ notation : %s\n\0".as_ptr(), n);
            exit(0);
        }
    } else {
        return make_find_symbol(n) as *mut c_void;
    }
    ret
}

/// `lisp.c:1286` (static)
unsafe fn lprint_string(st: *const u8) {
    if !current_print_file.is_null() {
        let mut s = st;
        while *s != 0 {
            bfile_write_byte(current_print_file, *s);
            s = s.add(1);
        }
    } else {
        dprintf(st);
    }
}

/// `lisp.c:1312`
#[export_name = "_Z6lprintPv"]
pub unsafe extern "C" fn lprint(i: *mut c_void) {
    print_level += 1;
    if i.is_null() {
        lprint_string(b"nil\0".as_ptr());
    } else {
        match item_type(i) as i16 as i32 {
            L_CONS_CELL => {
                let mut cs = i;
                lprint_string(b"(\0".as_ptr());
                while !cs.is_null() {
                    if item_type(cs) == L_CONS_CELL {
                        lprint(CAR(cs));
                        if !CDR(cs).is_null() {
                            lprint_string(b" \0".as_ptr());
                        }
                    } else {
                        lprint_string(b". \0".as_ptr());
                        lprint(cs);
                        cs = null_mut();
                    }
                    if !cs.is_null() {
                        cs = lcdr(cs);
                    }
                }
                lprint_string(b")\0".as_ptr());
            }
            L_NUMBER => {
                let mut num = [0u8; 10];
                sprintf(num.as_mut_ptr(), b"%d\0".as_ptr(), (*(i as *mut lisp_number)).num);
                lprint_string(num.as_ptr());
            }
            L_SYMBOL => {
                lprint_string(((*(i as *mut lisp_symbol)).name as *const u8).add(4));
            }
            L_USER_FUNCTION | L_SYS_FUNCTION => {
                lprint_string(b"err... function?\0".as_ptr());
            }
            L_C_FUNCTION => {
                lprint_string(b"C function, returns number\n\0".as_ptr());
            }
            L_C_BOOL => {
                lprint_string(b"C boolean function\n\0".as_ptr());
            }
            L_L_FUNCTION => {
                lprint_string(b"External lisp function\n\0".as_ptr());
            }
            L_STRING => {
                if !current_print_file.is_null() {
                    lprint_string(lstring_value(i));
                } else {
                    dprintf(b"\"%s\"\0".as_ptr(), lstring_value(i));
                }
            }
            L_POINTER => {
                let mut ptr = [0u8; 10];
                sprintf(ptr.as_mut_ptr(), b"%p\0".as_ptr(), lpointer_value(i));
                lprint_string(ptr.as_ptr());
            }
            L_FIXED_POINT => {
                let mut num = [0u8; 20];
                let v = lfixed_point_value(i);
                let d: f64 = ((v >> 16) as f64) + ((v & 0xffff) as f64) / (0x10000 as f64);
                sprintf(num.as_mut_ptr(), b"%g\0".as_ptr(), d);
                lprint_string(num.as_ptr());
            }
            L_CHARACTER => {
                if !current_print_file.is_null() {
                    let ch = (*(i as *mut lisp_character)).ch as u8;
                    let mut chb = ch;
                    bfile_write(current_print_file, &raw mut chb as *mut c_void, 1);
                } else {
                    let ch = (*(i as *mut lisp_character)).ch;
                    dprintf(b"#\\\0".as_ptr());
                    if ch == b'\n' as u16 {
                        dprintf(b"newline\0".as_ptr());
                    } else if ch == b' ' as u16 {
                        dprintf(b"space\0".as_ptr());
                    } else {
                        dprintf(b"%c\0".as_ptr(), ch as i32);
                    }
                }
            }
            L_OBJECT_VAR => {
                l_obj_print((*(i as *mut lisp_object_var)).number);
            }
            L_1D_ARRAY => {
                let a = i as *mut lisp_1d_array;
                let data = a.add(1) as *mut *mut c_void;
                dprintf(b"#(\0".as_ptr());
                let mut j: i32 = 0;
                while j < (*a).size as i32 {
                    lprint(*data.add(j as usize));
                    if j != (*a).size as i32 - 1 {
                        dprintf(b" \0".as_ptr());
                    }
                    j += 1;
                }
                dprintf(b")\0".as_ptr());
            }
            L_COLLECTED_OBJECT => {
                lprint_string(b"GC_refrence->\0".as_ptr());
                lprint((*(i as *mut lisp_collected_object)).new_reference);
            }
            _ => {
                dprintf(b"Shouldn't happen\n\0".as_ptr());
            }
        }
    }
    print_level -= 1;
    if print_level == 0 && current_print_file.is_null() {
        dprintf(b"\n\0".as_ptr());
    }
}

/// `lisp.c:1445`
#[export_name = "_Z13eval_functionP11lisp_symbolPv"]
pub unsafe extern "C" fn eval_function(sym: *mut c_void, mut arg_list: *mut c_void) -> *mut c_void {
    if item_type(sym) != L_SYMBOL {
        lprint(sym);
        lbreak(b"EVAL : is not a function name (not symbol either)\0".as_ptr());
        exit(0);
    }

    let mut fun: *mut c_void = (*(sym as *mut lisp_symbol)).function;
    let _ref2 = PRef::new(&raw mut fun);

    // make sure the arguments given to the function are the correct number
    let t = item_type(fun);
    let req_min: i32;
    let req_max: i32;
    match t {
        L_SYS_FUNCTION | L_C_FUNCTION | L_C_BOOL | L_L_FUNCTION => {
            req_min = (*(fun as *mut lisp_sys_function)).min_args as i32;
            req_max = (*(fun as *mut lisp_sys_function)).max_args as i32;
        }
        L_USER_FUNCTION => {
            return eval_user_fun(sym, arg_list);
        }
        _ => {
            lprint(sym);
            lbreak(b" is not a function name\0".as_ptr());
            exit(0);
        }
    }

    if req_min != -1 {
        let mut a = arg_list;
        let mut args: i32 = 0;
        while !a.is_null() {
            args += 1; // count number of paramaters
            a = CDR(a);
        }

        if args < req_min {
            lprint(arg_list);
            lprint((*(sym as *mut lisp_symbol)).name);
            lbreak(b"\nToo few parameters to function\n\0".as_ptr());
            exit(0);
        } else if req_max != -1 && args > req_max {
            lprint(arg_list);
            lprint((*(sym as *mut lisp_symbol)).name);
            lbreak(b"\nToo many parameters to function\n\0".as_ptr());
            exit(0);
        }
    }

    let _ref1 = PRef::new(&raw mut arg_list);
    let mut ret: *mut c_void = null_mut();

    match t {
        L_SYS_FUNCTION => {
            ret = eval_sys_function(fun as *mut lisp_sys_function, arg_list);
        }
        L_L_FUNCTION => {
            ret = l_caller((*(fun as *mut lisp_sys_function)).fun_number as i32, arg_list);
        }
        L_USER_FUNCTION => {
            return eval_user_fun(sym, arg_list);
        }
        L_C_FUNCTION => {
            let mut first: *mut c_void = null_mut();
            let mut cur: *mut c_void = null_mut();
            let _r1 = PRef::new(&raw mut first);
            let _r2 = PRef::new(&raw mut cur);
            while !arg_list.is_null() {
                if !first.is_null() {
                    let nc = new_cons_cell() as *mut c_void;
                    (*(cur as *mut cons_cell)).cdr = nc;
                    cur = nc;
                } else {
                    cur = new_cons_cell() as *mut c_void;
                    first = cur;
                }

                let val = eval(CAR(arg_list));
                (*(cur as *mut cons_cell)).car = val;
                arg_list = lcdr(arg_list);
            }
            ret = new_lisp_number(c_caller((*(fun as *mut lisp_sys_function)).fun_number as i32, first));
        }
        L_C_BOOL => {
            let mut first: *mut c_void = null_mut();
            let mut cur: *mut c_void = null_mut();
            let _r1 = PRef::new(&raw mut first);
            let _r2 = PRef::new(&raw mut cur);
            while !arg_list.is_null() {
                if !first.is_null() {
                    let nc = new_cons_cell() as *mut c_void;
                    (*(cur as *mut cons_cell)).cdr = nc;
                    cur = nc;
                } else {
                    cur = new_cons_cell() as *mut c_void;
                    first = cur;
                }

                let val = eval(CAR(arg_list));
                (*(cur as *mut cons_cell)).car = val;
                arg_list = lcdr(arg_list);
            }

            if c_caller((*(fun as *mut lisp_sys_function)).fun_number as i32, first) != 0 {
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        _ => {
            fprintf(stderr, b"not a fun, sholdn't happed\n\0".as_ptr());
        }
    }

    ret
}

/// `lisp.c:1600`
#[export_name = "_Z6mapcarPv"]
pub unsafe extern "C" fn mapcar(mut arg_list: *mut c_void) -> *mut c_void {
    let _r1 = PRef::new(&raw mut arg_list);
    let sym = eval(CAR(arg_list));
    match item_type(sym) as i16 as i32 {
        L_SYS_FUNCTION | L_USER_FUNCTION | L_SYMBOL => {}
        _ => {
            lprint(sym);
            lbreak(b" is not a function\n\0".as_ptr());
            exit(0);
        }
    }
    let num_args = list_length(CDR(arg_list));
    let mut stop = 0;
    if num_args == 0 {
        return null_mut();
    }

    let arg_on = jmalloc(4 * num_args, b"mapcar tmp array\0".as_ptr()) as *mut *mut c_void;
    let mut list_on = CDR(arg_list);
    let old_ptr_son = (*(&raw const l_ptr_stack)).son;

    let mut i: i32 = 0;
    while i < num_args {
        *arg_on.add(i as usize) = eval(CAR(list_on));
        crate::ports::lisp_gc::ptr_push(arg_on.add(i as usize) as *mut *mut c_void);

        list_on = CDR(list_on);
        if (*arg_on.add(i as usize)).is_null() {
            stop = 1;
        }
        i += 1;
    }

    if stop != 0 {
        jfree(arg_on as *mut c_void);
        return null_mut();
    }

    let mut na_list: *mut c_void;
    let mut return_list: *mut c_void = null_mut();
    let mut last_return: *mut c_void = null_mut();
    loop {
        na_list = null_mut(); // create a cons list with all of the parameters for the function

        let mut first: *mut c_void = null_mut(); // save the start of the list
        i = 0;
        while stop == 0 && i < num_args {
            if na_list.is_null() {
                na_list = new_cons_cell() as *mut c_void;
                first = na_list;
            } else {
                let nc = new_cons_cell() as *mut c_void;
                (*(na_list as *mut cons_cell)).cdr = nc;
                na_list = CDR(na_list);
            }

            if !(*arg_on.add(i as usize)).is_null() {
                (*(na_list as *mut cons_cell)).car = CAR(*arg_on.add(i as usize));
                *arg_on.add(i as usize) = CDR(*arg_on.add(i as usize));
            } else {
                stop = 1;
            }
            i += 1;
        }
        if stop == 0 {
            let c = new_cons_cell() as *mut c_void;
            let v = eval_function(sym, first);
            (*(c as *mut cons_cell)).car = v;
            if !return_list.is_null() {
                (*(last_return as *mut cons_cell)).cdr = c;
            } else {
                return_list = c;
            }
            last_return = c;
        }
        if stop != 0 {
            break;
        }
    }
    (*(&raw mut l_ptr_stack)).son = old_ptr_son;

    jfree(arg_on as *mut c_void);
    return_list
}

/// `lisp.c:1682`
#[export_name = "_Z11concatenatePv"]
pub unsafe extern "C" fn concatenate(mut prog_list: *mut c_void) -> *mut c_void {
    let mut el_list = CDR(prog_list);
    let _ref1 = PRef::new(&raw mut prog_list);
    let _ref2 = PRef::new(&raw mut el_list);
    let mut ret: *mut c_void = null_mut();
    let rtype = eval(CAR(prog_list));

    let mut len: i32 = 0; // determin the length of the resulting string
    if rtype == string_symbol {
        let elements = list_length(el_list); // see how many things we need to concat
        if elements == 0 {
            ret = new_lisp_string(b"\0".as_ptr() as *mut u8);
        } else {
            let str_eval = jmalloc(elements * 4, b"tmp eval array\0".as_ptr()) as *mut *mut c_void;
            let old_ptr_stack_start = (*(&raw const l_ptr_stack)).son;

            // evalaute all the strings and count their lengths
            let mut i: i32 = 0;
            while i < elements {
                *str_eval.add(i as usize) = eval(CAR(el_list));
                crate::ports::lisp_gc::ptr_push(str_eval.add(i as usize) as *mut *mut c_void);

                match item_type(*str_eval.add(i as usize)) as i16 as i32 {
                    L_CONS_CELL => {
                        let mut char_list = *str_eval.add(i as usize);
                        while !char_list.is_null() {
                            if item_type(CAR(char_list)) == L_CHARACTER {
                                len += 1;
                            } else {
                                lprint(*str_eval.add(i as usize));
                                lbreak(b" is not a character\n\0".as_ptr());
                                exit(0);
                            }
                            char_list = CDR(char_list);
                        }
                    }
                    L_STRING => {
                        len = len.wrapping_add(strlen(lstring_value(*str_eval.add(i as usize))) as i32);
                    }
                    _ => {
                        lprint(prog_list);
                        lbreak(b"type not supported\n\0".as_ptr());
                        exit(0);
                    }
                }
                el_list = CDR(el_list);
                i += 1;
            }
            let st = new_lisp_string_size(len.wrapping_add(1));
            let mut s = lstring_value(st);

            // now add the string up into the new string
            i = 0;
            while i < elements {
                match item_type(*str_eval.add(i as usize)) as i16 as i32 {
                    L_CONS_CELL => {
                        let mut char_list = *str_eval.add(i as usize);
                        while !char_list.is_null() {
                            if item_type(CAR(char_list)) == L_CHARACTER {
                                *s = (*(CAR(char_list) as *mut lisp_character)).ch as u8;
                                s = s.add(1);
                            }
                            char_list = CDR(char_list);
                        }
                    }
                    L_STRING => {
                        let src = lstring_value(*str_eval.add(i as usize));
                        let n = strlen(src);
                        memcpy(s as *mut c_void, src as *const c_void, n);
                        s = s.add(n);
                    }
                    _ => {}
                }
                i += 1;
            }
            jfree(str_eval as *mut c_void);
            (*(&raw mut l_ptr_stack)).son = old_ptr_stack_start; // restore pointer GC stack
            *s = 0;
            ret = st;
        }
    } else {
        lprint(prog_list);
        lbreak(b"concat operation not supported, try 'string\n\0".as_ptr());
        exit(0);
    }
    ret
}

/// `lisp.c:1774`
#[export_name = "_Z14backquote_evalPv"]
pub unsafe extern "C" fn backquote_eval(mut args: *mut c_void) -> *mut c_void {
    if item_type(args) != L_CONS_CELL {
        return args;
    } else if args.is_null() {
        return null_mut();
    } else if (*(args as *mut cons_cell)).car == comma_symbol {
        return eval(CAR(CDR(args)));
    }
    let mut first: *mut c_void = null_mut();
    let mut last: *mut c_void = null_mut();
    let mut cur: *mut c_void = null_mut();
    let _ref1 = PRef::new(&raw mut first);
    let _ref2 = PRef::new(&raw mut last);
    let _ref3 = PRef::new(&raw mut cur);
    let _ref4 = PRef::new(&raw mut args);
    while !args.is_null() {
        if item_type(args) == L_CONS_CELL {
            if CAR(args) == comma_symbol {
                // dot list with a comma?
                let v = eval(CAR(CDR(args)));
                (*(last as *mut cons_cell)).cdr = v;
                args = null_mut();
            } else {
                cur = new_cons_cell() as *mut c_void;
                if !first.is_null() {
                    (*(last as *mut cons_cell)).cdr = cur;
                } else {
                    first = cur;
                }
                last = cur;
                let v = backquote_eval(CAR(args));
                (*(cur as *mut cons_cell)).car = v;
                args = CDR(args);
            }
        } else {
            let v = backquote_eval(args);
            (*(last as *mut cons_cell)).cdr = v;
            args = null_mut();
        }
    }
    first
}

// --- eval_sys_function helpers for the cases that fall through in C (lisp.c:2172, 2333ff) ---

/// case 21 `and` body (lisp.c:2174-2187). Reached directly and by fall-through from case 19.
unsafe fn sys_and(arg_list: *mut c_void) -> *mut c_void {
    let mut l = arg_list;
    let _r1 = PRef::new(&raw mut l);
    let mut ret = true_symbol;
    while !l.is_null() {
        if eval(CAR(l)).is_null() {
            ret = null_mut();
            l = null_mut(); // short-circuit
        } else {
            l = CDR(l);
        }
    }
    ret
}

/// case 22 `or` body (lisp.c:2188-2201)
unsafe fn sys_or(arg_list: *mut c_void) -> *mut c_void {
    let mut l = arg_list;
    let _r1 = PRef::new(&raw mut l);
    let mut ret: *mut c_void = null_mut();
    while !l.is_null() {
        if !eval(CAR(l)).is_null() {
            ret = true_symbol;
            l = null_mut(); // short circuit
        } else {
            l = CDR(l);
        }
    }
    ret
}

/// case 34 `funcall` body (lisp.c:2279-2282). Reached directly and by fall-through from case 33.
unsafe fn sys_funcall(arg_list: *mut c_void) -> *mut c_void {
    let n1 = eval(CAR(arg_list));
    eval_function(n1, CDR(arg_list))
}

/// cases 98, 66, 43: `local_load`, `load`, `compile-file` (lisp.c:2367-2425)
unsafe fn sys_load(fun_number: i32, arg_list: *mut c_void) -> *mut c_void {
    let mut fn_: *mut c_void = eval(CAR(arg_list));
    let st = lstring_value(fn_);
    let _r1 = PRef::new(&raw mut fn_);
    let mut ret: *mut c_void = null_mut();
    let fp: *mut c_void;
    if fun_number == 98 {
        // local load
        fp = abuse_jfile_new(st as *mut i8, b"rb\0".as_ptr() as *mut i8) as *mut c_void;
    } else {
        fp = open_file(st, b"rb\0".as_ptr());
    }

    if abuse_bfile_open_failure(fp as *mut crate::types::bfile::bFILE) != 0 {
        abuse_bfile_delete(fp as *mut crate::types::bfile::bFILE);
        if symbol_value(load_warning) != l_undefined && !symbol_value(load_warning).is_null() {
            dprintf(b"Warning : file %s does not exists\n\0".as_ptr(), st);
        }
        ret = null_mut();
    } else {
        let l = abuse_bfile_file_size(fp as *mut crate::types::bfile::bFILE) as i32;
        let s = jmalloc(l + 1, b"loaded script\0".as_ptr()) as *mut u8;
        if s.is_null() {
            printf(b"Malloc error in load_script\n\0".as_ptr());
            exit(0);
        }

        bfile_read(fp, s as *mut c_void, l as u32);
        *s.add(l as usize) = 0;
        abuse_bfile_delete(fp as *mut crate::types::bfile::bFILE);
        let mut cs = s;
        let mut msg = [0u8; 100];
        sprintf(msg.as_mut_ptr(), b"(load \"%s\")\0".as_ptr(), st);
        if !stat_man.is_null() {
            abuse_lisp_stat_push(stat_man, msg.as_mut_ptr(), null_mut());
        }
        crc_get_filenumber(&raw mut CRC_MAN as *mut c_void, st); // make sure this file gets crc'ed

        let mut compiled_form: *mut c_void = null_mut();
        let _r11 = PRef::new(&raw mut compiled_form);
        while end_of_program(cs) == 0 {
            // see if there is anything left to compile and run
            if !stat_man.is_null() {
                abuse_lisp_stat_update(stat_man, ((cs as isize - s as isize) * 100 / l as isize) as i32);
            }
            let m = mark_heap(TMP_SPACE);
            compiled_form = compile(&raw mut cs);
            eval(compiled_form);
            compiled_form = null_mut();
            restore_heap(m, TMP_SPACE);
        }
        if !stat_man.is_null() {
            abuse_lisp_stat_update(stat_man, 100);
        }
        if !stat_man.is_null() {
            abuse_lisp_stat_pop(stat_man);
        }
        jfree(s as *mut c_void);
        ret = fn_;
    }
    ret
}

/// `lisp.c:2516` etc.: `symbol_value` as the C++ calls it (TYPE_CHECKING path)
unsafe fn symbol_value(symbol: *mut c_void) -> *mut c_void {
    if item_type(symbol) != L_SYMBOL {
        lprint(symbol);
        lbreak(b"is not a symbol\n\0".as_ptr());
        exit(0);
    }
    (*(symbol as *mut lisp_symbol)).value
}

/// `lisp.c:2153`: `eval_sys_function` (the big `switch (fun->fun_number)`)
#[export_name = "_Z17eval_sys_functionP17lisp_sys_functionPv"]
pub unsafe extern "C" fn eval_sys_function(fun: *mut lisp_sys_function, mut arg_list: *mut c_void) -> *mut c_void {
    let _ref1 = PRef::new(&raw mut arg_list);
    let mut ret: *mut c_void = null_mut();
    match (*fun).fun_number as i32 {
        0 => {
            // print
            ret = null_mut();
            while !arg_list.is_null() {
                ret = eval(CAR(arg_list));
                arg_list = CDR(arg_list);
                lprint(ret);
            }
            return ret;
        }
        1 => {
            // car
            ret = lcar(eval(CAR(arg_list)));
        }
        2 => {
            // cdr
            ret = lcdr(eval(CAR(arg_list)));
        }
        3 => {
            // length
            let v = eval(CAR(arg_list));
            match item_type(v) {
                L_STRING => {
                    ret = new_lisp_number(strlen(lstring_value(v)) as i32);
                }
                L_CONS_CELL => {
                    ret = new_lisp_number(list_length(v));
                }
                _ => {
                    lprint(v);
                    lbreak(b"length : type not supported\n\0".as_ptr());
                }
            }
        }
        4 => {
            // list
            let mut cur: *mut c_void = null_mut();
            let mut last: *mut c_void = null_mut();
            let mut first: *mut c_void = null_mut();
            let _r1 = PRef::new(&raw mut cur);
            let _r2 = PRef::new(&raw mut first);
            let _r3 = PRef::new(&raw mut last);
            while !arg_list.is_null() {
                cur = new_cons_cell() as *mut c_void;
                let val = eval(CAR(arg_list));
                (*(cur as *mut cons_cell)).car = val;
                if !last.is_null() {
                    (*(last as *mut cons_cell)).cdr = cur;
                } else {
                    first = cur;
                }
                last = cur;
                arg_list = CDR(arg_list);
            }
            ret = first;
        }
        5 => {
            // cons
            let mut c = new_cons_cell() as *mut c_void;
            let _r1 = PRef::new(&raw mut c);
            let val = eval(CAR(arg_list));
            (*(c as *mut cons_cell)).car = val;
            let val = eval(CAR(CDR(arg_list)));
            (*(c as *mut cons_cell)).cdr = val;
            ret = c;
        }
        6 => {
            // quote
            ret = CAR(arg_list);
        }
        7 => {
            // eq
            let v = eval(CAR(arg_list));
            user_push(v);
            let v = eval(CAR(CDR(arg_list)));
            user_push(v);
            let b = user_pop();
            let a = user_pop();
            ret = lisp_eq(a, b);
        }
        24 => {
            // equal
            let v = eval(CAR(arg_list));
            user_push(v);
            let v = eval(CAR(CDR(arg_list)));
            user_push(v);
            let b = user_pop();
            let a = user_pop();
            ret = lisp_equal(a, b);
        }
        8 => {
            // +
            let mut sum: i32 = 0;
            while !arg_list.is_null() {
                let v = lnumber_value(eval(CAR(arg_list)));
                sum = sum.wrapping_add(v);
                arg_list = CDR(arg_list);
            }
            ret = new_lisp_number(sum);
        }
        28 => {
            // *
            let mut sum: i32;
            let mut first = eval(CAR(arg_list));
            let _r1 = PRef::new(&raw mut first);
            if !arg_list.is_null() && item_type(first) == L_FIXED_POINT {
                sum = 1 << 16;
                loop {
                    let fv = lfixed_point_value(first);
                    sum = (sum >> 8).wrapping_mul(fv >> 8);
                    arg_list = CDR(arg_list);
                    if !arg_list.is_null() {
                        first = eval(CAR(arg_list));
                    }
                    if arg_list.is_null() {
                        break;
                    }
                }
                ret = new_lisp_fixed_point(sum);
            } else {
                sum = 1;
                loop {
                    let v = lnumber_value(eval(CAR(arg_list)));
                    sum = sum.wrapping_mul(v);
                    arg_list = CDR(arg_list);
                    if !arg_list.is_null() {
                        first = eval(CAR(arg_list));
                    }
                    if arg_list.is_null() {
                        break;
                    }
                }
                ret = new_lisp_number(sum);
            }
        }
        29 => {
            // /
            let mut sum: i32 = 0;
            let mut first: i32 = 1;
            while !arg_list.is_null() {
                let mut i = eval(CAR(arg_list));
                let _r1 = PRef::new(&raw mut i);
                if item_type(i) != L_NUMBER {
                    lprint(i);
                    lbreak(b"/ only defined for numbers, cannot divide \0".as_ptr());
                    exit(0);
                } else if first != 0 {
                    sum = (*(i as *mut lisp_number)).num;
                    first = 0;
                } else {
                    sum /= (*(i as *mut lisp_number)).num;
                }
                arg_list = CDR(arg_list);
            }
            ret = new_lisp_number(sum);
        }
        9 => {
            // -
            let mut x = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            while !arg_list.is_null() {
                let v = lnumber_value(eval(CAR(arg_list)));
                x = x.wrapping_sub(v);
                arg_list = CDR(arg_list);
            }
            ret = new_lisp_number(x);
        }
        10 => {
            // if
            if !eval(CAR(arg_list)).is_null() {
                ret = eval(CAR(CDR(arg_list)));
            } else {
                arg_list = CDR(CDR(arg_list)); // check for a else part
                if !arg_list.is_null() {
                    ret = eval(CAR(arg_list));
                } else {
                    ret = null_mut();
                }
            }
        }
        63 | 11 => {
            // setf
            let mut set_to = eval(CAR(CDR(arg_list)));
            let mut i: *mut c_void = null_mut();
            let _r1 = PRef::new(&raw mut set_to);
            let _r2 = PRef::new(&raw mut i);
            i = CAR(arg_list);

            let x = item_type(set_to);
            match item_type(i) {
                L_SYMBOL => {
                    let sym = i as *mut lisp_symbol;
                    match item_type((*sym).value) {
                        L_NUMBER => {
                            if x == L_NUMBER && (*sym).value != l_undefined {
                                let v = lnumber_value(set_to);
                                (*((*sym).value as *mut lisp_number)).num = v;
                            } else {
                                (*sym).value = set_to;
                            }
                        }
                        L_OBJECT_VAR => {
                            l_obj_set((*((*sym).value as *mut lisp_object_var)).number, set_to);
                        }
                        _ => {
                            (*sym).value = set_to;
                        }
                    }
                    ret = (*sym).value;
                }
                L_CONS_CELL => {
                    // this better be an 'aref'
                    let mut car = (*(i as *mut cons_cell)).car;
                    if car == car_symbol {
                        car = eval(CAR(CDR(i)));
                        if car.is_null() || item_type(car) != L_CONS_CELL {
                            lprint(car);
                            lbreak(b"setq car : evaled object is not a cons cell\n\0".as_ptr());
                            exit(0);
                        }
                        (*(car as *mut cons_cell)).car = set_to;
                    } else if car == cdr_symbol {
                        car = eval(CAR(CDR(i)));
                        if car.is_null() || item_type(car) != L_CONS_CELL {
                            lprint(car);
                            lbreak(b"setq cdr : evaled object is not a cons cell\n\0".as_ptr());
                            exit(0);
                        }
                        (*(car as *mut cons_cell)).cdr = set_to;
                    } else if car == aref_symbol {
                        let mut a = eval(CAR(CDR(i)));
                        let _r1b = PRef::new(&raw mut a);
                        if item_type(a) != L_1D_ARRAY {
                            lprint(a);
                            lbreak(b"is not an array (aref)\n\0".as_ptr());
                            exit(0);
                        }
                        let num = lnumber_value(eval(CAR(CDR(CDR(i)))));
                        if num >= (*(a as *mut lisp_1d_array)).size as i32 || num < 0 {
                            lbreak(b"aref : value of bounds (%d)\n\0".as_ptr(), num);
                            exit(0);
                        }
                        let data = (a as *mut lisp_1d_array).add(1) as *mut *mut c_void;
                        *data.add(num as usize) = set_to;
                    } else {
                        lbreak(b"expected (aref, car, cdr, or symbol) in setq\n\0".as_ptr());
                        exit(0);
                    }
                    ret = set_to;
                }
                _ => {
                    lprint(i);
                    lbreak(b"setq/setf only defined for symbols and arrays now..\n\0".as_ptr());
                    exit(0);
                }
            }
        }
        12 => {
            // symbol-list
            ret = null_mut();
        }
        13 => {
            // assoc
            let mut item = eval(CAR(arg_list));
            let _r1 = PRef::new(&raw mut item);
            let mut list = eval(CAR(CDR(arg_list)));
            let _r2 = PRef::new(&raw mut list);
            ret = assoc(item, list);
        }
        20 | 14 => {
            // not is the same as null
            if eval(CAR(arg_list)).is_null() {
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        15 => {
            // acons
            let mut i1 = eval(CAR(arg_list));
            let i2 = eval(CAR(CDR(arg_list)));
            let _r1 = PRef::new(&raw mut i1);
            let cs = new_cons_cell();
            (*cs).car = i1;
            (*cs).cdr = i2;
            ret = cs as *mut c_void;
        }
        16 => {
            // pairlis
            let v = eval(CAR(arg_list));
            user_push(v);
            arg_list = CDR(arg_list);
            let v = eval(CAR(arg_list));
            user_push(v);
            arg_list = CDR(arg_list);
            let n3 = eval(CAR(arg_list));
            let n2 = user_pop();
            let n1 = user_pop();
            ret = pairlis(n1, n2, n3);
        }
        17 => {
            // let
            // make an a-list of new variable names and new values
            let mut var_list = CAR(arg_list);
            let mut block_list = CDR(arg_list);
            let _r1 = PRef::new(&raw mut block_list);
            let _r2 = PRef::new(&raw mut var_list);
            let stack_start = (*(&raw const l_user_stack)).son;

            while !var_list.is_null() {
                let var_name = CAR(CAR(var_list));
                if item_type(var_name) != L_SYMBOL {
                    lprint(var_name);
                    lbreak(b"should be a symbol (let)\n\0".as_ptr());
                    exit(0);
                }

                user_push((*(var_name as *mut lisp_symbol)).value);
                let v = eval(CAR(CDR(CAR(var_list))));
                (*(var_name as *mut lisp_symbol)).value = v;
                var_list = CDR(var_list);
            }

            // now evaluate each of the blocks with the new enviroment and return value
            // from the last block
            while !block_list.is_null() {
                ret = eval(CAR(block_list));
                block_list = CDR(block_list);
            }

            let mut cur_stack = stack_start;
            var_list = CAR(arg_list); // now restore the old symbol values
            while !var_list.is_null() {
                let var_name = CAR(CAR(var_list));
                (*(var_name as *mut lisp_symbol)).value = *(*(&raw const l_user_stack)).sdata.add(cur_stack as usize);
                cur_stack += 1;
                var_list = CDR(var_list);
            }
            (*(&raw mut l_user_stack)).son = stack_start; // restore the stack
        }
        18 => {
            // defun
            let symbol = CAR(arg_list);
            if item_type(symbol) != L_SYMBOL {
                lprint(symbol);
                lbreak(b" is not a symbol! (DEFUN)\n\0".as_ptr());
                exit(0);
            }

            if item_type(arg_list) != L_CONS_CELL {
                lprint(arg_list);
                lbreak(b"is not a lambda list (DEFUN)\n\0".as_ptr());
                exit(0);
            }
            let block_list = CDR(CDR(arg_list));

            let a = cache_reg_lisp_block(&raw mut CASH as *mut c_void, lcar(lcdr(arg_list)));
            let b = cache_reg_lisp_block(&raw mut CASH as *mut c_void, block_list);
            let ufun = new_lisp_user_function(a, b);
            set_symbol_function(symbol, ufun);
            ret = symbol;
        }
        19 => {
            // atom (no break in C: falls through into `and`, case 21)
            ret = lisp_atom(eval(CAR(arg_list)));
            ret = sys_and(arg_list);
        }
        21 => {
            // and
            ret = sys_and(arg_list);
        }
        22 => {
            // or
            ret = sys_or(arg_list);
        }
        23 => {
            // progn
            ret = eval_block(arg_list);
        }
        25 => {
            // concatenate
            ret = concatenate(arg_list);
        }
        26 => {
            // char-code
            let mut i = eval(CAR(arg_list));
            let _r1 = PRef::new(&raw mut i);
            ret = null_mut();
            match item_type(i) {
                L_CHARACTER => {
                    ret = new_lisp_number((*(i as *mut lisp_character)).ch as i32);
                }
                L_STRING => {
                    // char is signed: sign extended into the long
                    ret = new_lisp_number(*lstring_value(i) as i8 as i32);
                }
                _ => {
                    lprint(i);
                    lbreak(b" is not character type\n\0".as_ptr());
                    exit(0);
                }
            }
        }
        27 => {
            // code-char
            let mut i = eval(CAR(arg_list));
            let _r1 = PRef::new(&raw mut i);
            if item_type(i) != L_NUMBER {
                lprint(i);
                lbreak(b" is not number type\n\0".as_ptr());
                exit(0);
            }
            ret = new_lisp_character((*(i as *mut lisp_number)).num as u16);
        }
        30 => {
            // cond
            let mut block_list = CAR(arg_list);
            let _r1 = PRef::new(&raw mut block_list);
            if block_list.is_null() {
                ret = null_mut();
            } else {
                ret = null_mut();
                while !block_list.is_null() {
                    if !eval(lcar(CAR(block_list))).is_null() {
                        ret = eval(CAR(CDR(CAR(block_list))));
                    }
                    block_list = CDR(block_list);
                }
            }
        }
        31 => {
            // select
            let mut selector = eval(CAR(arg_list));
            let mut sel = CDR(arg_list);
            let _r1 = PRef::new(&raw mut selector);
            let _r2 = PRef::new(&raw mut sel);
            while !sel.is_null() {
                let e = eval(CAR(CAR(sel)));
                if !lisp_equal(selector, e).is_null() {
                    sel = CDR(CAR(sel));
                    while !sel.is_null() {
                        ret = eval(CAR(sel));
                        sel = CDR(sel);
                    }
                    sel = null_mut();
                } else {
                    sel = CDR(sel);
                }
            }
        }
        32 => {
            // function
            ret = lookup_symbol_function(eval(CAR(arg_list)));
        }
        33 => {
            // mapcar (falls through into funcall, case 34)
            ret = mapcar(arg_list);
            ret = sys_funcall(arg_list);
        }
        34 => {
            // funcall
            ret = sys_funcall(arg_list);
        }
        35 => {
            // >
            let n1 = lnumber_value(eval(CAR(arg_list)));
            let n2 = lnumber_value(eval(CAR(CDR(arg_list))));
            if n1 > n2 {
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        36 => {
            // <
            let n1 = lnumber_value(eval(CAR(arg_list)));
            let n2 = lnumber_value(eval(CAR(CDR(arg_list))));
            if n1 < n2 {
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        47 => {
            // >=
            let n1 = lnumber_value(eval(CAR(arg_list)));
            let n2 = lnumber_value(eval(CAR(CDR(arg_list))));
            if n1 >= n2 {
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        48 => {
            // <=
            let n1 = lnumber_value(eval(CAR(arg_list)));
            let n2 = lnumber_value(eval(CAR(CDR(arg_list))));
            if n1 <= n2 {
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        37 => {
            // tmp-space
            tmp_space();
            ret = true_symbol;
        }
        38 => {
            // perm-space
            perm_space();
            ret = true_symbol;
        }
        39 => {
            // symbol-name
            let symb = eval(CAR(arg_list));
            if item_type(symb) != L_SYMBOL {
                lprint(symb);
                lbreak(b" is not a symbol (symbol-name)\n\0".as_ptr());
                exit(0);
            }
            ret = (*(symb as *mut lisp_symbol)).name;
        }
        40 => {
            // trace
            trace_level += 1;
            if !arg_list.is_null() {
                trace_print_level = lnumber_value(eval(CAR(arg_list)));
            }
            ret = true_symbol;
        }
        41 => {
            // untrace
            if trace_level > 0 {
                trace_level -= 1;
                ret = true_symbol;
            } else {
                ret = null_mut();
            }
        }
        42 => {
            // digitstr
            let mut tmp = [0u8; 50];
            let mut num = lnumber_value(eval(CAR(arg_list)));
            let mut dig = lnumber_value(eval(CAR(CDR(arg_list))));
            let mut tp: *mut u8 = tmp.as_mut_ptr().add(49);
            *tp = 0;
            tp = tp.sub(1);
            while num != 0 {
                let d = num % 10;
                *tp = (d + b'0' as i32) as u8;
                tp = tp.sub(1);
                num /= 10;
                dig -= 1;
            }
            while dig != 0 {
                dig -= 1;
                *tp = b'0';
                tp = tp.sub(1);
            }
            ret = new_lisp_string(tp.add(1));
        }
        98 | 66 | 43 => {
            // compile-file / load / local_load
            ret = sys_load((*fun).fun_number as i32, arg_list);
        }
        44 => {
            // abs
            ret = new_lisp_number(lnumber_value(eval(CAR(arg_list))).wrapping_abs());
        }
        45 => {
            // min
            let x = lnumber_value(eval(CAR(arg_list)));
            let y = lnumber_value(eval(CAR(CDR(arg_list))));
            if x < y {
                ret = new_lisp_number(x);
            } else {
                ret = new_lisp_number(y);
            }
        }
        46 => {
            // max
            let x = lnumber_value(eval(CAR(arg_list)));
            let y = lnumber_value(eval(CAR(CDR(arg_list))));
            if x > y {
                ret = new_lisp_number(x);
            } else {
                ret = new_lisp_number(y);
            }
        }
        49 => {
            // backquote
            ret = backquote_eval(CAR(arg_list));
        }
        50 => {
            // comma
            lprint(arg_list);
            lbreak(b"comma is illegal outside of backquote\n\0".as_ptr());
            exit(0);
        }
        51 => {
            // nth
            let x = lnumber_value(eval(CAR(arg_list)));
            ret = nth(x, eval(CAR(CDR(arg_list))));
        }
        52 => {
            resize_tmp(lnumber_value(eval(CAR(arg_list))));
        }
        53 => {
            resize_perm(lnumber_value(eval(CAR(arg_list))));
        }
        54 => {
            ret = new_lisp_fixed_point(lisp_cos(lnumber_value(eval(CAR(arg_list)))));
        }
        55 => {
            ret = new_lisp_fixed_point(lisp_sin(lnumber_value(eval(CAR(arg_list)))));
        }
        56 => {
            // atan2
            let y = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            let x = lnumber_value(eval(CAR(arg_list)));
            ret = new_lisp_number(lisp_atan2(y, x));
        }
        57 => {
            // enum
            let sp = current_space;
            current_space = PERM_SPACE;
            let mut x: i32 = 0;
            while !arg_list.is_null() {
                let mut sym = eval(CAR(arg_list));
                let _r1 = PRef::new(&raw mut sym);
                match item_type(sym) {
                    L_SYMBOL => {
                        let v = new_lisp_number(x);
                        (*(sym as *mut lisp_symbol)).value = v;
                    }
                    L_CONS_CELL => {
                        let mut s = eval(CAR(sym));
                        let _r1b = PRef::new(&raw mut s);
                        if item_type(s) != L_SYMBOL {
                            lprint(arg_list);
                            lbreak(b"expecting (sybmol value) for enum\n\0".as_ptr());
                            exit(0);
                        }
                        x = lnumber_value(eval(CAR(CDR(sym))));
                        let v = new_lisp_number(x);
                        (*(sym as *mut lisp_symbol)).value = v;
                    }
                    _ => {
                        lprint(arg_list);
                        lbreak(b"expecting symbol or (symbol value) in enum\n\0".as_ptr());
                        exit(0);
                    }
                }
                arg_list = CDR(arg_list);
                x = x.wrapping_add(1);
            }
            current_space = sp;
        }
        58 => {
            // quit
            exit(0);
        }
        59 => {
            // eval
            ret = eval(eval(CAR(arg_list)));
        }
        60 => {
            // break
            lbreak(b"User break\0".as_ptr());
        }
        61 => {
            // mod
            let x = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            let mut y = lnumber_value(eval(CAR(arg_list)));
            if y == 0 {
                lbreak(b"mod : division by zero\n\0".as_ptr());
                y = 1;
            }
            ret = new_lisp_number(x % y);
        }
        64 => {
            // for: the C++ declares `void *ret` again here, so the outer ret is never set
            let mut bind_var = CAR(arg_list);
            arg_list = CDR(arg_list);
            let _r1 = PRef::new(&raw mut bind_var);
            if item_type(bind_var) != L_SYMBOL {
                lbreak(b"expecting for iterator to be a symbol\n\0".as_ptr());
                exit(1);
            }

            if CAR(arg_list) != in_symbol {
                lbreak(b"expecting in after 'for iterator'\n\0".as_ptr());
                exit(1);
            }
            arg_list = CDR(arg_list);

            let mut ilist = eval(CAR(arg_list));
            arg_list = CDR(arg_list);
            let _r2 = PRef::new(&raw mut ilist);

            if CAR(arg_list) != do_symbol {
                lbreak(b"expecting do after 'for iterator in list'\n\0".as_ptr());
                exit(1);
            }
            arg_list = CDR(arg_list);

            let mut block: *mut c_void = null_mut();
            let mut inner_ret: *mut c_void = null_mut();
            let _r3 = PRef::new(&raw mut block);
            user_push(symbol_value(bind_var)); // save old symbol value
            while !ilist.is_null() {
                (*(bind_var as *mut lisp_symbol)).value = CAR(ilist);
                block = arg_list;
                while !block.is_null() {
                    inner_ret = eval(CAR(block));
                    block = CDR(block);
                }
                ilist = CDR(ilist);
            }
            let saved = user_pop();
            (*(bind_var as *mut lisp_symbol)).value = saved;
            let _ = inner_ret;
        }
        65 => {
            // open_file (with-open-file style: evaluates the body into a file)
            let old_file = current_print_file;
            let mut str1 = eval(CAR(arg_list));
            let _r1 = PRef::new(&raw mut str1);
            let str2 = eval(CAR(CDR(arg_list)));

            current_print_file = open_file(lstring_value(str1), lstring_value(str2));

            if abuse_bfile_open_failure(current_print_file as *mut crate::types::bfile::bFILE) == 0 {
                while !arg_list.is_null() {
                    ret = eval(CAR(arg_list));
                    arg_list = CDR(arg_list);
                }
            }
            abuse_bfile_delete(current_print_file as *mut crate::types::bfile::bFILE);
            current_print_file = old_file;
        }
        67 => {
            // bit-and
            let mut first = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            while !arg_list.is_null() {
                first &= lnumber_value(eval(CAR(arg_list)));
                arg_list = CDR(arg_list);
            }
            ret = new_lisp_number(first);
        }
        68 => {
            // bit-or
            let mut first = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            while !arg_list.is_null() {
                first |= lnumber_value(eval(CAR(arg_list)));
                arg_list = CDR(arg_list);
            }
            ret = new_lisp_number(first);
        }
        69 => {
            // bit-xor
            let mut first = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            while !arg_list.is_null() {
                first ^= lnumber_value(eval(CAR(arg_list)));
                arg_list = CDR(arg_list);
            }
            ret = new_lisp_number(first);
        }
        70 => {
            // make-array
            let l = lnumber_value(eval(CAR(arg_list)));
            if l >= 2 << 16 || l <= 0 {
                lbreak(b"bad array size %d\n\0".as_ptr(), l);
                exit(0);
            }
            ret = new_lisp_1d_array(l as u16, CDR(arg_list));
        }
        71 => {
            // aref
            let x = lnumber_value(eval(CAR(CDR(arg_list))));
            ret = lget_array_element(eval(CAR(arg_list)), x);
        }
        72 => {
            // if-1progn
            if !eval(CAR(arg_list)).is_null() {
                ret = eval_block(CAR(CDR(arg_list)));
            } else {
                ret = eval(CAR(CDR(CDR(arg_list))));
            }
        }
        73 => {
            // if-2progn
            if !eval(CAR(arg_list)).is_null() {
                ret = eval(CAR(CDR(arg_list)));
            } else {
                ret = eval_block(CAR(CDR(CDR(arg_list))));
            }
        }
        74 => {
            // if-12progn
            if !eval(CAR(arg_list)).is_null() {
                ret = eval_block(CAR(CDR(arg_list)));
            } else {
                ret = eval_block(CAR(CDR(CDR(arg_list))));
            }
        }
        75 => {
            // eq0
            let v = eval(CAR(arg_list));
            if item_type(v) != L_NUMBER || (*(v as *mut lisp_number)).num != 0 {
                ret = null_mut();
            } else {
                ret = true_symbol;
            }
        }
        76 => {
            // preport: L_PROFILE only, empty here
        }
        77 => {
            // search
            let mut arg1 = eval(CAR(arg_list));
            arg_list = CDR(arg_list);
            let _r1 = PRef::new(&raw mut arg1); // protect this refrence
            let haystack = lstring_value(eval(CAR(arg_list)));
            let needle = lstring_value(arg1);

            let find = strstr(haystack, needle);
            if !find.is_null() {
                ret = new_lisp_number(find.offset_from(haystack) as i32);
            } else {
                ret = null_mut();
            }
        }
        78 => {
            // elt
            let mut arg1 = eval(CAR(arg_list));
            arg_list = CDR(arg_list);
            let _r1 = PRef::new(&raw mut arg1); // protect this refrence
            let x = lnumber_value(eval(CAR(arg_list)));
            let st = lstring_value(arg1);
            if x < 0 || (x as usize) >= strlen(st) {
                lbreak(b"elt : out of range of string\n\0".as_ptr());
                ret = null_mut();
            } else {
                ret = new_lisp_character((*st.add(x as usize) as i8 as i32) as u16);
            }
        }
        79 => {
            // listp
            return if item_type_of_eval(CAR(arg_list)) == L_CONS_CELL { true_symbol } else { null_mut() };
        }
        80 => {
            // numberp
            let t = item_type_of_eval(CAR(arg_list));
            if t == L_NUMBER || t == L_FIXED_POINT {
                return true_symbol;
            } else {
                return null_mut();
            }
        }
        81 => {
            // do
            let mut init_var = CAR(arg_list);
            let _r1 = PRef::new(&raw mut init_var);
            let ustack_start = (*(&raw const l_user_stack)).son;
            let mut sym: *mut c_void = null_mut();
            let _r2 = PRef::new(&raw mut sym);

            // check to make sure iter vars are symbol and push old values
            init_var = CAR(arg_list);
            while !init_var.is_null() {
                sym = CAR(CAR(init_var));
                if item_type(sym) != L_SYMBOL {
                    lbreak(b"expecting symbol name for iteration var\n\0".as_ptr());
                    exit(0);
                }
                user_push(symbol_value(sym));
                init_var = CDR(init_var);
            }

            let mut do_evaled = (*(&raw mut l_user_stack)).sdata.add((*(&raw const l_user_stack)).son as usize);
            // push all of the init forms, so we can set the symbol
            init_var = CAR(arg_list);
            while !init_var.is_null() {
                let v = eval(CAR(CDR(CAR(init_var))));
                user_push(v);
                init_var = CDR(init_var);
            }

            // now set all the symbols
            init_var = CAR(arg_list);
            while !init_var.is_null() {
                sym = CAR(CAR(init_var));
                set_symbol_value(sym, *do_evaled as *mut c_void);
                init_var = CDR(init_var);
                do_evaled = do_evaled.add(1);
            }

            let mut i: i32;
            loop {
                i = (!eval(CAR(CAR(CDR(arg_list)))).is_null()) as i32;
                if i == 0 {
                    eval_block(CDR(CDR(arg_list)));
                    init_var = CAR(arg_list);
                    while !init_var.is_null() {
                        eval(CAR(CDR(CDR(CAR(init_var)))));
                        init_var = CDR(init_var);
                    }
                }
                if i != 0 {
                    break;
                }
            }

            ret = eval(CAR(CDR(CAR(CDR(arg_list)))));

            // restore old values for symbols
            do_evaled = (*(&raw mut l_user_stack)).sdata.add(ustack_start as usize);
            init_var = CAR(arg_list);
            while !init_var.is_null() {
                sym = CAR(CAR(init_var));
                set_symbol_value(sym, *do_evaled as *mut c_void);
                init_var = CDR(init_var);
                do_evaled = do_evaled.add(1);
            }

            (*(&raw mut l_user_stack)).son = ustack_start;
        }
        82 => {
            // gc
            collect_space(current_space);
        }
        83 => {
            // schar
            let s = lstring_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            let x = lnumber_value(eval(CAR(arg_list)));

            if (x as u32 as usize) >= strlen(s) {
                lbreak(b"SCHAR: index %d should be less than the length of the string\n\0".as_ptr(), x);
                exit(0);
            } else if x < 0 {
                lbreak(b"SCHAR: index should not be negative\n\0".as_ptr());
                exit(0);
            }
            return new_lisp_character((*s.add(x as usize) as i8 as i32) as u16);
        }
        84 => {
            // symbolp
            if item_type_of_eval(CAR(arg_list)) == L_SYMBOL {
                return true_symbol;
            } else {
                return null_mut();
            }
        }
        85 => {
            // num2str
            let mut str_ = [0u8; 10];
            let v = lnumber_value(eval(CAR(arg_list)));
            sprintf(str_.as_mut_ptr(), b"%d\0".as_ptr(), v);
            ret = new_lisp_string(str_.as_mut_ptr());
        }
        86 => {
            // nconc
            let mut l1 = eval(CAR(arg_list));
            arg_list = CDR(arg_list);
            let _r1 = PRef::new(&raw mut l1);
            let mut first = l1;
            let _r2 = PRef::new(&raw mut first);

            if l1.is_null() {
                l1 = eval(CAR(arg_list));
                first = l1;
                arg_list = CDR(arg_list);
            }

            if item_type(l1) != L_CONS_CELL {
                lprint(l1);
                lbreak(b"first arg should be a list\n\0".as_ptr());
            }
            loop {
                let mut next = l1;
                while !next.is_null() {
                    l1 = next;
                    next = lcdr(next);
                }
                let v = eval(CAR(arg_list));
                (*(l1 as *mut cons_cell)).cdr = v;
                arg_list = CDR(arg_list);
                if arg_list.is_null() {
                    break;
                }
            }
            ret = first;
        }
        87 => {
            ret = CAR(eval(CAR(arg_list)));
        }
        88 => {
            ret = CAR(CDR(eval(CAR(arg_list))));
        }
        89 => {
            ret = CAR(CDR(CDR(eval(CAR(arg_list)))));
        }
        90 => {
            ret = CAR(CDR(CDR(CDR(eval(CAR(arg_list))))));
        }
        91 => {
            ret = CAR(CDR(CDR(CDR(CDR(eval(CAR(arg_list)))))));
        }
        92 => {
            ret = CAR(CDR(CDR(CDR(CDR(CDR(eval(CAR(arg_list))))))));
        }
        93 => {
            ret = CAR(CDR(CDR(CDR(CDR(CDR(CDR(eval(CAR(arg_list)))))))));
        }
        94 => {
            ret = CAR(CDR(CDR(CDR(CDR(CDR(CDR(CDR(eval(CAR(arg_list))))))))));
        }
        95 => {
            ret = CAR(CDR(CDR(CDR(CDR(CDR(CDR(CDR(CDR(eval(CAR(arg_list)))))))))));
        }
        96 => {
            ret = CAR(CDR(CDR(CDR(CDR(CDR(CDR(CDR(CDR(CDR(eval(CAR(arg_list))))))))))));
        }
        97 => {
            // substr
            let x1 = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            let x2 = lnumber_value(eval(CAR(arg_list)));
            arg_list = CDR(arg_list);
            let mut st = eval(CAR(arg_list));
            let _r1 = PRef::new(&raw mut st);

            if x1 < 0 || x1 > x2 || (x2 as usize) >= strlen(lstring_value(st)) {
                lbreak(b"substr : bad x1 or x2 value\0".as_ptr());
            }

            let s = new_lisp_string_size(x2.wrapping_sub(x1).wrapping_add(2));
            if x2 != x1 {
                memcpy(
                    lstring_value(s) as *mut c_void,
                    lstring_value(st).add(x1 as usize) as *const c_void,
                    (x2 - x1 + 1) as usize,
                );
            }

            *lstring_value(s).add((x2 - x1 + 1) as usize) = 0;
            ret = s;
        }
        99 => {
            // (unregistered: function number 99 is not in sys_funcs)
            let mut r: *mut c_void = null_mut();
            let mut rstart: *mut c_void = null_mut();
            let _r1 = PRef::new(&raw mut r);
            let _r2 = PRef::new(&raw mut rstart);
            while !arg_list.is_null() {
                let q = eval(CAR(arg_list));
                if rstart.is_null() {
                    rstart = q;
                }
                while !r.is_null() && !CDR(r).is_null() {
                    r = CDR(r);
                }
                (*(r as *mut cons_cell)).cdr = q;
                arg_list = CDR(arg_list);
            }
            return rstart;
        }
        _ => {
            dprintf(
                b"Undefined system function number %d\n\0".as_ptr(),
                (*fun).fun_number as i32,
            );
        }
    }
    ret
}

/// `lisp.c:2859`
#[export_name = "_Z9tmp_spacev"]
pub unsafe extern "C" fn tmp_space() {
    current_space = TMP_SPACE;
}

/// `lisp.c:2864`
#[export_name = "_Z10perm_spacev"]
pub unsafe extern "C" fn perm_space() {
    current_space = PERM_SPACE;
}

/// `lisp.c:2869`
#[export_name = "_Z14use_user_spacePvl"]
pub unsafe extern "C" fn use_user_space(addr: *mut c_void, size: i32) {
    current_space = 2;
    free_space[USER_SPACE as usize] = addr as *mut u8;
    space[USER_SPACE as usize] = addr as *mut u8;
    space_size[USER_SPACE as usize] = size;
}

/// `lisp.c:2877`
#[export_name = "_Z13eval_user_funP11lisp_symbolPv"]
pub unsafe extern "C" fn eval_user_fun(sym: *mut c_void, mut arg_list: *mut c_void) -> *mut c_void {
    let mut ret: *mut c_void = null_mut();
    let _ref1 = PRef::new(&raw mut ret);

    if item_type(sym) != L_SYMBOL {
        lprint(sym);
        lbreak(b"EVAL : is not a function name (not symbol either)\0".as_ptr());
        exit(0);
    }

    let fun = (*(sym as *mut lisp_symbol)).function as *mut lisp_user_function;

    if item_type(fun as *mut c_void) != L_USER_FUNCTION {
        lprint(sym);
        lbreak(b"is not a user defined function\n\0".as_ptr());
    }

    let mut fun_arg_list = cache_lblock(&raw mut CASH as *mut c_void, (*fun).alist);
    let mut block_list = cache_lblock(&raw mut CASH as *mut c_void, (*fun).blist);
    let _r9 = PRef::new(&raw mut block_list);
    let _r10 = PRef::new(&raw mut fun_arg_list);

    // mark the start start, so we can restore when done
    let stack_start = (*(&raw const l_user_stack)).son;

    // first push all of the old symbol values
    let mut f_arg = fun_arg_list;
    let _r18 = PRef::new(&raw mut f_arg);
    let _r19 = PRef::new(&raw mut arg_list);
    while !f_arg.is_null() {
        user_push((*(CAR(f_arg) as *mut lisp_symbol)).value);
        f_arg = CDR(f_arg);
    }

    // open block so that local vars aren't saved on the stack
    {
        let new_start = (*(&raw const l_user_stack)).son;
        let mut i = new_start;
        // now push all the values we wish to gather
        f_arg = fun_arg_list;
        while !f_arg.is_null() {
            if arg_list.is_null() {
                lprint(sym);
                lbreak(b"too few parameter to function\n\0".as_ptr());
                exit(0);
            }
            let v = eval(CAR(arg_list));
            user_push(v);
            f_arg = CDR(f_arg);
            arg_list = CDR(arg_list);
        }

        // now store all the values and put them into the symbols
        f_arg = fun_arg_list;
        while !f_arg.is_null() {
            (*(CAR(f_arg) as *mut lisp_symbol)).value = *(*(&raw const l_user_stack)).sdata.add(i as usize);
            i += 1;
            f_arg = CDR(f_arg);
        }

        (*(&raw mut l_user_stack)).son = new_start;
    }

    if !f_arg.is_null() {
        lprint(sym);
        lbreak(b"too many parameter to function\n\0".as_ptr());
        exit(0);
    }

    // now evaluate the function block
    while !block_list.is_null() {
        ret = eval(CAR(block_list));
        block_list = CDR(block_list);
    }

    let mut cur_stack = stack_start;
    f_arg = fun_arg_list;
    while !f_arg.is_null() {
        (*(CAR(f_arg) as *mut lisp_symbol)).value = *(*(&raw const l_user_stack)).sdata.add(cur_stack as usize);
        cur_stack += 1;
        f_arg = CDR(f_arg);
    }

    (*(&raw mut l_user_stack)).son = stack_start;

    ret
}

/// `lisp.c:2984`
#[export_name = "_Z4evalPv"]
pub unsafe extern "C" fn eval(mut prog: *mut c_void) -> *mut c_void {
    let mut ret: *mut c_void = null_mut();
    let _ref1 = PRef::new(&raw mut prog);

    let tstart = trace_level;

    if trace_level != 0 {
        if trace_level <= trace_print_level {
            dprintf(
                b"%d (%d,%d,%d) TRACE : \0".as_ptr(),
                trace_level,
                space_size[PERM_SPACE as usize]
                    .wrapping_sub((free_space[PERM_SPACE as usize] as isize - space[PERM_SPACE as usize] as isize) as i32),
                space_size[TMP_SPACE as usize]
                    .wrapping_sub((free_space[TMP_SPACE as usize] as isize - space[TMP_SPACE as usize] as isize) as i32),
                (*(&raw const l_ptr_stack)).son,
            );
            lprint(prog);

            dprintf(b"\n\0".as_ptr());
        }
        trace_level += 1;
    }
    if !prog.is_null() {
        match item_type(prog) {
            L_BAD_CELL => {
                lbreak(b"error : eval on a bad cell\n\0".as_ptr());
                exit(0);
            }
            L_CHARACTER | L_STRING | L_NUMBER | L_POINTER | L_FIXED_POINT => {
                ret = prog;
            }
            L_SYMBOL => {
                if prog == true_symbol {
                    ret = prog;
                } else {
                    ret = lookup_symbol_value(prog);
                    if item_type(ret) == L_OBJECT_VAR {
                        ret = l_obj_get((*(ret as *mut lisp_object_var)).number);
                    }
                }
            }
            L_CONS_CELL => {
                ret = eval_function(CAR(prog), CDR(prog));
            }
            _ => {
                fprintf(stderr, b"shouldn't happen\n\0".as_ptr());
            }
        }
    }
    if tstart != 0 {
        trace_level -= 1;
        if trace_level <= trace_print_level {
            dprintf(
                b"%d (%d,%d,%d) TRACE ==> \0".as_ptr(),
                trace_level,
                space_size[PERM_SPACE as usize]
                    .wrapping_sub((free_space[PERM_SPACE as usize] as isize - space[PERM_SPACE as usize] as isize) as i32),
                space_size[TMP_SPACE as usize]
                    .wrapping_sub((free_space[TMP_SPACE as usize] as isize - space[TMP_SPACE as usize] as isize) as i32),
                (*(&raw const l_ptr_stack)).son,
            );
        }
        lprint(ret);
        dprintf(b"\n\0".as_ptr());
    }

    ret
}

/// `lisp.c:3121`
#[export_name = "_Z13total_symbolsv"]
pub unsafe extern "C" fn total_symbols() -> i32 {
    ltotal_syms
}

/// `lisp.c:3126`
#[export_name = "_Z11resize_permi"]
pub unsafe extern "C" fn resize_perm(new_size: i32) {
    let used = free_space[PERM_SPACE as usize] as isize - space[PERM_SPACE as usize] as isize;
    if (new_size as isize) < used {
        lbreak(b"resize perm : %d is to small to hold current heap\n\0".as_ptr(), new_size);
        exit(0);
    } else if new_size > space_size[PERM_SPACE as usize] {
        lbreak(b"Only smaller resizes allowed for now.\n\0".as_ptr());
        exit(0);
    } else {
        dprintf(b"doesn't work yet!\n\0".as_ptr());
    }
}

/// `lisp.c:3140`
#[export_name = "_Z10resize_tmpi"]
pub unsafe extern "C" fn resize_tmp(new_size: i32) {
    let used = free_space[TMP_SPACE as usize] as isize - space[TMP_SPACE as usize] as isize;
    if (new_size as isize) < used {
        lbreak(b"resize perm : %d is to small to hold current heap\n\0".as_ptr(), new_size);
        exit(0);
    } else if new_size > space_size[TMP_SPACE as usize] {
        printf(b"Only smaller resizes allowed for now.\n\0".as_ptr());
        exit(0);
    } else if free_space[TMP_SPACE as usize] == space[TMP_SPACE as usize] {
        let p = jrealloc(space[TMP_SPACE as usize] as *mut c_void, new_size, b"lisp tmp space\0".as_ptr()) as *mut u8;
        free_space[TMP_SPACE as usize] = p;
        space[TMP_SPACE as usize] = p;
        space_size[TMP_SPACE as usize] = new_size;
        dprintf(b"Lisp : tmp space resized to %d\n\0".as_ptr(), new_size);
    } else {
        dprintf(b"Lisp :tmp not empty, cannot resize\n\0".as_ptr());
    }
}

// lisp.c:3098-3117 tables (generated from the C source)
#[export_name = "sys_funcs"]
pub static mut sys_funcs: [*const u8; 99] = [
    b"print\0".as_ptr(), b"car\0".as_ptr(), b"cdr\0".as_ptr(), b"length\0".as_ptr(), b"list\0".as_ptr(), b"cons\0".as_ptr(),
    b"quote\0".as_ptr(), b"eq\0".as_ptr(), b"+\0".as_ptr(), b"-\0".as_ptr(), b"if\0".as_ptr(), b"setf\0".as_ptr(),
    b"symbol-list\0".as_ptr(), b"assoc\0".as_ptr(), b"null\0".as_ptr(), b"acons\0".as_ptr(), b"pairlis\0".as_ptr(), b"let\0".as_ptr(),
    b"defun\0".as_ptr(), b"atom\0".as_ptr(), b"not\0".as_ptr(), b"and\0".as_ptr(), b"or\0".as_ptr(), b"progn\0".as_ptr(),
    b"equal\0".as_ptr(), b"concatenate\0".as_ptr(), b"char-code\0".as_ptr(), b"code-char\0".as_ptr(), b"*\0".as_ptr(), b"/\0".as_ptr(),
    b"cond\0".as_ptr(), b"select\0".as_ptr(), b"function\0".as_ptr(), b"mapcar\0".as_ptr(), b"funcall\0".as_ptr(), b">\0".as_ptr(),
    b"<\0".as_ptr(), b"tmp-space\0".as_ptr(), b"perm-space\0".as_ptr(), b"symbol-name\0".as_ptr(), b"trace\0".as_ptr(), b"untrace\0".as_ptr(),
    b"digstr\0".as_ptr(), b"compile-file\0".as_ptr(), b"abs\0".as_ptr(), b"min\0".as_ptr(), b"max\0".as_ptr(), b">=\0".as_ptr(),
    b"<=\0".as_ptr(), b"backquote\0".as_ptr(), b"comma\0".as_ptr(), b"nth\0".as_ptr(), b"resize-tmp\0".as_ptr(), b"resize-perm\0".as_ptr(),
    b"cos\0".as_ptr(), b"sin\0".as_ptr(), b"atan2\0".as_ptr(), b"enum\0".as_ptr(), b"quit\0".as_ptr(), b"eval\0".as_ptr(),
    b"break\0".as_ptr(), b"mod\0".as_ptr(), b"write_profile\0".as_ptr(), b"setq\0".as_ptr(), b"for\0".as_ptr(), b"open_file\0".as_ptr(),
    b"load\0".as_ptr(), b"bit-and\0".as_ptr(), b"bit-or\0".as_ptr(), b"bit-xor\0".as_ptr(), b"make-array\0".as_ptr(), b"aref\0".as_ptr(),
    b"if-1progn\0".as_ptr(), b"if-2progn\0".as_ptr(), b"if-12progn\0".as_ptr(), b"eq0\0".as_ptr(), b"preport\0".as_ptr(), b"search\0".as_ptr(),
    b"elt\0".as_ptr(), b"listp\0".as_ptr(), b"numberp\0".as_ptr(), b"do\0".as_ptr(), b"gc\0".as_ptr(), b"schar\0".as_ptr(),
    b"symbolp\0".as_ptr(), b"num2str\0".as_ptr(), b"nconc\0".as_ptr(), b"first\0".as_ptr(), b"second\0".as_ptr(), b"third\0".as_ptr(),
    b"fourth\0".as_ptr(), b"fifth\0".as_ptr(), b"sixth\0".as_ptr(), b"seventh\0".as_ptr(), b"eighth\0".as_ptr(), b"ninth\0".as_ptr(),
    b"tenth\0".as_ptr(), b"substr\0".as_ptr(), b"local_load\0".as_ptr(),
];

#[export_name = "sys_args"]
pub static mut sys_args: [i16; 198] = [
    1, -1, 1, 1, 1, 1, 0, -1, 0, -1, 2, 2,
    1, 1, 2, 2, 0, -1, 1, -1, 2, 3, 2, 2,
    0, 0, 2, 2, 1, 1, 2, 2, 2, 2, 1, -1,
    2, -1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1,
    2, 2, 1, -1, 1, 1, 1, 1, -1, -1, 1, -1,
    -1, -1, 1, -1, 1, 1, 2, -1, 1, -1, 2, 2,
    2, 2, 0, 0, 0, 0, 1, 1, 0, -1, 0, -1,
    2, 2, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2,
    2, 2, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1,
    1, 1, 1, 1, 2, 2, 1, -1, 0, 0, 1, 1,
    0, 0, 2, 2, 1, 1, 2, 2, 4, -1, 2, -1,
    1, 1, 1, -1, 1, -1, 1, -1, 1, -1, 2, 2,
    2, 3, 2, 3, 2, 3, 1, 1, 1, 1, 2, 2,
    2, 2, 1, 1, 1, 1, 2, 3, 0, 0, 2, 2,
    1, 1, 1, 1, 2, -1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 3, 3, 1, 1,
];

/// `lisp.c:3159`
#[export_name = "_Z9lisp_initll"]
pub unsafe extern "C" fn lisp_init(perm_size: i32, tmp_size: i32) {
    lsym_root = null_mut();
    total_user_functions = 0;
    let p = jmalloc(perm_size, b"lisp perm space\0".as_ptr()) as *mut u8;
    free_space[0] = p;
    space[0] = p;
    space_size[0] = perm_size;

    let t = jmalloc(tmp_size, b"lisp tmp space\0".as_ptr()) as *mut u8;
    free_space[1] = t;
    space[1] = t;
    space_size[1] = tmp_size;

    current_space = PERM_SPACE;

    l_comp_init();
    let mut i: i32 = 0;
    while i < TOTAL_SYS_FUNCS {
        add_sys_function(
            sys_funcs[i as usize] as *mut u8,
            sys_args[(i * 2) as usize],
            sys_args[(i * 2 + 1) as usize],
            i as i16,
        );
        i += 1;
    }
    clisp_init();
    current_space = TMP_SPACE;
    dprintf(
        b"Lisp : %d symbols defined, %d system functions, %d pre-compiled functions\n\0".as_ptr(),
        total_symbols(),
        TOTAL_SYS_FUNCS,
        total_user_functions,
    );
}

/// `lisp.c:3184`
#[export_name = "_Z11lisp_uninitv"]
pub unsafe extern "C" fn lisp_uninit() {
    jfree(space[0] as *mut c_void);
    jfree(space[1] as *mut c_void);
    ldelete_syms(lsym_root);
    lsym_root = null_mut();
    ltotal_syms = 0;
}

/// `lisp.c:3193`
#[export_name = "_Z9clear_tmpv"]
pub unsafe extern "C" fn clear_tmp() {
    free_space[TMP_SPACE as usize] = space[TMP_SPACE as usize];
}

/// `lisp.c:3198`
#[export_name = "_Z11symbol_namePv"]
pub unsafe extern "C" fn symbol_name(symbol: *mut c_void) -> *mut c_void {
    (*(symbol as *mut lisp_symbol)).name
}

/// `lisp.c:3204`
#[export_name = "_Z17set_symbol_numberPvl"]
pub unsafe extern "C" fn set_symbol_number(symbol: *mut c_void, num: i32) -> *mut c_void {
    if item_type(symbol) != L_SYMBOL {
        lprint(symbol);
        lbreak(b"is not a symbol\n\0".as_ptr());
        exit(0);
    }
    let s = symbol as *mut lisp_symbol;
    if (*s).value != l_undefined && item_type((*s).value) == L_NUMBER {
        (*((*s).value as *mut lisp_number)).num = num;
    } else {
        let v = new_lisp_number(num);
        (*s).value = v;
    }
    (*s).value
}

/// `lisp.c:3223`
#[export_name = "_Z16set_symbol_valuePvS_"]
pub unsafe extern "C" fn set_symbol_value_c(symbol: *mut c_void, value: *mut c_void) -> *mut c_void {
    if item_type(symbol) != L_SYMBOL {
        lprint(symbol);
        lbreak(b"is not a symbol\n\0".as_ptr());
        exit(0);
    }
    (*(symbol as *mut lisp_symbol)).value = value;
    value
}

/// `lisp.c:3237`
#[export_name = "_Z15symbol_functionPv"]
pub unsafe extern "C" fn symbol_function(symbol: *mut c_void) -> *mut c_void {
    if item_type(symbol) != L_SYMBOL {
        lprint(symbol);
        lbreak(b"is not a symbol\n\0".as_ptr());
        exit(0);
    }
    (*(symbol as *mut lisp_symbol)).function
}

/// `lisp.c:3250`
#[export_name = "_Z12symbol_valuePv"]
pub unsafe extern "C" fn symbol_value_c(symbol: *mut c_void) -> *mut c_void {
    symbol_value(symbol)
}

/// Rust-side name for `set_symbol_value` (the C++ symbol is `_Z16set_symbol_valuePvS_`).
#[inline(always)]
unsafe fn set_symbol_value(symbol: *mut c_void, value: *mut c_void) -> *mut c_void {
    set_symbol_value_c(symbol, value)
}

// `void lbreak(const char *format, ...)` is C variadic, which stable Rust cannot define (PLAN 4.5b F4).
// This i386 cdecl stub passes the address of the first variadic argument as the va_list (a plain
// pointer on i386) to abuse_lisp_lbreak_v(format, ap), then the caller pops its own arguments.
core::arch::global_asm!(
    ".globl lbreak",
    ".type lbreak,@function",
    "lbreak:",
    "lea eax, [esp+8]",
    "push eax",
    "push dword ptr [esp+8]",
    "call {f}",
    "add esp, 8",
    "ret",
    f = sym abuse_lisp_lbreak_v,
);

/// status_manager virtuals (StatusVt order): push (0), update (1), pop (2). Formerly shim/common/tramp_lisp.cc.
pub(crate) unsafe fn abuse_lisp_stat_push(s: *mut c_void, name: *mut u8, show: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut u8, *mut c_void)>(s, 0)(s, name, show)
}
pub(crate) unsafe fn abuse_lisp_stat_update(s: *mut c_void, percentage: i32) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32)>(s, 1)(s, percentage)
}
pub(crate) unsafe fn abuse_lisp_stat_pop(s: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(s, 2)(s)
}
