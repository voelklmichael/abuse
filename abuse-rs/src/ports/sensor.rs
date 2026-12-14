//! abuse/src/sensor.c -- literal port of sensor_ai. game_object/view members are read through
//! trampolines (shim/common/tramp_sensor.cc) instead of a mirror of the large C++ classes.
use core::ffi::c_void;

extern "C" {
    static mut current_object: *mut c_void; // game_object*
    static mut player_list: *mut c_void;    // view*
    static mut current_level: *mut c_void;  // level*
    static mut true_symbol: *mut c_void;
    static mut S_blocking: i32;             // extern long (compiled.hpp)
    #[link_name = "_ZN5level8attackerEP11game_object"]
    fn level_attacker(this: *mut c_void, o: *mut c_void) -> *mut c_void;
    #[link_name = "_ZN11game_object9set_stateE15character_statei"]
    fn go_set_state(this: *mut c_void, s: i32, frame_direction: i32);
}

/// `enum character_state {dead, dieing, stopped, ...}` (chars.hpp:12)
const STOPPED: i32 = 2;
/// `enum { un_offable };` -- lvars index (sensor.c:6)
const UN_OFFABLE: usize = 0;

/// `void *sensor_ai()`  // sensor.c:8
#[export_name = "_Z9sensor_aiv"]
pub unsafe extern "C" fn sensor_ai() -> *mut c_void {
    let o = current_object;
    let b: *mut c_void;
    if abuse_go_aistate(o) == 0 {
        // turned off, wait for player to enter
        if !abuse_view_next(player_list).is_null() {
            // find closest player
            b = level_attacker(current_level, current_object);
        } else {
            b = abuse_view_focus(player_list);
        }
        // inside area?
        if abuse_go_x(b).wrapping_sub(abuse_go_x(o)).wrapping_abs() < abuse_go_xvel(o) as i32
            && abuse_go_y(b).wrapping_sub(abuse_go_y(o)).wrapping_abs() < abuse_go_yvel(o) as i32
        {
            if abuse_go_hp(o) == 0 {
                abuse_go_set_aistate(o, 1);
            } else {
                abuse_go_set_aistate(o, abuse_go_hp(o));
            }
            go_set_state(o, S_blocking, 1);
        } else if abuse_go_state(o) != STOPPED {
            go_set_state(o, STOPPED, 1);
        }
    } else if *abuse_go_lvars(o).add(UN_OFFABLE) == 0 {
        if abuse_go_hp(o) == 0 {
            if !abuse_view_next(player_list).is_null() {
                b = level_attacker(current_level, current_object);
            } else {
                b = abuse_view_focus(player_list);
            }
            if abuse_go_x(o).wrapping_sub(abuse_go_x(b)).wrapping_abs() > abuse_go_xacel(o) as i32
                || abuse_go_y(o).wrapping_sub(abuse_go_y(b)).wrapping_abs() > abuse_go_yacel(o) as i32
            {
                abuse_go_set_aistate(o, 0);
            }
        } else {
            let a = abuse_go_aistate(o) as i32;
            abuse_go_set_aistate(o, a.wrapping_sub(1) as u16);
        }
    }
    true_symbol
}

// ---- accessors for game_object and view members (were shim/common/tramp_sensor.cc, PLAN 4.5) ----
use crate::types::simple_object::game_object;
use crate::types::view::view;

#[no_mangle]
pub unsafe extern "C" fn abuse_go_x(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.x }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_y(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.y }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_state(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.state }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_aistate(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.Aistate }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_hp(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.Hp }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_set_aistate(o: *mut c_void, s: u16) { (*(o as *mut game_object)).base.Aistate = s; }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_xvel(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Xvel }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_yvel(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Yvel }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_xacel(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Xacel }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_yacel(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Yacel }
#[no_mangle]
pub unsafe extern "C" fn abuse_go_lvars(o: *mut c_void) -> *mut i32 { (*(o as *mut game_object)).lvars }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_focus(v: *mut c_void) -> *mut c_void { (*(v as *mut view)).focus }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_next(v: *mut c_void) -> *mut c_void { (*(v as *mut view)).next as *mut c_void }
