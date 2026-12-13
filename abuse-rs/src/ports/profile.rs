//! abuse/src/profile.c -- literal port (the profiling window of the headless and X11 builds).
//! No C++ shim: profile.c defines no class, no virtual and no constructor. Every function is exported under its
//! C++ name; the file-scope globals `prof_win`, `prof_height`, `prof_list` are exported under their plain names.
//! Calls into C++ (window_manager, jwindow frame helpers, JCFont, image, property_manager, jmalloc) are direct.
//! Inline C++ members used here are expanded by hand, as g++ does:
//!   jwindow::x1() = frame_left(), x2() = l - frame_right() - 1, y1() = frame_top();
//!   JCFont::width() = tl, height() = th; window_manager::bright_color() = hi;
//!   property_manager::getd(name, def) = (int)get(name, def) (chop conversion, see fist_chop).
//!
//! Floating point, checked against profile.o (objdump of build/out.headless-O2/abuse/src/profile.o):
//! - profile_add_time: `total_time += amount` is a single fadds/fstps; both operands are float, so the x87
//!   extended intermediate and the f32 add give the same value (64 >= 2*24+2).
//! - profile_update: `(float)max_bar_length / total_time` is fildl (exact int), fdivs, fstps. The quotient is
//!   correctly rounded in extended and then to f32; computing it in f64 and then rounding to f32 is the same
//!   (53 >= 2*24+2). max_bar_length is an int that is exact in f64; the C++ cast to float is not applied
//!   (fildl loads it exactly), which the port mirrors by not casting to f32 before the division.
//! - `(int)(total_time*time_scaler)`: fmuls of two floats is exact in extended (48 bits), then fistpl with the
//!   chop rounding mode. The port uses the exact f64 product and fist_chop (NaN and out-of-range give
//!   INT_MIN, the x87 "integer indefinite" value).
//! - `total_time<=0.0` (profile.c:98): NaN is not <= 0, so the update continues as in C++.
//! - p_sorter: fcomi on two floats; NaN compares as equal (0), as in the port's f32 comparisons.
//! Integer detail: the bar's x1 is `spliter-1-(int)(...)` passed as short; profile_update.o subtracts in 16 bits
//! (sub %ax), which gives the same low 16 bits, so the port wraps the i32 result to i16.
//!
//! Argument order (g++ -m32 evaluates call arguments right to left, checked in profile.o): in profile_init the
//! getd("profile y") call happens before getd("profile x"); the JCFont and prof_height reads are pure.
//! C++ bugs kept: profile_update reads prof_list[i] for i < prof_height without a bound against total_objects,
//! and calls prof_list[0] without a NULL test (only reached with the window open, as in C++).
#![allow(non_snake_case, dead_code)]
use crate::types::event::event;
use crate::types::fonts::JCFont;
use crate::types::image::image;
use crate::types::jwindow::jwindow;
use crate::types::window_manager::window_manager;
use crate::types::property_manager::property_manager;
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of_mut, null_mut};

// event.hpp
const EV_CLOSE_WINDOW: i32 = 0x100;

extern "C" {
    static mut eh: *mut window_manager;          // game.c:54 window_manager *eh
    static mut console_font: *mut JCFont;        // loadgame.c / loader2.c: JCFont *console_font
    static mut prop: *mut property_manager;      // loader2.c:28 property_manager *prop
    static mut total_objects: i32;               // objects.c:25 int total_objects
    static mut object_names: *mut *mut c_char;   // objects.hpp:13 char **object_names

    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> i32);

    // jwindow.hpp: int frame_top(); int frame_left(); int frame_right();
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z11frame_rightv"]
    fn frame_right() -> i32;

    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut window_manager, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *const c_char) -> *mut jwindow;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: *mut window_manager, j: *mut jwindow);
    #[link_name = "_ZN16property_manager3getEPcd"]
    fn prop_get(this: *mut property_manager, name: *mut c_char, def: f64) -> f64;
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: *mut JCFont, screen: *mut image, x: i32, y: i32, st: *mut c_char, color: i32);
}

/// profile.c:12 `prof_info` (ushort otype; float total_time; size 8, align 4)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct prof_info {
    pub otype: u16,
    pub total_time: f32,
}

// profile.c:14-16
#[no_mangle]
pub static mut prof_win: *mut jwindow = null_mut();
#[no_mangle]
pub static mut prof_height: i32 = 10;
#[no_mangle]
pub static mut prof_list: *mut prof_info = null_mut();

/// double -> int as g++ emits it under the chop rounding mode (fistpl): truncation, and NaN or an
/// out-of-range value gives the "integer indefinite" 0x80000000.
#[inline]
fn fist_chop(d: f64) -> i32 {
    if d.is_nan() || d >= 2147483648.0 || d < -2147483648.0 {
        i32::MIN
    } else {
        d as i32
    }
}

/// property.h `int getd(char *name, int def) { return (int)get(name,def); }`
#[inline]
unsafe fn getd(name: *mut c_char, def: i32) -> i32 {
    fist_chop(prop_get(*addr_of_mut!(prop), name, def as f64))
}

/// jwindow::x1() = WINDOW_FRAME_LEFT
#[inline]
unsafe fn win_x1(_j: *mut jwindow) -> i32 {
    frame_left()
}

/// jwindow::x2() = l - WINDOW_FRAME_RIGHT - 1
#[inline]
unsafe fn win_x2(j: *mut jwindow) -> i32 {
    let l = (*j).l;
    l.wrapping_sub(frame_right()).wrapping_sub(1)
}

/// jwindow::y1() = WINDOW_FRAME_TOP
#[inline]
unsafe fn win_y1(_j: *mut jwindow) -> i32 {
    frame_top()
}

// profile.c:22
#[export_name = "_Z9profilingv"]
pub unsafe extern "C" fn profiling() -> i32 {
    (*addr_of_mut!(prof_list) != null_mut()) as i32
}

// profile.c:24
#[export_name = "_Z14profile_togglev"]
pub unsafe extern "C" fn profile_toggle() {
    if *addr_of_mut!(prof_win) != null_mut() {
        profile_uninit();
    } else {
        profile_init();
    }
}

// profile.c:30
#[export_name = "_Z20profile_handle_eventR5event"]
pub unsafe extern "C" fn profile_handle_event(ev: *mut event) -> i32 {
    if (*ev).ty == EV_CLOSE_WINDOW && (*ev).window == *addr_of_mut!(prof_win) as *mut c_void {
        profile_toggle();
        return 1;
    } else {
        return 0;
    }
}

// profile.c:39
#[export_name = "_Z12profile_initv"]
pub unsafe extern "C" fn profile_init() {
    if *addr_of_mut!(prof_list) != null_mut() {
        profile_uninit();
    }
    *addr_of_mut!(prof_list) = jmalloc(
        (core::mem::size_of::<prof_info>() as i32).wrapping_mul(total_objects),
        b"prof info\0".as_ptr() as *const c_char,
    ) as *mut prof_info;
    profile_reset();

    // g++ evaluates the arguments right to left: the "profile y" getd runs before "profile x" (profile.o)
    let font = *addr_of_mut!(console_font);
    let h_arg = (*addr_of_mut!(prof_height)).wrapping_add(1).wrapping_mul((*font).th);
    let w_arg = (*font).tl.wrapping_mul(20);
    let y = getd(b"profile y\0".as_ptr() as *mut c_char, -1);
    let x = getd(b"profile x\0".as_ptr() as *mut c_char, -1);
    *addr_of_mut!(prof_win) = wm_new_window(
        *addr_of_mut!(eh),
        x,
        y,
        w_arg,
        h_arg,
        null_mut(),
        b"PROFILE\0".as_ptr() as *mut c_char,
    );
}

// profile.c:55
#[export_name = "_Z13profile_resetv"]
pub unsafe extern "C" fn profile_reset() {
    let mut i: i32 = 0;
    while i < total_objects {
        let p = (*addr_of_mut!(prof_list)).add(i as usize);
        (*p).otype = i as u16;
        (*p).total_time = 0.0;
        i += 1;
    }
}

// profile.c:67
#[export_name = "_Z14profile_uninitv"]
pub unsafe extern "C" fn profile_uninit() {
    if *addr_of_mut!(prof_list) != null_mut() {
        jfree(*addr_of_mut!(prof_list) as *mut c_void);
    }
    *addr_of_mut!(prof_list) = null_mut();
    if *addr_of_mut!(prof_win) != null_mut() {
        wm_close_window(*addr_of_mut!(eh), *addr_of_mut!(prof_win));
        *addr_of_mut!(prof_win) = null_mut();
    }
}

// profile.c:75
#[export_name = "_Z16profile_add_timeif"]
pub unsafe extern "C" fn profile_add_time(ty: i32, amount: f32) {
    if *addr_of_mut!(prof_list) != null_mut() {
        let p = (*addr_of_mut!(prof_list)).offset(ty as isize);
        (*p).total_time += amount;
    }
}

// profile.c:81 (static; passed to qsort)
unsafe extern "C" fn p_sorter(a: *const c_void, b: *const c_void) -> i32 {
    let a = a as *const prof_info;
    let b = b as *const prof_info;
    if (*a).total_time < (*b).total_time {
        1
    } else if (*a).total_time > (*b).total_time {
        -1
    } else {
        0
    }
}

// profile.c:90 (static, inlined into profile_update by g++)
unsafe fn profile_sort() {
    qsort(
        *addr_of_mut!(prof_list) as *mut c_void,
        total_objects as usize,
        core::mem::size_of::<prof_info>(),
        p_sorter,
    );
}

// profile.c:96
#[export_name = "_Z14profile_updatev"]
pub unsafe extern "C" fn profile_update() {
    profile_sort();
    let list = *addr_of_mut!(prof_list);
    if (*list).total_time <= 0.0 {
        return; // nothing took any time!
    }

    let win = *addr_of_mut!(prof_win);
    let mut i: i32 = 0;
    let spliter: i32 = (win_x2(win).wrapping_add(win_x1(win))) / 2;
    let max_bar_length: i32 = spliter.wrapping_sub(win_x1(win));

    // (float)max_bar_length / total_time: x87 fildl, fdivs, fstps (see the module comment)
    let time_scaler: f32 = ((max_bar_length as f64) / ((*list).total_time as f64)) as f32;

    let screen = (*win).screen;
    image_bar(
        screen,
        0,
        win_y1(win) as i16,
        ((*screen).w as i32 - 1) as i16,
        (*screen).h,
        0,
    );
    let mut dy: i32 = frame_top(); // WINDOW_FRAME_TOP
    while i < *addr_of_mut!(prof_height) {
        let font = *addr_of_mut!(console_font);
        let entry = (*addr_of_mut!(prof_list)).add(i as usize);
        font_put_string(
            font,
            screen,
            spliter.wrapping_add(1),
            dy,
            *(*addr_of_mut!(object_names)).add((*entry).otype as usize),
            -1,
        );
        // the bar: x1 = (short)(spliter-1 - (int)(total*scaler)), colour = (uchar)eh->bright_color()
        let prod = ((*entry).total_time as f64) * (time_scaler as f64);
        let x1 = spliter.wrapping_sub(1).wrapping_sub(fist_chop(prod)) as i16;
        let hi = (*(*addr_of_mut!(eh))).hi as u8;
        let font_h = (*font).th;
        image_bar(
            screen,
            x1,
            dy.wrapping_add(1) as i16,
            spliter.wrapping_sub(1) as i16,
            dy.wrapping_add(font_h).wrapping_sub(1) as i16,
            hi,
        );
        dy = dy.wrapping_add((*font).th).wrapping_add(1);
        i += 1;
    }
}
