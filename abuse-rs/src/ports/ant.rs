//! abuse/src/ant.c -- literal port of can_see, ant_congestion, ant_dodge, ant_ai, show_stats.
//! game_object/level/view/window/image members are read and written through trampolines
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of_mut, null_mut};

extern "C" {
    static mut current_object: *mut c_void; // game_object*
    static mut current_level: *mut c_void;  // level*
    static mut player_list: *mut c_void;    // view*
    static mut the_game: *mut c_void;       // game*
    static mut eh: *mut c_void;             // window_manager*
    static mut screen: *mut c_void;         // image*
    static mut cash: u8;                    // cache_list (only its address is used, as `this`)
    static mut xres: u32;                   // unsigned xres (video.hpp)
    static mut true_symbol: *mut c_void;
    static mut l_difficulty: *mut c_void;
    static mut l_easy: *mut c_void;
    static mut l_medium: *mut c_void;
    static mut l_hard: *mut c_void;
    static mut l_extreme: *mut c_void;
    static mut l_fire_object: *mut c_void;
    static mut rtable: [u16; 1024];         // jrand.hpp (inline jrand() reads these)
    static mut rand_on: u16;
    // compiled.hpp: `extern long S_...` (runtime ids of sounds and character states)
    static mut S_ALAND_SND: i32;
    static mut S_ASCREAM_SND: i32;
    static mut S_ASLASH_SND: i32;
    static mut S_SCARE_SND: i32;
    static mut S_ANT_ROOF: i32;
    static mut S_HIDDEN_ANT: i32;
    static mut S_falling: i32;
    static mut S_fall_start: i32;
    static mut S_landing: i32;
    static mut S_hanging: i32;
    static mut S_pounce_wait: i32;
    static mut S_weapon_fire: i32;
    static mut S_fire_wait: i32;
    static mut S_jump_up: i32;
    static mut S_top_walk: i32;
    static mut S_ceil_fire: i32;

    // out-of-line C++ members (the U symbols of ant.o)
    #[link_name = "_ZN11game_object9set_stateE15character_statei"]
    fn go_set_state(this: *mut c_void, s: i32, frame_direction: i32);
    #[link_name = "_ZN11game_object11change_typeEi"]
    fn go_change_type(this: *mut c_void, new_type: i32);
    #[link_name = "_ZN11game_object12next_pictureEv"]
    fn go_next_picture(this: *mut c_void) -> i32;
    #[link_name = "_ZN11game_object4moveEiii"]
    fn go_move(this: *mut c_void, cx: i32, cy: i32, button: i32) -> i32;
    #[link_name = "_ZN11game_object5moverEiii"]
    fn go_mover(this: *mut c_void, cx: i32, cy: i32, button: i32) -> i32;
    #[link_name = "_ZN11game_object8try_moveEllRlS0_i"]
    fn go_try_move(this: *mut c_void, x: i32, y: i32, xv: *mut i32, yv: *mut i32, checks: i32) -> *mut c_void;
    #[link_name = "_ZN5level8attackerEP11game_object"]
    fn level_attacker(this: *mut c_void, who: *mut c_void) -> *mut c_void;
    #[link_name = "_ZN5level16boundary_setbackEP11game_objectllRlS2_"]
    fn level_boundary_setback(this: *mut c_void, subject: *mut c_void, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32) -> *mut c_void;
    #[link_name = "_ZN5level20foreground_intersectEllRlS0_"]
    fn level_foreground_intersect(this: *mut c_void, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN4game10play_soundEiill"]
    fn game_play_sound(this: *mut c_void, id: i32, vol: i32, x: i32, y: i32);
    #[link_name = "_Z11get_abilityi7ability"]
    fn get_ability(who: i32, a: i32) -> i32;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(symbol: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13eval_user_funP11lisp_symbolPv"]
    fn eval_user_fun(sym: *mut c_void, arg_list: *mut c_void) -> *mut c_void;
    #[link_name = "_Z14push_onto_listPvRS_"]
    fn push_onto_list(object: *mut c_void, list: *mut *mut c_void);
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(x: i32) -> *mut c_void;
    #[link_name = "_Z16new_lisp_pointerPv"]
    fn new_lisp_pointer(p: *mut c_void) -> *mut c_void;
    #[link_name = "_Z10lisp_atan2ll"]
    fn lisp_atan2(dy: i32, dx: i32) -> i32;
    #[link_name = "_Z7fade_inP5imagei"]
    fn fade_in(im: *mut c_void, steps: i32);
    #[link_name = "_Z8fade_outi"]
    fn fade_out(steps: i32);
    #[link_name = "_Z10milli_waitj"]
    fn milli_wait(ms: u32);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: *mut c_void);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: *mut c_void, scr: *mut c_void, x: i32, y: i32, st: *mut c_char, color: i32);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut c_void, color: i16);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut c_void, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut c_void, dest: *mut c_void, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: *mut c_void, filename: *mut c_char, name: *mut c_char, typ: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut c_char) -> *mut c_char;


    // libc
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn isdigit(c: c_int) -> c_int;
}

// ant.c:6  enum { ANT_need_to_dodge, ANT_no_see_time, ANT_hide_flag }  (lvars indices)
const ANT_NEED_TO_DODGE: usize = 0;
const ANT_NO_SEE_TIME: usize = 1;
const ANT_HIDE_FLAG: usize = 2;

// ant.hpp  enum { ANT_START, ANT_HANGING=15, ANT_HIDING=16, ANT_FALL_DOWN=1, ANT_LANDING=9, ANT_RUNNING=2,
//                 ANT_POUNCE_WAIT=4, ANT_JUMP=6, ANT_FIRE=8, ANT_JUMP_ROOF=12, ANT_ROOF_WALK=13, ANT_CEIL_SHOOT=14 }
const ANT_START: u16 = 0;
const ANT_FALL_DOWN: u16 = 1;
const ANT_RUNNING: u16 = 2;
const ANT_POUNCE_WAIT: u16 = 4;
const ANT_JUMP: u16 = 6;
const ANT_FIRE: u16 = 8;
const ANT_LANDING: u16 = 9;
const ANT_JUMP_ROOF: u16 = 12;
const ANT_ROOF_WALK: u16 = 13;
const ANT_CEIL_SHOOT: u16 = 14;
const ANT_HANGING: u16 = 15;
const ANT_HIDING: u16 = 16;

// chars.hpp  enum character_state {dead, dieing, stopped, start_run_jump, run_jump, run_jump_fall,
//            end_run_jump, flinch_up, flinch_down, morph_pose, running}
const DEAD: i32 = 0;
const STOPPED: i32 = 2;
const RUN_JUMP: i32 = 4;
const FLINCH_UP: i32 = 7;
const FLINCH_DOWN: i32 = 8;
const RUNNING_STATE: i32 = 10;

// objects.hpp  BLOCKED_DOWN
const BLOCKED_DOWN: i32 = 8;
// ability.hpp  enum ability { start_hp, start_accel, stop_accel, jump_xvel, jump_yvel, run_top_speed, ... }
const RUN_TOP_SPEED: i32 = 5;
// specs.hpp  SPEC_IMAGE
const SPEC_IMAGE: i32 = 4;

#[inline(always)]
unsafe fn gx(o: *mut c_void) -> i32 {
    *abuse_ant_x(o)
}
#[inline(always)]
unsafe fn gy(o: *mut c_void) -> i32 {
    *abuse_ant_y(o)
}
/// `abs(a-b)` on C ints (wrapping, as -fwrapv)
#[inline(always)]
fn absdiff(a: i32, b: i32) -> i32 {
    a.wrapping_sub(b).wrapping_abs()
}
#[inline(always)]
unsafe fn lv(o: *mut c_void, i: usize) -> *mut i32 {
    abuse_ant_lvars(o).add(i)
}

/// inline `jrand()` (jrand.hpp): rtable[(rand_on++) & (RAND_TABLE_SIZE-1)]
#[inline(always)]
unsafe fn jrand() -> u16 {
    let i = (rand_on & 1023) as usize;
    rand_on = rand_on.wrapping_add(1);
    *(addr_of_mut!(rtable) as *mut u16).add(i)
}

/// ant.c:16  int can_see(game_object *o, long x1, long y1, long x2, long y2)
#[export_name = "_Z7can_seeP11game_objectllll"]
pub unsafe extern "C" fn can_see(o: *mut c_void, x1: i32, y1: i32, mut x2: i32, mut y2: i32) -> c_int {
    let nx2 = x2;
    let ny2 = y2;
    level_foreground_intersect(current_level, x1, y1, &mut x2, &mut y2);
    if x2 != nx2 || y2 != ny2 {
        return 0;
    }
    level_boundary_setback(current_level, o, x1, y1, &mut x2, &mut y2);
    (x2 == nx2 && y2 == ny2) as c_int
}

/// ant.c:26  if we first saw the player or it's been a while since we've seen the player then do a scream
unsafe fn scream_check(o: *mut c_void, b: *mut c_void) {
    if can_see(o, gx(o), gy(o), gx(b), gy(b)) != 0 {
        let t = *lv(o, ANT_NO_SEE_TIME);
        if t == 0 || t > 20 {
            game_play_sound(the_game, S_ASCREAM_SND, 127, gx(o), gy(o));
        }
        *lv(o, ANT_NO_SEE_TIME) = 1;
    } else {
        let p = lv(o, ANT_NO_SEE_TIME);
        *p = (*p).wrapping_add(1);
    }
}

/// ant.c:37  int ant_congestion(game_object *o)
#[export_name = "_Z14ant_congestionP11game_object"]
pub unsafe extern "C" fn ant_congestion(o: *mut c_void) -> c_int {
    let mut d = abuse_ant_first_active(current_level);
    while !d.is_null() {
        // sic: the C++ compares o->x with d->y for the second test (ant.c:41)
        if abuse_ant_otype(d) == abuse_ant_otype(o)
            && absdiff(gx(o), gx(d)) < 30
            && absdiff(gx(o), gy(d)) < 20
        {
            return 1;
        }
        d = abuse_ant_next_active(d);
    }
    0
}

/// ant.c:50  int ant_dodge(game_object *o)
#[export_name = "_Z9ant_dodgeP11game_object"]
pub unsafe extern "C" fn ant_dodge(o: *mut c_void) -> c_int {
    if *lv(o, ANT_NEED_TO_DODGE) == 1 {
        *lv(o, ANT_NEED_TO_DODGE) = 0;
        if jrand() % 2 == 0 {
            go_set_state(o, STOPPED, 1);
            abuse_ant_set_aistate(o, ANT_JUMP);
            // is there a roof above?
            if can_see(o, gx(o), gy(o), gx(o), gy(o).wrapping_sub(120)) == 0 {
                abuse_ant_set_yvel(o, -17);
                abuse_ant_set_xvel(o, 0);
                abuse_ant_set_aistate(o, ANT_JUMP_ROOF);
                let _ = ant_ai();
            } else {
                abuse_ant_set_yvel(o, -12);
                if *abuse_ant_direction(o) > 0 {
                    abuse_ant_set_xvel(o, 22);
                } else {
                    abuse_ant_set_xvel(o, -22);
                }
                abuse_ant_set_aistate(o, ANT_JUMP);
            }
        }
        1
    } else {
        0
    }
}

/// ant.c:81  static int alien_wait_time()
unsafe fn alien_wait_time() -> i32 {
    let v = symbol_value(l_difficulty);
    if v == l_easy {
        6
    } else if v == l_medium {
        4
    } else if v == l_hard {
        2
    } else {
        1
    }
}

/// ant.c:93  static int can_hit_player(game_object *o, game_object *b)
unsafe fn can_hit_player(o: *mut c_void, b: *mut c_void) -> c_int {
    let dx = if *abuse_ant_direction(o) > 0 { 15 } else { -15 };
    can_see(o, gx(o).wrapping_add(dx), gy(o).wrapping_sub(15), gx(b), gy(b).wrapping_sub(15))
}

/// ant.c:99  static void fire_at_player(game_object *o, game_object *b)
unsafe fn fire_at_player(o: *mut c_void, b: *mut c_void) {
    let dir = if *abuse_ant_direction(o) > 0 { 15 } else { -15 };
    let firex = gx(o).wrapping_add(dir);
    let firey = gy(o).wrapping_sub(15);
    let playerx = gx(b).wrapping_add(abuse_ant_xvel(b).wrapping_mul(8));
    let playery = gy(b).wrapping_sub(15).wrapping_add(abuse_ant_yvel(b).wrapping_mul(2));
    if can_see(o, gx(o), gy(o), firex, firey) != 0 && can_see(o, firex, firey, playerx, playery) != 0 {
        let angle = lisp_atan2(firey.wrapping_sub(playery), playerx.wrapping_sub(firex)) as i32;
        let mut call_list: *mut c_void = null_mut();
        ptr_push(addr_of_mut!(call_list)); // p_ref r1(call_list)
        push_onto_list(new_lisp_pointer(b), addr_of_mut!(call_list));
        push_onto_list(new_lisp_number(angle), addr_of_mut!(call_list));
        push_onto_list(new_lisp_number(firey), addr_of_mut!(call_list));
        push_onto_list(new_lisp_number(firex), addr_of_mut!(call_list));
        push_onto_list(new_lisp_number(abuse_ant_aitype(o) as i32), addr_of_mut!(call_list));
        push_onto_list(new_lisp_pointer(o), addr_of_mut!(call_list));
        eval_user_fun(l_fire_object, call_list);
        go_set_state(o, S_weapon_fire, 1);
        ptr_pop1(); // ~p_ref
    }
}

/// ant.c:139  void *ant_ai()
#[export_name = "_Z6ant_aiv"]
pub unsafe extern "C" fn ant_ai() -> *mut c_void {
    let o = current_object;
    let mut b: *mut c_void = null_mut();

    if abuse_ant_hp(o) == 0 {
        // if we are dead return NULL and get deleted
        if abuse_ant_state(o) == DEAD {
            return null_mut();
        } else {
            go_set_state(o, DEAD, 1);
        }
        return true_symbol;
    }

    if abuse_ant_state(o) == FLINCH_UP || abuse_ant_state(o) == FLINCH_DOWN {
        go_next_picture(o);
        return true_symbol;
    }

    match abuse_ant_aistate(o) {
        ANT_START => {
            go_set_state(o, S_hanging, 1);
            if *lv(o, ANT_HIDE_FLAG) != 0 {
                abuse_ant_set_aistate(o, ANT_HIDING);
            } else {
                abuse_ant_set_aistate(o, ANT_HANGING);
            }
        }
        ANT_HIDING => {
            if jrand() % 128 == 0 {
                game_play_sound(the_game, S_SCARE_SND, 127, gx(o), gy(o));
            }
            if abuse_ant_otype(o) as i32 != S_HIDDEN_ANT {
                go_change_type(o, S_HIDDEN_ANT); // switch types so noone hurts us.
                go_set_state(o, STOPPED, 1);
                abuse_ant_set_aistate(o, ANT_HIDING);
            }

            let mut fall = 0;
            if abuse_ant_total_objects(o) == 0 {
                if !abuse_ant_view_next(player_list).is_null() {
                    b = level_attacker(current_level, current_object);
                } else {
                    b = abuse_ant_view_focus(player_list);
                }
                if absdiff(gx(b), gx(o)) < 130 && gy(o) < gy(b) {
                    fall = 1;
                }
            } else if abuse_ant_aistate(abuse_ant_get_object(o, 0)) != 0 {
                fall = 1;
            }

            if fall != 0 {
                go_change_type(o, S_ANT_ROOF);
                go_set_state(o, S_falling, 1);
                abuse_ant_set_aistate(o, ANT_FALL_DOWN);
                abuse_ant_set_targetable(o, 1);
            } else {
                abuse_ant_set_targetable(o, 0);
            }
        }
        ANT_HANGING => {
            let mut fall = 0;
            if jrand() % 128 == 0 {
                game_play_sound(the_game, S_SCARE_SND, 127, gx(o), gy(o));
            }
            if *lv(o, ANT_HIDE_FLAG) != 0 {
                abuse_ant_set_aistate(o, ANT_HIDING);
            } else {
                go_set_state(o, S_hanging, 1);
                if abuse_ant_total_objects(o) != 0 {
                    if abuse_ant_aistate(abuse_ant_get_object(o, 0)) != 0 {
                        fall = 1;
                    }
                } else {
                    if !abuse_ant_view_next(player_list).is_null() {
                        b = level_attacker(current_level, current_object);
                    } else {
                        b = abuse_ant_view_focus(player_list);
                    }
                    if absdiff(gx(b), gx(o)) < 130 && gy(o) < gy(b) {
                        fall = 1;
                    }
                }
                if fall != 0 {
                    go_set_state(o, S_fall_start, 1);
                    abuse_ant_set_aistate(o, ANT_FALL_DOWN);
                    abuse_ant_set_targetable(o, 1);
                } else {
                    abuse_ant_set_targetable(o, 0);
                }
            }
        }
        ANT_FALL_DOWN => {
            go_set_state(o, S_falling, 1);

            if !abuse_ant_view_next(player_list).is_null() {
                b = level_attacker(current_level, current_object);
            } else {
                b = abuse_ant_view_focus(player_list);
            }

            scream_check(o, b);
            let ret = go_mover(o, 0, 0, 0);
            if (ret & BLOCKED_DOWN) != 0 || can_see(o, gx(o), gy(o), gx(o), gy(o).wrapping_add(1)) == 0 {
                go_set_state(o, S_landing, 1);
                game_play_sound(the_game, S_ALAND_SND, 127, gx(o), gy(o));
                abuse_ant_set_aistate(o, ANT_LANDING);
            }
        }
        ANT_LANDING => {
            if go_next_picture(o) == 0 {
                let mut xv: i32 = 0;
                let mut yv: i32 = 2;
                go_try_move(o, gx(o), gy(o), &mut xv, &mut yv, 1);
                if yv != 0 {
                    abuse_ant_set_gravity(o, 1);
                    abuse_ant_set_aistate(o, ANT_FALL_DOWN);
                } else {
                    go_set_state(o, STOPPED, 1);
                    abuse_ant_set_aistate(o, ANT_RUNNING);
                    // sic: ant.c:184 `return ant_ai;` returns the function's address (non-NULL), not true_symbol
                    return ant_ai as usize as *mut c_void;
                }
            }
        }
        ANT_RUNNING => {
            if !abuse_ant_view_next(player_list).is_null() {
                b = level_attacker(current_level, current_object);
            } else {
                b = abuse_ant_view_focus(player_list);
            }
            scream_check(o, b);

            if jrand() % 16 == 0 {
                *lv(o, ANT_NEED_TO_DODGE) = 1;
            }
            if ant_dodge(o) == 0 {
                let dir = *abuse_ant_direction(o) as i32;
                if (gx(o) > gx(b) && dir == -1) || (gx(o) < gx(b) && dir == 1) {
                    go_next_picture(o);
                    if jrand() % 4 == 0
                        && absdiff(gx(o), gx(b)) < 180
                        && absdiff(gy(o), gy(b)) < 100
                        && can_hit_player(o, b) != 0
                    {
                        go_set_state(o, S_weapon_fire, 1);
                        abuse_ant_set_aistate(o, ANT_FIRE);
                    } else if absdiff(gx(o), gx(b)) < 100 && absdiff(gy(o), gy(b)) < 10 && jrand() % 4 == 0 {
                        abuse_ant_set_aistate(o, ANT_POUNCE_WAIT);
                    } else if absdiff(gx(o), gx(b)) > 140 && ant_congestion(o) == 0 {
                        abuse_ant_set_aistate(o, ANT_JUMP);
                    } else {
                        // ant.c:266 re-reads o->direction live (next_picture() may run a Lisp hook that changes it)
                        let speed = get_ability(abuse_ant_otype(o) as i32, RUN_TOP_SPEED);
                        let xm: i32 = if *abuse_ant_direction(o) > 0 { speed } else { speed.wrapping_neg() };
                        let mut ym: i32 = 0;
                        let mut new_xm: i32 = xm;
                        if abuse_ant_state(o) != RUNNING_STATE {
                            go_set_state(o, RUNNING_STATE, 1);
                        }

                        go_try_move(o, gx(o), gy(o), &mut new_xm, &mut ym, 3);
                        if new_xm != xm {
                            // blocked, see if we can climb ramp
                            new_xm = xm;
                            ym = xm.wrapping_abs().wrapping_neg();
                            go_try_move(o, gx(o), gy(o), &mut new_xm, &mut ym, 3);
                            if new_xm == xm {
                                *abuse_ant_x(o) = gx(o).wrapping_add(new_xm);
                                *abuse_ant_y(o) = gy(o).wrapping_add(ym);
                                new_xm = 0;
                                ym = xm.wrapping_abs(); // now get back on the ground
                                go_try_move(o, gx(o), gy(o), &mut new_xm, &mut ym, 3);
                                *abuse_ant_x(o) = gx(o).wrapping_add(new_xm);
                                *abuse_ant_y(o) = gy(o).wrapping_add(ym);
                            } else {
                                // ant.c:287 `o->direction=0-o->direction` (live read)
                                *abuse_ant_direction(o) = 0i32.wrapping_sub(*abuse_ant_direction(o) as i32) as i8;
                                abuse_ant_set_aistate(o, ANT_JUMP);
                            }
                        } else {
                            *abuse_ant_x(o) = gx(o).wrapping_add(new_xm);
                        }
                        new_xm = 0;
                        ym = 10; // see if we should fall
                        go_try_move(o, gx(o), gy(o), &mut new_xm, &mut ym, 3);
                        if ym == 10 {
                            abuse_ant_set_aistate(o, ANT_FALL_DOWN);
                        } else {
                            *abuse_ant_y(o) = gy(o).wrapping_add(ym);
                        }
                    }
                } else {
                    *abuse_ant_direction(o) = if gx(o) > gx(b) { -1 } else { 1 };
                    abuse_ant_set_aistate(o, ANT_LANDING);
                }
            }
        }
        ANT_POUNCE_WAIT => {
            if ant_dodge(o) == 0 {
                go_set_state(o, S_pounce_wait, 1);
                if abuse_ant_aistate_time(o) as i32 > alien_wait_time() {
                    game_play_sound(the_game, S_ASLASH_SND, 127, gx(o), gy(o));
                    go_set_state(o, STOPPED, 1);
                    abuse_ant_set_aistate(o, ANT_JUMP);
                }
            }
        }
        ANT_JUMP => {
            *lv(o, ANT_NEED_TO_DODGE) = 0;
            if go_move(o, *abuse_ant_direction(o) as i32, -1, 0) & BLOCKED_DOWN != 0 {
                abuse_ant_set_aistate(o, ANT_RUNNING);
            }
        }
        ANT_FIRE => {
            if ant_dodge(o) == 0 {
                if abuse_ant_state(o) == S_fire_wait {
                    if go_next_picture(o) == 0 || symbol_value(l_difficulty) == l_extreme {
                        if !abuse_ant_view_next(player_list).is_null() {
                            b = level_attacker(current_level, current_object);
                        } else {
                            b = abuse_ant_view_focus(player_list);
                        }
                        fire_at_player(o, b);
                        go_set_state(o, STOPPED, 1);
                        abuse_ant_set_aistate(o, ANT_RUNNING);
                    }
                } else {
                    go_set_state(o, S_fire_wait, 1);
                }
            }
        }
        ANT_JUMP_ROOF => {
            *lv(o, ANT_NEED_TO_DODGE) = 0;
            go_set_state(o, S_jump_up, 1);
            abuse_ant_set_xacel(o, 0);
            let mut xv: i32 = 0;
            let mut yv: i32 = abuse_ant_yvel(o);
            *abuse_ant_y(o) = gy(o).wrapping_sub(31);
            go_try_move(o, gx(o), gy(o), &mut xv, &mut yv, 1);
            *abuse_ant_y(o) = gy(o).wrapping_add(31i32.wrapping_add(yv));
            if yv != abuse_ant_yvel(o) {
                if abuse_ant_yvel(o) > 0 {
                    go_set_state(o, STOPPED, 1);
                    abuse_ant_set_aistate(o, ANT_RUNNING);
                } else {
                    go_set_state(o, S_top_walk, 1);
                    abuse_ant_set_aistate(o, ANT_ROOF_WALK);
                }
                abuse_ant_set_yvel(o, 0);
            }
        }
        ANT_ROOF_WALK => {
            if !abuse_ant_view_next(player_list).is_null() {
                b = level_attacker(current_level, current_object);
            } else {
                b = abuse_ant_view_focus(player_list);
            }
            scream_check(o, b);
            if (jrand() % 8 == 0 && absdiff(gx(o), gx(b)) < 10 && gy(o) < gy(b))
                || *lv(o, ANT_NEED_TO_DODGE) == 1
            {
                abuse_ant_set_gravity(o, 1);
                go_set_state(o, RUN_JUMP, 1);
                abuse_ant_set_aistate(o, ANT_JUMP);
                let _ = ant_ai();
            } else {
                let dir = *abuse_ant_direction(o) as i32;
                if (gx(o) > gx(b) && dir > 0) || (gx(o) < gx(b) && dir < 0) {
                    *abuse_ant_direction(o) = 0i32.wrapping_sub(dir) as i8;
                } else if absdiff(gx(o), gx(b)) < 120 && jrand() % 4 == 0 {
                    go_set_state(o, S_ceil_fire, 1);
                    abuse_ant_set_aistate(o, ANT_CEIL_SHOOT);
                    let _ = ant_ai();
                } else {
                    let speed = get_ability(abuse_ant_otype(o) as i32, RUN_TOP_SPEED);
                    let speed: i32 = if dir > 0 { speed } else { speed.wrapping_neg() };
                    if can_see(o, gx(o), gy(o).wrapping_sub(31), gx(o).wrapping_add(speed), gy(o).wrapping_sub(31)) != 0
                        && can_see(
                            o,
                            gx(o).wrapping_add(speed),
                            gy(o).wrapping_sub(31),
                            gx(o).wrapping_add(speed),
                            gy(o).wrapping_sub(32),
                        ) == 0
                    {
                        *abuse_ant_x(o) = gx(o).wrapping_add(speed);
                        if go_next_picture(o) == 0 {
                            go_set_state(o, S_top_walk, 1);
                        }
                    } else {
                        abuse_ant_set_aistate(o, ANT_FALL_DOWN);
                    }
                }
            }
        }
        ANT_CEIL_SHOOT => {
            if go_next_picture(o) == 0 {
                if !abuse_ant_view_next(player_list).is_null() {
                    b = level_attacker(current_level, current_object);
                } else {
                    b = abuse_ant_view_focus(player_list);
                }
                fire_at_player(o, b);
                go_set_state(o, S_top_walk, 1);
                abuse_ant_set_aistate(o, ANT_ROOF_WALK);
            }
        }
        _ => {}
    }

    true_symbol
}

/// ant.c:427  void show_stats()  (end-of-level screen; needs a level and waits 500 ms, not reached by selftests)
#[export_name = "_Z10show_statsv"]
pub unsafe extern "C" fn show_stats() {
    if !current_level.is_null() {
        fade_out(8);
        abuse_ant_eh_set_mouse(0, 0);
        image_clear(screen, -1);
        let cash_p = addr_of_mut!(cash) as *mut c_void;
        let id = cache_reg(
            cash_p,
            b"art/frame.spe\0".as_ptr() as *mut c_char,
            b"end_level_screen\0".as_ptr() as *mut c_char,
            SPEC_IMAGE,
            1,
        );
        let im = cache_img(cash_p, id);
        image_put_image(im, screen, 0, 0, 0);

        let x1 = abuse_ant_image_width(im).wrapping_add(1);
        let y1: i32 = 0;
        let x2 = xres as i32;
        let y2 = abuse_ant_image_height(screen);
        fade_in(null_mut(), 16);

        let mut name = [0u8; 50];
        let np = name.as_mut_ptr() as *mut c_char;
        strcpy(np, abuse_ant_original_name(current_level));
        // char dig1=name[strlen(name)-strlen(".spe")-2]; (size_t arithmetic)
        let idx1 = (strlen(np) as u32).wrapping_sub(4).wrapping_sub(2);
        let idx2 = (strlen(np) as u32).wrapping_sub(4).wrapping_sub(1);
        let dig1 = *np.wrapping_add(idx1 as usize);
        let dig2 = *np.wrapping_add(idx2 as usize);

        let mut msg = [0u8; 50];
        let mp = msg.as_mut_ptr() as *mut c_char;
        if isdigit(dig1 as c_int) != 0 && isdigit(dig2 as c_int) != 0 {
            if dig1 != b'0' as c_char {
                sprintf(
                    mp,
                    b"%s : %c%c\0".as_ptr() as *const c_char,
                    symbol_str(b"lev_complete\0".as_ptr() as *mut c_char),
                    dig1 as c_int,
                    dig2 as c_int,
                );
            } else {
                sprintf(
                    mp,
                    b"%s : %c\0".as_ptr() as *const c_char,
                    symbol_str(b"lev_complete\0".as_ptr() as *mut c_char),
                    dig2 as c_int,
                );
            }
        } else {
            sprintf(
                mp,
                b"%s : %s\0".as_ptr() as *const c_char,
                symbol_str(b"lev_complete\0".as_ptr() as *mut c_char),
                abuse_ant_original_name(current_level),
            );
        }

        let font = abuse_ant_eh_font();
        // int w=eh->font()->width()*strlen(msg): int * size_t is unsigned
        let w = (abuse_ant_font_width(font) as u32).wrapping_mul(strlen(mp) as u32) as i32;
        let h = abuse_ant_font_height(font);
        let x = x1.wrapping_add(x2) / 2 - w / 2;
        let y = y1.wrapping_add(y2) / 2 - h / 2;
        let bright = abuse_ant_eh_bright_color();
        let medium = abuse_ant_eh_medium_color();
        let dark = abuse_ant_eh_dark_color();
        image_bar(
            screen,
            x.wrapping_sub(10) as i16,
            y.wrapping_sub(10) as i16,
            x.wrapping_add(w).wrapping_add(10) as i16,
            y.wrapping_add(h).wrapping_add(10) as i16,
            bright as u8,
        );
        image_bar(
            screen,
            x.wrapping_sub(9) as i16,
            y.wrapping_sub(9) as i16,
            x.wrapping_add(w).wrapping_add(9) as i16,
            y.wrapping_add(h).wrapping_add(9) as i16,
            medium as u8,
        );

        font_put_string(font, screen, x.wrapping_add(1), y.wrapping_add(1), mp, dark);
        font_put_string(font, screen, x, y, mp, bright);
        wm_flush_screen(eh);
        milli_wait(500);
    }
}

// ---- accessors (were shim/common/tramp_ant.cc, PLAN 4.5) ----
use crate::ports::game::eh as wm;
use crate::ports::lisp_gc::{ptr_pop1, ptr_push};
use crate::ports::mouse::jcmouse_set_position;
use crate::types::event_handler::event_handler;
use crate::types::fonts::JCFont;
use crate::types::image::image;
use crate::types::level::level;
use crate::types::simple_object::game_object;
use crate::types::view::view;

extern "C" {
    /// lbreak(fmt, ...) from the C library layer (variadic, as in lisp_gc.rs)
    fn lbreak(fmt: *const u8, ...);
}

#[no_mangle]
pub unsafe extern "C" fn abuse_ant_x(o: *mut c_void) -> *mut i32 { addr_of_mut!((*(o as *mut game_object)).base.x) }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_y(o: *mut c_void) -> *mut i32 { addr_of_mut!((*(o as *mut game_object)).base.y) }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_direction(o: *mut c_void) -> *mut i8 { addr_of_mut!((*(o as *mut game_object)).base.direction) }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_state(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.state }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_otype(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.otype }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_aitype(o: *mut c_void) -> u8 { (*(o as *mut game_object)).base.Aitype }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_aistate(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.Aistate }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_aistate_time(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.Aistate_time }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_set_aistate(o: *mut c_void, s: u16) { (*(o as *mut game_object)).base.Aistate = s; }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_hp(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.Hp }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_xvel(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Xvel }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_yvel(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Yvel }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_set_xvel(o: *mut c_void, v: i32) { (*(o as *mut game_object)).base.Xvel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_set_yvel(o: *mut c_void, v: i32) { (*(o as *mut game_object)).base.Yvel = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_set_xacel(o: *mut c_void, v: i32) { (*(o as *mut game_object)).base.Xacel = v; }
/// simple_object::set_gravity(int x) { grav_on=x; } (uchar member)
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_set_gravity(o: *mut c_void, v: i32) { (*(o as *mut game_object)).base.grav_on = v as u8; }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_set_targetable(o: *mut c_void, v: u8) { (*(o as *mut game_object)).base.targetable_on = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_total_objects(o: *mut c_void) -> u8 { (*(o as *mut game_object)).base.tobjs }
/// game_object::get_object(int x): bounds check, then objs[x] (extend.hpp:98)
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_get_object(o: *mut c_void, i: i32) -> *mut c_void {
    let g = o as *mut game_object;
    if i >= (*g).base.tobjs as i32 {
        lbreak(b"bad x for object\n\0".as_ptr());
        std::process::exit(0);
    }
    *(*g).base.objs.add(i as usize) as *mut c_void
}
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_lvars(o: *mut c_void) -> *mut i32 { (*(o as *mut game_object)).lvars }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_next_active(o: *mut c_void) -> *mut c_void { (*(o as *mut game_object)).next_active as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_first_active(l: *mut c_void) -> *mut c_void { (*(l as *mut level)).first_active as *mut c_void }
/// level::original_name(): first_name if set, else Name
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_original_name(l: *mut c_void) -> *mut c_char {
    let l = l as *mut level;
    if !(*l).first_name.is_null() { (*l).first_name } else { (*l).Name }
}
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_view_focus(v: *mut c_void) -> *mut c_void { (*(v as *mut view)).focus }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_view_next(v: *mut c_void) -> *mut c_void { (*(v as *mut view)).next as *mut c_void }
/// window_manager::set_mouse_position -> event_handler::set_mouse_position: if (mouse) mouse->set_position
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_eh_set_mouse(x: i32, y: i32) {
    let ev = (*wm).eh as *mut event_handler;
    if !(*ev).mouse.is_null() { jcmouse_set_position((*ev).mouse, x, y); }
}
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_eh_font() -> *mut c_void { (*wm).fnt as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_eh_bright_color() -> i32 { (*wm).hi }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_eh_medium_color() -> i32 { (*wm).med }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_eh_dark_color() -> i32 { (*wm).low }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_font_width(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).tl }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_font_height(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).th }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_image_width(im: *mut c_void) -> i32 { (*(im as *mut image)).w as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_ant_image_height(im: *mut c_void) -> i32 { (*(im as *mut image)).h as i32 }
