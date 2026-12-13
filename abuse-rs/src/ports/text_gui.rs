//! abuse/src/text_gui.c -- literal port of the non-Watcom (Linux) branch.
//! Watcom-only code (set_cursor, put_char, bar, box, nice_copy body, K_avail body, bios input) is not built on Linux.
//! Selftested (hl_selftest_text_gui.c): change_dir, nice_copy, modify_install_path.
//! REVIEW-ONLY (read stdin, never run by a selftest): show_yes_no, nice_menu, nice_input.
//! K_avail: empty body in the C++ source; kept in shim/text_gui.cc (no caller in the headless build).
use crate::types::cons_cell::cons_cell;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::null_mut;

const L_CONS_CELL: i32 = 1; // lisp.hpp enum: L_BAD_CELL=0, L_CONS_CELL=1

extern "C" {
    fn chdir(path: *const c_char) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn fprintf(f: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn fgets(s: *mut c_char, n: c_int, f: *mut c_void) -> *mut c_char;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn toupper(c: c_int) -> c_int;
    static mut stdin: *mut c_void;
    static mut stderr: *mut c_void;
    static mut true_symbol: *mut c_void;

    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(x: *mut c_void) -> *mut c_char;
    #[link_name = "_Z4evalPv"]
    fn eval(prog: *mut c_void) -> *mut c_void;
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(x: i32) -> *mut c_void;
    #[link_name = "_Z15new_lisp_stringPc"]
    fn new_lisp_string(s: *mut c_char) -> *mut c_void;

    // shim/common/tramp_text_gui.cc: p_ref (lisp_gc.hpp) as explicit push/pop on l_ptr_stack
    fn abuse_text_gui_pref_push(r: *mut *mut c_void);
    fn abuse_text_gui_pref_pop();
}

/// lisp.hpp `item_type(c)`: NULL counts as a cons cell.
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() {
        L_CONS_CELL
    } else {
        *(c as *const i32)
    }
}

/// lisp.hpp `CAR(x)` / `CDR(x)`
unsafe fn car(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).car
}
unsafe fn cdr(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).cdr
}

#[inline(always)]
fn s(b: &'static [u8]) -> *const c_char {
    b.as_ptr() as *const c_char
}

// text_gui.c:12 (Linux: empty; the Watcom body is not built)
#[export_name = "_Z19modify_install_pathPc"]
pub unsafe extern "C" fn modify_install_path(_path: *mut c_char) {}

// text_gui.c:57 (non-Watcom branch).  chdir is called twice ("weird", kept): for a relative path
// the second call fails, so the result is 0 although the first call already changed directory.
#[export_name = "_Z10change_dirPc"]
pub unsafe extern "C" fn change_dir(path: *mut c_char) -> c_int {
    let _first = chdir(path);
    let ret = chdir(path);
    (ret == 0) as c_int
}

// text_gui.c: Linux branch of nice_copy is a stub
#[export_name = "_Z9nice_copyPcS_S_"]
pub unsafe extern "C" fn nice_copy(_title: *mut c_char, _source: *mut c_char, _dest: *mut c_char) -> c_int {
    0
}

// text_gui.c: show_yes_no, Linux branch (REVIEW-ONLY: reads stdin)
#[export_name = "_Z11show_yes_noPvS_S_S_"]
pub unsafe extern "C" fn show_yes_no(
    mut t: *mut c_void,
    mut msg: *mut c_void,
    mut y: *mut c_void,
    mut n: *mut c_void,
) -> *mut c_void {
    abuse_text_gui_pref_push(&mut t);
    abuse_text_gui_pref_push(&mut msg);
    abuse_text_gui_pref_push(&mut y);
    abuse_text_gui_pref_push(&mut n);
    t = eval(t);
    msg = eval(msg);
    y = eval(y);
    n = eval(n);
    let yes = lstring_value(y);
    let no = lstring_value(n);
    let mut c: c_int;
    loop {
        printf(s(b"\n\n\n\n\n%s\n\n\0"), lstring_value(t));
        let mut v = msg;
        if item_type(v) == L_CONS_CELL {
            while !v.is_null() {
                printf(s(b"** %s\n\0"), lstring_value(car(v)));
                v = cdr(v);
            }
        } else {
            printf(s(b"** %s\n\0"), lstring_value(v));
        }
        let mut buf = [0 as c_char; 100];
        fgets(buf.as_mut_ptr(), 100, stdin);
        c = buf[0] as c_int;
        if !(toupper(c) != toupper(*yes as c_int) && toupper(c) != toupper(*no as c_int)) {
            break;
        }
    }
    let r = if toupper(c) == toupper(*yes as c_int) { true_symbol } else { null_mut() };
    abuse_text_gui_pref_pop();
    abuse_text_gui_pref_pop();
    abuse_text_gui_pref_pop();
    abuse_text_gui_pref_pop();
    r
}

// text_gui.c: nice_menu, Linux branch (REVIEW-ONLY: reads stdin)
#[export_name = "_Z9nice_menuPvS_S_"]
pub unsafe extern "C" fn nice_menu(mut main_title: *mut c_void, mut menu_title: *mut c_void, mut list: *mut c_void) -> *mut c_void {
    abuse_text_gui_pref_push(&mut main_title);
    abuse_text_gui_pref_push(&mut menu_title);
    abuse_text_gui_pref_push(&mut list);
    main_title = eval(main_title);
    menu_title = eval(menu_title);
    list = eval(list);
    let mut msg = [0 as c_char; 100];
    let mut i: i32 = 0;
    // C++ leaves d uninitialised when sscanf fails; 0 here
    let mut d: i32 = 0;
    loop {
        printf(
            s(b"\n\n\n\n\n%s\n\n%s\n-----------------------------------\n\0"),
            lstring_value(main_title),
            lstring_value(menu_title),
        );
        let mut v = list;
        while !v.is_null() {
            printf(s(b"%d) %s\n\0"), i.wrapping_add(1), lstring_value(car(v)));
            v = cdr(v);
            i = i.wrapping_add(1);
        }
        fprintf(stderr, s(b"> \0"));
        fgets(msg.as_mut_ptr(), 100, stdin);
        sscanf(msg.as_ptr(), s(b"%d\0"), &mut d as *mut i32);
        if !(d.wrapping_sub(1) >= i && d <= 0) {
            break;
        }
    }
    let r = new_lisp_number(d.wrapping_sub(1));
    abuse_text_gui_pref_pop();
    abuse_text_gui_pref_pop();
    abuse_text_gui_pref_pop();
    r
}

// text_gui.c: nice_input, Linux branch (REVIEW-ONLY: reads stdin)
#[export_name = "_Z10nice_inputPcS_S_"]
pub unsafe extern "C" fn nice_input(t: *mut c_char, p: *mut c_char, d: *mut c_char) -> *mut c_void {
    let mut x: i32 = 0;
    // C++: 40-strlen(t)/2 is size_t arithmetic, so a title over 80 chars wraps (preserved)
    let bound: u32 = 40u32.wrapping_sub((strlen(t) as u32) / 2);
    while (x as u32) < bound {
        printf(s(b" \0"));
        x += 1;
    }
    printf(s(b"%s\n\0"), t);
    x = 0;
    while x < 78 {
        printf(s(b"-\0"));
        x += 1;
    }
    printf(s(b"\n\0"));
    fprintf(stderr, s(b"%s (ENTER=%s) > \0"), p, d);
    // C++ leaves ln uninitialised when fgets fails; zeroed here
    let mut ln = [0 as c_char; 100];
    fgets(ln.as_mut_ptr(), 100, stdin);
    // ln[strlen(ln)-1]=0; with size_t arithmetic: an empty line writes one byte before ln (preserved)
    let idx = (strlen(ln.as_ptr()) as u32).wrapping_sub(1);
    *ln.as_mut_ptr().wrapping_add(idx as usize) = 0;
    if ln[0] == 0 {
        strcpy(ln.as_mut_ptr(), d); // d might get collect in next new
        new_lisp_string(ln.as_mut_ptr())
    } else {
        new_lisp_string(ln.as_mut_ptr())
    }
}
