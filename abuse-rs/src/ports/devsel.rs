//! abuse/src/devsel.c -- literal port of tile_picker. The class ctor, the vtable and the two virtuals
//! (handle_inside_event, scroll_event) are forwarded from shim/devsel.cc; virtual calls go through
//! shim/common/tramp_devsel.cc. Inline C++ members are reached through one-line shim accessors.
//! Notes on C++ behaviour kept as is:
//! - `last_sel` is not initialised by the ctor; handle_inside_event reads it before any scroll_event.
//! - `blank` (devsel.c) is written and never read; `yo` and `pi` have no effect.
//! - scroll_event blacks the background with the global `eh`, not with its `wm` argument.
//! - the FORETILE / BACKTILE paths need the tile cache (game data) and are review-only in the selftest.
use core::ffi::{c_char, c_void};
use crate::types::event::event;
use core::ptr::addr_of_mut;
use crate::types::backtile::backtile;
use crate::types::foretile::foretile;
use crate::types::image::image;
use crate::types::tile_picker::tile_picker;
use crate::types::timage::trans_image;

const SPEC_FORETILE: i32 = 5;
const SPEC_BACKTILE: i32 = 6;
const SPEC_CHARACTER: i32 = 7;
const EV_MOUSE_BUTTON: i32 = 2;

#[no_mangle]
pub static mut cur_bg: i32 = 0; // devsel.c:6 (globals, unmangled)
#[no_mangle]
pub static mut cur_fg: i32 = 0;
#[no_mangle]
pub static mut cur_char: i32 = 0;

extern "C" {
    static mut foretiles: *mut i32;
    static mut backtiles: *mut i32;
    static mut nforetiles: i32;
    static mut nbacktiles: i32;
    static mut total_objects: i32;
    static mut eh: *mut c_void; // window_manager *eh
    static mut cash: u8; // cache_list cash: only its address is used

    #[link_name = "_ZN10cache_list5foretEi"]
    fn cache_foret(this: *mut c_void, id: i32) -> *mut foretile;
    #[link_name = "_ZN10cache_list5backtEi"]
    fn cache_backt(this: *mut c_void, id: i32) -> *mut backtile;
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9rectangleEssssh"]
    fn image_rectangle(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN11trans_image9put_imageEP5imageii"]
    fn trans_put_image(this: *mut trans_image, screen: *mut image, x: i32, y: i32);
    #[link_name = "_Z9scale_putP5imageS0_iiss"]
    fn scale_put(im: *mut image, screen: *mut image, x: i32, y: i32, w: i16, h: i16);
    #[link_name = "_Z15scale_put_transP5imageS0_iiss"]
    fn scale_put_trans(im: *mut image, screen: *mut image, x: i32, y: i32, w: i16, h: i16);

    // shim/devsel.cc
}

#[inline]
unsafe fn cash_addr() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}

// devsel.c:9 tile_picker::picw
#[export_name = "_ZN11tile_picker4picwEv"]
pub unsafe extern "C" fn tile_picker_picw(this: *mut tile_picker) -> i32 {
    match (*this).kind {
        SPEC_FORETILE => {
            let ft = cache_foret(cash_addr(), *foretiles);
            ((*(*ft).im).w as i32) / (*this).scale
        }
        SPEC_BACKTILE => {
            let bt = cache_backt(cash_addr(), *backtiles);
            ((*(*bt).im).w as i32) / (*this).scale
        }
        _ => 30 / (*this).scale,
    }
}

// devsel.c:27 tile_picker::pich
#[export_name = "_ZN11tile_picker4pichEv"]
pub unsafe extern "C" fn tile_picker_pich(this: *mut tile_picker) -> i32 {
    match (*this).kind {
        SPEC_FORETILE => {
            let ft = cache_foret(cash_addr(), *foretiles);
            ((*(*ft).im).h as i32) / (*this).scale
        }
        SPEC_BACKTILE => {
            let bt = cache_backt(cash_addr(), *backtiles);
            ((*(*bt).im).h as i32) / (*this).scale
        }
        _ => 40 / (*this).scale,
    }
}

// devsel.c:45 tile_picker::total
#[export_name = "_ZN11tile_picker5totalEv"]
pub unsafe extern "C" fn tile_picker_total(this: *mut tile_picker) -> i32 {
    match (*this).kind {
        SPEC_FORETILE => return nforetiles,
        SPEC_BACKTILE => return nbacktiles,
        SPEC_CHARACTER => return total_objects,
        _ => {}
    }
    1
}

// devsel.c:76 tile_picker::get_current
#[export_name = "_ZN11tile_picker11get_currentEv"]
pub unsafe extern "C" fn tile_picker_get_current(this: *mut tile_picker) -> i32 {
    match (*this).kind {
        SPEC_FORETILE => cur_fg,
        SPEC_BACKTILE => cur_bg,
        SPEC_CHARACTER => cur_char,
        _ => 0,
    }
}

// devsel.c:90 tile_picker::set_current
#[export_name = "_ZN11tile_picker11set_currentEi"]
pub unsafe extern "C" fn tile_picker_set_current(this: *mut tile_picker, x: i32) {
    match (*this).kind {
        SPEC_FORETILE => cur_fg = x,
        SPEC_BACKTILE => cur_bg = x,
        SPEC_CHARACTER => cur_char = x,
        _ => {}
    }
}

// devsel.c:8 tile_picker::recenter
#[export_name = "_ZN11tile_picker8recenterEP5imageP14window_manager"]
pub unsafe extern "C" fn tile_picker_recenter(this: *mut tile_picker, screen: *mut image, wm: *mut c_void) {
    let c = tile_picker_get_current(this);
    abuse_devsel_vset_x(this as *mut c_void, c, screen, wm);
}

// devsel.c:20 tile_picker::tile_picker (body; the scroller base is initialised in shim/devsel.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_devsel_ctor(this: *mut tile_picker, spec_type: i32, scale: i32, scroll_h: i32, wid: i32) {
    (*this).wid = wid;
    (*this).kind = spec_type;
    (*this).th = scroll_h;
    (*this).scale = scale;
    // set_size(picw()*wid, pich()*th): scroller::set_size is inline, so l/h are written directly
    let pw = tile_picker_picw(this).wrapping_mul(wid);
    let ph = tile_picker_pich(this).wrapping_mul(scroll_h);
    (*this).l = pw;
    (*this).h = ph;
    (*this).sx = tile_picker_get_current(this);
    (*this).t = tile_picker_total(this);
}

// devsel.c:103 tile_picker::scroll_event (virtual; forwarded from shim/devsel.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_devsel_scroll_event(this: *mut tile_picker, newx: i32, screen: *mut image, wm: *mut c_void) {
    let mut yo = (*this).y;
    let ya = tile_picker_pich(this);
    let xw = tile_picker_picw(this);
    let c = tile_picker_get_current(this);
    let mut xo: i32;
    let im = abuse_devsel_new_image(xw as i16, ya as i16); // image im(xw,ya)
    (*this).last_sel = newx;
    let x = (*this).x;
    let y = (*this).y;
    let l = (*this).l;
    let h = (*this).h;
    let wid = (*this).wid;
    let th = (*this).th;
    let t = (*this).t;
    // screen->bar(x,y,x+l-1,y+h-1,eh->black()) -- black comes from the global eh
    image_bar(
        screen,
        x as i16,
        y as i16,
        x.wrapping_add(l).wrapping_sub(1) as i16,
        y.wrapping_add(h).wrapping_sub(1) as i16,
        abuse_devsel_wm_black(eh) as u8,
    );
    let end = newx.wrapping_add(th.wrapping_mul(wid));
    let mut i = newx;
    while i < end {
        xo = x.wrapping_add((i.wrapping_sub(newx) % wid).wrapping_mul(xw));
        yo = y.wrapping_add((i.wrapping_sub(newx) / wid).wrapping_mul(ya));

        if i < t {
            match (*this).kind {
                SPEC_FORETILE => {
                    if *foretiles.offset(i as isize) < 0 {
                        // blank
                    } else {
                        image_clear(im, -1);
                        let fg = abuse_devsel_get_fg(i);
                        trans_put_image((*fg).im, im, 0, 0);
                        if (*this).rev != 0 {
                            image_bar(
                                screen,
                                xo as i16,
                                yo as i16,
                                xo.wrapping_add(xw).wrapping_sub(1) as i16,
                                yo.wrapping_add(ya).wrapping_sub(1) as i16,
                                abuse_devsel_wm_bright(wm) as u8,
                            );
                            scale_put_trans(im, screen, xo, yo, xw as i16, ya as i16);
                        } else {
                            scale_put(im, screen, xo, yo, xw as i16, ya as i16);
                        }
                    }
                }
                SPEC_BACKTILE => {
                    if *backtiles.offset(i as isize) < 0 {
                        // blank
                    } else {
                        let bg = abuse_devsel_get_bg(i);
                        scale_put((*bg).im, screen, xo, yo, xw as i16, ya as i16);
                    }
                }
                SPEC_CHARACTER => {
                    let fwd = abuse_devsel_char_forward(i);
                    trans_put_image(fwd, im, 0, 0);
                    scale_put(im, screen, xo, yo, xw as i16, ya as i16);
                }
                _ => {}
            }
        } else {
            // blank
        }

        if i == c {
            image_rectangle(
                screen,
                xo as i16,
                yo as i16,
                xo.wrapping_add(xw).wrapping_sub(1) as i16,
                yo.wrapping_add(ya).wrapping_sub(1) as i16,
                abuse_devsel_wm_bright(wm) as u8,
            );
        }
        i = i.wrapping_add(1);
    }
    abuse_devsel_delete_image(im);
}

// devsel.c:138 tile_picker::handle_inside_event (virtual; forwarded from shim/devsel.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_devsel_handle_inside_event(
    this: *mut tile_picker,
    ev: *mut c_void,
    screen: *mut image,
    wm: *mut c_void,
    _inm: *mut c_void,
) {
    if abuse_devsel_ev_type(ev) == EV_MOUSE_BUTTON {
        let y = (*this).y;
        let x = (*this).x;
        let pich = tile_picker_pich(this);
        let wid = (*this).wid;
        let picw = tile_picker_picw(this);
        let sel = (abuse_devsel_ev_y(ev).wrapping_sub(y) / pich)
            .wrapping_mul(wid)
            .wrapping_add(abuse_devsel_ev_x(ev).wrapping_sub(x) / picw)
            .wrapping_add((*this).last_sel);
        if sel < (*this).t && sel >= 0 && sel != tile_picker_get_current(this) {
            tile_picker_set_current(this, sel);
            abuse_devsel_vscroll_event(this as *mut c_void, (*this).last_sel, screen, wm);
        }
    }
}

// ---- tile_picker's vtable and constructor (were in shim/devsel.cc). tile_picker derives from scroller and overrides
// handle_inside_event, scroll_event and read (returns the object); the rest is scroller's layout. ----
use crate::ports::scroller::{ScrollerVt, sc_area, sc_draw_first, sc_draw, sc_handle_event, sc_selectable, sc_remap,
    sc_find, sc_unlink, sc_d1, sc_d0, sc_activate_on_mouse_move, sc_handle_up,
    sc_handle_down, sc_handle_left, sc_handle_right, sc_area_config_noop, sc_set_x};
unsafe extern "C" fn td_handle_inside_event(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    abuse_devsel_handle_inside_event(this as *mut tile_picker, ev as *mut c_void, screen, wm, inm)
}
unsafe extern "C" fn td_scroll_event(this: *mut c_void, newx: i32, screen: *mut image, wm: *mut c_void) {
    abuse_devsel_scroll_event(this as *mut tile_picker, newx, screen, wm)
}
unsafe extern "C" fn td_read(this: *mut c_void) -> *mut c_char {
    this as *mut c_char
}
#[export_name = "_ZTV11tile_picker"]
pub static TILE_PICKER_VT: ScrollerVt = ScrollerVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: sc_area,
    draw_first: sc_draw_first,
    draw: sc_draw,
    handle_event: sc_handle_event,
    selectable: sc_selectable,
    remap: sc_remap,
    read: td_read,
    find: sc_find,
    unlink: sc_unlink,
    d1: sc_d1,
    d0: sc_d0,
    activate_on_mouse_move: sc_activate_on_mouse_move,
    handle_inside_event: td_handle_inside_event,
    scroll_event: td_scroll_event,
    handle_up: sc_handle_up,
    handle_down: sc_handle_down,
    handle_left: sc_handle_left,
    handle_right: sc_handle_right,
    area_config: sc_area_config_noop,
    set_x: sc_set_x,
};

/// `tile_picker::tile_picker(X, Y, ID, spec_type, wm, scale, scroll_h, Wid, Next) : scroller(X,Y,ID,2,2,1,0,Next)`
#[export_name = "_ZN11tile_pickerC2EiiiiP14window_manageriiiP6ifield"]
pub unsafe extern "C" fn tile_picker_ctor_c2(this: *mut tile_picker, x: i32, y: i32, id: i32, spec_type: i32, _wm: *mut c_void,
                                             scale: i32, scroll_h: i32, wid: i32, next: *mut c_void) {
    crate::ports::scroller::scroller_ctor_c2(this as *mut crate::types::scroller::scroller, x, y, id, 2, 2, 1, 0, next);
    (*this).vptr = TILE_PICKER_VT.vptr() as *mut c_void;
    abuse_devsel_ctor(this, spec_type, scale, scroll_h, wid)
}
#[export_name = "_ZN11tile_pickerC1EiiiiP14window_manageriiiP6ifield"]
pub unsafe extern "C" fn tile_picker_ctor_c1(this: *mut tile_picker, x: i32, y: i32, id: i32, spec_type: i32, wm: *mut c_void,
                                             scale: i32, scroll_h: i32, wid: i32, next: *mut c_void) {
    tile_picker_ctor_c2(this, x, y, id, spec_type, wm, scale, scroll_h, wid, next)
}


// ---- formerly shim/common/tramp_devsel.cc. Virtuals through the scroller vtable: set_x (slot 19), scroll_event (13).
unsafe fn abuse_devsel_vset_x(o: *mut c_void, x: i32, screen: *mut image, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void)>(o, 19)(o, x, screen, wm)
}
unsafe fn abuse_devsel_vscroll_event(o: *mut c_void, newx: i32, screen: *mut image, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void)>(o, 13)(o, newx, screen, wm)
}
unsafe fn abuse_devsel_get_fg(i: i32) -> *mut foretile {
    crate::ports::game::get_fg_(crate::ports::game::the_game, i)
}
unsafe fn abuse_devsel_get_bg(i: i32) -> *mut backtile {
    crate::ports::game::get_bg_(crate::ports::game::the_game, i)
}
extern "C" {
    #[link_name = "_ZN14character_type12get_sequenceE15character_state"]
    fn devsel_character_get_sequence(this: *mut c_void, s: i32) -> *mut c_void;
}
/// `figures[i]->get_sequence(stopped)->get_figure(0)->forward`.
unsafe fn abuse_devsel_char_forward(i: i32) -> *mut trans_image {
    let ct = *crate::ports::chars::figures.offset(i as isize);
    let seq = devsel_character_get_sequence(ct as *mut c_void, 2) as *mut crate::types::sequence::sequence;
    let fig = crate::ports::morpher::get_figure(seq, 0);
    (*fig).forward
}
unsafe fn abuse_devsel_wm_black(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).bk }
unsafe fn abuse_devsel_wm_bright(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).hi }
/// `new image(w, h)`.
unsafe fn abuse_devsel_new_image(w: i16, h: i16) -> *mut image {
    crate::ports::image::abuse_new_image(w, h)
}
/// `delete im`: deleting destructor (vtable slot 2).
unsafe fn abuse_devsel_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im as *mut c_void, 2)(im as *mut c_void) }
}
unsafe fn abuse_devsel_ev_type(e: *mut c_void) -> i32 { (*(e as *mut event)).ty as i32 }
unsafe fn abuse_devsel_ev_x(e: *mut c_void) -> i32 { (*(e as *mut event)).mouse_move_x }
unsafe fn abuse_devsel_ev_y(e: *mut c_void) -> i32 { (*(e as *mut event)).mouse_move_y }
