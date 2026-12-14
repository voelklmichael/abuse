//! abuse/src/gui.c -- literal port. The ctors, the dtor of ico_switch_button, the vtables and the
//! forwarders of the methods live in shim/gui.cc; virtual calls on ifield and the `new event` / font
//! accessors go through shim/common/tramp_gui.cc. Mirrors: types/ifield.rs, types/ico_button.rs,
//! types/ico_switch_button.rs, types/filter.rs (color_filter), types/event.rs, types/image.rs.
//! Known C++ behaviour kept on purpose: ico_button::draw pushes the activate event twice when the
//! button becomes active (two identical tests in a row); the ctor leaves `act` uninitialised (the first
//! draw reads it); ico_switch_button::handle_event dereferences cur_but without a NULL test (empty list).
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::filter::color_filter;
use crate::types::event::event;
use crate::types::ico_button::ico_button;
use crate::types::ico_switch_button::ico_switch_button;
use crate::types::ifield::ifield;
use crate::ports::input::{ifield_find_default, ifield_remap_default, ifield_selectable_default, ifield_unlink_default, IfieldVt};
use crate::types::window_manager::window_manager;
use core::ffi::c_char;
use crate::types::image::image;
use crate::ports::input::{abuse_input_v_draw_first, abuse_input_v_read};

// event.hpp
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;

extern "C" {
    static mut cash: u8; // cache_list cash: only its address is used
    static mut color_table: *mut color_filter; // loader2.hpp: color_filter *color_table
    static mut S_BUTTON_PRESS_SND: i32;        // long, 32 bit
    static mut sfx_volume: i32;

    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut i8) -> *mut i8;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut image;
    #[link_name = "_ZN10cache_list3sfxEi"]
    fn cache_sfx(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_ZN12sound_effect4playEiii"]
    fn sound_play(this: *mut c_void, volume: i32, pitch: i32, panpot: i32);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: *mut c_void, screen: *mut image, x: i32, y: i32, st: *mut i8, color: i32);


    fn strncpy(d: *mut i8, s: *const i8, n: usize) -> *mut i8;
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

// image::width()/height() return short; the int expressions widen them
#[inline]
unsafe fn width(im: *mut image) -> i32 {
    (*im).w as i32
}
#[inline]
unsafe fn height(im: *mut image) -> i32 {
    (*im).h as i32
}

// ifield::area / draw / handle_event / unlink / dtor, virtual calls as in C++
#[inline]
unsafe fn v_area(f: *mut ifield, x1: &mut i32, y1: &mut i32, x2: &mut i32, y2: &mut i32, wm: *mut c_void) {
    abuse_gui_ifield_area(f, x1, y1, x2, y2, wm);
}
#[inline]
unsafe fn v_draw(f: *mut ifield, active: i32, screen: *mut image, wm: *mut c_void) {
    abuse_gui_ifield_draw(f, active, screen, wm);
}
#[inline]
unsafe fn v_handle_event(f: *mut ifield, ev: *mut event, screen: *mut image, wm: *mut c_void, im: *mut c_void) {
    abuse_gui_ifield_handle_event(f, ev, screen, wm, im);
}

// gui.c: `ev.type==EV_KEY && ev.key==13 || ev.type==EV_MOUSE_BUTTON && ev.mouse_button`
#[inline]
unsafe fn is_activation(ev: *mut event) -> bool {
    ((*ev).ty == EV_KEY && (*ev).key == 13) || ((*ev).ty == EV_MOUSE_BUTTON && (*ev).mouse_button != 0)
}

// filter.hpp:33  color_filter::lookup_color (inline in the header; color_table is the only member)
#[inline]
unsafe fn lookup_color(r: i32, g: i32, b: i32) -> u8 {
    let t = (*color_table).color_table;
    *t.offset(r.wrapping_mul(32 * 32).wrapping_add(g.wrapping_mul(32)).wrapping_add(b) as isize)
}

// gui.c:10  ico_button::set_act_id
#[export_name = "_ZN10ico_button10set_act_idEi"]
pub unsafe extern "C" fn abuse_gui_ico_button_set_act_id(this: *mut ico_button, id: i32) {
    (*this).activate_id = id;
}

// gui.c:94  ico_button::draw
#[no_mangle]
pub unsafe extern "C" fn abuse_gui_ico_button_draw(this: *mut ico_button, active: i32, screen: *mut image, wm: *mut c_void) {
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    v_area(this as *mut ifield, &mut x1, &mut y1, &mut x2, &mut y2, wm);

    if active != (*this).act && (*this).activate_id != -1 && active != 0 {
        abuse_gui_push_message(wm, (*this).activate_id, null_mut());
    }

    if (*this).up != 0 && active == 0 {
        image_put_image(img((*this).u), screen, x1 as i16, y1 as i16, 0);
    } else if (*this).up != 0 && active != 0 {
        image_put_image(img((*this).ua), screen, x1 as i16, y1 as i16, 0);
    } else if (*this).up == 0 && active == 0 {
        image_put_image(img((*this).d), screen, x1 as i16, y1 as i16, 0);
    } else {
        image_put_image(img((*this).da), screen, x1 as i16, y1 as i16, 0);
    }

    // the same condition as above: the activate event is pushed a second time (C++ behaviour)
    if (*this).act != active && active != 0 && (*this).activate_id != -1 {
        abuse_gui_push_message(wm, (*this).activate_id, null_mut());
    }
    (*this).act = active;

    if active != 0 && (*this).key[0] != 0 {
        let g = 80;
        image_bar(screen, 0, 0, 144, 20, 0);
        let font = abuse_gui_wm_font(wm);
        let s = symbol_str((*this).key.as_mut_ptr());
        let c = lookup_color(g >> 3, g >> 3, g >> 3) as i32;
        font_put_string(font, screen, 0, 0, s, c);
    } else if active == 0 && (*this).key[0] != 0 {
        image_bar(screen, 0, 0, 144, 20, 0);
    }
}

// gui.c:136  ico_button::handle_event
#[no_mangle]
pub unsafe extern "C" fn abuse_gui_ico_button_handle_event(this: *mut ico_button, ev: *mut event, screen: *mut image, wm: *mut c_void, _im: *mut c_void) {
    if is_activation(ev) {
        let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
        v_area(this as *mut ifield, &mut x1, &mut y1, &mut x2, &mut y2, wm);
        (*this).up = ((*this).up == 0) as i32;
        v_draw(this as *mut ifield, (*this).act, screen, wm);
        abuse_gui_push_message(wm, (*this).base.id, this as *mut c_void);
        if S_BUTTON_PRESS_SND != 0 {
            let s = cache_sfx(cash_ptr(), S_BUTTON_PRESS_SND);
            sound_play(s, sfx_volume, 128, 128);
        }
    }
}

// gui.c:161  ico_button::area
#[no_mangle]
pub unsafe extern "C" fn abuse_gui_ico_button_area(this: *mut ico_button, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, _wm: *mut c_void) {
    *x1 = (*this).base.x;
    *y1 = (*this).base.y;
    *x2 = (*this).base.x.wrapping_add(width(img((*this).u))).wrapping_sub(1);
    *y2 = (*this).base.y.wrapping_add(height(img((*this).u))).wrapping_sub(1);
}

// gui.c:168  ico_button::ico_button (the vptr is stored by the shim's C++ ctor before this runs)
#[export_name = "_ZN10ico_buttonC2EiiiiiiiP6ifieldiPc"]
pub unsafe extern "C" fn abuse_gui_ico_button_ctor(this: *mut ico_button, X: i32, Y: i32, ID: i32, Up: i32, down: i32, upa: i32, downa: i32,
                                                  Next: *mut ifield, act_id: i32, help_key: *mut i8) {
    (*this).base.vptr = ICO_BUTTON_VT.vptr();
    if !help_key.is_null() {
        strncpy((*this).key.as_mut_ptr(), help_key, 15);
        (*this).key[15] = 0;
    } else {
        (*this).key[0] = 0;
    }
    (*this).up = 1;
    (*this).base.x = X;
    (*this).base.y = Y;
    (*this).base.id = ID;
    (*this).u = Up;
    (*this).d = down;
    (*this).ua = upa;
    (*this).da = downa;
    (*this).base.next = Next;
    (*this).activate_id = act_id;
}

// gui.c:188  ico_switch_button::ico_switch_button
#[export_name = "_ZN17ico_switch_buttonC2EiiiiP6ifieldS1_"]
pub unsafe extern "C" fn abuse_gui_ico_switch_ctor(this: *mut ico_switch_button, X: i32, Y: i32, ID: i32, mut start_on: i32,
                                                  butts: *mut ifield, Next: *mut ifield) {
    (*this).base.vptr = ICO_SWITCH_BUTTON_VT.vptr();
    (*this).base.x = X;
    (*this).base.y = Y;
    (*this).base.id = ID;
    (*this).base.next = Next;
    (*this).blist = butts;
    (*this).cur_but = butts;
    (*this).act = 0;
    let mut b = (*this).blist;
    while !b.is_null() {
        (*b).x = (*this).base.x;
        (*b).y = (*this).base.y;
        b = (*b).next;
    }
    // while (cur_but && start_on--) cur_but=cur_but->next;
    while !(*this).cur_but.is_null() {
        let t = start_on;
        start_on = start_on.wrapping_sub(1);
        if t == 0 {
            break;
        }
        (*this).cur_but = (*(*this).cur_but).next;
    }
    if (*this).cur_but.is_null() {
        (*this).cur_but = (*this).blist;
    }
}

// gui.c:216  ico_switch_button::area
#[no_mangle]
pub unsafe extern "C" fn abuse_gui_ico_switch_area(this: *mut ico_switch_button, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut c_void) {
    let (mut mx1, mut my1, mut mx2, mut my2) = (10000i32, 10000i32, -10000i32, -10000i32);
    let (mut X1, mut Y1, mut X2, mut Y2) = (0i32, 0i32, 0i32, 0i32);
    let mut b = (*this).blist;
    while !b.is_null() {
        v_area(b, &mut X1, &mut Y1, &mut X2, &mut Y2, wm);
        if X1 < mx1 {
            mx1 = X1;
        }
        if Y1 < my1 {
            my1 = Y1;
        }
        if X2 > mx2 {
            mx2 = X2;
        }
        if Y2 > my2 {
            my2 = Y2;
        }
        b = (*b).next;
    }
    if (*this).blist.is_null() {
        mx1 = (*this).base.x;
        mx2 = mx1;
        my1 = (*this).base.y;
        my2 = my1;
    }
    *x1 = mx1;
    *y1 = my1;
    *x2 = mx2;
    *y2 = my2;
}

// gui.c:242  ico_switch_button::unlink
#[no_mangle]
pub unsafe extern "C" fn abuse_gui_ico_switch_unlink(this: *mut ico_switch_button, id: i32) -> *mut ifield {
    let mut last: *mut ifield = null_mut();
    let mut b = (*this).blist;
    while !b.is_null() {
        if (*b).id == id {
            if !last.is_null() {
                (*last).next = (*b).next;
            } else {
                (*this).blist = (*b).next;
            }
            if (*this).cur_but == b {
                (*this).cur_but = (*this).blist;
            }
            return b;
        }
        let x = abuse_gui_ifield_unlink(b, id);
        if !x.is_null() {
            return x;
        }
        last = b;
        b = (*b).next;
    }
    null_mut()
}

// gui.c:264  ico_switch_button::handle_event
#[no_mangle]
pub unsafe extern "C" fn abuse_gui_ico_switch_handle_event(this: *mut ico_switch_button, ev: *mut event, screen: *mut image, wm: *mut c_void, im: *mut c_void) {
    if is_activation(ev) {
        (*this).cur_but = (*(*this).cur_but).next;
        if (*this).cur_but.is_null() {
            (*this).cur_but = (*this).blist;
        }
        v_draw((*this).cur_but, (*this).act, screen, wm);
        v_handle_event((*this).cur_but, ev, screen, wm, im);
    }
}

// gui.c:293  ico_switch_button::~ico_switch_button (the shim's C++ dtor calls this, then ifield's dtor runs)
pub unsafe extern "C" fn abuse_gui_ico_switch_dtor(this: *mut ico_switch_button) {
    while !(*this).blist.is_null() {
        let i = (*this).blist;
        (*this).blist = (*i).next;
        abuse_gui_ifield_delete(i);
    }
}

#[export_name = "_ZN10ico_buttonC1EiiiiiiiP6ifieldiPc"]
pub unsafe extern "C" fn ico_button_ctor_c1(this: *mut ico_button, X: i32, Y: i32, ID: i32, Up: i32, down: i32, upa: i32, downa: i32, Next: *mut ifield, act_id: i32, help_key: *mut i8) {
    abuse_gui_ico_button_ctor(this, X, Y, ID, Up, down, upa, downa, Next, act_id, help_key)
}

#[export_name = "_ZN17ico_switch_buttonC1EiiiiP6ifieldS1_"]
pub unsafe extern "C" fn ico_switch_ctor_c1(this: *mut ico_switch_button, X: i32, Y: i32, ID: i32, mut start_on: i32, butts: *mut ifield, Next: *mut ifield) {
    abuse_gui_ico_switch_ctor(this, X, Y, ID, start_on, butts, Next)
}


// ---- destructors and vtables (PLAN 4.5b F5e). ico_button's implicit destructor is ifield's;
// ico_switch_button's is out of line (abuse_gui_ico_switch_dtor) and then ifield's.
extern "C" {
    #[link_name = "_ZdlPv"]
    fn op_delete_gui(p: *mut c_void);
}

unsafe fn ico_switch_dtor_full(this: *mut ico_switch_button) {
    abuse_gui_ico_switch_dtor(this);
    crate::ports::jwindow::abuse_jwindow_ifield_dtor(this as *mut ifield);
}

#[export_name = "_ZN17ico_switch_buttonD2Ev"]
pub unsafe extern "C" fn ico_switch_dtor_d2(this: *mut ico_switch_button) { ico_switch_dtor_full(this) }
#[export_name = "_ZN17ico_switch_buttonD1Ev"]
pub unsafe extern "C" fn ico_switch_dtor_d1(this: *mut ico_switch_button) { ico_switch_dtor_full(this) }
#[export_name = "_ZN17ico_switch_buttonD0Ev"]
pub unsafe extern "C" fn ico_switch_dtor_d0(this: *mut ico_switch_button) {
    ico_switch_dtor_full(this);
    op_delete_gui(this as *mut c_void);
}

// ico_button (macabuse/inc/gui.hpp:6-25). Slots: area, draw_first (inline: draw(0,...)), draw, handle_event,
// selectable/remap/find/unlink from ifield, read (inline: &up).
unsafe extern "C" fn ico_button_area_slot(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    abuse_gui_ico_button_area(this as *mut ico_button, x1, y1, x2, y2, wm as *mut c_void)
}
unsafe extern "C" fn ico_button_draw_first_slot(this: *mut c_void, screen: *mut image, wm: *mut window_manager) {
    abuse_gui_ico_button_draw(this as *mut ico_button, 0, screen, wm as *mut c_void)
}
unsafe extern "C" fn ico_button_draw_slot(this: *mut c_void, active: i32, screen: *mut image, wm: *mut window_manager) {
    abuse_gui_ico_button_draw(this as *mut ico_button, active, screen, wm as *mut c_void)
}
unsafe extern "C" fn ico_button_handle_event_slot(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    abuse_gui_ico_button_handle_event(this as *mut ico_button, ev, screen, wm as *mut c_void, im)
}
unsafe extern "C" fn ico_button_read_slot(this: *mut c_void) -> *mut c_char {
    &raw mut (*(this as *mut ico_button)).up as *mut c_char
}
unsafe extern "C" fn ico_button_d1(this: *mut c_void) {
    crate::ports::jwindow::abuse_jwindow_ifield_dtor(this as *mut ifield);
}
unsafe extern "C" fn ico_button_d0(this: *mut c_void) {
    ico_button_d1(this);
    op_delete_gui(this);
}
#[export_name = "_ZTV10ico_button"]
pub static ICO_BUTTON_VT: IfieldVt = IfieldVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: ico_button_area_slot,
    draw_first: ico_button_draw_first_slot,
    draw: ico_button_draw_slot,
    handle_event: ico_button_handle_event_slot,
    selectable: ifield_selectable_default,
    remap: ifield_remap_default,
    read: ico_button_read_slot,
    find: ifield_find_default,
    unlink: ifield_unlink_default,
    d1: ico_button_d1,
    d0: ico_button_d0,
};

// ico_switch_button (macabuse/inc/gui.hpp:27-40). draw_first, draw and read go to cur_but virtually (the
// inline bodies); draw also records act.
unsafe extern "C" fn ico_switch_area_slot(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    abuse_gui_ico_switch_area(this as *mut ico_switch_button, x1, y1, x2, y2, wm as *mut c_void)
}
unsafe extern "C" fn ico_switch_draw_first_slot(this: *mut c_void, screen: *mut image, wm: *mut window_manager) {
    abuse_input_v_draw_first((*(this as *mut ico_switch_button)).cur_but, screen, wm)
}
unsafe extern "C" fn ico_switch_draw_slot(this: *mut c_void, active: i32, screen: *mut image, wm: *mut window_manager) {
    let t = this as *mut ico_switch_button;
    abuse_gui_ifield_draw((*t).cur_but, active, screen, wm as *mut c_void);
    (*t).act = active;
}
unsafe extern "C" fn ico_switch_handle_event_slot(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    abuse_gui_ico_switch_handle_event(this as *mut ico_switch_button, ev, screen, wm as *mut c_void, im)
}
unsafe extern "C" fn ico_switch_read_slot(this: *mut c_void) -> *mut c_char {
    abuse_input_v_read((*(this as *mut ico_switch_button)).cur_but)
}
unsafe extern "C" fn ico_switch_unlink_slot(this: *mut c_void, id: i32) -> *mut c_void {
    abuse_gui_ico_switch_unlink(this as *mut ico_switch_button, id) as *mut c_void
}
unsafe extern "C" fn ico_switch_d1(this: *mut c_void) { ico_switch_dtor_full(this as *mut ico_switch_button) }
unsafe extern "C" fn ico_switch_d0(this: *mut c_void) {
    ico_switch_dtor_full(this as *mut ico_switch_button);
    op_delete_gui(this);
}
#[export_name = "_ZTV17ico_switch_button"]
pub static ICO_SWITCH_BUTTON_VT: IfieldVt = IfieldVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: ico_switch_area_slot,
    draw_first: ico_switch_draw_first_slot,
    draw: ico_switch_draw_slot,
    handle_event: ico_switch_handle_event_slot,
    selectable: ifield_selectable_default,
    remap: ifield_remap_default,
    read: ico_switch_read_slot,
    find: ifield_find_default,
    unlink: ico_switch_unlink_slot,
    d1: ico_switch_d1,
    d0: ico_switch_d0,
};

// ---- ico/ifield virtual calls, message push and wm font (formerly shim/common/tramp_gui.cc).
pub(crate) unsafe fn abuse_gui_ifield_area(f: *mut ifield, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, *mut c_void)>(f as *mut c_void, 0)(f as *mut c_void, x1, y1, x2, y2, wm)
}
pub(crate) unsafe fn abuse_gui_ifield_draw(f: *mut ifield, active: i32, screen: *mut image, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void)>(f as *mut c_void, 2)(f as *mut c_void, active, screen, wm)
}
pub(crate) unsafe fn abuse_gui_ifield_handle_event(f: *mut ifield, ev: *mut event, screen: *mut image, wm: *mut c_void, im: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut c_void, *mut c_void)>(f as *mut c_void, 3)(f as *mut c_void, ev, screen, wm, im)
}
pub(crate) unsafe fn abuse_gui_ifield_unlink(f: *mut ifield, id: i32) -> *mut ifield {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32) -> *mut ifield>(f as *mut c_void, 8)(f as *mut c_void, id)
}
/// `delete f` on an ifield: its deleting destructor (slot 10); null is a no-op.
pub(crate) unsafe fn abuse_gui_ifield_delete(f: *mut ifield) {
    if !f.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(f as *mut c_void, 10)(f as *mut c_void) }
}
/// wm->push_event(new event(id, data)) (game.rs abuse_game_push_new_event).
pub(crate) unsafe fn abuse_gui_push_message(wm: *mut c_void, id: i32, data: *mut c_void) {
    crate::ports::game::abuse_game_push_new_event(wm as *mut window_manager, id, data)
}
/// wm->font() (the JCFont pointer, jwindow.hpp).
pub(crate) unsafe fn abuse_gui_wm_font(wm: *mut c_void) -> *mut c_void {
    (*(wm as *mut window_manager)).fnt as *mut c_void
}
