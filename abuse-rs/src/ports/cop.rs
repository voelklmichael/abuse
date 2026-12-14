//! abuse/src/cop.c -- literal port of the player and AI gameplay code (lisp-callable functions).
//!
//! game_object, view, level, figure, palette, image, window_manager and JCFont members and inline
//! methods are read through shim/common/tramp_cop.cc (each accessor returns what the C++ returns);
//! out-of-line C++ methods are called directly by their mangled names (nm -C of the baseline cop.o).
//! `p_ref` is `abuse_cop_p_push` / `abuse_cop_p_pop` through the `PRef` guard (scope = C++ scope).
//!
//! Notes that matter for bit-exactness:
//! - g++ -m32 evaluates the arguments of `create(type, o->x+jrand()%4, o->y+jrand()%4)` right to left
//!   (checked in the disassembly of sgun_ai): the y argument draws its random number first.
//! - Preserved C++ bugs (reproduced, see the comments): top_ufun compares otype with the macro DFRIS (6),
//!   not S_DFRIS_TOP; player_fast's SNEAKY/FAST last2 save writes last2_x twice and never last2_y;
//!   bottom_draw's ramp clamp sets r (not ra) to 0 when ra < 0.
//! - get_object's bounds check (lbreak + exit) is still the C++ inline, reached through abuse_cop_go_get.
//!   p_ref's pop() underflow check (lbreak) is omitted: the guard always pops what it pushed.
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};
use crate::types::cons_cell::cons_cell;

type P = *mut c_void;

extern "C" {
    static mut current_object: P;           // objects.hpp
    static mut current_level: P;            // level.hpp
    static mut player_list: P;              // view.hpp
    static mut true_symbol: P;              // lisp2.hpp
    static mut figures: *mut P;             // chars.hpp character_type**
    static mut weapon_types: *mut i32;      // chars.hpp
    static mut bad_guy_array: *mut u8;      // compiled.hpp
    static mut registered: i32;             // extern int registered
    static mut the_game: P;                 // game.hpp
    static mut eh: P;                       // game.hpp window_manager*
    static mut screen: P;                   // video.hpp image*
    static mut pal: P;                      // loader2.hpp palette*
    static mut cash: u8;                    // cache.hpp cache_list (only its address is used)
    static mut rtable: [u16; 1024];         // jrand.hpp
    static mut rand_on: u16;                // jrand.hpp

    static mut l_FIRE: P;
    static mut l_fire_object: P;
    static mut l_player_draw: P;
    static mut l_draw_fast: P;
    static mut l_player_tints: P;
    static mut l_player_text_color: P;
    static mut l_restart_player: P;

    static mut S_climbing: i32;
    static mut S_climb_off: i32;
    static mut S_climb_on: i32;
    static mut S_bright_tint: i32;
    static mut S_CLOUD: i32;
    static mut S_MGUN_TOP: i32;
    static mut S_ROCKET: i32;
    static mut S_ROCKET_TOP: i32;
    static mut S_BFG_TOP: i32;
    static mut S_DFRIS_TOP: i32;
    static mut S_GRENADE_TOP: i32;
    static mut S_FIREBOMB_TOP: i32;
    static mut S_EXPLODE5: i32;
    static mut S_EXPLODE3: i32;
    static mut S_FLY_SND: i32;
    static mut S_SPEED_SND: i32;
    static mut S_LOW_HEALTH_SND: i32;
    static mut S_health_image: i32;
    static mut S_fly_image: i32;
    static mut S_fast_image: i32;
    static mut S_sneaky_image: i32;
    static mut S_fast_stopped: i32;
    static mut S_fast_running: i32;
    static mut S_fast_start_run_jump: i32;
    static mut S_fast_run_jump: i32;
    static mut S_fast_run_jump_fall: i32;
    static mut S_fast_end_run_jump: i32;
    static mut S_fly_stopped: i32;
    static mut S_fly_running: i32;
    static mut S_fly_start_run_jump: i32;
    static mut S_fly_run_jump: i32;
    static mut S_fly_run_jump_fall: i32;
    static mut S_fly_end_run_jump: i32;

    // shim/common/tramp_cop.cc (inline C++ members, fields by address, p_ref)
    fn abuse_cop_go_picture_height(o: P) -> i32;
    fn abuse_cop_palette_delete(p: P);

    // out-of-line C++ (nm -C baseline: game_object, simple_object, level, view, game, image, ...)
    #[link_name = "_ZN11game_object9set_stateE15character_statei"]
    fn go_set_state(this: P, s: i32, frame_direction: i32);
    #[link_name = "_ZN11game_object12next_pictureEv"]
    fn go_next_picture(this: P) -> i32;
    #[link_name = "_ZN11game_object5moverEiii"]
    fn go_mover(this: P, xm: i32, ym: i32, but: i32) -> i32;
    #[link_name = "_ZN11game_object8try_moveEllRlS0_i"]
    fn go_try_move(this: P, x: i32, y: i32, xv: *mut i32, yv: *mut i32, checks: i32) -> P;
    #[link_name = "_ZN11game_object5bmoveERiPS_"]
    fn go_bmove(this: P, whit: *mut i32, exclude: P) -> P;
    #[link_name = "_ZN11game_object9do_damageEiPS_llll"]
    fn go_do_damage(this: P, amount: i32, from: P, hitx: i32, hity: i32, pxv: i32, pyv: i32);
    #[link_name = "_ZN11game_object9draw_tintEi"]
    fn go_draw_tint(this: P, tint: i32);
    #[link_name = "_ZN11game_object16draw_double_tintEii"]
    fn go_draw_double_tint(this: P, t1: i32, t2: i32);
    #[link_name = "_ZN11game_object10draw_transEii"]
    fn go_draw_trans(this: P, count: i32, max: i32);
    #[link_name = "_ZN11game_object13draw_predatorEv"]
    fn go_draw_predator(this: P);
    #[link_name = "_ZN11game_object6drawerEv"]
    fn go_drawer(this: P);
    #[link_name = "_ZN13simple_object10add_objectEP11game_object"]
    fn so_add_object(this: P, o: P);
    #[link_name = "_ZN13simple_object13remove_objectEP11game_object"]
    fn so_remove_object(this: P, o: P);
    #[link_name = "_Z6createillii"]
    fn create(ty: i32, x: i32, y: i32, skip: i32, aitype: i32) -> P;
    #[link_name = "_ZN5level10add_objectEP11game_object"]
    fn level_add_object(this: P, o: P);
    #[link_name = "_ZN5level16add_object_afterEP11game_objectS1_"]
    fn level_add_object_after(this: P, o: P, after: P);
    #[link_name = "_ZN5level20foreground_intersectEllRlS0_"]
    fn level_foreground_intersect(this: P, x: i32, y: i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN5level20all_boundary_setbackEP11game_objectllRlS2_"]
    fn level_all_boundary_setback(this: P, o: P, x: i32, y: i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN4view12local_playerEv"]
    fn view_local_player(this: P) -> i32;
    #[link_name = "_ZN4view12reset_playerEv"]
    fn view_reset_player(this: P);
    #[link_name = "_ZN4view12weapon_totalEi"]
    fn view_weapon_total(this: P, w: i32) -> i32;
    #[link_name = "_ZN4view8add_ammoEii"]
    fn view_add_ammo(this: P, w: i32, n: i32);
    #[link_name = "_ZN4game10play_soundEiill"]
    fn game_play_sound(this: P, id: i32, vol: i32, x: i32, y: i32);
    #[link_name = "_ZN4game9show_helpEPc"]
    fn game_show_help(this: P, s: *mut u8);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: P);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: P, color: i16);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: P, dst: P, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN5image9wiget_barEsssshhh"]
    fn image_wiget_bar(this: P, x1: i16, y1: i16, x2: i16, y2: i16, hi: u8, med: u8, low: u8);
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: P, id: i32) -> P;
    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: P, filename: *mut u8, name: *mut u8, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: P, dst: P, x: i32, y: i32, st: *mut u8, color: i32);
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(this: P) -> P;
    #[link_name = "_ZN7palette4loadEv"]
    fn palette_load(this: P);
    #[link_name = "_Z10lisp_atan2ll"]
    fn lisp_atan2(dy: i32, dx: i32) -> i32;
    #[link_name = "_Z8lisp_cosl"]
    fn lisp_cos(x: i32) -> i32;
    #[link_name = "_Z8lisp_sinl"]
    fn lisp_sin(x: i32) -> i32;
    #[link_name = "_Z11get_abilityi7ability"]
    fn get_ability(who: i32, a: i32) -> i32;
    #[link_name = "_Z8fade_outi"]
    fn fade_out(steps: i32);
    #[link_name = "_Z10milli_waitj"]
    fn milli_wait(ms: u32);
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut u8) -> *mut u8;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: P) -> P;
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function(sym: P, args: P) -> P;
    #[link_name = "_Z4evalPv"]
    fn eval(prog: P) -> P;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(x: P) -> i32;
    #[link_name = "_Z14push_onto_listPvRS_"]
    fn push_onto_list(obj: P, list: *mut P);
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(x: i32) -> P;
    #[link_name = "_Z16new_lisp_pointerPv"]
    fn new_lisp_pointer(x: P) -> P;
    #[link_name = "_Z18lget_array_elementPvl"]
    fn lget_array_element(arr: P, i: i32) -> P;

    // libc
    fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    fn strlen(s: *const u8) -> usize;
    fn strcat(d: *mut u8, s: *const u8) -> *mut u8;
    fn strncpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8;
    fn qsort(base: P, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> i32);
}

// enum { point_angle, fire_delay1 };  (cop.c:11)
const POINT_ANGLE: usize = 0;
const FIRE_DELAY1: usize = 1;
// fire weapon types (cop.c:13)
const SHOTGUN: i32 = 10;
const GRENADE: i32 = 2;
const ROCKET: i32 = 3;
const PLASMA: i32 = 4;
const FIREBOMB: i32 = 5;
const DFRIS: i32 = 6;
const LSABER: i32 = 7;
// enum { in_climbing_area, ... } (cop.c:76)
const IN_CLIMBING_AREA: usize = 0;
const DISABLE_TOP_DRAW: usize = 1;
const JUST_HIT: usize = 2;
const SHIP_PAN_X: usize = 3;
const SPECIAL_POWER: usize = 4;
const USED_SPECIAL_POWER: usize = 5;
const LAST1_X: usize = 6;
const LAST1_Y: usize = 7;
const LAST2_X: usize = 8;
const LAST2_Y: usize = 9;
const HAS_SAVED_THIS_LEVEL: usize = 10;
const R_RAMP: usize = 11;
const G_RAMP: usize = 12;
const B_RAMP: usize = 13;
const IS_TELEPORTING: usize = 14;
const JUST_FIRED: usize = 15;
// enum { top_point_angle, top_fire_delay1, top_just_fired } (cop.c:104)
const TOP_POINT_ANGLE: usize = 0;
const TOP_FIRE_DELAY1: usize = 1;
const TOP_JUST_FIRED: usize = 2;
// enum { sgb_speed, sgb_angle, sgb_lastx, sgb_lasty, sgb_bright_color, sgb_medium_color, sgb_lifetime } (cop.c:90)
const SGB_SPEED: usize = 0;
const SGB_ANGLE: usize = 1;
const SGB_LASTX: usize = 2;
const SGB_LASTY: usize = 3;
const SGB_LIFETIME: usize = 6;
// enum { NO_POWER, FAST_POWER, FLY_POWER, SNEAKY_POWER, HEALTH_POWER } (cop.c:98)
const NO_POWER: i32 = 0;
const FAST_POWER: i32 = 1;
const FLY_POWER: i32 = 2;
const SNEAKY_POWER: i32 = 3;
const HEALTH_POWER: i32 = 4;
// enum character_state (chars.hpp:14)
const DEAD: i32 = 0;
const STOPPED: i32 = 2;
const START_RUN_JUMP: i32 = 3;
const RUN_JUMP: i32 = 4;
const RUN_JUMP_FALL: i32 = 5;
const END_RUN_JUMP: i32 = 6;
const RUNNING: i32 = 10;
// enum ability (ability.hpp:4): jump_yvel is the 5th
const JUMP_YVEL: i32 = 4;
// keys.hpp
const JK_ENTER: i32 = 13;
const JK_SPACE: i32 = 32;
// specs.hpp
const SPEC_IMAGE: i32 = 4;

/// cop.c:23
#[no_mangle]
pub static mut small_fire_off: [i8; 24 * 2] = [
    17, 20, 17, 23, 17, 28, 15, 33, 11, 39, 7, 43, -3, 44, -10, 42, -16, 39, -20, 34, -20, 28, -20, 25,
    -19, 20, -19, 16, -16, 14, -14, 11, -11, 9, -7, 8, -3, 8, 2, 8, 6, 9, 10, 10, 14, 13, 16, 15,
];
/// cop.c:49
#[no_mangle]
pub static mut large_fire_off: [i8; 24 * 2] = [
    18, 25, 17, 30, 15, 34, 14, 36, 10, 39, 7, 41, 4, 42, -3, 41, -8, 39, -11, 37, -14, 33, -16, 30,
    -18, 25, -17, 21, -14, 17, -11, 15, -7, 13, -4, 12, 3, 12, 9, 12, 12, 15, 14, 16, 15, 18, 16, 21,
];

// ---- small helpers -------------------------------------------------------------------------------

/// p_ref (lisp_gc.hpp): registers the address of a local for the lifetime of the guard.
struct PRef;
impl PRef {
    #[inline(always)]
    unsafe fn new(r: *mut P) -> PRef {
        abuse_cop_p_push(r);
        PRef
    }
}
impl Drop for PRef {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { abuse_cop_p_pop() }
    }
}

/// jrand() (jrand.hpp): rtable[(rand_on++)&1023]
#[inline(always)]
unsafe fn jrand() -> i32 {
    let idx = (rand_on & 1023) as usize;
    rand_on = rand_on.wrapping_add(1);
    rtable[idx] as i32
}

/// CAR / CDR (lisp.hpp)
#[inline(always)]
unsafe fn car(x: P) -> P {
    (*(x as *mut cons_cell)).car
}
#[inline(always)]
unsafe fn cdr(x: P) -> P {
    (*(x as *mut cons_cell)).cdr
}

/// game_object::total_objects() > 0 as used in `if (o->total_objects())`
#[inline(always)]
unsafe fn total(o: P) -> i32 {
    abuse_cop_go_total(o)
}

/// `o->total_objects() ? o->get_object(0) : 0`
#[inline(always)]
unsafe fn first_or_null(o: P) -> P {
    if abuse_cop_go_total(o) != 0 {
        abuse_cop_go_get(o, 0)
    } else {
        null_mut()
    }
}

/// `int angle_diff(int a1, int a2)`  // cop.c:108
fn angle_diff(a1: i32, a2: i32) -> i32 {
    if a1 < a2 {
        if a2.wrapping_sub(a1) < 180 {
            a2.wrapping_sub(a1)
        } else {
            360i32.wrapping_sub(a2).wrapping_add(a1)
        }
    } else if a1.wrapping_sub(a2) < 180 {
        a1.wrapping_sub(a2)
    } else {
        360i32.wrapping_sub(a1).wrapping_add(a2)
    }
}

/// `static int ammo_type(int otype)`  // cop.c:268
unsafe fn ammo_type(otype: i32) -> i32 {
    if otype == S_GRENADE_TOP {
        GRENADE
    } else if otype == S_FIREBOMB_TOP {
        FIREBOMB
    } else if otype == S_DFRIS_TOP {
        DFRIS
    } else {
        SHOTGUN
    }
}

// ---- top character (cop.c:125) -------------------------------------------------------------------

/// `void *top_ai()`  // cop.c:125
#[export_name = "_Z6top_aiv"]
pub unsafe extern "C" fn top_ai() -> P {
    let o = current_object;
    if total(o) != 0 {
        let q = abuse_cop_go_get(o, 0);
        let v = abuse_cop_go_controller(q);
        if !v.is_null() {
            if *abuse_cop_view_freeze_time(v) == 0 {
                *abuse_cop_go_direction(o) = 1; // always face right
                if *abuse_cop_go_direction(q) < 0 {
                    *abuse_cop_go_x(q) = (*abuse_cop_go_x(q)).wrapping_add(4);
                }
                let fire_off: *const i8 = if *abuse_cop_go_otype(o) as i32 == S_DFRIS_TOP {
                    addr_of!(large_fire_off) as *const i8
                } else if *abuse_cop_go_otype(o) as i32 == S_ROCKET_TOP {
                    addr_of!(large_fire_off) as *const i8
                } else if *abuse_cop_go_otype(o) as i32 == S_BFG_TOP {
                    addr_of!(large_fire_off) as *const i8
                } else {
                    addr_of!(small_fire_off) as *const i8
                };
                let mut f = fire_off;
                let mut best_diff: i32 = 200;
                let mut best_num: i32 = 0;
                let mut fb: *const i8 = fire_off;
                let iy = *f.add(1) as i32;
                let ix = *f.add(6 * 2) as i32;

                let best_angle = lisp_atan2(
                    (*abuse_cop_go_y(q)).wrapping_sub(iy).wrapping_sub(*abuse_cop_view_pointer_y(v)),
                    (*abuse_cop_view_pointer_x(v)).wrapping_sub(*abuse_cop_go_x(q)).wrapping_sub(ix),
                );
                // check all the angles to see which would best fit animation wise
                for i in 0..24 {
                    let this_angle = lisp_atan2(
                        (*f.add(1) as i32).wrapping_sub(iy),
                        (*f as i32).wrapping_sub(ix),
                    );
                    let this_diff = angle_diff(this_angle, best_angle);
                    if this_diff < best_diff {
                        best_diff = this_diff;
                        best_num = i;
                        fb = f;
                    }
                    f = f.add(2);
                }

                // if the pointer is too close to the player go with the angle shown, not the angle through the pointer
                let c1 = (*abuse_cop_go_y(q))
                    .wrapping_sub(*fb.add(1) as i32)
                    .wrapping_sub(*abuse_cop_view_pointer_y(v))
                    .wrapping_abs()
                    < 45;
                let c2 = (*abuse_cop_view_pointer_x(v))
                    .wrapping_sub(*abuse_cop_go_x(q))
                    .wrapping_add(*fb as i32)
                    .wrapping_abs()
                    < 40;
                if c1 & c2 {
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE) =
                        lisp_atan2((*fb.add(1) as i32).wrapping_sub(iy), (*fb as i32).wrapping_sub(ix));
                } else {
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE) = lisp_atan2(
                        (*abuse_cop_go_y(q))
                            .wrapping_sub(*fb.add(1) as i32)
                            .wrapping_sub(*abuse_cop_view_pointer_y(v)),
                        (*abuse_cop_view_pointer_x(v))
                            .wrapping_sub((*abuse_cop_go_x(q)).wrapping_add(*fb as i32)),
                    );
                }

                if *abuse_cop_go_direction(q) < 0 {
                    *abuse_cop_go_x(q) = (*abuse_cop_go_x(q)).wrapping_sub(4);
                }

                *abuse_cop_go_x(o) = *abuse_cop_go_x(q);
                *abuse_cop_go_y(o) = (*abuse_cop_go_y(q))
                    .wrapping_add(29)
                    .wrapping_sub(abuse_cop_go_picture_height(q));

                rand_on = rand_on.wrapping_add(*abuse_cop_go_lvars(o).add(POINT_ANGLE) as u16);
                *abuse_cop_go_current_frame(o) = best_num as i16;

                if *abuse_cop_go_lvars(o).add(FIRE_DELAY1) != 0 {
                    *abuse_cop_go_lvars(o).add(FIRE_DELAY1) -= 1;
                }

                *abuse_cop_go_otype(o) = *weapon_types.add(*abuse_cop_view_current_weapon(v) as usize) as u16;
            }
        }
    }
    true_symbol
}

// ---- firing (cop.c:191 .. 404) -------------------------------------------------------------------

/// `int player_fire_weapon(game_object *o, int type, game_object *target, int angle, signed char *fire_off)`  // cop.c:191
#[export_name = "_Z18player_fire_weaponP11game_objectiS0_iPa"]
pub unsafe extern "C" fn player_fire_weapon(
    o: P,
    ty: i32,
    target: P,
    angle: i32,
    fire_off: *mut i8,
) -> i32 {
    if total(o) == 0 {
        return 0;
    }
    let other = abuse_cop_go_get(o, 0);
    let ox = *abuse_cop_go_x(other);
    let oy = *abuse_cop_go_y(other);
    if *abuse_cop_go_direction(other) < 0 {
        *abuse_cop_go_x(other) = (*abuse_cop_go_x(other)).wrapping_add(4);
    }

    let cf = *abuse_cop_go_current_frame(o) as isize;
    let firex = (*abuse_cop_go_x(other)).wrapping_add(*fire_off.offset(cf * 2) as i32);
    let firey = (*abuse_cop_go_y(other)).wrapping_sub(*fire_off.offset(cf * 2 + 1) as i32);

    // fire try to move up to gun level
    let mut x2: i32 = *abuse_cop_go_x(o);
    let mut y2: i32 = firey;
    *abuse_cop_go_y(other) = y2;

    if *abuse_cop_go_y(other) == firey {
        // now try to move out to end of gun if we were not blocked above
        x2 = firex;
        level_foreground_intersect(current_level, *abuse_cop_go_x(other), *abuse_cop_go_y(other), &mut x2, &mut y2);
        level_all_boundary_setback(
            current_level,
            other,
            *abuse_cop_go_x(other),
            *abuse_cop_go_y(other),
            &mut x2,
            &mut y2,
        );
        *abuse_cop_go_x(o) = x2;
    }

    let mut list: P = null_mut();
    let lp = addr_of_mut!(list);
    let _r1 = PRef::new(lp);
    push_onto_list(new_lisp_pointer(target), lp);
    push_onto_list(new_lisp_number(angle), lp);
    push_onto_list(new_lisp_number(y2), lp);
    push_onto_list(new_lisp_number(x2), lp);
    push_onto_list(new_lisp_number(ty), lp);
    push_onto_list(new_lisp_pointer(abuse_cop_go_get(o, 0)), lp);
    eval_function(l_fire_object, *lp);
    *abuse_cop_go_lvars(o).add(TOP_JUST_FIRED) = 1;
    *abuse_cop_go_lvars(other).add(JUST_FIRED) = 1;
    *abuse_cop_go_x(other) = ox;
    *abuse_cop_go_y(other) = oy;

    1
}

/// `void *laser_ufun(void *args)`  // cop.c:238  (shotgun)
#[export_name = "_Z10laser_ufunPv"]
pub unsafe extern "C" fn laser_ufun(args_in: P) -> P {
    let o = current_object;
    let mut args = args_in;
    let _r1 = PRef::new(addr_of_mut!(args));
    let signal = car(args);
    args = cdr(args);
    let mut ret: P = null_mut();

    if signal == l_FIRE {
        if *abuse_cop_go_lvars(o).add(FIRE_DELAY1) == 0 {
            // make sur we are not waiting of previous fire
            let value = lnumber_value(eval(car(args)));
            if value != 0 {
                // do we have ammo ?
                *abuse_cop_go_lvars(o).add(FIRE_DELAY1) = 3;
                if player_fire_weapon(
                    o,
                    SHOTGUN,
                    null_mut(),
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE),
                    addr_of_mut!(small_fire_off) as *mut i8,
                ) != 0
                {
                    ret = new_lisp_number(-1);
                } else {
                    ret = new_lisp_number(0);
                }
            } else {
                *abuse_cop_go_lvars(o).add(FIRE_DELAY1) = 5; // no ammo, set large fire delay for next shot
                player_fire_weapon(
                    o,
                    SHOTGUN,
                    null_mut(),
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE),
                    addr_of_mut!(small_fire_off) as *mut i8,
                );
                ret = new_lisp_number(0);
            }
        } else {
            ret = new_lisp_number(0); // can't fire yet, return 0 ammo subtract
        }
    }
    ret
}

/// `void *top_ufun(void *args)`  // cop.c:280  (generic top character GRENADE && FIREBOMB)
#[export_name = "_Z8top_ufunPv"]
pub unsafe extern "C" fn top_ufun(args_in: P) -> P {
    let o = current_object;
    let mut args = args_in;
    let _r1 = PRef::new(addr_of_mut!(args));
    let signal = car(args);
    args = cdr(args);
    let mut ret: P = null_mut();

    if signal == l_FIRE {
        if *abuse_cop_go_lvars(o).add(FIRE_DELAY1) == 0 {
            let value = lnumber_value(eval(car(args)));
            if value != 0 {
                *abuse_cop_go_lvars(o).add(FIRE_DELAY1) = 6;
                // C++ compares the otype with the macro DFRIS (6), not with S_DFRIS_TOP (kept)
                let fo = if *abuse_cop_go_otype(o) as i32 == DFRIS {
                    addr_of_mut!(large_fire_off) as *mut i8
                } else {
                    addr_of_mut!(small_fire_off) as *mut i8
                };
                if player_fire_weapon(
                    o,
                    ammo_type(*abuse_cop_go_otype(o) as i32),
                    null_mut(),
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE),
                    fo,
                ) != 0
                {
                    ret = new_lisp_number(-1);
                } else {
                    ret = new_lisp_number(0);
                }
            } else {
                ret = new_lisp_number(0);
            }
        } else {
            ret = new_lisp_number(0); // can't fire yet, return 0 ammo subtract
        }
    }
    ret
}

/// `void *plaser_ufun(void *args)`  // cop.c:307  (plasma)
#[export_name = "_Z11plaser_ufunPv"]
pub unsafe extern "C" fn plaser_ufun(args_in: P) -> P {
    let o = current_object;
    let mut args = args_in;
    let _r1 = PRef::new(addr_of_mut!(args));
    let signal = car(args);
    args = cdr(args);
    let mut ret: P = null_mut();

    if signal == l_FIRE {
        if *abuse_cop_go_lvars(o).add(FIRE_DELAY1) == 0 {
            let value = lnumber_value(eval(car(args)));
            if value != 0 {
                *abuse_cop_go_lvars(o).add(FIRE_DELAY1) = 2;
                if player_fire_weapon(
                    o,
                    PLASMA,
                    null_mut(),
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE),
                    addr_of_mut!(small_fire_off) as *mut i8,
                ) != 0
                {
                    ret = new_lisp_number(-1);
                } else {
                    ret = new_lisp_number(0);
                }
            } else {
                ret = new_lisp_number(0);
            }
        } else {
            ret = new_lisp_number(0); // can't fire yet, return 0 ammo subtract
        }
    }
    ret
}

/// `void *lsaber_ufun(void *args)`  // cop.c:331
#[export_name = "_Z11lsaber_ufunPv"]
pub unsafe extern "C" fn lsaber_ufun(args_in: P) -> P {
    let o = current_object;
    let mut args = args_in;
    let _r1 = PRef::new(addr_of_mut!(args));
    let signal = car(args);
    args = cdr(args);
    let mut ret: P = null_mut();

    if signal == l_FIRE {
        if *abuse_cop_go_lvars(o).add(FIRE_DELAY1) == 0 {
            let value = lnumber_value(eval(car(args)));
            if value != 0 {
                *abuse_cop_go_lvars(o).add(FIRE_DELAY1) = 1;
                let tick = (abuse_cop_level_tick(current_level) & 7) as i32;
                let angle = (*abuse_cop_go_lvars(o).add(POINT_ANGLE)).wrapping_add(tick).wrapping_sub(8);
                if player_fire_weapon(
                    o,
                    LSABER,
                    null_mut(),
                    angle,
                    addr_of_mut!(small_fire_off) as *mut i8,
                ) != 0
                {
                    ret = new_lisp_number(-1);
                } else {
                    ret = new_lisp_number(0);
                }
            } else {
                ret = new_lisp_number(0);
            }
        } else {
            ret = new_lisp_number(0); // can't fire yet, return 0 ammo subtract
        }
    }
    ret
}

/// `void *player_rocket_ufun(void *args)`  // cop.c:358  (rocket, tracks the nearest bad guy)
#[export_name = "_Z18player_rocket_ufunPv"]
pub unsafe extern "C" fn player_rocket_ufun(args_in: P) -> P {
    let o = current_object;
    let mut args = args_in;
    let _r1 = PRef::new(addr_of_mut!(args));
    let signal = car(args);
    args = cdr(args);
    let mut ret: P = null_mut();
    let mut cl: i32 = 0xfffffff;

    if signal == l_FIRE {
        if *abuse_cop_go_lvars(o).add(FIRE_DELAY1) == 0 {
            let value = lnumber_value(eval(car(args)));
            if value != 0 {
                *abuse_cop_go_lvars(o).add(FIRE_DELAY1) = 6;
                let mut target: P = null_mut();
                let bot = first_or_null(o);
                if !bad_guy_array.is_null() {
                    let other = first_or_null(current_object);
                    let mut p = abuse_cop_level_first_active(current_level);
                    while !p.is_null() {
                        let xd = (*abuse_cop_go_x(p)).wrapping_sub(*abuse_cop_go_x(o)).wrapping_abs();
                        let yd = (*abuse_cop_go_y(p)).wrapping_sub(*abuse_cop_go_y(o)).wrapping_abs();
                        if xd < 160 && yd < 130 && *bad_guy_array.add(*abuse_cop_go_otype(p) as usize) != 0 && p != other {
                            if abuse_cop_go_targetable(p) != 0
                                && !(*abuse_cop_go_otype(p) as i32 == S_ROCKET
                                    && total(p) != 0
                                    && abuse_cop_go_get(p, 0) == bot)
                            {
                                let d = xd.wrapping_mul(xd).wrapping_add(yd.wrapping_mul(yd));
                                if d < cl {
                                    cl = d;
                                    target = p;
                                }
                            }
                        }
                        p = abuse_cop_go_next_active(p);
                    }
                }
                if player_fire_weapon(
                    o,
                    ROCKET,
                    target,
                    *abuse_cop_go_lvars(o).add(POINT_ANGLE),
                    addr_of_mut!(large_fire_off) as *mut i8,
                ) != 0
                {
                    ret = new_lisp_number(-1);
                } else {
                    ret = new_lisp_number(0);
                }
            } else {
                ret = new_lisp_number(0);
            }
        } else {
            ret = new_lisp_number(0); // can't fire yet, return 0 ammo subtract
        }
    }
    ret
}

// ---- player movement (cop.c:406 .. 597) ----------------------------------------------------------

/// `static int player_move(game_object *o, int xm, int ym, int but)`  // cop.c:406
unsafe fn player_move(o: P, xm: i32, ym: i32, but: i32) -> i32 {
    if *abuse_cop_go_lvars(o).add(IN_CLIMBING_AREA) == 0 {
        if *abuse_cop_go_state(o) == S_climbing {
            abuse_cop_go_set_gravity(o, 1);
            go_set_state(o, RUN_JUMP_FALL, 1);
        }
        go_next_picture(o);
        go_mover(o, xm, ym, but)
    } else {
        climb_handler(o, xm, ym, but)
    }
}

/// `static void undo_special_power(game_object *o)`  // cop.c:422
unsafe fn undo_special_power(o: P) {
    match *abuse_cop_go_lvars(o).add(SPECIAL_POWER) {
        3 => {
            // SNEAKY_POWER
            if *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) > 0 {
                *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) -= 1;
            }
        }
        1 => {
            // FAST_POWER
            *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) = 0;
        }
        _ => {}
    }
}

/// `static void do_special_power(game_object *o, int xm, int ym, int but, game_object *top)`  // cop.c:438
unsafe fn do_special_power(o: P, xm: i32, ym: i32, but: i32, _top: P) {
    match *abuse_cop_go_lvars(o).add(SPECIAL_POWER) {
        2 => {
            // FLY_POWER
            if registered != 0 {
                let cx = (*abuse_cop_go_x(o)).wrapping_add((*abuse_cop_go_direction(o) as i32).wrapping_mul(-10));
                let cy = (*abuse_cop_go_y(o)).wrapping_add(jrand() % 5);
                let cloud = create(S_CLOUD, cx, cy, 0, 0);
                if !current_level.is_null() {
                    level_add_object(current_level, cloud);
                }
                go_set_state(o, RUN_JUMP, 1);
                abuse_cop_go_set_gravity(o, 1);
                abuse_cop_go_set_yacel(o, 0);
                if abuse_cop_go_yvel(o) > 0 {
                    abuse_cop_go_set_yvel(o, abuse_cop_go_yvel(o) / 2);
                }
                if ym < 0 {
                    abuse_cop_go_set_yvel(o, abuse_cop_go_yvel(o).wrapping_sub(3));
                } else {
                    abuse_cop_go_set_yvel(o, abuse_cop_go_yvel(o).wrapping_sub(2));
                }
                game_play_sound(the_game, S_FLY_SND, 32, *abuse_cop_go_x(o), *abuse_cop_go_y(o));
            }
        }
        1 => {
            // FAST_POWER
            if (abuse_cop_level_tick(current_level) % 16) == 0 {
                game_play_sound(the_game, S_SPEED_SND, 100, *abuse_cop_go_x(o), *abuse_cop_go_y(o));
            }

            *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) = 1;
            *abuse_cop_go_lvars(o).add(LAST1_X) = *abuse_cop_go_x(o);
            *abuse_cop_go_lvars(o).add(LAST1_Y) = *abuse_cop_go_y(o);
            let oyvel = abuse_cop_go_yvel(o);
            let inn = *abuse_cop_go_lvars(o).add(IN_CLIMBING_AREA);

            player_move(o, xm, ym, but);
            if ym < 0 && oyvel == 0 && abuse_cop_go_yvel(o) < 0 {
                // if they just jumped, make them go higher
                abuse_cop_go_set_yvel(o, abuse_cop_go_yvel(o).wrapping_add(abuse_cop_go_yvel(o) / 3));
            }
            *abuse_cop_go_lvars(o).add(IN_CLIMBING_AREA) = inn;

            // C++ bug kept: LAST2_X is written twice and LAST2_Y never
            *abuse_cop_go_lvars(o).add(LAST2_X) = *abuse_cop_go_x(o);
            *abuse_cop_go_lvars(o).add(LAST2_X) = *abuse_cop_go_y(o);
        }
        3 => {
            // SNEAKY_POWER
            if registered != 0 && *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) < 15 {
                *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) += 1;
            }
        }
        _ => {}
    }
}

/// `static int climb_off_handler(game_object *o)`  // cop.c:492
unsafe fn climb_off_handler(o: P) -> i32 {
    if go_next_picture(o) != 0 {
        *abuse_cop_view_pan_y(abuse_cop_go_controller(o)) -= 4;
    } else {
        *abuse_cop_go_y(o) = (*abuse_cop_go_y(o)).wrapping_sub(28);
        *abuse_cop_view_pan_y(abuse_cop_go_controller(o)) += 28;
        *abuse_cop_view_last_y(abuse_cop_go_controller(o)) -= 28;
        go_set_state(o, STOPPED, 1);
    }
    0
}

/// `static int climb_on_handler(game_object *o)`  // cop.c:507
unsafe fn climb_on_handler(o: P) -> i32 {
    if go_next_picture(o) != 0 {
        *abuse_cop_view_pan_y(abuse_cop_go_controller(o)) += 4;
    } else {
        go_set_state(o, S_climbing, 1);
    }
    0
}

/// `static int climb_handler(game_object *o, int xm, int ym, int but)`  // cop.c:516
unsafe fn climb_handler(o: P, xm: i32, ym: i32, but: i32) -> i32 {
    let yd = *abuse_cop_go_lvars(o).add(IN_CLIMBING_AREA); // see how from the top we are
    *abuse_cop_go_lvars(o).add(IN_CLIMBING_AREA) = 0; // ladders will set back to proper if still in area
    if *abuse_cop_go_state(o) == S_climb_off {
        climb_off_handler(o);
    } else if *abuse_cop_go_state(o) == S_climb_on {
        climb_on_handler(o);
    } else {
        if *abuse_cop_go_state(o) == S_climbing {
            if ym > 0 {
                // going down
                if *abuse_cop_go_current_frame(o) == 0 {
                    *abuse_cop_go_current_frame(o) = 9;
                }
                *abuse_cop_go_current_frame(o) = (*abuse_cop_go_current_frame(o)).wrapping_sub(1);
                *abuse_cop_go_y(o) = (*abuse_cop_go_y(o)).wrapping_add(3);
            } else if ym < 0 {
                if yd < 32 {
                    go_set_state(o, S_climb_off, 1);
                } else {
                    if go_next_picture(o) == 0 {
                        go_set_state(o, S_climbing, 1);
                    }
                    *abuse_cop_go_y(o) = (*abuse_cop_go_y(o)).wrapping_sub(3);
                }
            }
            if xm != 0 {
                // trying to get off the ladder, check to see if that's ok
                let mut x2: i32 = 0;
                let mut y2: i32 = -20;
                go_try_move(o, *abuse_cop_go_x(o), *abuse_cop_go_y(o), &mut x2, &mut y2, 3);
                if y2 == -20 {
                    abuse_cop_go_set_gravity(o, 1);
                    if ym >= 0 {
                        go_set_state(o, RUN_JUMP_FALL, 1);
                    } else {
                        go_set_state(o, RUN_JUMP, 1);
                        abuse_cop_go_set_yvel(o, get_ability(*abuse_cop_go_otype(o) as i32, JUMP_YVEL));
                    }
                }
            }
        } else if ym > 0 && yd < 10 {
            *abuse_cop_go_y(o) = (*abuse_cop_go_y(o)).wrapping_add(28);
            *abuse_cop_view_pan_y(abuse_cop_go_controller(o)) -= 28;
            *abuse_cop_view_last_y(abuse_cop_go_controller(o)) += 28;
            go_set_state(o, S_climb_on, 1);
        } else if abuse_cop_go_yvel(o) >= 0 && (ym > 0 || (ym < 0 && yd > 8)) {
            go_set_state(o, S_climbing, 1);
            abuse_cop_go_set_gravity(o, 0);
            abuse_cop_go_set_xvel(o, 0);
            abuse_cop_go_set_yvel(o, 0);
            abuse_cop_go_set_xacel(o, 0);
            abuse_cop_go_set_yacel(o, 0);
            return 0;
        } else {
            go_next_picture(o);
            return go_mover(o, xm, ym, but);
        }
    }
    0
}

/// `void *cop_mover(int xm, int ym, int but)`  // cop.c:600
#[export_name = "_Z9cop_moveriii"]
pub unsafe extern "C" fn cop_mover(xm: i32, ym: i32, but: i32) -> P {
    let mut ret: i32 = 0;
    let o = current_object;
    let top: P;
    let c = abuse_cop_go_controller(o);
    if !c.is_null() && *abuse_cop_view_freeze_time(c) != 0 {
        *abuse_cop_view_freeze_time(c) -= 1;
        if but != 0 || abuse_cop_view_key_down(c, JK_SPACE) != 0 || abuse_cop_view_key_down(c, JK_ENTER) != 0 {
            *abuse_cop_view_freeze_time(c) = 0;
        }
    } else {
        // if no top create one
        if total(o) == 0 {
            top = create(S_MGUN_TOP, *abuse_cop_go_x(o), *abuse_cop_go_y(o), 0, 0);
            level_add_object_after(current_level, top, o);
            so_add_object(o, top);
            so_add_object(top, o);
        } else {
            top = abuse_cop_go_get(o, 0);
        }

        if abuse_cop_go_yvel(o) > 10 {
            abuse_cop_go_set_yacel(o, 0);
            abuse_cop_go_set_yvel(o, abuse_cop_go_yvel(o).wrapping_sub(1)); // terminal velocity
        }

        if abuse_cop_go_aistate(o) == 0 {
            // just started, wait for button
            abuse_cop_go_set_aistate(o, 1);
        } else if abuse_cop_go_aistate(o) == 1 {
            // normal play
            if abuse_cop_go_hp(o) == 0 {
                abuse_cop_go_set_aistate(o, 2); // go to deing state
                go_set_state(o, DEAD, 1);
            } else {
                let hp = abuse_cop_go_hp(o);
                let tick = abuse_cop_level_tick(current_level);
                // if low on health play heart beat
                if hp < 40 && (tick % 16) == 0 {
                    game_play_sound(the_game, S_LOW_HEALTH_SND, 127, *abuse_cop_go_x(o), *abuse_cop_go_y(o));
                } else if hp < 15 && (tick % 8) == 0 {
                    game_play_sound(the_game, S_LOW_HEALTH_SND, 127, *abuse_cop_go_x(o), *abuse_cop_go_y(o));
                } else if hp < 7 && (tick % 4) == 0 {
                    game_play_sound(the_game, S_LOW_HEALTH_SND, 127, *abuse_cop_go_x(o), *abuse_cop_go_y(o));
                }

                if (but & 1) != 0 {
                    do_special_power(o, xm, ym, but, top);
                } else {
                    undo_special_power(o);
                }
                ret = player_move(o, xm, ym, but);
                *abuse_cop_go_x(top) = *abuse_cop_go_x(o);
                *abuse_cop_go_y(top) = (*abuse_cop_go_y(o))
                    .wrapping_add(29)
                    .wrapping_sub(abuse_cop_go_picture_height(top));

                if (but & 2) != 0
                    && *abuse_cop_go_lvars(o).add(IS_TELEPORTING) == 0
                    && *abuse_cop_go_state(o) != S_climbing
                    && *abuse_cop_go_state(o) != S_climb_off
                {
                    let mut args: P = null_mut();
                    let _r1 = PRef::new(addr_of_mut!(args));
                    let v = abuse_cop_go_controller(o);

                    push_onto_list(
                        new_lisp_number(view_weapon_total(v, *abuse_cop_view_current_weapon(v))),
                        addr_of_mut!(args),
                    );
                    push_onto_list(l_FIRE, addr_of_mut!(args));

                    current_object = top;
                    let fun = abuse_cop_figure_user_fun(*abuse_cop_go_otype(top) as i32);
                    let rv = eval_function(fun, args);
                    current_object = o;
                    view_add_ammo(v, *abuse_cop_view_current_weapon(v), lnumber_value(rv));
                }
            }
        } else if abuse_cop_go_aistate(o) == 3 {
            let c = abuse_cop_go_controller(o);
            if c.is_null() || abuse_cop_view_key_down(c, JK_SPACE) != 0 {
                eval_function(l_restart_player, null_mut()); // call the user function to reset the player
                view_reset_player(abuse_cop_go_controller(o));
                abuse_cop_go_set_aistate(o, 0);
            } else if !abuse_cop_go_controller(o).is_null() && view_local_player(abuse_cop_go_controller(o)) != 0 {
                game_show_help(the_game, symbol_str(b"space_cont\0".as_ptr() as *mut u8));
            }
        } else {
            abuse_cop_go_set_aistate(o, abuse_cop_go_aistate(o).wrapping_add(1));
        }
    }

    new_lisp_number(ret)
}

// ---- ladder, draw and AI helpers (cop.c:687 .. 981) ----------------------------------------------

/// `void *ladder_ai()`  // cop.c:687
#[export_name = "_Z9ladder_aiv"]
pub unsafe extern "C" fn ladder_ai() -> P {
    let mut f = player_list;
    let o = current_object;
    if total(o) != 0 {
        let other = abuse_cop_go_get(o, 0);
        while !f.is_null() {
            let focus = abuse_cop_view_focus(f);
            let mex = *abuse_cop_go_x(focus);
            let mey = *abuse_cop_go_y(focus);

            if *abuse_cop_go_x(o) <= mex
                && *abuse_cop_go_y(o) <= mey
                && *abuse_cop_go_x(other) >= mex
                && *abuse_cop_go_y(other) >= mey
            {
                if *abuse_cop_go_state(focus) == S_climbing {
                    *abuse_cop_go_x(focus) = (*abuse_cop_go_x(o)).wrapping_add(*abuse_cop_go_x(other)) / 2;
                }
                *abuse_cop_go_lvars(focus).add(IN_CLIMBING_AREA) = mey.wrapping_sub(*abuse_cop_go_y(o));
            }
            f = abuse_cop_view_next(f);
        }
    }
    true_symbol
}

/// `void *player_draw(int just_fired_var, int num)`  // cop.c:712
#[export_name = "_Z11player_drawii"]
pub unsafe extern "C" fn player_draw(just_fired_var: i32, num: i32) -> P {
    let o = current_object;
    let jf = just_fired_var as usize;
    if num == 0 {
        if *abuse_cop_go_lvars(o).add(jf) != 0 {
            go_draw_tint(o, S_bright_tint);
            *abuse_cop_go_lvars(o).add(jf) = 0;
        } else {
            go_drawer(o);
        }
    } else if *abuse_cop_go_lvars(o).add(jf) != 0 {
        let tint = lnumber_value(lget_array_element(symbol_value(l_player_tints), num as i32));
        go_draw_double_tint(o, tint, S_bright_tint);
        *abuse_cop_go_lvars(o).add(jf) = 0;
    } else {
        go_draw_tint(o, lnumber_value(lget_array_element(symbol_value(l_player_tints), num as i32)));
    }
    null_mut()
}

/// `void *top_draw()`  // cop.c:737
#[export_name = "_Z8top_drawv"]
pub unsafe extern "C" fn top_draw() -> P {
    let o = current_object;
    if total(o) != 0 {
        let bot = abuse_cop_go_get(o, 0);
        let st = *abuse_cop_go_state(bot);
        if st == STOPPED || st == RUNNING || st == RUN_JUMP || st == RUN_JUMP_FALL || st == END_RUN_JUMP {
            let oldy = *abuse_cop_go_y(o);
            *abuse_cop_go_x(o) = *abuse_cop_go_x(bot);
            if *abuse_cop_go_direction(bot) < 0 {
                *abuse_cop_go_x(o) = (*abuse_cop_go_x(o)).wrapping_add(4);
            }
            *abuse_cop_go_y(o) = (*abuse_cop_go_y(bot))
                .wrapping_add(29)
                .wrapping_sub(abuse_cop_go_picture_height(bot));

            let mut ret: P = null_mut();
            {
                let _r1 = PRef::new(addr_of_mut!(ret));
                push_onto_list(
                    new_lisp_number(*abuse_cop_view_player_number(abuse_cop_go_controller(bot))),
                    addr_of_mut!(ret),
                );

                if *abuse_cop_go_lvars(bot).add(SPECIAL_POWER) == SNEAKY_POWER {
                    if *abuse_cop_go_lvars(bot).add(USED_SPECIAL_POWER) == 0 {
                        player_draw(TOP_JUST_FIRED as i32, *abuse_cop_view_player_number(abuse_cop_go_controller(bot)));
                    } else if *abuse_cop_go_lvars(bot).add(USED_SPECIAL_POWER) < 15 {
                        go_draw_trans(o, *abuse_cop_go_lvars(bot).add(USED_SPECIAL_POWER), 16);
                    } else {
                        go_draw_predator(o);
                    }
                } else {
                    eval_function(l_player_draw, ret);
                }
            }

            *abuse_cop_go_y(o) = oldy;
            if *abuse_cop_go_direction(bot) < 0 {
                *abuse_cop_go_x(o) = (*abuse_cop_go_x(o)).wrapping_sub(4);
            }
        }
    }
    null_mut()
}

/// `void *bottom_draw()`  // cop.c:779
#[export_name = "_Z11bottom_drawv"]
pub unsafe extern "C" fn bottom_draw() -> P {
    let o = current_object;

    if *abuse_cop_go_lvars(o).add(R_RAMP) != 0
        || *abuse_cop_go_lvars(o).add(G_RAMP) != 0
        || *abuse_cop_go_lvars(o).add(B_RAMP) != 0
    {
        let mut r = *abuse_cop_go_lvars(o).add(R_RAMP);
        if r > 7 {
            r -= 7;
        } else {
            r = 0;
        }
        *abuse_cop_go_lvars(o).add(R_RAMP) = r;

        let mut g = *abuse_cop_go_lvars(o).add(G_RAMP);
        if g > 7 {
            g -= 7;
        } else {
            g = 0;
        }
        *abuse_cop_go_lvars(o).add(G_RAMP) = g;

        let mut b = *abuse_cop_go_lvars(o).add(B_RAMP);
        if b > 7 {
            b -= 7;
        } else {
            b = 0;
        }
        *abuse_cop_go_lvars(o).add(B_RAMP) = b;

        let p = palette_copy(pal);
        let mut addr = abuse_cop_pal_addr(p) as *mut u8;
        for _ in 0..256 {
            let mut ra = (*addr as i32).wrapping_add(r);
            if ra > 255 {
                ra = 255;
            } else if ra < 0 {
                r = 0; // C++ bug kept: clamps the ramp, not ra
            }
            *addr = ra as u8;
            addr = addr.add(1);
            let mut ga = (*addr as i32).wrapping_add(g);
            if ga > 255 {
                ga = 255;
            } else if ga < 0 {
                g = 0; // C++ bug kept
            }
            *addr = ga as u8;
            addr = addr.add(1);
            let mut ba = (*addr as i32).wrapping_add(b);
            if ba > 255 {
                ba = 255;
            } else if ba < 0 {
                b = 0; // C++ bug kept
            }
            *addr = ba as u8;
            addr = addr.add(1);
        }
        palette_load(p);
        abuse_cop_palette_delete(p);
    }

    if abuse_cop_go_aistate(o) > 0 {
        match *abuse_cop_go_lvars(o).add(SPECIAL_POWER) {
            NO_POWER => {
                player_draw(JUST_FIRED as i32, *abuse_cop_view_player_number(abuse_cop_go_controller(o)));
            }
            HEALTH_POWER => {
                let c = abuse_cop_go_controller(o);
                player_draw(JUST_FIRED as i32, *abuse_cop_view_player_number(c));
                if !c.is_null() && view_local_player(c) != 0 {
                    image_put_image(
                        cache_img(addr_of_mut!(cash) as P, S_health_image),
                        screen,
                        (*abuse_cop_view_cx2(c)).wrapping_sub(20) as i16,
                        (*abuse_cop_view_cy1(c)).wrapping_add(5) as i16,
                        1,
                    );
                }
            }
            FAST_POWER => {
                eval_function(l_draw_fast, null_mut());
                let old_state = *abuse_cop_go_state(o);
                match *abuse_cop_go_state(o) {
                    STOPPED => *abuse_cop_go_state(o) = S_fast_stopped,
                    RUNNING => *abuse_cop_go_state(o) = S_fast_running,
                    START_RUN_JUMP => *abuse_cop_go_state(o) = S_fast_start_run_jump,
                    RUN_JUMP => *abuse_cop_go_state(o) = S_fast_run_jump,
                    RUN_JUMP_FALL => *abuse_cop_go_state(o) = S_fast_run_jump_fall,
                    END_RUN_JUMP => *abuse_cop_go_state(o) = S_fast_end_run_jump,
                    _ => {}
                }

                let c = abuse_cop_go_controller(o);
                player_draw(JUST_FIRED as i32, *abuse_cop_view_player_number(c));
                *abuse_cop_go_state(o) = old_state;
                if !c.is_null() && view_local_player(c) != 0 {
                    image_put_image(
                        cache_img(addr_of_mut!(cash) as P, S_fast_image),
                        screen,
                        (*abuse_cop_view_cx2(c)).wrapping_sub(20) as i16,
                        (*abuse_cop_view_cy1(c)).wrapping_add(5) as i16,
                        1,
                    );
                }
            }
            FLY_POWER => {
                let old_state = *abuse_cop_go_state(o);
                match *abuse_cop_go_state(o) {
                    STOPPED => *abuse_cop_go_state(o) = S_fly_stopped,
                    RUNNING => *abuse_cop_go_state(o) = S_fly_running,
                    START_RUN_JUMP => *abuse_cop_go_state(o) = S_fly_start_run_jump,
                    RUN_JUMP => *abuse_cop_go_state(o) = S_fly_run_jump,
                    RUN_JUMP_FALL => *abuse_cop_go_state(o) = S_fly_run_jump_fall,
                    END_RUN_JUMP => *abuse_cop_go_state(o) = S_fly_end_run_jump,
                    _ => {}
                }

                let c = abuse_cop_go_controller(o);
                player_draw(JUST_FIRED as i32, *abuse_cop_view_player_number(c));
                *abuse_cop_go_state(o) = old_state;

                if !c.is_null() && view_local_player(c) != 0 {
                    image_put_image(
                        cache_img(addr_of_mut!(cash) as P, S_fly_image),
                        screen,
                        (*abuse_cop_view_cx2(c)).wrapping_sub(20) as i16,
                        (*abuse_cop_view_cy1(c)).wrapping_add(5) as i16,
                        1,
                    );
                }
            }
            SNEAKY_POWER => {
                if *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) == 0 {
                    player_draw(JUST_FIRED as i32, *abuse_cop_view_player_number(abuse_cop_go_controller(o)));
                } else if *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER) < 15 {
                    go_draw_trans(o, *abuse_cop_go_lvars(o).add(USED_SPECIAL_POWER), 16);
                } else {
                    go_draw_predator(o);
                }

                let c = abuse_cop_go_controller(o);
                if !c.is_null() && view_local_player(c) != 0 {
                    image_put_image(
                        cache_img(addr_of_mut!(cash) as P, S_sneaky_image),
                        screen,
                        (*abuse_cop_view_cx2(c)).wrapping_sub(20) as i16,
                        (*abuse_cop_view_cy1(c)).wrapping_add(5) as i16,
                        1,
                    );
                }
            }
            _ => {}
        }
    }
    null_mut()
}

// ---- AI (cop.c:888 .. 981) and scoreboard (cop.c:983 .. 1079) -------------------------------------

/// `void *sgun_ai()`  // cop.c:888  (a flying shot)
#[export_name = "_Z7sgun_aiv"]
pub unsafe extern "C" fn sgun_ai() -> P {
    let o = current_object;

    if *abuse_cop_go_lvars(o).add(SGB_LIFETIME) == 0 {
        return null_mut();
    }
    *abuse_cop_go_lvars(o).add(SGB_LIFETIME) -= 1;

    *abuse_cop_go_lvars(o).add(SGB_LASTX) = *abuse_cop_go_x(o);
    *abuse_cop_go_lvars(o).add(SGB_LASTY) = *abuse_cop_go_y(o);
    *abuse_cop_go_lvars(o).add(SGB_SPEED) = (*abuse_cop_go_lvars(o).add(SGB_SPEED)).wrapping_mul(6) / 5;

    let ang = *abuse_cop_go_lvars(o).add(SGB_ANGLE);
    let mag = *abuse_cop_go_lvars(o).add(SGB_SPEED);

    let xvel = lisp_cos(ang).wrapping_mul(mag);
    abuse_cop_go_set_xvel(current_object, xvel >> 16);
    abuse_cop_go_set_fxvel(current_object, ((xvel & 0xffff) >> 8) as u8);
    let yvel = lisp_sin(ang).wrapping_neg().wrapping_mul(mag);
    abuse_cop_go_set_yvel(current_object, yvel >> 16);
    abuse_cop_go_set_fyvel(current_object, ((yvel & 0xffff) >> 8) as u8);

    let mut whit: i32 = 0;
    let who = go_bmove(o, &mut whit, first_or_null(o));

    if whit != 0
        || (!who.is_null()
            && abuse_cop_figure_unactive_shield(*abuse_cop_go_otype(who) as i32) != 0
            && total(who) != 0
            && abuse_cop_go_aistate(abuse_cop_go_get(who, 0)) == 0)
    {
        *abuse_cop_go_lvars(o).add(SGB_LIFETIME) = 0;
        // g++ -m32 evaluates the y argument (and its jrand()) before the x argument
        let yy = (*abuse_cop_go_y(o)).wrapping_add(jrand() % 4);
        let xx = (*abuse_cop_go_x(o)).wrapping_add(jrand() % 4);
        let n = create(S_EXPLODE5, xx, yy, 0, 0);
        level_add_object(current_level, n);
    } else if !who.is_null() && abuse_cop_figure_hurtable(*abuse_cop_go_otype(who) as i32) != 0 {
        *abuse_cop_go_lvars(o).add(SGB_LIFETIME) = 0;
        let yy = (*abuse_cop_go_y(o)).wrapping_add(jrand() % 4);
        let xx = (*abuse_cop_go_x(o)).wrapping_add(jrand() % 4);
        let n = create(S_EXPLODE3, xx, yy, 0, 0);
        level_add_object(current_level, n);
        go_do_damage(
            who,
            5,
            o,
            *abuse_cop_go_x(o),
            *abuse_cop_go_y(o),
            lisp_cos(ang).wrapping_mul(10) >> 16,
            lisp_sin(ang).wrapping_mul(10) >> 16,
        );
    }
    true_symbol
}

/// `void *mover_ai()`  // cop.c:932
#[export_name = "_Z8mover_aiv"]
pub unsafe extern "C" fn mover_ai() -> P {
    let o = current_object;
    if total(o) == 2 {
        if abuse_cop_go_aistate(o) < 2 {
            let obj = abuse_cop_go_get(o, 1);
            so_remove_object(o, obj);
            let d = abuse_cop_go_get(o, 0);
            so_add_object(d, obj);
            abuse_cop_go_set_aistate(d, abuse_cop_go_aitype(d) as u16);
        } else {
            abuse_cop_go_set_aistate(o, abuse_cop_go_aistate(o).wrapping_sub(1));
            let d = abuse_cop_go_get(o, 0);
            let obj = abuse_cop_go_get(o, 1);

            *abuse_cop_go_x(obj) = (*abuse_cop_go_x(d)).wrapping_sub(
                (*abuse_cop_go_x(d))
                    .wrapping_sub(*abuse_cop_go_x(o))
                    .wrapping_mul(abuse_cop_go_aistate(o) as i32)
                    / abuse_cop_go_aitype(o) as i32,
            );
            *abuse_cop_go_y(obj) = (*abuse_cop_go_y(d)).wrapping_sub(
                (*abuse_cop_go_y(d))
                    .wrapping_sub(*abuse_cop_go_y(o))
                    .wrapping_mul(abuse_cop_go_aistate(o) as i32)
                    / abuse_cop_go_aitype(o) as i32,
            );
        }
    }
    true_symbol
}

/// `void *respawn_ai()`  // cop.c:958
#[export_name = "_Z10respawn_aiv"]
pub unsafe extern "C" fn respawn_ai() -> P {
    let o = current_object;
    let x = total(o);
    if x != 0 {
        let last = abuse_cop_go_get(o, x - 1);
        if *abuse_cop_go_x(last) == *abuse_cop_go_x(o) && *abuse_cop_go_y(last) == *abuse_cop_go_y(o) {
            if abuse_cop_go_fade_count(last) != 0 {
                abuse_cop_go_set_fade_count(last, abuse_cop_go_fade_count(last).wrapping_sub(1));
            }
            abuse_cop_go_set_aistate_time(o, 0);
        } else if abuse_cop_go_aistate_time(o) as i32 > abuse_cop_go_xvel(o) {
            // jrandom(x) = jrand() % x
            let typ = *abuse_cop_go_otype(abuse_cop_go_get(o, jrand() % x)) as i32;
            let n = create(typ, *abuse_cop_go_x(o), *abuse_cop_go_y(o), 0, 0);
            level_add_object(current_level, n);
            so_add_object(o, n);
            abuse_cop_go_set_fade_count(n, 15);
            abuse_cop_go_set_aistate_time(o, 0);
        }
    }
    true_symbol
}

/// `static int compare_players(const void *a, const void *b)`  // cop.c:983
extern "C" fn compare_players(a: *const c_void, b: *const c_void) -> i32 {
    unsafe {
        let va = *(a as *const P);
        let vb = *(b as *const P);
        if *abuse_cop_view_kills(va) > *abuse_cop_view_kills(vb) {
            -1
        } else if *abuse_cop_view_kills(va) < *abuse_cop_view_kills(vb) {
            1
        } else if *abuse_cop_view_player_number(va) > *abuse_cop_view_player_number(vb) {
            -1
        } else if *abuse_cop_view_player_number(va) < *abuse_cop_view_player_number(vb) {
            1
        } else {
            0
        }
    }
}

/// `void *score_draw()`  // cop.c:996
#[export_name = "_Z10score_drawv"]
pub unsafe extern "C" fn score_draw() -> P {
    let mut sorted: [P; 16] = [null_mut(); 16];
    let sp = sorted.as_mut_ptr();
    let mut local: P = null_mut();
    let mut tp: usize = 0;
    let mut f = player_list;
    while !f.is_null() {
        *sp.add(tp) = f;
        tp += 1;
        if view_local_player(f) != 0 {
            local = f;
        }
        f = abuse_cop_view_next(f);
    }

    let fnt = abuse_cop_wm_font(eh);
    if !local.is_null() {
        qsort(sp as P, tp, core::mem::size_of::<P>(), compare_players);

        let x = *abuse_cop_view_cx1(local);
        let mut y = *abuse_cop_view_cy1(local);
        let mut msg = [0u8; 100];
        for i in 0..tp {
            let p = *sp.add(i);
            let color = lnumber_value(lget_array_element(
                symbol_value(l_player_text_color),
                *abuse_cop_view_player_number(p) as i32,
            ));
            sprintf(
                msg.as_mut_ptr(),
                b"%3d %s\0".as_ptr(),
                *abuse_cop_view_kills(p),
                abuse_cop_view_name(p),
            );
            if *sp.add(i) == local {
                strcat(msg.as_mut_ptr(), b" <<\0".as_ptr());
            }

            font_put_string(fnt, screen, x, y, msg.as_mut_ptr(), color);
            y += abuse_cop_font_height(fnt);
        }
    }
    null_mut()
}

/// `void *show_kills()`  // cop.c:1036  (ends with a 4 second wait: review-only, not in the selftests)
#[export_name = "_Z10show_killsv"]
pub unsafe extern "C" fn show_kills() -> P {
    fade_out(8);
    abuse_cop_wm_set_mouse(eh, 0, 0);
    image_clear(screen, -1);
    let id = cache_reg(
        addr_of_mut!(cash) as P,
        b"art/frame.spe\0".as_ptr() as *mut u8,
        b"end_level_screen\0".as_ptr() as *mut u8,
        SPEC_IMAGE,
        1,
    );
    let im = cache_img(addr_of_mut!(cash) as P, id);
    image_put_image(im, screen, 0, 0, 0);
    let x1 = abuse_cop_image_width(im) + 1;
    let y1 = 0;
    let y2 = abuse_cop_image_height(screen);
    let fnt = abuse_cop_wm_font(eh);

    let mut v = player_list;
    let mut tp: i32 = 0;
    while !v.is_null() {
        tp += 1;
        v = abuse_cop_view_next(v);
    }

    let mut y = (y1 + y2) / 2 - (tp + 2).wrapping_mul(abuse_cop_font_height(fnt)) / 2;
    let x = x1 + 10;
    let header_str = symbol_str(b"score_header\0".as_ptr() as *mut u8);
    font_put_string(fnt, screen, x, y, header_str, abuse_cop_wm_bright(eh));
    y += abuse_cop_font_height(fnt);

    image_wiget_bar(
        screen,
        x as i16,
        (y + 2) as i16,
        x.wrapping_add((strlen(header_str) as i32).wrapping_mul(abuse_cop_font_width(fnt))) as i16,
        (y + abuse_cop_font_height(fnt) - 3) as i16,
        abuse_cop_wm_bright(eh) as u8,
        abuse_cop_wm_medium(eh) as u8,
        abuse_cop_wm_dark(eh) as u8,
    );
    y += abuse_cop_font_height(fnt);
    v = player_list;
    for _ in 0..tp {
        let color = lnumber_value(lget_array_element(
            symbol_value(l_player_text_color),
            *abuse_cop_view_player_number(v) as i32,
        ));
        let mut max_name = [0u8; 18];
        strncpy(max_name.as_mut_ptr(), abuse_cop_view_name(v) as *const u8, 18 - 1);
        max_name[18 - 1] = 0;
        let mut msg = [0u8; 100];

        sprintf(
            msg.as_mut_ptr(),
            b"%-17s %3d  %3d\0".as_ptr(),
            max_name.as_ptr(),
            *abuse_cop_view_kills(v),
            (*abuse_cop_view_tkills(v)).wrapping_add(*abuse_cop_view_kills(v)),
        );
        font_put_string(fnt, screen, x, y, msg.as_mut_ptr(), color);

        y += abuse_cop_font_height(fnt);
        v = abuse_cop_view_next(v);
    }

    wm_flush_screen(eh);
    milli_wait(4000); // wait 4 seconds
    null_mut()
}

// ---- accessors (were shim/common/tramp_cop.cc, PLAN 4.5; palette delete stays C++ until the delete phase) ----

// ---- accessors (were shim/common/tramp_cop.cc, PLAN 4.5; palette delete stays C++ until the delete phase) ----
use crate::ports::lisp_gc::{ptr_pop1, ptr_push};
use crate::ports::mouse::jcmouse_set_position;
use crate::types::event_handler::event_handler;
use crate::types::fonts::JCFont;
use crate::types::image::{image, palette};
use crate::types::level::level;
use crate::types::simple_object::game_object;
use crate::types::view::view;
use crate::types::window_manager::window_manager;

/// CFLAG_HURTABLE and CFLAG_UNACTIVE_SHIELD (chars.hpp enum: HURT_ALL=0 ... UNACTIVE_SHIELD=10); OFUN_USER_FUN=6
const CFLAG_HURTABLE_BIT: u16 = 4;
const CFLAG_UNACTIVE_SHIELD_BIT: u16 = 10;

/// `figures[otype]` (chars.hpp: character_type **figures)
#[inline(always)]
unsafe fn cop_fig(otype: i32) -> *mut crate::types::character_type::character_type {
    *figures.offset(otype as isize) as *mut crate::types::character_type::character_type
}
#[inline(always)]
unsafe fn cop_go(o: *mut c_void) -> *mut game_object { o as *mut game_object }
#[inline(always)]
unsafe fn cop_view(v: *mut c_void) -> *mut view { v as *mut view }

#[no_mangle]
pub unsafe extern "C" fn abuse_cop_p_push(r: *mut *mut c_void) { ptr_push(r); }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_p_pop() { ptr_pop1(); }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_x(o: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_go(o)).base.x) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_y(o: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_go(o)).base.y) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_direction(o: *mut c_void) -> *mut i8 { addr_of_mut!((*cop_go(o)).base.direction) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_otype(o: *mut c_void) -> *mut u16 { addr_of_mut!((*cop_go(o)).base.otype) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_state(o: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_go(o)).base.state) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_current_frame(o: *mut c_void) -> *mut i16 { addr_of_mut!((*cop_go(o)).base.current_frame) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_lvars(o: *mut c_void) -> *mut i32 { (*cop_go(o)).lvars }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_next_active(o: *mut c_void) -> *mut c_void { (*cop_go(o)).next_active as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_total(o: *mut c_void) -> i32 { (*cop_go(o)).base.tobjs as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_get(o: *mut c_void, i: i32) -> *mut c_void {
    crate::ports::ant::abuse_ant_get_object(o, i)
}
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_controller(o: *mut c_void) -> *mut c_void { (*cop_go(o)).base.Controller as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_targetable(o: *mut c_void) -> i32 { (*cop_go(o)).base.targetable_on as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_xvel(o: *mut c_void) -> i32 { (*cop_go(o)).base.Xvel }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_yvel(o: *mut c_void) -> i32 { (*cop_go(o)).base.Yvel }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_xvel(o: *mut c_void, v: i32) { (*cop_go(o)).base.Xvel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_yvel(o: *mut c_void, v: i32) { (*cop_go(o)).base.Yvel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_xacel(o: *mut c_void, v: i32) { (*cop_go(o)).base.Xacel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_yacel(o: *mut c_void, v: i32) { (*cop_go(o)).base.Yacel = v; }
/// set_fxvel(uchar xv) { Fxvel=abs(xv); } (abs of a uchar is the identity)
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_fxvel(o: *mut c_void, v: u8) { (*cop_go(o)).base.Fxvel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_fyvel(o: *mut c_void, v: u8) { (*cop_go(o)).base.Fyvel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_gravity(o: *mut c_void, v: i32) { (*cop_go(o)).base.grav_on = v as u8; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_aistate(o: *mut c_void) -> u16 { (*cop_go(o)).base.Aistate }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_aistate(o: *mut c_void, s: u16) { (*cop_go(o)).base.Aistate = s; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_aistate_time(o: *mut c_void) -> u16 { (*cop_go(o)).base.Aistate_time }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_aistate_time(o: *mut c_void, t: u16) { (*cop_go(o)).base.Aistate_time = t; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_hp(o: *mut c_void) -> u16 { (*cop_go(o)).base.Hp }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_aitype(o: *mut c_void) -> u8 { (*cop_go(o)).base.Aitype }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_fade_count(o: *mut c_void) -> u8 { (*cop_go(o)).base.Fade_count }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_set_fade_count(o: *mut c_void, f: u8) { (*cop_go(o)).base.Fade_count = f; }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_level_tick(l: *mut c_void) -> u32 { (*(l as *mut level)).ctick }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_level_first_active(l: *mut c_void) -> *mut c_void { (*(l as *mut level)).first_active as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_freeze_time(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).freeze_time) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_pointer_x(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).pointer_x) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_pointer_y(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).pointer_y) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_current_weapon(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).current_weapon) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_kills(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).kills) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_tkills(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).tkills) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_player_number(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).player_number) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_pan_y(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).pan_y) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_last_y(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).last_y) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_cx1(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).cx1) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_cy1(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).cy1) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_cx2(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).cx2) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_cy2(v: *mut c_void) -> *mut i32 { addr_of_mut!((*cop_view(v)).cy2) }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_name(v: *mut c_void) -> *mut c_char { (*cop_view(v)).name.as_mut_ptr() }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_next(v: *mut c_void) -> *mut c_void { (*cop_view(v)).next as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_focus(v: *mut c_void) -> *mut c_void { (*cop_view(v)).focus }
/// view::key_down(k) = keymap[k/8] & (1<<(k%8))
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_view_key_down(v: *mut c_void, k: i32) -> i32 {
    ((*cop_view(v)).keymap[(k / 8) as usize] as i32) & (1 << (k % 8))
}
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_figure_unactive_shield(otype: i32) -> i32 {
    crate::ports::objects::get_cflag(cop_fig(otype), CFLAG_UNACTIVE_SHIELD_BIT)
}
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_figure_hurtable(otype: i32) -> i32 {
    crate::ports::objects::get_cflag(cop_fig(otype), CFLAG_HURTABLE_BIT)
}
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_figure_user_fun(otype: i32) -> *mut c_void {
    crate::ports::objects::get_fun(cop_fig(otype), 6)
}
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_pal_addr(p: *mut c_void) -> *mut c_void { (*(p as *mut palette)).pal as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_image_width(im: *mut c_void) -> i32 { (*(im as *mut image)).w as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_image_height(im: *mut c_void) -> i32 { (*(im as *mut image)).h as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_wm_font(wm: *mut c_void) -> *mut c_void { (*(wm as *mut window_manager)).fnt as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_wm_bright(wm: *mut c_void) -> i32 { (*(wm as *mut window_manager)).hi }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_wm_medium(wm: *mut c_void) -> i32 { (*(wm as *mut window_manager)).med }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_wm_dark(wm: *mut c_void) -> i32 { (*(wm as *mut window_manager)).low }
/// window_manager::set_mouse_position -> event_handler::set_mouse_position: if (mouse) mouse->set_position
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_wm_set_mouse(wm: *mut c_void, x: i32, y: i32) {
    let ev = (*(wm as *mut window_manager)).eh as *mut event_handler;
    if !(*ev).mouse.is_null() { jcmouse_set_position((*ev).mouse, x, y); }
}
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_font_height(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).th }
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_font_width(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).tl }
