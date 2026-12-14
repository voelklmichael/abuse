//! abuse/src/collide.c -- literal port: add_collide, collide_patch::copy, level::check_collisions.
//! add_collide is only called from itself (dead code in the game): the selftest hl_selftest_collide.c
//! is its only exerciser. check_collisions needs live game objects and figures; the oracle covers it.
//! game_object / level members are reached through trampolines (shim/common/tramp_collide.cc,
//! tramp_sensor.cc); non-virtual C++ methods are called directly by their mangled names.
use core::ffi::c_void;
use core::ptr::null_mut;

use crate::types::collide_patch::collide_patch;
use crate::types::figure::figure;
use crate::types::simple_object::game_object;

/// class level (level.hpp) is large and its lists are private: only used through pointers here.
pub enum level {}

/// point_list (points.hpp): `{ unsigned char tot; unsigned char *data; }`, as in ports/points.rs.
#[repr(C)]
struct PointList {
    tot: u8,
    data: *mut u8,
}

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Znwj"]
    fn operator_new(size: u32) -> *mut c_void;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;

    #[link_name = "_Z17setback_intersectllRlS_lllll"]
    fn setback_intersect(
        x1: i32, y1: i32, x2: *mut i32, y2: *mut i32,
        xp1: i32, yp1: i32, xp2: i32, yp2: i32, inside: i32,
    ) -> i32;
    #[link_name = "_ZN11game_object13picture_spaceERlS0_S0_S0_"]
    fn go_picture_space(this: *mut game_object, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN11game_object8can_hurtEPS_"]
    fn go_can_hurt(this: *mut game_object, who: *mut game_object) -> i32;
    #[link_name = "_ZN11game_object8x_centerEv"]
    fn go_x_center(this: *mut game_object) -> i32;
    #[link_name = "_ZN11game_object9do_damageEiPS_llll"]
    fn go_do_damage(
        this: *mut game_object, amount: i32, from: *mut game_object,
        hitx: i32, hity: i32, push_xvel: i32, push_yvel: i32,
    );
    #[link_name = "_ZN11game_object11note_attackEPS_"]
    fn go_note_attack(this: *mut game_object, whom: *mut game_object);
    #[link_name = "_ZN5level12try_pushbackEP11game_objectS1_"]
    fn level_try_pushback(this: *mut level, subject: *mut game_object, target: *mut game_object);

    // shim/common/tramp_sensor.cc
    fn abuse_go_x(o: *mut game_object) -> i32;
    fn abuse_go_y(o: *mut game_object) -> i32;
}

/// `sizeof(collide_patch)` on i386 (see types/collide_patch.rs).
const COLLIDE_PATCH_SIZE: u32 = 28;
/// `sizeof(game_object *)`
const PTR_SIZE: i32 = 4;

/// `collide_patch(long X1,long Y1,long X2,long Y2,collide_patch *Next)` (collide.c:10, inline in C++)
unsafe fn collide_patch_new(x1: i32, y1: i32, x2: i32, y2: i32, next: *mut collide_patch) -> *mut collide_patch {
    let p = operator_new(COLLIDE_PATCH_SIZE) as *mut collide_patch;
    (*p).x1 = x1;
    (*p).y1 = y1;
    (*p).x2 = x2;
    (*p).y2 = y2;
    (*p).next = next;
    (*p).total = 0;
    (*p).touch = null_mut();
    p
}

/// `collide_patch *collide_patch::copy(collide_patch *Next)`  // collide.c:23
#[export_name = "_ZN13collide_patch4copyEPS_"]
pub unsafe extern "C" fn collide_patch_copy(this: *mut collide_patch, next: *mut collide_patch) -> *mut collide_patch {
    let p = collide_patch_new((*this).x1, (*this).y1, (*this).x2, (*this).y2, next);
    (*p).total = (*this).total;
    if (*this).total != 0 {
        (*p).touch = jmalloc(
            (*this).total.wrapping_mul(PTR_SIZE),
            b"collide patches\0".as_ptr(),
        ) as *mut *mut game_object;
        memcpy(
            (*p).touch as *mut c_void,
            (*this).touch as *const c_void,
            ((*this).total as u32).wrapping_mul(4) as usize,
        );
    } else {
        (*p).touch = null_mut();
    }
    p
}

/// `void add_collide(collide_patch *&first, long x1, long y1, long x2, long y2, game_object *who)`
/// collide.c:38. `first` is the C++ reference, passed as a pointer to the head pointer.
#[export_name = "_Z11add_collideRP13collide_patchllllP11game_object"]
pub unsafe extern "C" fn add_collide(
    first: *mut *mut collide_patch,
    x1: i32, y1: i32, x2: i32, y2: i32,
    who: *mut game_object,
) {
    let mut p = *first;
    while !p.is_null() {
        let next = (*p).next;
        // first see if light patch we are adding is enclosed entirely by another patch
        if x1 >= (*p).x1 && y1 >= (*p).y1 && x2 <= (*p).x2 && y2 <= (*p).y2 {
            if x1 > (*p).x1 {
                *first = collide_patch_copy(p, *first);
                (**first).x2 = x1.wrapping_sub(1);
            }
            if x2 < (*p).x2 {
                *first = collide_patch_copy(p, *first);
                (**first).x1 = x2.wrapping_add(1);
            }
            if y1 > (*p).y1 {
                *first = collide_patch_copy(p, *first);
                (**first).x1 = x1;
                (**first).x2 = x2;
                (**first).y2 = y1.wrapping_sub(1);
            }
            if y2 < (*p).y2 {
                *first = collide_patch_copy(p, *first);
                (**first).x1 = x1;
                (**first).x2 = x2;
                (**first).y1 = y2.wrapping_add(1);
            }
            (*p).x1 = x1;
            (*p).y1 = y1;
            (*p).x2 = x2;
            (*p).y2 = y2;

            (*p).total = (*p).total.wrapping_add(1);
            (*p).touch = jrealloc(
                (*p).touch as *mut c_void,
                PTR_SIZE.wrapping_mul((*p).total),
                b"object_patch_list\0".as_ptr(),
            ) as *mut *mut game_object;
            *(*p).touch.add(((*p).total - 1) as usize) = who;
            return;
        }

        // see if the patch completly covers another patch.
        if x1 <= (*p).x1 && y1 <= (*p).y1 && x2 >= (*p).x2 && y2 >= (*p).y2 {
            if x1 < (*p).x1 {
                add_collide(first, x1, y1, (*p).x1.wrapping_sub(1), y2, who);
            }
            if x2 > (*p).x2 {
                add_collide(first, (*p).x2.wrapping_add(1), y1, x2, y2, who);
            }
            if y1 < (*p).y1 {
                add_collide(first, (*p).x1, y1, (*p).x2, (*p).y1.wrapping_sub(1), who);
            }
            if y2 > (*p).y2 {
                add_collide(first, (*p).x1, (*p).y2.wrapping_add(1), (*p).x2, y2, who);
            }
            (*p).total = (*p).total.wrapping_add(1);
            (*p).touch = jrealloc(
                (*p).touch as *mut c_void,
                PTR_SIZE.wrapping_mul((*p).total),
                b"object_patch_list\0".as_ptr(),
            ) as *mut *mut game_object;
            *(*p).touch.add(((*p).total - 1) as usize) = who;
            return;
        }

        // see if we intersect another rect
        if !(x2 < (*p).x1 || y2 < (*p).y1 || x1 > (*p).x2 || y1 > (*p).y2) {
            // max(x,y) is `x>y ? x:y` and min(x,y) is `x<y ? x:y` in macs.hpp
            let (ax1, ay1, ax2, ay2);
            if x1 < (*p).x1 {
                let lo = if y1 > (*p).y1 { y1 } else { (*p).y1 };
                let hi = if y2 < (*p).y2 { y2 } else { (*p).y2 };
                add_collide(first, x1, lo, (*p).x1.wrapping_sub(1), hi, who);
                ax1 = (*p).x1;
            } else {
                ax1 = x1;
            }

            if x2 > (*p).x2 {
                let lo = if y1 > (*p).y1 { y1 } else { (*p).y1 };
                let hi = if y2 < (*p).y2 { y2 } else { (*p).y2 };
                add_collide(first, (*p).x2.wrapping_add(1), lo, x2, hi, who);
                ax2 = (*p).x2;
            } else {
                ax2 = x2;
            }

            if y1 < (*p).y1 {
                add_collide(first, x1, y1, x2, (*p).y1.wrapping_sub(1), who);
                ay1 = (*p).y1;
            } else {
                ay1 = y1;
            }

            if y2 > (*p).y2 {
                add_collide(first, x1, (*p).y2.wrapping_add(1), x2, y2, who);
                ay2 = (*p).y2;
            } else {
                ay2 = y2;
            }

            add_collide(first, ax1, ay1, ax2, ay2, who);
            return;
        }

        p = next;
    }

    *first = collide_patch_new(x1, y1, x2, y2, *first);
    (**first).total = 1;
    (**first).touch = jmalloc(PTR_SIZE, b"object_patch_list\0".as_ptr()) as *mut *mut game_object;
    *(**first).touch = who;
}

/// `void level::check_collisions()`  // collide.c:147
#[export_name = "_ZN5level16check_collisionsEv"]
pub unsafe extern "C" fn level_check_collisions(this: *mut level) {
    let mut l: i32 = 0;
    while l < abuse_collide_level_attack_total(this) {
        let subject = *abuse_collide_level_attack_list(this).add(l as usize);
        let (mut sx1, mut sy1, mut sx2, mut sy2) = (0i32, 0i32, 0i32, 0i32);
        go_picture_space(subject, &mut sx1, &mut sy1, &mut sx2, &mut sy2);
        let mut rec: *mut game_object = null_mut();
        // hitx/hity are only read when rec was set in the same pass (C leaves them uninitialised)
        let mut hitx: i32 = 0;
        let mut hity: i32 = 0;

        let mut j: i32 = 0;
        while j < abuse_collide_level_target_total(this) && rec.is_null() {
            let target = *abuse_collide_level_target_list(this).add(j as usize);
            let (mut tx1, mut ty1, mut tx2, mut ty2) = (0i32, 0i32, 0i32, 0i32);
            go_picture_space(target, &mut tx1, &mut ty1, &mut tx2, &mut ty2);
            // check to see if picture spaces collide
            if !(sx2 < tx1 || sy2 < ty1 || sx1 > tx2 || sy1 > ty2) {
                level_try_pushback(this, subject, target);

                // see if we can hurt him before calculating
                if go_can_hurt(subject, target) != 0 {
                    let _t_centerx = go_x_center(target);
                    let s_hit = (*abuse_collide_go_current_figure(subject)).hit as *mut PointList;
                    let t_damage = if abuse_collide_go_direction(target) > 0 {
                        (*abuse_collide_go_current_figure(target)).f_damage
                    } else {
                        (*abuse_collide_go_current_figure(target)).b_damage
                    } as *mut PointList;

                    let mut s_dat: *mut u8 = (*s_hit).data;
                    let mut i: i32 = (*s_hit).tot as i32 - 1;
                    while i > 0 && rec.is_null() {
                        let mut t_dat: *mut u8 = (*t_damage).data;
                        let mut jj: i32 = (*t_damage).tot as i32 - 1;
                        while jj > 0 && rec.is_null() {
                            // the two line segments to check; t_dat advances by two bytes per point
                            let xp1 = abuse_go_x(target).wrapping_add(abuse_collide_go_tx(target, *t_dat as i32));
                            t_dat = t_dat.add(1);
                            let yp1 = abuse_go_y(target).wrapping_add(abuse_collide_go_ty(target, *t_dat as i32));
                            t_dat = t_dat.add(1);
                            let xp2 = abuse_go_x(target).wrapping_add(abuse_collide_go_tx(target, *t_dat as i32));
                            let yp2 = abuse_go_y(target)
                                .wrapping_add(abuse_collide_go_ty(target, *t_dat.add(1) as i32));

                            let x1 = abuse_go_x(subject).wrapping_add(abuse_collide_go_tx(subject, *s_dat as i32));
                            let y1 = abuse_go_y(subject)
                                .wrapping_add(abuse_collide_go_ty(subject, *s_dat.add(1) as i32));
                            let mut x2 = abuse_go_x(subject)
                                .wrapping_add(abuse_collide_go_tx(subject, *s_dat.add(2) as i32));
                            let mut y2 = abuse_go_y(subject)
                                .wrapping_add(abuse_collide_go_ty(subject, *s_dat.add(3) as i32));

                            // ok, now we know which line segemnts to check for intersection
                            let _x2 = x2;
                            let _y2 = y2;
                            setback_intersect(x1, y1, &mut x2, &mut y2, xp1, yp1, xp2, yp2, 0);

                            if x2 != _x2 || _y2 != y2 {
                                rec = target;
                                hitx = (x1.wrapping_add(x2) / 2).wrapping_add(xp1.wrapping_add(xp2) / 2) / 2;
                                // sic: y1+y1, as in collide.c:212
                                hity = (y1.wrapping_add(y1) / 2).wrapping_add(yp1.wrapping_add(yp2) / 2) / 2;
                            }
                            jj -= 1;
                        }
                        s_dat = s_dat.add(2);
                        i -= 1;
                    }
                }
            }
            j += 1;
        }
        if !rec.is_null() {
            let amount = (*abuse_collide_go_current_figure(subject)).hit_damage as i32;
            go_do_damage(rec, amount, subject, hitx, hity, 0, 0);
            go_note_attack(subject, rec);
        }
        l += 1;
    }
}

// ---- accessors (were shim/common/tramp_collide.cc, PLAN 4.5) ----
use crate::ports::objects::{go_current_figure, go_tx, go_ty};

#[no_mangle]
pub unsafe extern "C" fn abuse_collide_go_tx(o: *mut game_object, x: i32) -> i32 { go_tx(o, x) }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_go_ty(o: *mut game_object, y: i32) -> i32 { go_ty(o, y) }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_go_direction(o: *mut game_object) -> i32 { (*o).base.direction as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_go_current_figure(o: *mut game_object) -> *mut figure { go_current_figure(o) }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_level_attack_list(l: *mut level) -> *mut *mut game_object { (*(l as *mut crate::types::level::level)).attack_list as *mut *mut game_object }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_level_attack_total(l: *mut level) -> i32 { (*(l as *mut crate::types::level::level)).attack_total }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_level_target_list(l: *mut level) -> *mut *mut game_object { (*(l as *mut crate::types::level::level)).target_list as *mut *mut game_object }
#[no_mangle]
pub unsafe extern "C" fn abuse_collide_level_target_total(l: *mut level) -> i32 { (*(l as *mut crate::types::level::level)).target_total }
