//! compiled.c -- literal port.  All entry points are free functions and globals: no C++ shim needed.
use crate::types::cons_cell::cons_cell;
use crate::types::lisp_symbol::lisp_symbol;
use core::ffi::c_void;

const L_CONS_CELL: i32 = 1;
const L_NUMBER: i32 = 2;

extern "C" {
    static mut total_objects: i32; // extern int (defined in the C++ object code)
    static mut last_save_game_number: i32; // loadgame.c:23
    static mut l_undefined: *mut c_void; // lisp.c
    fn memset(s: *mut c_void, c: i32, n: u32) -> *mut c_void;
    fn lbreak(fmt: *const i8, ...); // extern "C" in lisp.hpp
    #[link_name = "_Z11find_symbolPc"]
    fn find_symbol(name: *mut i8) -> *mut lisp_symbol;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut i8) -> *mut lisp_symbol;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(s: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(n: *mut c_void) -> i32;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const i8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
}

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL  (ltype = long = i32)
#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

// compiled.c:4-11 (globals; all written by compiled_init, `B` in the baseline object)
#[no_mangle] pub static mut bad_guy_array: *mut u8 = core::ptr::null_mut();
#[no_mangle] pub static mut S_fall_start: i32 = 0;
#[no_mangle] pub static mut S_falling: i32 = 0;
#[no_mangle] pub static mut S_landing: i32 = 0;
#[no_mangle] pub static mut S_pounce_wait: i32 = 0;
#[no_mangle] pub static mut S_turn_around: i32 = 0;
#[no_mangle] pub static mut S_fire_wait: i32 = 0;
#[no_mangle] pub static mut S_ceil_fire: i32 = 0;
#[no_mangle] pub static mut S_top_walk: i32 = 0;
#[no_mangle] pub static mut S_blown_back_dead: i32 = 0;
#[no_mangle] pub static mut S_jump_up: i32 = 0;
#[no_mangle] pub static mut S_hiding: i32 = 0;
#[no_mangle] pub static mut S_weapon_fire: i32 = 0;
#[no_mangle] pub static mut S_hanging: i32 = 0;
#[no_mangle] pub static mut S_blocking: i32 = 0;
#[no_mangle] pub static mut S_rotate: i32 = 0;
#[no_mangle] pub static mut S_climbing: i32 = 0;
#[no_mangle] pub static mut S_climb_off: i32 = 0;
#[no_mangle] pub static mut S_fly_stopped: i32 = 0;
#[no_mangle] pub static mut S_fast_stopped: i32 = 0;
#[no_mangle] pub static mut S_fast_running: i32 = 0;
#[no_mangle] pub static mut S_fly_running: i32 = 0;
#[no_mangle] pub static mut S_fly_start_run_jump: i32 = 0;
#[no_mangle] pub static mut S_fly_run_jump: i32 = 0;
#[no_mangle] pub static mut S_fly_run_jump_fall: i32 = 0;
#[no_mangle] pub static mut S_fly_end_run_jump: i32 = 0;
#[no_mangle] pub static mut S_fast_start_run_jump: i32 = 0;
#[no_mangle] pub static mut S_fast_run_jump: i32 = 0;
#[no_mangle] pub static mut S_fast_run_jump_fall: i32 = 0;
#[no_mangle] pub static mut S_fast_end_run_jump: i32 = 0;
#[no_mangle] pub static mut S_bright_tint: i32 = 0;
#[no_mangle] pub static mut S_climb_on: i32 = 0;
#[no_mangle] pub static mut S_ASCREAM_SND: i32 = 0;
#[no_mangle] pub static mut S_ALAND_SND: i32 = 0;
#[no_mangle] pub static mut S_ASLASH_SND: i32 = 0;
#[no_mangle] pub static mut S_ROCKET_TOP: i32 = 0;
#[no_mangle] pub static mut S_BFG_TOP: i32 = 0;
#[no_mangle] pub static mut S_GRENADE_TOP: i32 = 0;
#[no_mangle] pub static mut S_FIREBOMB_TOP: i32 = 0;
#[no_mangle] pub static mut S_DFRIS_TOP: i32 = 0;
#[no_mangle] pub static mut S_ANT_ROOF: i32 = 0;
#[no_mangle] pub static mut S_MGUN_TOP: i32 = 0;
#[no_mangle] pub static mut S_CLOUD: i32 = 0;
#[no_mangle] pub static mut S_HIDDEN_ANT: i32 = 0;
#[no_mangle] pub static mut S_health_image: i32 = 0;
#[no_mangle] pub static mut S_fly_image: i32 = 0;
#[no_mangle] pub static mut S_fast_image: i32 = 0;
#[no_mangle] pub static mut S_sneaky_image: i32 = 0;
#[no_mangle] pub static mut S_EXPLODE3: i32 = 0;
#[no_mangle] pub static mut S_EXPLODE5: i32 = 0;
#[no_mangle] pub static mut S_ROCKET: i32 = 0;
#[no_mangle] pub static mut S_SCARE_SND: i32 = 0;
#[no_mangle] pub static mut S_TRACK_GUN: i32 = 0;
#[no_mangle] pub static mut S_SPRAY_GUN: i32 = 0;
#[no_mangle] pub static mut S_LPING_SND: i32 = 0;
#[no_mangle] pub static mut S_FLY_SND: i32 = 0;
#[no_mangle] pub static mut S_SPEED_SND: i32 = 0;
#[no_mangle] pub static mut S_LOW_HEALTH_SND: i32 = 0;
#[no_mangle] pub static mut S_BUTTON_PRESS_SND: i32 = 0;
#[no_mangle] pub static mut S_LINK_SND: i32 = 0;
#[no_mangle] pub static mut S_DELETE_SND: i32 = 0;
#[no_mangle] pub static mut compile_error: i32 = 0;

/// `long c_state(char *name)`  // compiled.c:14
#[export_name = "_Z7c_statePc"]
pub unsafe extern "C" fn c_state(name: *mut i8) -> i32 {
    let sym = find_symbol(name);
    if !sym.is_null() {
        if item_type((*sym).value) != L_NUMBER {
            compile_error = 1;
        } else {
            return lnumber_value((*sym).value);
        }
    } else {
        compile_error = 1;
    }
    0
}

/// c_state("name") with a NUL-terminated byte literal
#[inline(always)]
unsafe fn cs(name: &[u8]) -> i32 {
    c_state(name.as_ptr() as *mut i8)
}

/// `void compiled_init()`  // compiled.c:46
#[export_name = "_Z13compiled_initv"]
pub unsafe extern "C" fn compiled_init() {
    S_fall_start = cs(b"fall_start\0");
    S_falling = cs(b"falling\0");
    S_landing = cs(b"landing\0");
    S_pounce_wait = cs(b"pounce_wait\0");
    S_turn_around = cs(b"turn_around\0");
    S_fire_wait = cs(b"fire_wait\0");
    S_ceil_fire = cs(b"ceil_fire\0");
    S_top_walk = cs(b"top_walk\0");
    S_jump_up = cs(b"jump_up\0");
    S_rotate = cs(b"rotate\0");
    S_hiding = cs(b"hiding\0");
    S_weapon_fire = cs(b"weapon_fire\0");
    S_climbing = cs(b"climbing\0");
    S_climb_off = cs(b"climb_off\0");
    S_blown_back_dead = cs(b"blown_back_dead\0");
    S_hanging = cs(b"hanging\0");
    S_blocking = cs(b"blocking\0");

    S_fly_stopped = cs(b"fly_stopped\0");
    S_fast_stopped = cs(b"fast_stopped\0");
    S_fast_running = cs(b"fast_running\0");
    S_fly_running = cs(b"fly_running\0");

    S_fly_start_run_jump = cs(b"fly_start_run_jump\0");
    S_fly_run_jump = cs(b"fly_run_jump\0");
    S_fly_run_jump_fall = cs(b"fly_run_jump_fall\0");
    S_fly_end_run_jump = cs(b"fly_end_run_jump\0");

    S_fast_start_run_jump = cs(b"fast_start_run_jump\0");
    S_fast_run_jump = cs(b"fast_run_jump\0");
    S_fast_run_jump_fall = cs(b"fast_run_jump_fall\0");
    S_fast_end_run_jump = cs(b"fast_end_run_jump\0");
    S_bright_tint = cs(b"bright_tint\0");
    S_climb_on = cs(b"climb_on\0");

    S_ALAND_SND = cs(b"ALAND_SND\0");
    S_ASCREAM_SND = cs(b"ASCREAM_SND\0");
    S_ASLASH_SND = cs(b"ASLASH_SND\0");
    S_GRENADE_TOP = cs(b"GRENADE_TOP\0");
    S_FIREBOMB_TOP = cs(b"FIREBOMB_TOP\0");
    S_ANT_ROOF = cs(b"ANT_ROOF\0");
    S_MGUN_TOP = cs(b"MGUN_TOP\0");
    S_DFRIS_TOP = cs(b"DFRIS_TOP\0");
    S_ROCKET_TOP = cs(b"ROCKET_TOP\0");
    S_BFG_TOP = cs(b"BFG_TOP\0");
    S_CLOUD = cs(b"CLOUD\0");
    S_HIDDEN_ANT = cs(b"HIDDEN_ANT\0");
    S_health_image = cs(b"health_image\0");
    S_fly_image = cs(b"fly_image\0");
    S_sneaky_image = cs(b"sneaky_image\0");
    S_fast_image = cs(b"fast_image\0");
    S_EXPLODE5 = cs(b"EXPLODE5\0");
    S_EXPLODE3 = cs(b"EXPLODE3\0");
    S_ROCKET = cs(b"ROCKET\0");
    S_TRACK_GUN = cs(b"TRACK_GUN\0");
    S_SPRAY_GUN = cs(b"SPRAY_GUN\0");
    S_LPING_SND = cs(b"LPING_SND\0");
    S_FLY_SND = cs(b"FLY_SND\0");
    S_SPEED_SND = cs(b"SPEED_SND\0");
    S_LOW_HEALTH_SND = cs(b"LOW_HEALTH_SND\0");
    S_SCARE_SND = cs(b"SCARE_SND\0");
    S_BUTTON_PRESS_SND = cs(b"BUTTON_PRESS_SND\0");
    S_LINK_SND = cs(b"LINK_OBJECT_SND\0");
    S_DELETE_SND = cs(b"DEL_OBJECT_SND\0");

    let mut b = make_find_symbol(b"bad_guy_list\0".as_ptr() as *mut i8) as *mut c_void;
    if !b.is_null() && symbol_value(b) != l_undefined {
        b = symbol_value(b);
        bad_guy_array = jmalloc(total_objects, b"bad_guy_array\0".as_ptr() as *const i8) as *mut u8;
        memset(bad_guy_array as *mut c_void, 0, total_objects as u32);
        while !b.is_null() {
            let x = lnumber_value((*(b as *mut cons_cell)).car);
            if x >= 0 && x < total_objects {
                *bad_guy_array.add(x as usize) = 1;
            } else {
                lbreak(b"objetc number out of range %d\n\0".as_ptr() as *const i8, x);
            }
            b = lcdr(b);
        }
    }

    let v = symbol_value(make_find_symbol(b"last_save_game\0".as_ptr() as *mut i8) as *mut c_void);
    if v != l_undefined {
        last_save_game_number = lnumber_value(v);
    } else {
        last_save_game_number = 0;
    }
}

/// `void compiled_uninit()`  // compiled.c:127
#[export_name = "_Z15compiled_uninitv"]
pub unsafe extern "C" fn compiled_uninit() {
    if !bad_guy_array.is_null() {
        jfree(bad_guy_array as *mut c_void);
    }
}
