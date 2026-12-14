//! abuse/src/statbar.c -- literal port. The ctor, the global `sbar` and the C++ forwarders of
//! class status_bar live in shim/statbar.cc; the field mirror is types/status_bar.rs, the view
//! mirror types/view.rs. game/level/event-handler state is read through shim/common/tramp_statbar.cc.
//! Integer rules: `xres`/`yres` are unsigned, so `xres/2-sb_w/2` is unsigned arithmetic (wrapping_sub).
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::image::image;
use crate::types::status_bar::{status_bar, TOTAL_WEAPONS};
use crate::types::view::view;

const SPEC_IMAGE: i32 = 4; // specs.hpp
const EDIT_MODE: i32 = 1;  // id.hpp

extern "C" {
    #[link_name = "_Z13playing_statei"]
    fn playing_state(state: i32) -> i32;
    static mut cash: u8; // cache_list cash: only its address is used
    static mut c_mouse1: i32;
    static mut c_mouse2: i32;
    static mut c_normal: i32;
    static mut c_target: i32;
    static mut dev: i32;
    static mut last_demo_mx: i32;
    static mut last_demo_my: i32;
    static mut last_demo_mbut: i32;
    static mut l_mouse_can_switch: *mut c_void;
    static l_undefined: *mut c_void;
    static mut small_render: *mut image; // dev.cpp: image *small_render (NULL unless small rendering)
    static mut screen: *mut image;       // headless video.c: the global screen
    static mut total_weapons: i32;
    static mut xres: u32;
    static mut yres: u32;

    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(sym: *mut c_void) -> *mut u8;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut u8) -> *mut c_void;
    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: *mut c_void, filename: *mut u8, name: *mut u8, typ: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut image;
    #[link_name = "_ZN5image4copyEv"]
    fn image_copy(this: *mut image) -> *mut image;
    #[link_name = "_Z15scale_put_transP5imageS0_iiss"]
    fn scale_put_trans(im: *mut image, scr: *mut image, x: i32, y: i32, w: i16, h: i16);
    #[link_name = "_Z9scale_putP5imageS0_iiss"]
    fn scale_put(im: *mut image, scr: *mut image, x: i32, y: i32, w: i16, h: i16);
    #[link_name = "_ZN4view12weapon_totalEi"]
    fn view_weapon_total(this: *mut view, t: i32) -> i32;


    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;
    fn sprintf(s: *mut u8, fmt: *const u8, ...) -> i32;
    fn puts(s: *const u8) -> i32;
}

#[inline]
unsafe fn cash_ptr() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}

// cash.img(id)
#[inline]
unsafe fn img(id: i32) -> *mut image {
    cache_img(cash_ptr(), id)
}

// cash.reg(name, iname, SPEC_IMAGE)  (rm_dups = 0)
#[inline]
unsafe fn reg(sbname: *mut u8, iname: *mut u8) -> i32 {
    cache_reg(cash_ptr(), sbname, iname, SPEC_IMAGE, 0)
}

// image::width()/height() return short; the int expressions in statbar.c widen them
#[inline]
unsafe fn width(im: *mut image) -> i32 {
    (*im).w as i32
}
#[inline]
unsafe fn height(im: *mut image) -> i32 {
    (*im).h as i32
}

// `small_render ? a : b` on a pointer test
#[inline]
unsafe fn small() -> bool {
    !small_render.is_null()
}

// view.hpp:  int has_weapon(int t) { return god || (weapons[t]!=-1); }
#[inline]
unsafe fn has_weapon(v: *mut view, t: i32) -> i32 {
    ((*v).god != 0 || *(*v).weapons.offset(t as isize) != -1) as i32
}

// statbar.c:14  status_bar::status_bar() is in shim/statbar.cc (ctor forwarder)
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_ctor(this: *mut status_bar) {
    (*this).v = null_mut();
    (*this).need_rf = 1;
    (*this).changed_cursor = 0;
    (*this).icon_in_selection = -1;
    (*this).currently_selected_weapon = -1;
}

// statbar.c:26
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_load(this: *mut status_bar) {
    let mut sbname = [0u8; 100];
    let mut iname = [0u8; 20];
    let l_name = make_find_symbol(b"sbar_file\0".as_ptr() as *mut u8);
    if symbol_value(l_name) != l_undefined {
        strcpy(sbname.as_mut_ptr(), lstring_value(symbol_value(l_name)));
    } else {
        strcpy(sbname.as_mut_ptr(), b"art/statbar.spe\0".as_ptr());
    }

    for i in 0..TOTAL_WEAPONS {
        sprintf(iname.as_mut_ptr(), b"bweap%04d.pcx\0".as_ptr(), (i + 1) as i32);
        (*this).bweap[i] = reg(sbname.as_mut_ptr(), iname.as_mut_ptr());

        sprintf(iname.as_mut_ptr(), b"dweap%04d.pcx\0".as_ptr(), (i + 1) as i32);
        (*this).dweap[i] = reg(sbname.as_mut_ptr(), iname.as_mut_ptr());
    }

    for i in 0..30 {
        sprintf(iname.as_mut_ptr(), b"bnum%02d\0".as_ptr(), i as i32);
        (*this).bnum[i] = reg(sbname.as_mut_ptr(), iname.as_mut_ptr());
    }

    (*this).sbar = reg(sbname.as_mut_ptr(), b"sbar\0".as_ptr() as *mut u8);
    (*this).sbar_select = reg(sbname.as_mut_ptr(), b"sbar_select\0".as_ptr() as *mut u8);
    (*this).sbar_numpad = reg(sbname.as_mut_ptr(), b"sbar_numpad\0".as_ptr() as *mut u8);
}

// statbar.c:72  (private; reached from redraw/draw_health/draw_ammo)
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_draw_num(_this: *mut status_bar, scr: *mut image, mut x: i32, y: i32, mut num: i32, offset: *mut i32) {
    if num < 0 || num > 999 {
        puts(b"bad number for statbar\0".as_ptr());
        return;
    }

    let im = img(*offset);
    let dw = if small() { width(im).wrapping_mul(2) } else { width(im) };
    let dh = if small() { height(im).wrapping_mul(2) } else { height(im) };

    let mut n = num / 100;
    scale_put(img(*offset.add(n as usize)), scr, x, y, dw as i16, dh as i16);
    num = num.wrapping_sub(n.wrapping_mul(100));

    x = x.wrapping_add(dw);
    n = num / 10;
    scale_put(img(*offset.add(n as usize)), scr, x, y, dw as i16, dh as i16);
    num = num.wrapping_sub(n.wrapping_mul(10));

    x = x.wrapping_add(dw);
    scale_put(img(*offset.add(num as usize)), scr, x, y, dw as i16, dh as i16);
}

// statbar.c:98 (private)
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_area(this: *mut status_bar, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32) {
    if (*this).sbar <= 0 || total_weapons == 0 {
        *x2 = xres as i32;
        *y2 = yres as i32;
        *x1 = *x2;
        *y1 = *y2;
        return;
    }

    let sb = img((*this).sbar);

    // status bar width & height
    let mut sb_w = width(sb);
    let mut sb_h = height(sb);
    if small() {
        sb_w = sb_w.wrapping_mul(2);
        sb_h = sb_h.wrapping_mul(2);
    }

    *x1 = (xres / 2).wrapping_sub((sb_w / 2) as u32) as i32;
    *y1 = yres.wrapping_sub(sb_h as u32) as i32;
    *x2 = (xres / 2).wrapping_add((sb_w / 2) as u32) as i32;
    *y2 = yres as i32;
}

// statbar.c:117
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_draw_health(this: *mut status_bar, scr: *mut image, amount: i32) {
    if total_weapons != 0 {
        let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
        abuse_statbar_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
        abuse_statbar_draw_num(
            this,
            scr,
            x1.wrapping_add(if small() { 17 * 2 } else { 17 }),
            y1.wrapping_add(if small() { 11 * 2 } else { 11 }),
            amount,
            (*this).bnum.as_mut_ptr(),
        );
    }
}

// statbar.c:129
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_draw_ammo(this: *mut status_bar, scr: *mut image, weapon_num: i32, amount: i32, light: i32) {
    if total_weapons != 0 {
        let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
        abuse_statbar_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
        let x = if small() {
            x1.wrapping_add(52 * 2).wrapping_add(weapon_num.wrapping_mul(34 * 2))
        } else {
            x1.wrapping_add(52).wrapping_add(weapon_num.wrapping_mul(34))
        };
        let y = y1.wrapping_add(if small() { 25 * 2 } else { 25 });
        abuse_statbar_draw_num(this, scr, x, y, amount, (*this).bnum.as_mut_ptr().add(if light != 0 { 20 } else { 10 }));
    }
}

// statbar.c:140 (private)
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_mouse_in_area(this: *mut status_bar) -> i32 {
    let v = (*this).v;
    if v.is_null() {
        return 0;
    }
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    abuse_statbar_area(this, &mut x1, &mut y1, &mut x2, &mut y2);

    let (mx, my) = if small() {
        (
            (*v).pointer_x.wrapping_sub((*v).cx1).wrapping_mul(2).wrapping_add((*v).cx1),
            (*v).pointer_y.wrapping_sub((*v).cy1).wrapping_mul(2).wrapping_add((*v).cy1),
        )
    } else {
        ((*v).pointer_x, (*v).pointer_y)
    };

    if mx >= x1 && my >= y1 && mx <= x2 && my <= y2 {
        1
    } else {
        0
    }
}

// statbar.c:162
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_draw_update(this: *mut status_bar) {
    if total_weapons != 0 && !(*this).v.is_null() {
        if symbol_value(l_mouse_can_switch) != l_undefined && !symbol_value(l_mouse_can_switch).is_null() && abuse_statbar_mouse_in_area(this) != 0 {
            if (abuse_statbar_tick_counter() & 4) == 0 {
                abuse_statbar_set_mouse_shape(image_copy(img(c_mouse1)), 4, 4);
            } else {
                abuse_statbar_set_mouse_shape(image_copy(img(c_mouse2)), 4, 4);
            }
            (*this).changed_cursor = 1;
        } else if (*this).changed_cursor != 0 {
            if (dev & EDIT_MODE) == 0 {
                abuse_statbar_set_mouse_shape(image_copy(img(c_target)), 8, 8);
            } else {
                abuse_statbar_set_mouse_shape(image_copy(img(c_normal)), 1, 1);
            }
            (*this).changed_cursor = 0;
        }

        if (*this).need_rf != 0 {
            abuse_statbar_redraw(this, screen);
        }
    }
}

// statbar.c:189
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_redraw(this: *mut status_bar, scr: *mut image) {
    (*this).need_rf = 0;
    let v = (*this).v;
    if v.is_null() {
        return;
    }

    if total_weapons != 0 {
        if abuse_statbar_playing_state() == 0 {
            return;
        }

        let sb = img((*this).sbar);

        // status bar width & height
        let mut sb_w = width(sb);
        let mut sb_h = height(sb);
        if small() {
            sb_w = sb_w.wrapping_mul(2);
            sb_h = sb_h.wrapping_mul(2);
        }

        // status bar x & y position
        let sx = (xres / 2).wrapping_sub((sb_w / 2) as u32) as i32;
        let sy = yres.wrapping_sub(sb_h as u32) as i32;

        // weapon x offset, and x add increment
        let wx = if small() { 80 } else { 40 };
        let wa = if small() { 34 * 2 } else { 34 };

        // weapon icon width & height
        let ww = if small() { width(img((*this).bweap[0])) * 2 } else { width(img((*this).bweap[0])) };
        let wh = if small() { height(img((*this).bweap[0])) * 2 } else { height(img((*this).bweap[0])) };

        // numpad y offset
        let np_yo = if small() { 42 } else { 21 };
        let np_w = if small() { width(img((*this).sbar_numpad)) * 2 } else { width(img((*this).sbar_numpad)) };
        let np_h = if small() { height(img((*this).sbar_numpad)) * 2 } else { height(img((*this).sbar_numpad)) };

        // selection bar width * height
        let sel_w = if small() { width(img((*this).sbar_select)) * 2 } else { width(img((*this).sbar_select)) };
        let sel_h = if small() { height(img((*this).sbar_select)) * 2 } else { height(img((*this).sbar_select)) };

        let sel_off = if small() { 8 } else { 4 };
        scale_put(sb, scr, sx, sy, sb_w as i16, sb_h as i16);

        if !(*v).focus.is_null() {
            abuse_statbar_draw_num(
                this,
                scr,
                sx.wrapping_add(if small() { 17 * 2 } else { 17 }),
                sy.wrapping_add(if small() { 11 * 2 } else { 11 }),
                abuse_statbar_hp((*v).focus),
                (*this).bnum.as_mut_ptr(),
            );
        }

        let mut ammo_x;
        let ammo_y;
        if small() {
            ammo_x = sx.wrapping_add(52 * 2);
            ammo_y = sy.wrapping_add(25 * 2);
        } else {
            ammo_x = sx.wrapping_add(52);
            ammo_y = sy.wrapping_add(25);
        }

        let mut x_on = sx.wrapping_add(wx);
        let mut t = TOTAL_WEAPONS as i32;
        if t >= total_weapons {
            t = total_weapons;
        }
        let mut i: i32 = 0;
        while i < t {
            if has_weapon(v, i) != 0 {
                if (*v).current_weapon == i {
                    scale_put_trans(img((*this).bweap[i as usize]), scr, x_on, sy, ww as i16, wh as i16);
                } else {
                    scale_put_trans(img((*this).dweap[i as usize]), scr, x_on, sy, ww as i16, wh as i16);
                }

                scale_put_trans(img((*this).sbar_numpad), scr, x_on.wrapping_sub(2), sy.wrapping_add(np_yo), np_w as i16, np_h as i16);

                if (*v).current_weapon == i {
                    abuse_statbar_draw_num(this, scr, ammo_x, ammo_y, view_weapon_total(v, i), (*this).bnum.as_mut_ptr().add(20));
                } else {
                    abuse_statbar_draw_num(this, scr, ammo_x, ammo_y, view_weapon_total(v, i), (*this).bnum.as_mut_ptr().add(10));
                }

                if i == (*this).icon_in_selection {
                    scale_put_trans(img((*this).sbar_select), scr, x_on.wrapping_add(sel_off), sy, sel_w as i16, sel_h as i16);
                }
            }
            i += 1;
            x_on = x_on.wrapping_add(wa);
            ammo_x = ammo_x.wrapping_add(wa);
        }
    }
}

// statbar.c:224
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_step(this: *mut status_bar) {
    let v = (*this).v;
    if v.is_null() {
        return;
    }
    if symbol_value(l_mouse_can_switch) == l_undefined || symbol_value(l_mouse_can_switch).is_null() {
        return;
    }

    // the C++ computes sb_w/sb_h here but never reads them; the cash.img() call still happens
    if (*this).sbar > 0 && total_weapons != 0 {
        let sb = img((*this).sbar);
        let _ = width(sb);
        let _ = height(sb);
    }

    // see if the mouse is in the sbar region (demo_x already corrected for small_render)
    let (mut sx1, mut sy1, mut sx2, mut sy2) = (0i32, 0i32, 0i32, 0i32);
    abuse_statbar_area(this, &mut sx1, &mut sy1, &mut sx2, &mut sy2);

    let view_y2 = if small() { ((*v).cy2.wrapping_sub((*v).cy1).wrapping_add(1)).wrapping_mul(2).wrapping_add((*v).cy1) } else { (*v).cy2 };
    if sy1 < view_y2 {
        // tell view to shrink if it is overlapping the status bar
        (*v).suggest.send_view = 1;
        (*v).suggest.cx1 = (*v).cx1;
        (*v).suggest.cy1 = (*v).cy1;
        (*v).suggest.cx2 = (*v).cx2;
        (*v).suggest.cy2 = if small() { (sy1.wrapping_sub((*v).cy1).wrapping_sub(2)) / 2 + (*v).cy1 } else { sy1.wrapping_sub(2) };
    }

    if (*this).sbar <= 0 || total_weapons == 0 {
        return;
    }

    let mut mx = if small() { (last_demo_mx.wrapping_sub((*v).cx1)).wrapping_mul(2).wrapping_add((*v).cx1) } else { last_demo_mx };
    let my = if small() { (last_demo_my.wrapping_sub((*v).cy1)).wrapping_mul(2).wrapping_add((*v).cy1) } else { last_demo_my };

    if mx > sx1 && my > sy1 && mx < sx2 && my < sy2 {
        let new_target: i32;

        mx = mx.wrapping_sub(sx1);
        if small() {
            mx /= 2;
        }

        mx = mx.wrapping_sub(47);
        if mx < 0 {
            new_target = 0;
        } else {
            let mut nt = mx / 33;
            if nt >= TOTAL_WEAPONS as i32 {
                nt = TOTAL_WEAPONS as i32 - 1;
            }
            if nt >= total_weapons {
                nt = total_weapons - 1;
            }
            new_target = nt;
        }

        if has_weapon(v, new_target) != 0 && new_target != (*this).icon_in_selection {
            (*this).icon_in_selection = new_target;
            (*this).need_rf = 1; // need_refresh()
        }

        if last_demo_mbut == 2 && (*this).icon_in_selection != (*v).current_weapon && (*this).icon_in_selection != -1 {
            // the user requested a weapon change
            (*v).suggest.send_weapon_change = 1;
            (*v).suggest.new_weapon = (*this).icon_in_selection;
        }
    } else if (*this).icon_in_selection != -1 {
        (*this).icon_in_selection = -1;
        (*this).need_rf = 1; // need_refresh()
    }

    // see if a new weapon has been selected other than the one we think is selected,
    // if so redraw the status bar
    if (*this).currently_selected_weapon != (*v).current_weapon {
        (*this).currently_selected_weapon = (*v).current_weapon;
        (*this).need_rf = 1; // need_refresh()
    }
}

// ---- accessors (were shim/common/tramp_statbar.cc, PLAN 4.5) ----
use crate::types::simple_object::game_object;
use crate::ports::game::{eh as wm, the_game};
use crate::ports::level::current_level;
use crate::ports::mouse::jcmouse_set_shape;

#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_playing_state() -> i32 { playing_state((*the_game).state) }
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_tick_counter() -> u32 { (*current_level).ctick }
/// window_manager::set_mouse_shape -> event_handler::set_mouse_shape -> JCMouse::set_shape(im, -cx, -cy)
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_set_mouse_shape(im: *mut image, centerx: i32, centery: i32) {
    let ev = (*wm).eh as *mut crate::types::event_handler::event_handler;
    jcmouse_set_shape((*ev).mouse, im, -centerx, -centery);
}
#[no_mangle]
pub unsafe extern "C" fn abuse_statbar_hp(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.Hp as i32 }

// ---- status_bar: the global `sbar`, its static initialiser and the C++ method names (was shim/statbar.cc; PLAN 4.5b F3) ----
// The C++ dynamic initialiser of `sbar` is replaced by static_init(), called first thing in game_main.
#[no_mangle]
pub static mut sbar: status_bar = unsafe { core::mem::zeroed() };

pub unsafe fn static_init() {
    abuse_statbar_ctor(addr_of_mut!(sbar));
}

#[export_name = "_ZN10status_barC1Ev"]
pub unsafe extern "C" fn status_bar_ctor_c1(this: *mut status_bar) { abuse_statbar_ctor(this) }
#[export_name = "_ZN10status_barC2Ev"]
pub unsafe extern "C" fn status_bar_ctor_c2(this: *mut status_bar) { abuse_statbar_ctor(this) }
#[export_name = "_ZN10status_bar4loadEv"]
pub unsafe extern "C" fn status_bar_load(this: *mut status_bar) { abuse_statbar_load(this) }
#[export_name = "_ZN10status_bar6redrawEP5image"]
pub unsafe extern "C" fn status_bar_redraw(this: *mut status_bar, scr: *mut image) { abuse_statbar_redraw(this, scr) }
#[export_name = "_ZN10status_bar4stepEv"]
pub unsafe extern "C" fn status_bar_step(this: *mut status_bar) { abuse_statbar_step(this) }
#[export_name = "_ZN10status_bar11draw_healthEP5imagei"]
pub unsafe extern "C" fn status_bar_draw_health(this: *mut status_bar, scr: *mut image, amount: i32) { abuse_statbar_draw_health(this, scr, amount) }
#[export_name = "_ZN10status_bar9draw_ammoEP5imageiii"]
pub unsafe extern "C" fn status_bar_draw_ammo(this: *mut status_bar, scr: *mut image, weapon_num: i32, amount: i32, light: i32) {
    abuse_statbar_draw_ammo(this, scr, weapon_num, amount, light)
}
#[export_name = "_ZN10status_bar11draw_updateEv"]
pub unsafe extern "C" fn status_bar_draw_update(this: *mut status_bar) { abuse_statbar_draw_update(this) }
#[export_name = "_ZN10status_bar4areaERiS0_S0_S0_"]
pub unsafe extern "C" fn status_bar_area(this: *mut status_bar, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32) {
    abuse_statbar_area(this, x1, y1, x2, y2)
}
#[export_name = "_ZN10status_bar8draw_numEP5imageiiiPi"]
pub unsafe extern "C" fn status_bar_draw_num(this: *mut status_bar, scr: *mut image, x: i32, y: i32, num: i32, offset: *mut i32) {
    abuse_statbar_draw_num(this, scr, x, y, num, offset)
}
#[export_name = "_ZN10status_bar13mouse_in_areaEv"]
pub unsafe extern "C" fn status_bar_mouse_in_area(this: *mut status_bar) -> i32 { abuse_statbar_mouse_in_area(this) }
