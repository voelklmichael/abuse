//! imlib/pmenu.c -- literal port (pmenu, pmenu_item, psub_menu: the editor's menu bar and pull-down menus).
//! Constructors and destructors stay in C++ (shim/pmenu.cc forwards to abuse_pmenu_* below); the C++
//! `delete` of menu items and submenus and the `new event` pushed to the window manager are trampolines
//! in the same shim. Everything else is here. All arithmetic on C ints is wrapping (-fwrapv).
//! C++ bugs preserved: psub_menu::handle_event's second branch passes absolute window coordinates to
//! pmenu_item::handle_event, which adds the window origin again; psub_menu::handle_event dereferences
//! `win` (NULL before the first draw); pmenu::itemw calls strlen on a top-level item without a name.
use crate::types::event::event;
use crate::types::fonts::JCFont;
use crate::types::image::image;
use crate::types::jwindow::jwindow;
use crate::types::pmenu::{pmenu, pmenu_item, psub_menu};
use crate::types::window_manager::window_manager;
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;

const EV_MOUSE_MOVE: i32 = 1; // event.hpp
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;

extern "C" {
    static mut screen: *mut image; // game-wide screen (psub_menu uses it without a parameter)
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    // jwindow.hpp WINDOW_FRAME_* macros
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_Z12frame_bottomv"]
    fn frame_bottom() -> i32;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z11frame_rightv"]
    fn frame_right() -> i32;

    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image7xor_barEssssh"]
    fn image_xor_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9wiget_barEsssshhh"]
    fn image_wiget_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, a: u8, b: u8, c: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut JCFont, screen: *mut image, x: i32, y: i32, st: *mut c_char, color: i32);
    #[link_name = "_ZN7jwindow15set_moveabilityEi"]
    fn jwindow_set_moveability(this: *mut jwindow, x: i32);
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut window_manager, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *mut c_char) -> *mut jwindow;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: *mut window_manager, j: *mut jwindow);
    #[link_name = "_ZN14window_manager11move_windowEP7jwindowii"]
    fn wm_move_window(this: *mut window_manager, j: *mut jwindow, x: i32, y: i32);

}

// window_manager::font() / JCFont::width() / JCFont::height() are inline in the headers
#[inline(always)]
unsafe fn fwidth(wm: *mut window_manager) -> i32 {
    (*(*wm).fnt).tl
}
#[inline(always)]
unsafe fn fheight(wm: *mut window_manager) -> i32 {
    (*(*wm).fnt).th
}
#[inline(always)]
unsafe fn bright(wm: *mut window_manager) -> u8 {
    (*wm).hi as u8
}
#[inline(always)]
unsafe fn medium(wm: *mut window_manager) -> u8 {
    (*wm).med as u8
}
#[inline(always)]
unsafe fn dark(wm: *mut window_manager) -> u8 {
    (*wm).low as u8
}

// pmenu.hpp: pmenu_item::name() is `n`; pmenu::itemw is inline: strlen(name)*width+2 (unsigned multiply)
#[inline(always)]
unsafe fn itemw(p: *mut pmenu_item, wm: *mut window_manager) -> i32 {
    (strlen((*p).n) as u32).wrapping_mul(fwidth(wm) as u32).wrapping_add(2) as i32
}

// psub_menu::item_num (pmenu.hpp, inline): `while (x-- && p) p=p->next;`
#[inline(always)]
unsafe fn item_num(this: *mut psub_menu, x: i32) -> *mut pmenu_item {
    let mut p = (*this).first;
    let mut x = x;
    loop {
        let old = x;
        x = x.wrapping_sub(1);
        if old == 0 || p.is_null() {
            break;
        }
        p = (*p).next;
    }
    p
}

// ---------------------------------------------------------------- pmenu

// pmenu.c:3
#[export_name = "_ZN5pmenu4moveEii"]
pub unsafe extern "C" fn pmenu_move(this: *mut pmenu, new_x: i32, new_y: i32) {
    wm_move_window((*this).wm, (*this).bar, new_x, new_y);
}

// pmenu.c:8 (pmenu::pmenu, C1/C2: forwarded from shim/pmenu.cc)
#[export_name = "_ZN5pmenuC2EiiP10pmenu_itemP5imageP14window_manager"]
pub unsafe extern "C" fn abuse_pmenu_init(this: *mut pmenu, x: i32, y: i32, first: *mut pmenu_item, scr: *mut image, wmanager: *mut window_manager) {
    (*this).top = first;
    (*this).active = null_mut();
    (*this).wm = wmanager;

    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(scr, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if (cx1 as i32) < x {
        cx1 = x as i16;
    }
    let w = (cx2 as i32).wrapping_sub(cx1 as i32).wrapping_add(1);
    let h = fheight(wmanager).wrapping_add(4);

    (*this).bar = wm_new_window(
        wmanager,
        x,
        y,
        w.wrapping_sub(frame_left()).wrapping_sub(frame_right()),
        h.wrapping_sub(frame_top()).wrapping_sub(frame_bottom()),
        null_mut(),
        null_mut(),
    );
    jwindow_set_moveability((*this).bar, 0); // can't drag this window
    image_wiget_bar(
        (*(*this).bar).screen,
        0,
        0,
        w.wrapping_sub(1) as i16,
        h.wrapping_sub(1) as i16,
        bright(wmanager),
        medium(wmanager),
        dark(wmanager),
    );

    // pmenu.c:31-37: the C++ also counts items and computes tw/tx for the layout (tx is never used)
    let mut p = (*this).top;
    while !p.is_null() {
        // p==active is always false here (active was just set to NULL)
        let is_active = (p == (*this).active) as i32;
        pmenu_item_draw_self(
            p,
            (*this).bar,
            pmenu_itemx(this, p, wmanager),
            1,
            itemw(p, wmanager),
            1,
            wmanager,
            is_active,
        );
        p = (*p).next;
    }
}

// pmenu.c:85 (D1/D2 destructor: forwarded from shim/pmenu.cc)
#[export_name = "_ZN5pmenuD2Ev"]
pub unsafe extern "C" fn abuse_pmenu_dtor(this: *mut pmenu) {
    while !(*this).top.is_null() {
        let p = (*this).top;
        (*this).top = (*p).next;
        abuse_pmenu_item_delete(p);
    }
    if !(*this).bar.is_null() {
        wm_close_window((*this).wm, (*this).bar);
    }
}

// pmenu.c:272
#[export_name = "_ZN5pmenu5itemxEP10pmenu_itemP14window_manager"]
pub unsafe extern "C" fn pmenu_itemx(this: *mut pmenu, p: *mut pmenu_item, _wm: *mut window_manager) -> i32 {
    if (*p).xp != -1 {
        return (*p).xp;
    }
    let w = (*(*(*this).bar).screen).w as i32;

    // C++: `int x;` is set only when p is found in the list; an unfound p reads an uninitialised x
    // (not reproducible; not reachable from pmenu.c, every caller passes a top-level item).
    let mut total = 0i32;
    let mut i = 0i32;
    let mut x = 0i32;
    let mut pp = (*this).top;
    while !pp.is_null() {
        if pp == p {
            x = i;
        }
        total = total.wrapping_add(1);
        pp = (*pp).next;
        i = i.wrapping_add(1);
    }
    let tw = w / total.wrapping_add(1);
    (tw / 2).wrapping_add(x.wrapping_mul(tw))
}

// pmenu.c:290 (empty in the original)
#[export_name = "_ZN5pmenu4drawEP5imageP14window_manageri"]
pub unsafe extern "C" fn pmenu_draw(_this: *mut pmenu, _screen: *mut image, _wm: *mut window_manager, _top_only: i32) {}

// pmenu.c:398
#[export_name = "_ZN5pmenu12handle_eventER5eventP5imageP14window_manager"]
pub unsafe extern "C" fn pmenu_handle_event(this: *mut pmenu, ev: *mut event, scr: *mut image, wm: *mut window_manager) -> i32 {
    if (*this).active.is_null() && (*ev).window != (*this).bar as *mut c_void {
        return 0;
    }
    match (*ev).ty {
        EV_KEY => {
            let mut p = (*this).top;
            while !p.is_null() {
                let r = pmenu_item_find_key(p, (*ev).key);
                if !r.is_null() {
                    abuse_pmenu_push_event(wm, (*r).id, r as *mut c_void);
                    return 1;
                }
                p = (*p).next;
            }
            0
        }
        EV_MOUSE_MOVE => {
            let new_selection = pmenu_inarea(this, (*ev).mouse_move_x, (*ev).mouse_move_y, scr, wm);
            if new_selection.is_null()
                && !(*this).active.is_null()
                && pmenu_item_handle_event(
                    (*this).active,
                    (*this).bar,
                    pmenu_itemx(this, (*this).active, wm),
                    1,
                    itemw((*this).active, wm),
                    1,
                    wm,
                    ev,
                ) != 0
            {
                return 1;
            } else if (*this).active != new_selection {
                if !(*this).active.is_null() {
                    pmenu_item_draw(
                        (*this).active,
                        (*this).bar,
                        pmenu_itemx(this, (*this).active, wm),
                        1,
                        itemw((*this).active, wm),
                        1,
                        wm,
                        0,
                    );
                }
                (*this).active = new_selection;
                if !(*this).active.is_null() {
                    pmenu_item_draw(
                        (*this).active,
                        (*this).bar,
                        pmenu_itemx(this, (*this).active, wm),
                        1,
                        itemw((*this).active, wm),
                        1,
                        wm,
                        1,
                    );
                }
            }
            ((*this).active != null_mut()) as i32
        }
        EV_MOUSE_BUTTON => {
            if !(*this).active.is_null() {
                if pmenu_item_handle_event(
                    (*this).active,
                    (*this).bar,
                    pmenu_itemx(this, (*this).active, wm),
                    1,
                    itemw((*this).active, wm),
                    1,
                    wm,
                    ev,
                ) != 0
                {
                    pmenu_item_draw(
                        (*this).active,
                        (*this).bar,
                        pmenu_itemx(this, (*this).active, wm),
                        1,
                        itemw((*this).active, wm),
                        1,
                        wm,
                        0,
                    );
                    (*this).active = null_mut();
                    1
                } else {
                    0
                }
            } else {
                0
            }
        }
        _ => 0,
    }
}

// pmenu.c:360
#[export_name = "_ZN5pmenu6inareaEiiP5imageP14window_manager"]
pub unsafe extern "C" fn pmenu_inarea(this: *mut pmenu, mx: i32, my: i32, scr: *mut image, wm: *mut window_manager) -> *mut pmenu_item {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(scr, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let mx = mx.wrapping_sub((*(*this).bar).x);
    let my = my.wrapping_sub((*(*this).bar).y);
    let bs = (*(*this).bar).screen;
    if mx < 0 || my < 0 || mx >= (*bs).w as i32 || my >= (*bs).h as i32 {
        return null_mut();
    }
    let mut p = (*this).top;
    while !p.is_null() {
        if (*p).next.is_null() {
            return p;
        } else if pmenu_itemx(this, (*p).next, wm) > mx {
            return p;
        }
        p = (*p).next;
    }
    null_mut()
}

// ---------------------------------------------------------------- pmenu_item

// pmenu.c:47 (C1/C2 constructor, id form; forwarded from shim/pmenu.cc)
#[export_name = "_ZN10pmenu_itemC2EiPcS0_iPS_"]
pub unsafe extern "C" fn abuse_pmenu_item_init_id(this: *mut pmenu_item, id: i32, name: *mut c_char, on_off_flag: *mut c_char, hotkey: i32, next: *mut pmenu_item) {
    (*this).xp = -1;
    (*this).id = id;
    (*this).hotkey = hotkey;
    (*this).on_off = on_off_flag;
    if !name.is_null() {
        (*this).n = strcpy(jmalloc(strlen(name) as i32 + 1, b"pmenu_item::name\0".as_ptr() as *const c_char) as *mut c_char, name);
    } else {
        (*this).n = null_mut();
    }
    (*this).next = next;
    (*this).sub = null_mut();
}

// pmenu.c:60 (C1/C2 constructor, submenu form; forwarded from shim/pmenu.cc)
#[export_name = "_ZN10pmenu_itemC2EPcP9psub_menuPS_i"]
pub unsafe extern "C" fn abuse_pmenu_item_init_sub(this: *mut pmenu_item, name: *mut c_char, sub: *mut psub_menu, next: *mut pmenu_item, xpos: i32) {
    (*this).xp = xpos;
    (*this).id = 0;
    (*this).hotkey = -1;
    (*this).next = next;
    (*this).on_off = null_mut();
    // CONDITION(Name,...) is compiled out (NO_CHECK)
    (*this).n = strcpy(jmalloc(strlen(name) as i32 + 1, b"pmenu_item::name\0".as_ptr() as *const c_char) as *mut c_char, name);
    (*this).sub = sub;
}

// pmenu.c:394 (D1/D2 destructor; forwarded from shim/pmenu.cc)
#[export_name = "_ZN10pmenu_itemD2Ev"]
pub unsafe extern "C" fn abuse_pmenu_item_dtor(this: *mut pmenu_item) {
    if !(*this).n.is_null() {
        jfree((*this).n as *mut c_void);
    }
    if !(*this).sub.is_null() {
        abuse_psub_menu_delete((*this).sub);
    }
}

// pmenu.c:71
#[export_name = "_ZN10pmenu_item7find_idEi"]
pub unsafe extern "C" fn pmenu_item_find_id(this: *mut pmenu_item, search_id: i32) -> *mut pmenu_item {
    if (*this).id == search_id {
        this
    } else if !(*this).sub.is_null() {
        psub_find_id((*this).sub, search_id)
    } else {
        null_mut()
    }
}

// pmenu.c:78
#[export_name = "_ZN10pmenu_item8find_keyEi"]
pub unsafe extern "C" fn pmenu_item_find_key(this: *mut pmenu_item, key: i32) -> *mut pmenu_item {
    if key == (*this).hotkey && (*this).hotkey != -1 {
        this
    } else if !(*this).sub.is_null() {
        psub_find_key((*this).sub, key)
    } else {
        null_mut()
    }
}

// pmenu.c:205
#[export_name = "_ZN10pmenu_item9draw_selfEP7jwindowiiiiP14window_manageri"]
pub unsafe extern "C" fn pmenu_item_draw_self(this: *mut pmenu_item, parent: *mut jwindow, x: i32, y: i32, w: i32, _top: i32, wm: *mut window_manager, active: i32) {
    let mut bx = x;
    if !(*this).on_off.is_null() {
        bx = x.wrapping_sub(fwidth(wm));
    }
    let scr = (*parent).screen;
    if (*this).n.is_null() {
        let h = fheight(wm);
        image_wiget_bar(
            scr,
            x as i16,
            y.wrapping_add(h / 2).wrapping_sub(1) as i16,
            x.wrapping_add(w).wrapping_sub(1) as i16,
            y.wrapping_add(h / 2) as i16,
            dark(wm),
            medium(wm),
            bright(wm),
        );
    } else if active != 0 {
        if (*this).xp != -1 {
            image_xor_bar(scr, bx as i16, y as i16, x.wrapping_add(w).wrapping_sub(1) as i16, y.wrapping_add(fheight(wm)).wrapping_add(1) as i16, dark(wm));
        } else {
            image_bar(scr, bx as i16, y as i16, x.wrapping_add(w).wrapping_sub(1) as i16, y.wrapping_add(fheight(wm)).wrapping_add(1) as i16, dark(wm));
            jcfont_put_string((*wm).fnt, scr, x.wrapping_add(1), y.wrapping_add(1), (*this).n, medium(wm) as i32);
            if !(*this).on_off.is_null() && *(*this).on_off != 0 {
                jcfont_put_string((*wm).fnt, scr, bx.wrapping_add(1), y.wrapping_add(1), b"*\0".as_ptr() as *mut c_char, medium(wm) as i32);
            }
        }
    } else if (*this).xp != -1 {
        image_xor_bar(scr, bx as i16, y as i16, x.wrapping_add(w).wrapping_sub(1) as i16, y.wrapping_add(fheight(wm)).wrapping_add(1) as i16, dark(wm));
    } else {
        image_bar(scr, bx as i16, y as i16, x.wrapping_add(w).wrapping_sub(1) as i16, y.wrapping_add(fheight(wm)).wrapping_add(1) as i16, medium(wm));
        jcfont_put_string((*wm).fnt, scr, x.wrapping_add(1), y.wrapping_add(1), (*this).n, bright(wm) as i32);
        if !(*this).on_off.is_null() && *(*this).on_off != 0 {
            jcfont_put_string((*wm).fnt, scr, bx.wrapping_add(1), y.wrapping_add(1), b"*\0".as_ptr() as *mut c_char, bright(wm) as i32);
        }
    }
}

// pmenu.c:240
#[export_name = "_ZN10pmenu_item4drawEP7jwindowiiiiP14window_manageri"]
pub unsafe extern "C" fn pmenu_item_draw(this: *mut pmenu_item, parent: *mut jwindow, x: i32, y: i32, w: i32, top: i32, wm: *mut window_manager, active: i32) {
    if !(*this).n.is_null() {
        if active != 0 {
            pmenu_item_draw_self(this, parent, x, y, w, top, wm, active);
            if !(*this).sub.is_null() {
                if top != 0 {
                    psub_draw((*this).sub, parent, x, y.wrapping_add(fheight(wm)).wrapping_add(2), wm);
                } else {
                    psub_draw((*this).sub, parent, x.wrapping_add(w), y, wm);
                }
            }
        } else {
            if !(*this).sub.is_null() {
                if top != 0 {
                    psub_hide((*this).sub, parent, x, y.wrapping_add(fheight(wm)).wrapping_add(2), wm);
                } else {
                    psub_hide((*this).sub, parent, x.wrapping_add(w), y, wm);
                }
            }
            pmenu_item_draw_self(this, parent, x, y, w, top, wm, active);
        }
    } else {
        pmenu_item_draw_self(this, parent, x, y, w, top, wm, active);
    }
}

// pmenu.c:337
#[export_name = "_ZN10pmenu_item12handle_eventEP7jwindowiiiiP14window_managerR5event"]
pub unsafe extern "C" fn pmenu_item_handle_event(this: *mut pmenu_item, parent: *mut jwindow, x: i32, y: i32, w: i32, top: i32, wm: *mut window_manager, ev: *mut event) -> i32 {
    let x = x.wrapping_add((*parent).x);
    let y = y.wrapping_add((*parent).y);
    let mx = (*ev).mouse_move_x;
    let my = (*ev).mouse_move_y;
    if mx >= x && my >= y && mx < x.wrapping_add(w) && my < y.wrapping_add(fheight(wm)).wrapping_add(2) {
        if !(*this).sub.is_null() {
            1
        } else {
            if (*ev).ty == EV_MOUSE_BUTTON && !(*this).n.is_null() {
                abuse_pmenu_push_event(wm, (*this).id, this as *mut c_void);
            }
            1
        }
    } else if !(*this).sub.is_null() {
        if top != 0 {
            psub_handle_event((*this).sub, parent, x, y.wrapping_add(fheight(wm)).wrapping_add(2), wm, ev)
        } else {
            psub_handle_event((*this).sub, parent, x.wrapping_add(w), y, wm, ev)
        }
    } else {
        0
    }
}

// pmenu.c:387
#[export_name = "_ZN10pmenu_item9own_eventER5event"]
pub unsafe extern "C" fn pmenu_item_own_event(this: *mut pmenu_item, ev: *mut event) -> i32 {
    if !(*this).sub.is_null() {
        psub_own_event((*this).sub, ev)
    } else {
        0
    }
}

// ---------------------------------------------------------------- psub_menu

// pmenu.c:170 (note: `win` is closed with the member `wm`; the parameter replaces it afterwards)
#[export_name = "_ZN9psub_menu4drawEP7jwindowiiP14window_manager"]
pub unsafe extern "C" fn psub_draw(this: *mut psub_menu, parent: *mut jwindow, x: i32, y: i32, wmanager: *mut window_manager) {
    if !(*this).win.is_null() {
        wm_close_window((*this).wm, (*this).win);
    }
    (*this).wm = wmanager;
    let wm = wmanager;

    let mut x = x;
    let mut y = y;
    let (mut w, mut h) = (0i32, 0i32);
    psub_calc_size(this, &mut w, &mut h, wm);
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if (*parent).x.wrapping_add(w).wrapping_add(x) > cx2 as i32 {
        x = (cx2 as i32).wrapping_sub(w).wrapping_sub((*parent).x);
    }
    if h.wrapping_add(y).wrapping_add((*parent).y) > cy2 as i32 {
        if (*parent).y.wrapping_add((*parent).h).wrapping_add(fheight(wm)) > cy2 as i32 {
            y = h.wrapping_neg();
        } else {
            y = y.wrapping_sub(h).wrapping_add(fheight(wm)).wrapping_add(5);
        }
    }

    (*this).win = wm_new_window(
        wm,
        (*parent).x.wrapping_add(x),
        (*parent).y.wrapping_add(y),
        w.wrapping_sub(frame_left()).wrapping_sub(frame_right()),
        h.wrapping_sub(frame_top()).wrapping_sub(frame_bottom()),
        null_mut(),
        null_mut(),
    );
    jwindow_set_moveability((*this).win, 0);
    image_wiget_bar(
        (*(*this).win).screen,
        0,
        0,
        w.wrapping_sub(1) as i16,
        h.wrapping_sub(1) as i16,
        bright(wm),
        medium(wm),
        dark(wm),
    );

    let mut has_flags = 0;
    let mut p = (*this).first;
    while !p.is_null() {
        if !(*p).on_off.is_null() {
            has_flags = 1;
        }
        p = (*p).next;
    }
    x = if has_flags != 0 { 3i32.wrapping_add(fwidth(wm)) } else { 3 };
    y = 3;

    let mut i = 0i32;
    p = (*this).first;
    while !p.is_null() {
        pmenu_item_draw(p, (*this).win, x, y, w.wrapping_sub(6), 0, wm, (i == (*this).active) as i32);
        p = (*p).next;
        i = i.wrapping_add(1);
        y = y.wrapping_add(fheight(wm)).wrapping_add(1);
    }
}

// pmenu.c:130 (`wm` is the parameter everywhere; the member is not touched)
#[export_name = "_ZN9psub_menu4hideEP7jwindowiiP14window_manager"]
pub unsafe extern "C" fn psub_hide(this: *mut psub_menu, _parent: *mut jwindow, x: i32, y: i32, wm: *mut window_manager) {
    let mut x = x;
    let (mut w, mut h) = (0i32, 0i32);
    psub_calc_size(this, &mut w, &mut h, wm);
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if w.wrapping_add(x) > cx2 as i32 {
        x = (cx2 as i32).wrapping_sub(w);
    }

    if !(*this).win.is_null() {
        if (*this).active != -1 {
            let (mut w2, mut h2) = (0i32, 0i32);
            psub_calc_size(this, &mut w2, &mut h2, wm);
            let item = item_num(this, (*this).active);
            pmenu_item_draw(
                item,
                (*this).win,
                x.wrapping_add(3),
                y.wrapping_add(3).wrapping_add((*this).active.wrapping_mul(fheight(wm).wrapping_add(1))),
                w2.wrapping_sub(6),
                0,
                wm,
                0,
            );
        }
        wm_close_window(wm, (*this).win);
        (*this).win = null_mut();
    }
}

// pmenu.c:153
#[export_name = "_ZN9psub_menu9calc_sizeERiS0_P14window_manager"]
pub unsafe extern "C" fn psub_calc_size(this: *mut psub_menu, w: *mut i32, h: *mut i32, wm: *mut window_manager) {
    let tw = fwidth(wm);
    let th = fheight(wm);
    let mut ww = 0i32;
    let mut hh = 0i32;
    let mut p = (*this).first;
    while !p.is_null() {
        if !(*p).n.is_null() {
            let mut l = (strlen((*p).n) as u32).wrapping_mul(tw as u32).wrapping_add(8) as i32;
            if !(*p).on_off.is_null() {
                l = l.wrapping_add(tw.wrapping_mul(4));
            }
            if l > ww {
                ww = l;
            }
        }
        hh = hh.wrapping_add(1);
        p = (*p).next;
    }
    *w = ww;
    *h = hh.wrapping_mul(th.wrapping_add(1)).wrapping_add(8);
}

// pmenu.c:296
#[export_name = "_ZN9psub_menu12handle_eventEP7jwindowiiP14window_managerR5event"]
pub unsafe extern "C" fn psub_handle_event(this: *mut psub_menu, _parent: *mut jwindow, _x: i32, _y: i32, wm: *mut window_manager, ev: *mut event) -> i32 {
    // x and y are overwritten below by the window position (C++ assigns to the parameters)
    let (mut w, mut h) = (0i32, 0i32);
    psub_calc_size(this, &mut w, &mut h, wm);
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);

    let x = (*(*this).win).x;
    let y = (*(*this).win).y;

    let mut has_flags = 0;
    let mut dx = 3i32;
    let mut p = (*this).first;
    while !p.is_null() {
        if !(*p).on_off.is_null() {
            has_flags = 1;
        }
        p = (*p).next;
    }
    if has_flags != 0 {
        dx = dx.wrapping_add(fwidth(wm));
    }

    let th = fheight(wm);
    let mx = (*ev).mouse_move_x;
    let my = (*ev).mouse_move_y;
    if mx >= x && my >= y && mx < x.wrapping_add(w) && my < y.wrapping_add(h) {
        let mut new_active = my.wrapping_sub(y).wrapping_sub(3) / th.wrapping_add(1);
        if item_num(this, new_active).is_null() {
            new_active = -1;
        }

        if new_active != (*this).active {
            if (*this).active != -1 {
                pmenu_item_draw(
                    item_num(this, (*this).active),
                    (*this).win,
                    dx,
                    3i32.wrapping_add((*this).active.wrapping_mul(th.wrapping_add(1))),
                    w.wrapping_sub(6),
                    0,
                    wm,
                    0,
                );
            }
            (*this).active = new_active;
            if (*this).active != -1 {
                pmenu_item_draw(
                    item_num(this, (*this).active),
                    (*this).win,
                    dx,
                    3i32.wrapping_add((*this).active.wrapping_mul(th.wrapping_add(1))),
                    w.wrapping_sub(6),
                    0,
                    wm,
                    1,
                );
            }
        }
        if (*ev).ty == EV_MOUSE_BUTTON {
            if (*this).active != -1 {
                pmenu_item_handle_event(
                    item_num(this, (*this).active),
                    (*this).win,
                    dx,
                    3i32.wrapping_add((*this).active.wrapping_mul(th.wrapping_add(1))),
                    w.wrapping_sub(6),
                    0,
                    wm,
                    ev,
                )
            } else {
                0
            }
        } else {
            1
        }
    } else if (*this).active != -1 {
        pmenu_item_handle_event(
            item_num(this, (*this).active),
            (*this).win,
            (*(*this).win).x.wrapping_add(dx),
            (*(*this).win).y.wrapping_add(3).wrapping_add((*this).active.wrapping_mul(th.wrapping_add(1))),
            w.wrapping_sub(6),
            0,
            wm,
            ev,
        )
    } else {
        0
    }
}

// pmenu.c:378
#[export_name = "_ZN9psub_menu9own_eventER5event"]
pub unsafe extern "C" fn psub_own_event(this: *mut psub_menu, ev: *mut event) -> i32 {
    if !(*this).win.is_null() && (*ev).window == (*this).win as *mut c_void {
        return 1;
    }
    let mut p = (*this).first;
    while !p.is_null() {
        if pmenu_item_own_event(p, ev) != 0 {
            return 1;
        }
        p = (*p).next;
    }
    0
}

// pmenu.c:119
#[export_name = "_ZN9psub_menu8find_keyEi"]
pub unsafe extern "C" fn psub_find_key(this: *mut psub_menu, key: i32) -> *mut pmenu_item {
    let mut f = (*this).first;
    while !f.is_null() {
        let ret = pmenu_item_find_key(f, key);
        if !ret.is_null() {
            return ret;
        }
        f = (*f).next;
    }
    null_mut()
}

// pmenu.c:109
#[export_name = "_ZN9psub_menu7find_idEi"]
pub unsafe extern "C" fn psub_find_id(this: *mut psub_menu, search_id: i32) -> *mut pmenu_item {
    let mut f = (*this).first;
    while !f.is_null() {
        let ret = pmenu_item_find_id(f, search_id);
        if !ret.is_null() {
            return ret;
        }
        f = (*f).next;
    }
    null_mut()
}

// pmenu.c:96 (D1/D2 destructor; forwarded from shim/pmenu.cc)
#[export_name = "_ZN9psub_menuD2Ev"]
pub unsafe extern "C" fn abuse_psub_menu_dtor(this: *mut psub_menu) {
    if !(*this).win.is_null() {
        wm_close_window((*this).wm, (*this).win);
    }
    while !(*this).first.is_null() {
        let tmp = (*this).first;
        (*this).first = (*tmp).next;
        abuse_pmenu_item_delete(tmp);
    }
}

#[export_name = "_ZN5pmenuC1EiiP10pmenu_itemP5imageP14window_manager"]
pub unsafe extern "C" fn pmenu_init_c1(this: *mut pmenu, x: i32, y: i32, first: *mut pmenu_item, scr: *mut image, wmanager: *mut window_manager) {
    abuse_pmenu_init(this, x, y, first, scr, wmanager)
}

#[export_name = "_ZN5pmenuD1Ev"]
pub unsafe extern "C" fn pmenu_dtor_d1(this: *mut pmenu) {
    abuse_pmenu_dtor(this)
}

#[export_name = "_ZN10pmenu_itemC1EiPcS0_iPS_"]
pub unsafe extern "C" fn pmenu_item_init_id_c1(this: *mut pmenu_item, id: i32, name: *mut c_char, on_off_flag: *mut c_char, hotkey: i32, next: *mut pmenu_item) {
    abuse_pmenu_item_init_id(this, id, name, on_off_flag, hotkey, next)
}

#[export_name = "_ZN10pmenu_itemC1EPcP9psub_menuPS_i"]
pub unsafe extern "C" fn pmenu_item_init_sub_c1(this: *mut pmenu_item, name: *mut c_char, sub: *mut psub_menu, next: *mut pmenu_item, xpos: i32) {
    abuse_pmenu_item_init_sub(this, name, sub, next, xpos)
}

#[export_name = "_ZN10pmenu_itemD1Ev"]
pub unsafe extern "C" fn pmenu_item_dtor_d1(this: *mut pmenu_item) {
    abuse_pmenu_item_dtor(this)
}

#[export_name = "_ZN9psub_menuD1Ev"]
pub unsafe extern "C" fn psub_menu_dtor_d1(this: *mut psub_menu) {
    abuse_psub_menu_dtor(this)
}

/// `delete p` on a pmenu_item: non-virtual destructor (the Rust D1 port) then operator delete (formerly shim/common/tramp_pmenu.cc).
pub(crate) unsafe fn abuse_pmenu_item_delete(p: *mut pmenu_item) {
    if !p.is_null() { pmenu_item_dtor_d1(p); crate::ports::jmalloc::operator_delete(p as *mut c_void) }
}
/// `delete s` on a psub_menu.
pub(crate) unsafe fn abuse_psub_menu_delete(s: *mut psub_menu) {
    if !s.is_null() { psub_menu_dtor_d1(s); crate::ports::jmalloc::operator_delete(s as *mut c_void) }
}
/// wm->push_event(new event(id, data)) (game.rs abuse_game_push_new_event).
pub(crate) unsafe fn abuse_pmenu_push_event(wm: *mut window_manager, id: i32, data: *mut c_void) {
    crate::ports::game::abuse_game_push_new_event(wm, id, data)
}
