//! imlib/jwindow.c -- literal port: window_manager, input_manager, jwindow, the frame_* functions and the
//! jw_* globals. The constructors and destructors of the three classes are in shim/jwindow.cc and forward to
//! `abuse_jwindow_*` below; the C++ `new`/`delete` of jwindow, input_manager, image and event_handler and the
//! virtual calls on ifield are trampolines in shim/common/tramp_jwindow.cc. The ifield vtable and the virtual
//! ~ifield are emitted by shim/jwindow.cc (its key function). Everything else is here.
//! C++ bugs preserved: close_window, hide_window, resize_window, move_window and the raise path of get_event walk
//! the window list and dereference NULL when the window is not in it; input_manager::handle_event's TAB cycle
//! (do-while) never ends when no field is selectable; get_event stores key_state[ev.key] unchecked;
//! jwindow::redraw draws the bottom bar (wiget_bar 0,9) twice. `yres` is unsigned in C++: the ctor's Y<0 and X<0
//! arithmetic is unsigned, the same bits as wrapping i32 arithmetic.
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use crate::types::event::event;
use crate::types::filter::filter;
use crate::types::fonts::JCFont;
use crate::types::ifield::ifield;
use crate::types::image::{image, image_descriptor, palette};
use crate::types::input_manager::input_manager;
use crate::types::jwindow::jwindow;
use crate::types::window_manager::window_manager;
use core::ffi::{c_char, c_void};
use core::ptr::{addr_of_mut, null_mut};

// event.hpp
const EV_MOUSE_MOVE: i32 = 1;
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;
const EV_REDRAW: i32 = 16;
const EV_SPURIOUS: i32 = 32;
const EV_KEYRELEASE: i32 = 128;
const EV_CLOSE_WINDOW: i32 = 256;
const EV_DRAG_WINDOW: i32 = 512;
// keys.hpp
const JK_TAB: i32 = 9;
const JK_ESC: i32 = 27;
// window_manager::state
const INPUTING: i32 = 0;
const DRAGGING: i32 = 1;

// jwindow.c:6 (int globals, C++ names unmangled)
#[no_mangle]
pub static mut jw_left: i32 = 5;
#[no_mangle]
pub static mut jw_right: i32 = 5;
#[no_mangle]
pub static mut jw_top: i32 = 15;
#[no_mangle]
pub static mut jw_bottom: i32 = 5;

extern "C" {
    static xres: u32; // video.hpp: unsigned int xres,yres
    static yres: u32;

    #[link_name = "_Z12update_dirtyP5imageii"]
    fn update_dirty(im: *mut image, x: i32, y: i32);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const c_char) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;

    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN16image_descriptor12delete_dirtyEiiii"]
    fn image_descriptor_delete_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN5image11change_sizeEssPh"]
    fn image_change_size(this: *mut image, w: i16, h: i16, page: *mut u8);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image4lineEssssh"]
    fn image_line(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN5image8set_clipEssss"]
    fn image_set_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN5image8put_partEPS_ssssssc"]
    fn image_put_part(this: *mut image, screen: *mut image, x: i16, y: i16, x1: i16, y1: i16, x2: i16, y2: i16, transparent: i8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN5image9rectangleEssssh"]
    fn image_rectangle(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9wiget_barEsssshhh"]
    fn image_wiget_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, light: u8, med: u8, dark: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut JCFont, screen: *mut image, x: i32, y: i32, st: *mut c_char, color: i32);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN13event_handler9get_eventER5event"]
    fn event_handler_get_event(this: *mut c_void, ev: *mut event);

}

// ---------------------------------------------------------------- helpers (jwindow.hpp / image.hpp inline)

#[inline(always)]
unsafe fn add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    // image::add_dirty (inline): if (special) special->add_dirty(...)
    let d = (*im).special;
    if !d.is_null() {
        image_descriptor_add_dirty(d, x1, y1, x2, y2);
    }
}

#[inline(always)]
unsafe fn delete_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    let d = (*im).special;
    if !d.is_null() {
        image_descriptor_delete_dirty(d, x1, y1, x2, y2);
    }
}

// image::width() / height() (inline, short)
#[inline(always)]
unsafe fn iwidth(im: *mut image) -> i32 {
    (*im).w as i32
}
#[inline(always)]
unsafe fn iheight(im: *mut image) -> i32 {
    (*im).h as i32
}

// JCFont::width() (inline) is tl
#[inline(always)]
unsafe fn ifield_selectable(f: *mut ifield) -> i32 {
    abuse_jwindow_ifield_selectable(f)
}

#[inline(always)]
unsafe fn ev_window(ev: *mut event) -> *mut jwindow {
    (*ev).window as *mut jwindow
}

#[inline(always)]
unsafe fn set_ev_window(ev: *mut event, w: *mut jwindow) {
    (*ev).window = w as *mut c_void;
}

// jwindow.hpp WINDOW_FRAME_* macros (frame_top() etc. are defined below)
#[inline(always)]
unsafe fn y1_of(_j: *mut jwindow) -> i32 {
    frame_top()
}

// ---------------------------------------------------------------- frame functions

// jwindow.c:8
#[export_name = "_Z9frame_topv"]
pub unsafe extern "C" fn frame_top() -> i32 {
    jw_top
}

// jwindow.c:9
#[export_name = "_Z12frame_bottomv"]
pub unsafe extern "C" fn frame_bottom() -> i32 {
    jw_bottom
}

// jwindow.c:10
#[export_name = "_Z10frame_leftv"]
pub unsafe extern "C" fn frame_left() -> i32 {
    jw_left
}

// jwindow.c:11
#[export_name = "_Z11frame_rightv"]
pub unsafe extern "C" fn frame_right() -> i32 {
    jw_right
}

// jwindow.c:14 (the ifield destructor body is empty)
#[export_name = "_ZN6ifieldD2Ev"]
pub unsafe extern "C" fn abuse_jwindow_ifield_dtor(_f: *mut ifield) {}

// jwindow.c:16
#[export_name = "_Z14set_frame_sizei"]
pub unsafe extern "C" fn set_frame_size(x: i32) {
    let mut x = x;
    if x < 1 {
        x = 1;
    }
    jw_left = x;
    jw_right = x;
    jw_top = 10i32.wrapping_add(x);
    jw_bottom = x;
}

// ---------------------------------------------------------------- window_manager

// jwindow.c:27 (window_in_area: true if a window lies in this area)
#[export_name = "_ZN14window_manager14window_in_areaEiiii"]
pub unsafe extern "C" fn wm_window_in_area(this: *mut window_manager, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    let mut f = (*this).first;
    while !f.is_null() {
        if (*f).x <= x2
            && (*f).y <= y2
            && (*f).x.wrapping_add((*f).l).wrapping_sub(1) >= x1
            && (*f).y.wrapping_add((*f).h).wrapping_sub(1) >= y1
        {
            return 1;
        }
        f = (*f).next;
    }
    0
}

// jwindow.c:36
#[export_name = "_ZN14window_manager10grab_focusEP7jwindow"]
pub unsafe extern "C" fn wm_grab_focus(this: *mut window_manager, j: *mut jwindow) {
    (*this).grab = j;
}

// jwindow.c:37
#[export_name = "_ZN14window_manager13release_focusEv"]
pub unsafe extern "C" fn wm_release_focus(this: *mut window_manager) {
    (*this).grab = null_mut();
}

// jwindow.c:41
#[export_name = "_ZN14window_manager12close_windowEP7jwindow"]
pub unsafe extern "C" fn wm_close_window(this: *mut window_manager, j: *mut jwindow) {
    if (*this).grab == j {
        (*this).grab = null_mut();
    }
    if (*this).state == DRAGGING && j == (*this).drag_window {
        // close the window we were dragging
        (*this).state = INPUTING;
    }

    if j == (*this).first {
        (*this).first = (*(*this).first).next;
    } else {
        let mut k = (*this).first;
        while (*k).next != j {
            add_dirty((*k).screen, (*j).x.wrapping_sub((*k).x), (*j).y.wrapping_sub((*k).y),
                      (*j).x.wrapping_add((*j).l).wrapping_sub(1).wrapping_sub((*k).x),
                      (*j).y.wrapping_add((*j).h).wrapping_sub(1).wrapping_sub((*k).y));
            k = (*k).next;
        }
        add_dirty((*k).screen, (*j).x.wrapping_sub((*k).x), (*j).y.wrapping_sub((*k).y),
                  (*j).x.wrapping_add((*j).l).wrapping_sub(1).wrapping_sub((*k).x),
                  (*j).y.wrapping_add((*j).h).wrapping_sub(1).wrapping_sub((*k).y));
        (*k).next = (*j).next;
    }
    add_dirty((*this).screen, (*j).x, (*j).y, (*j).x.wrapping_add((*j).l).wrapping_sub(1), (*j).y.wrapping_add((*j).h).wrapping_sub(1));
    abuse_jwindow_delete(j);
}

// jwindow.c:65
#[export_name = "_ZN14window_manager12hide_windowsEv"]
pub unsafe extern "C" fn wm_hide_windows(this: *mut window_manager) {
    let mut p = (*this).first;
    while !p.is_null() {
        if (*p).property.hidden == 0 {
            (*p).property.hidden = 1;
            add_dirty((*this).screen, (*p).x, (*p).y, (*p).x.wrapping_add((*p).l).wrapping_sub(1), (*p).y.wrapping_add((*p).h).wrapping_sub(1));
        }
        p = (*p).next;
    }
}

// jwindow.c:78
#[export_name = "_ZN14window_manager12show_windowsEv"]
pub unsafe extern "C" fn wm_show_windows(this: *mut window_manager) {
    let mut p = (*this).first;
    while !p.is_null() {
        if (*p).property.hidden != 0 {
            wm_show_window(this, p);
        }
        p = (*p).next;
    }
}

// jwindow.c:85
#[export_name = "_ZN14window_manager11hide_windowEP7jwindow"]
pub unsafe extern "C" fn wm_hide_window(this: *mut window_manager, j: *mut jwindow) {
    if j == (*this).first {
        (*this).first = (*(*this).first).next;
    } else {
        let mut k = (*this).first;
        while (*k).next != j {
            add_dirty((*k).screen, (*j).x.wrapping_sub((*k).x), (*j).y.wrapping_sub((*k).y),
                      (*j).x.wrapping_add((*j).l).wrapping_sub(1).wrapping_sub((*k).x),
                      (*j).y.wrapping_add((*j).h).wrapping_sub(1).wrapping_sub((*k).y));
            k = (*k).next;
        }
        add_dirty((*k).screen, (*j).x.wrapping_sub((*k).x), (*j).y.wrapping_sub((*k).y),
                  (*j).x.wrapping_add((*j).l).wrapping_sub(1).wrapping_sub((*k).x),
                  (*j).y.wrapping_add((*j).h).wrapping_sub(1).wrapping_sub((*k).y));
        (*k).next = (*j).next;
    }
    add_dirty((*this).screen, (*j).x, (*j).y, (*j).x.wrapping_add((*j).l).wrapping_sub(1), (*j).y.wrapping_add((*j).h).wrapping_sub(1));
    (*j).property.hidden = 1;
}

// jwindow.c:109
#[export_name = "_ZN14window_manager11show_windowEP7jwindow"]
pub unsafe extern "C" fn wm_show_window(_this: *mut window_manager, j: *mut jwindow) {
    if (*j).property.hidden != 0 {
        (*j).property.hidden = 0;
        add_dirty((*j).screen, 0, 0, (*j).l - 1, (*j).h - 1);
    }
}

// jwindow.c:118
#[export_name = "_ZN14window_manager9get_eventER5event"]
pub unsafe extern "C" fn wm_get_event(this: *mut window_manager, ev: *mut event) {
    event_handler_get_event((*this).eh, ev);
    if (*ev).ty == EV_KEY {
        *addr_of_mut!((*this).key_state).cast::<i32>().offset((*ev).key as isize) = 1;
    } else if (*ev).ty == EV_KEYRELEASE {
        *addr_of_mut!((*this).key_state).cast::<i32>().offset((*ev).key as isize) = 0;
    }

    if (*this).state == INPUTING {
        let mut j = (*this).first;
        set_ev_window(ev, null_mut());
        while !j.is_null() {
            if (*j).property.hidden == 0
                && (*ev).mouse_move_x >= (*j).x
                && (*ev).mouse_move_y >= (*j).y
                && (*ev).mouse_move_x < (*j).x.wrapping_add((*j).l)
                && (*ev).mouse_move_y < (*j).y.wrapping_add((*j).h)
            {
                set_ev_window(ev, j);
            }
            j = (*j).next;
        }

        if ev_window(ev).is_null() && !(*this).grab.is_null() {
            set_ev_window(ev, (*this).grab);
        }

        if !ev_window(ev).is_null() {
            let mut closew = 0;
            let mut movew = 0;

            let w = ev_window(ev);
            if (*ev).ty == EV_MOUSE_BUTTON
                && (*ev).mouse_button == 1
                && !w.is_null()
                && (*ev).mouse_move_x >= (*w).x
                && (*ev).mouse_move_y >= (*w).y
                && (*ev).mouse_move_x < (*w).x.wrapping_add((*w).l)
                && (*ev).mouse_move_y < (*w).y.wrapping_add(y1_of(w))
            {
                if (*ev).mouse_move_x.wrapping_sub((*w).x) < 11 {
                    closew = 1;
                } else if (*w).property.moveable != 0 {
                    movew = 1;
                }
            } else if !(*this).grab.is_null() {
                set_ev_window(ev, (*this).grab);
            }

            if (*ev).ty == EV_KEY && (*ev).key == JK_ESC {
                closew = 1;
            }

            let w = ev_window(ev);
            if closew != 0 {
                (*ev).ty = EV_CLOSE_WINDOW;
            } else if movew != 0 {
                let mut red = 0;
                if w == (*this).first {
                    // see if we need to raise the window
                    (*this).first = (*(*this).first).next;
                    if !(*this).first.is_null() {
                        red = 1;
                    }
                } else {
                    let mut last = (*this).first;
                    while (*last).next != w {
                        last = (*last).next;
                    }
                    if !(*w).next.is_null() {
                        red = 1;
                    }
                    (*last).next = (*w).next;
                }
                if (*this).first.is_null() {
                    (*this).first = w;
                } else {
                    let mut last = (*this).first;
                    while !(*last).next.is_null() {
                        last = (*last).next;
                    }
                    (*last).next = w;
                }
                (*w).next = null_mut();
                if red != 0 {
                    let j = w;
                    add_dirty((*j).screen, 0, 0, (*j).l - 1, (*j).h - 1);
                    wm_flush_screen(this);
                }

                (*this).state = DRAGGING;
                (*this).drag_window = w;
                (*this).drag_mousex = (*w).x.wrapping_sub((*ev).mouse_move_x);
                (*this).drag_mousey = (*w).y.wrapping_sub((*ev).mouse_move_y);
                (*ev).ty = EV_SPURIOUS;
            } else if !w.is_null() {
                im_handle_event((*w).inm as *mut input_manager, ev, w, this);
            }
        }
    } else if (*this).state == DRAGGING {
        set_ev_window(ev, (*this).drag_window);
        if (*ev).ty == EV_MOUSE_BUTTON && (*ev).mouse_button == 0 {
            // user released the mouse
            (*this).state = INPUTING;
            (*ev).ty = EV_SPURIOUS;
        } else if (*ev).ty == EV_MOUSE_MOVE {
            wm_move_window(this, (*this).drag_window,
                           (*ev).mouse_move_x.wrapping_add((*this).drag_mousex),
                           (*ev).mouse_move_y.wrapping_add((*this).drag_mousey));
            wm_flush_screen(this);
            (*ev).ty = EV_DRAG_WINDOW;
            (*ev).window_position_x = (*ev).mouse_move_x.wrapping_add((*this).drag_mousex);
            (*ev).window_position_y = (*ev).mouse_move_y.wrapping_add((*this).drag_mousey);
        }
    }
    if (*ev).ty == EV_REDRAW {
        let x1 = (*ev).redraw_x1;
        let y1 = (*ev).redraw_y1;
        let x2 = (*ev).redraw_x2;
        let y2 = (*ev).redraw_y2;
        let mut j = (*this).first;
        while !j.is_null() {
            add_dirty((*j).screen, x1.wrapping_sub((*j).x), y1.wrapping_sub((*j).y),
                      x2.wrapping_sub((*j).x), y2.wrapping_sub((*j).y));
            j = (*j).next;
        }
        add_dirty((*this).screen, x1, y1, x2, y2);
        wm_flush_screen(this);
        (*ev).ty = EV_SPURIOUS; // we took care of this one by ourselves.
    }
}

// jwindow.c:211 (window_manager::resize_window)
#[export_name = "_ZN14window_manager13resize_windowEP7jwindowii"]
pub unsafe extern "C" fn wm_resize_window(this: *mut window_manager, j: *mut jwindow, l: i32, h: i32) {
    add_dirty((*this).screen, (*j).x, (*j).y, (*j).x.wrapping_add((*j).l).wrapping_sub(1), (*j).y.wrapping_add((*j).h).wrapping_sub(1));
    let mut p = (*this).first;
    while p != j {
        add_dirty((*p).screen, (*j).x.wrapping_sub((*p).x), (*j).y.wrapping_sub((*p).y),
                  (*j).x.wrapping_add((*j).l).wrapping_sub(1).wrapping_sub((*p).x),
                  (*j).y.wrapping_add((*j).h).wrapping_sub(1).wrapping_sub((*p).y));
        p = (*p).next;
    }
    jwindow_resize(j, l, h);
    if (*this).frame_suppress == 0 {
        jwindow_redraw(j, (*this).hi, (*this).med, (*this).low, (*this).wframe_fnt);
    }
}

// jwindow.c:226 (window_manager::move_window)
#[export_name = "_ZN14window_manager11move_windowEP7jwindowii"]
pub unsafe extern "C" fn wm_move_window(this: *mut window_manager, j: *mut jwindow, x: i32, y: i32) {
    add_dirty((*this).screen, (*j).x, (*j).y, (*j).x.wrapping_add((*j).l).wrapping_sub(1), (*j).y.wrapping_add((*j).h).wrapping_sub(1));
    let mut p = (*this).first;
    while p != j {
        add_dirty((*p).screen, (*j).x.wrapping_sub((*p).x), (*j).y.wrapping_sub((*p).y),
                  (*j).x.wrapping_add((*j).l).wrapping_sub(1).wrapping_sub((*p).x),
                  (*j).y.wrapping_add((*j).h).wrapping_sub(1).wrapping_sub((*p).y));
        p = (*p).next;
    }
    (*j).x = x;
    (*j).y = y;
    add_dirty((*j).screen, 0, 0, (*j).l - 1, (*j).h - 1);
}

// jwindow.c:240 (window_manager::window_manager; C1/C2 forwarded from shim/jwindow.cc)
#[export_name = "_ZN14window_managerC2EP5imageP7paletteiiiP6JCFont"]
pub unsafe extern "C" fn abuse_jwindow_wm_ctor(this: *mut window_manager, Screen: *mut image, Pal: *mut palette,
                                                Hi: i32, Med: i32, Low: i32, Font: *mut JCFont) {
    (*this).screen = Screen;
    (*this).hi = Hi;
    (*this).low = Low;
    (*this).med = Med;
    (*this).first = null_mut();
    (*this).pal = Pal;
    (*this).grab = null_mut();
    (*this).bk = palette_find_closest(Pal, 0, 0, 0);
    (*this).state = INPUTING;
    (*this).fnt = Font;
    (*this).wframe_fnt = Font;
    core::ptr::write_bytes(addr_of_mut!((*this).key_state).cast::<u8>(), 0, core::mem::size_of::<[i32; 512]>());
    (*this).eh = abuse_jwindow_new_event_handler((*this).screen, Pal);
    (*this).frame_suppress = 0;
}

// jwindow.c:252
#[export_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
pub unsafe extern "C" fn wm_new_window(this: *mut window_manager, x: i32, y: i32, l: i32, h: i32,
                                        fields: *mut ifield, name: *mut c_char) -> *mut jwindow {
    let mut x = x;
    let mut y = y;
    if x > iwidth((*this).screen).wrapping_sub(4) {
        x = iwidth((*this).screen).wrapping_sub(25);
    }
    if y > iheight((*this).screen).wrapping_sub(4) {
        y = iheight((*this).screen).wrapping_sub(10);
    }

    let j = abuse_jwindow_new(x, y, l, h, this, fields, name);
    (*j).property.hidden = 0;
    if (*this).first.is_null() {
        (*this).first = j;
    } else {
        let mut k = (*this).first;
        while !(*k).next.is_null() {
            k = (*k).next;
        }
        (*k).next = j;
        (*j).next = null_mut();
    }
    if (*this).frame_suppress == 0 {
        jwindow_redraw(j, (*this).hi, (*this).med, (*this).low, (*this).wframe_fnt);
    }
    j
}

// jwindow.c:280
#[export_name = "_ZN14window_manager12flush_screenEv"]
pub unsafe extern "C" fn wm_flush_screen(this: *mut window_manager) {
    let mut mouse_pic: *mut image = null_mut();
    let mut mouse_save: *mut image = null_mut();
    let mut mx: i32 = 0;
    let mut my: i32 = 0;

    if abuse_jwindow_has_mouse(this) != 0 {
        abuse_jwindow_mouse_info(this, &mut mouse_pic, &mut mouse_save, &mut mx, &mut my);

        image_put_part((*this).screen, mouse_save, 0, 0, mx as i16, my as i16,
                       (mx.wrapping_add(iwidth(mouse_pic)).wrapping_sub(1)) as i16,
                       (my.wrapping_add(iheight(mouse_pic)).wrapping_sub(1)) as i16, 0);
        image_put_image(mouse_pic, (*this).screen, mx as i16, my as i16, 1);
    }

    let mut p = (*this).first;
    while !p.is_null() {
        if (*p).property.hidden == 0 {
            delete_dirty((*this).screen, (*p).x, (*p).y, (*p).x.wrapping_add((*p).l).wrapping_sub(1), (*p).y.wrapping_add((*p).h).wrapping_sub(1));
        }
        p = (*p).next;
    }
    update_dirty((*this).screen, 0, 0);

    if abuse_jwindow_has_mouse(this) != 0 {
        image_put_image(mouse_save, (*this).screen, mx as i16, my as i16, 0);
    }

    let mut p = (*this).first;
    while !p.is_null() {
        if (*p).property.hidden == 0 {
            if abuse_jwindow_has_mouse(this) != 0 {
                image_put_part((*p).screen, mouse_save, 0, 0,
                               mx.wrapping_sub((*p).x) as i16, my.wrapping_sub((*p).y) as i16,
                               (mx.wrapping_sub((*p).x).wrapping_add(iwidth(mouse_pic)).wrapping_sub(1)) as i16,
                               (my.wrapping_sub((*p).y).wrapping_add(iheight(mouse_pic)).wrapping_sub(1)) as i16, 0);
                if abuse_jwindow_has_mouse(this) != 0 {
                    image_put_image(mouse_pic, (*p).screen, mx.wrapping_sub((*p).x) as i16, my.wrapping_sub((*p).y) as i16, 1);
                }
            }

            let mut q = (*p).next;
            while !q.is_null() {
                if (*q).property.hidden == 0 {
                    delete_dirty((*p).screen,
                                 (*q).x.wrapping_sub((*p).x),
                                 (*q).y.wrapping_sub((*p).y),
                                 (*q).x.wrapping_add((*q).l).wrapping_sub(1).wrapping_sub((*p).x),
                                 (*q).y.wrapping_add((*q).h).wrapping_sub(1).wrapping_sub((*p).y));
                }
                q = (*q).next;
            }
            update_dirty((*p).screen, (*p).x, (*p).y);
            if abuse_jwindow_has_mouse(this) != 0 {
                image_put_image(mouse_save, (*p).screen, mx.wrapping_sub((*p).x) as i16, my.wrapping_sub((*p).y) as i16, 0);
            }
        }
        p = (*p).next;
    }
}

// jwindow.c:350 (window_manager::window_manager ... see abuse_jwindow_wm_ctor)

// ---------------------------------------------------------------- input_manager

// jwindow.c:468 (input_manager ctor; C1/C2 forwarded from shim/jwindow.cc)
#[export_name = "_ZN13input_managerC2EP5imageP14window_managerP6ifield"]
pub unsafe extern "C" fn abuse_jwindow_im_ctor(this: *mut input_manager, Screen: *mut image, WM: *mut window_manager, First: *mut ifield) {
    (*this).no_selections_allowed = 0;
    (*this).cur = null_mut();
    (*this).grab = null_mut();
    (*this).screen = Screen;
    (*this).wm = WM;
    (*this).first = First;
    (*this).active = First;
    while !(*this).active.is_null() && ifield_selectable((*this).active) == 0 {
        (*this).active = (*(*this).active).next;
    }
    im_redraw(this);
}

// jwindow.c:402 (input_manager dtor; D1/D2 forwarded from shim/jwindow.cc)
#[export_name = "_ZN13input_managerD2Ev"]
pub unsafe extern "C" fn abuse_jwindow_im_dtor(this: *mut input_manager) {
    while !(*this).first.is_null() {
        let i = (*this).first;
        (*this).first = (*(*this).first).next;
        abuse_jwindow_delete_ifield(i);
    }
}

// jwindow.c:409
#[export_name = "_ZN13input_manager13clear_currentEv"]
pub unsafe extern "C" fn im_clear_current(this: *mut input_manager) {
    if !(*this).active.is_null() {
        abuse_jwindow_ifield_draw((*this).active, 0, (*this).screen, (*this).wm);
    }
    (*this).active = null_mut();
}

// jwindow.c:416
#[export_name = "_ZN13input_manager12handle_eventER5eventP7jwindowP14window_manager"]
pub unsafe extern "C" fn im_handle_event(this: *mut input_manager, ev: *mut event, j: *mut jwindow, wm: *mut window_manager) {
    let mut in_area: *mut ifield = null_mut();
    let mut x1: i32 = 0;
    let mut y1: i32 = 0;
    let mut x2: i32 = 0;
    let mut y2: i32 = 0;
    if !j.is_null() {
        (*ev).mouse_move_x = (*ev).mouse_move_x.wrapping_sub((*j).x);
        (*ev).mouse_move_y = (*ev).mouse_move_y.wrapping_sub((*j).y);
        (*this).cur = j;
    }

    if (*this).grab.is_null() {
        if ((*ev).ty == EV_MOUSE_BUTTON && (*ev).mouse_button == 1) || (*ev).ty == EV_MOUSE_MOVE {
            let mut i = (*this).first;
            while !i.is_null() {
                abuse_jwindow_ifield_area(i, &mut x1, &mut y1, &mut x2, &mut y2, wm);
                if (*ev).mouse_move_x >= x1 && (*ev).mouse_move_y >= y1 && (*ev).mouse_move_x <= x2 && (*ev).mouse_move_y <= y2 {
                    in_area = i;
                }
                i = (*i).next;
            }
            if in_area != (*this).active
                && ((*this).no_selections_allowed != 0 || (!in_area.is_null() && ifield_selectable(in_area) != 0))
            {
                if !(*this).active.is_null() {
                    abuse_jwindow_ifield_draw((*this).active, 0, (*this).screen, wm);
                }
                (*this).active = in_area;
                if !(*this).active.is_null() {
                    abuse_jwindow_ifield_draw((*this).active, 1, (*this).screen, wm);
                }
            }
        }
        if (*ev).ty == EV_KEY && (*ev).key == JK_TAB && !(*this).active.is_null() {
            abuse_jwindow_ifield_draw((*this).active, 0, (*this).screen, wm);
            loop {
                (*this).active = (*(*this).active).next;
                if (*this).active.is_null() {
                    (*this).active = (*this).first;
                }
                if (*this).active.is_null() || ifield_selectable((*this).active) != 0 {
                    break;
                }
            }
            abuse_jwindow_ifield_draw((*this).active, 1, (*this).screen, wm);
        }
    } else {
        (*this).active = (*this).grab;
    }

    if !(*this).active.is_null() {
        if (*ev).ty != EV_MOUSE_MOVE && (*ev).ty != EV_MOUSE_BUTTON {
            abuse_jwindow_ifield_handle_event((*this).active, ev, (*this).screen, wm, this);
        } else {
            abuse_jwindow_ifield_area((*this).active, &mut x1, &mut y1, &mut x2, &mut y2, wm);
            if !(*this).grab.is_null()
                || ((*ev).mouse_move_x >= x1 && (*ev).mouse_move_y >= y1 && (*ev).mouse_move_x <= x2 && (*ev).mouse_move_y <= y2)
            {
                if !j.is_null() {
                    abuse_jwindow_ifield_handle_event((*this).active, ev, (*this).screen, wm, (*j).inm as *mut input_manager);
                } else {
                    abuse_jwindow_ifield_handle_event((*this).active, ev, (*this).screen, wm, this);
                }
            }
        }
    }

    if !j.is_null() {
        (*ev).mouse_move_x = (*ev).mouse_move_x.wrapping_add((*j).x);
        (*ev).mouse_move_y = (*ev).mouse_move_y.wrapping_add((*j).y);
    }
}

// jwindow.c:479
#[export_name = "_ZN13input_manager19allow_no_selectionsEv"]
pub unsafe extern "C" fn im_allow_no_selections(this: *mut input_manager) {
    (*this).no_selections_allowed = 1;
}

// jwindow.c:484
#[export_name = "_ZN13input_manager6redrawEv"]
pub unsafe extern "C" fn im_redraw_export(this: *mut input_manager) {
    im_redraw(this);
}

unsafe fn im_redraw(this: *mut input_manager) {
    let mut i = (*this).first;
    while !i.is_null() {
        abuse_jwindow_ifield_draw_first(i, (*this).screen, (*this).wm);
        i = (*i).next;
    }
    if !(*this).active.is_null() {
        abuse_jwindow_ifield_draw((*this).active, 1, (*this).screen, (*this).wm);
    }
}

// jwindow.c:496 (input_manager::input_manager ... see abuse_jwindow_im_ctor)

// jwindow.c:510 (grab_focus of input_manager, not window_manager)
#[export_name = "_ZN13input_manager10grab_focusEP6ifield"]
pub unsafe extern "C" fn im_grab_focus(this: *mut input_manager, i: *mut ifield) {
    (*this).grab = i;
    if !(*this).cur.is_null() {
        wm_grab_focus((*this).wm, (*this).cur);
    }
}

// jwindow.c:516
#[export_name = "_ZN13input_manager13release_focusEv"]
pub unsafe extern "C" fn im_release_focus(this: *mut input_manager) {
    (*this).grab = null_mut();
    if !(*this).cur.is_null() {
        wm_release_focus((*this).wm);
    }
}

// jwindow.c:523
#[export_name = "_ZN13input_manager5remapEP6filter"]
pub unsafe extern "C" fn im_remap(this: *mut input_manager, f: *mut filter) {
    let mut i = (*this).first;
    while !i.is_null() {
        abuse_jwindow_ifield_remap(i, f);
        i = (*i).next;
    }
    im_redraw(this);
}

// jwindow.c:530
#[export_name = "_ZN13input_manager3addEP6ifield"]
pub unsafe extern "C" fn im_add(this: *mut input_manager, i: *mut ifield) {
    let mut f = (*this).first;
    if ifield_selectable(i) != 0 {
        if f.is_null() {
            (*this).first = i;
        } else {
            while !(*f).next.is_null() {
                f = (*f).next;
            }
            (*f).next = i;
        }
    }
}

// jwindow.c:542
#[export_name = "_ZN13input_manager3getEi"]
pub unsafe extern "C" fn im_get(this: *mut input_manager, id: i32) -> *mut ifield {
    let mut f = (*this).first;
    while !f.is_null() {
        let ret = abuse_jwindow_ifield_find(f, id);
        if !ret.is_null() {
            return ret;
        }
        f = (*f).next;
    }
    null_mut()
}

// jwindow.c:375 (unlink ID from the fields list and return the pointer to it)
#[export_name = "_ZN13input_manager6unlinkEi"]
pub unsafe extern "C" fn im_unlink(this: *mut input_manager, id: i32) -> *mut ifield {
    let mut last: *mut ifield = null_mut();
    let mut i = (*this).first;
    while !i.is_null() {
        if (*i).id == id {
            if i == (*this).first {
                (*this).first = (*(*this).first).next;
            } else {
                (*last).next = (*i).next;
            }
            if (*this).active == i {
                (*this).active = (*this).first;
            }
            return i;
        }
        let x = abuse_jwindow_ifield_unlink(i, id);
        if !x.is_null() {
            return x;
        }
        last = i;
        i = (*i).next;
    }
    null_mut() // no such id
}

// ---------------------------------------------------------------- jwindow

// jwindow.c:560 (jwindow::resize)
#[export_name = "_ZN7jwindow6resizeEii"]
pub unsafe extern "C" fn jwindow_resize(this: *mut jwindow, L: i32, H: i32) {
    image_change_size((*this).screen, L as i16, H as i16, null_mut());
    (*this).l = L;
    (*this).h = H;
}

// jwindow.c:564 (jwindow::set_moveability)
#[export_name = "_ZN7jwindow15set_moveabilityEi"]
pub unsafe extern "C" fn jwindow_set_moveability(this: *mut jwindow, x: i32) {
    (*this).property.moveable = x as u8;
}

// jwindow.c:589 (jwindow::local_close is empty)
#[export_name = "_ZN7jwindow11local_closeEv"]
pub unsafe extern "C" fn jwindow_local_close(_this: *mut jwindow) {}

// jwindow.c:568 (jwindow ctor; C1/C2 forwarded from shim/jwindow.cc)
#[export_name = "_ZN7jwindowC2EiiiiP14window_managerP6ifieldPc"]
pub unsafe extern "C" fn abuse_jwindow_ctor(this: *mut jwindow, X: i32, Y: i32, L: i32, H: i32,
                                             wm: *mut window_manager, fields: *mut ifield, name_arg: *mut c_char) {
    let mut x1: i32 = 0;
    let mut y1: i32 = 0;
    let mut x2: i32 = 0;
    let mut y2: i32 = 0;
    (*this).l = 0;
    (*this).h = 0;
    (*this).property.moveable = 1;
    if !fields.is_null() {
        let mut i = fields;
        while !i.is_null() {
            abuse_jwindow_ifield_area(i, &mut x1, &mut y1, &mut x2, &mut y2, wm);
            if y2 > (*this).h {
                (*this).h = y2.wrapping_add(1);
            }
            if x2 > (*this).l {
                (*this).l = x2.wrapping_add(1);
            }
            i = (*i).next;
        }
    } else {
        (*this).l = 2;
        (*this).h = 2;
    }

    if L <= 0 {
        (*this).l = (*this).l.wrapping_sub(L);
    } else {
        (*this).l = L.wrapping_add(jw_left);
    }
    if H <= 0 {
        (*this).h = (*this).h.wrapping_sub(H);
    } else {
        (*this).h = H.wrapping_add(jw_top);
    }

    // yres is unsigned in C++; the same bits as wrapping i32 arithmetic
    let yr = yres as i32;
    let xr = xres as i32;
    if Y < 0 {
        (*this).y = yr.wrapping_sub((*this).h).wrapping_add(Y).wrapping_sub(frame_top()).wrapping_sub(frame_bottom()).wrapping_sub(1);
    } else {
        (*this).y = Y;
    }
    if X < 0 {
        (*this).x = xr.wrapping_sub((*this).l).wrapping_add(X).wrapping_sub(frame_left()).wrapping_sub(frame_right()).wrapping_sub(1);
    } else {
        (*this).x = X;
    }

    (*this).backg = (*wm).med;
    (*this).l = (*this).l.wrapping_add(frame_right());
    (*this).h = (*this).h.wrapping_add(frame_bottom());

    if (*this).l < 18 {
        (*this).l = 18;
    }
    if (*this).h < 12 {
        (*this).h = 12;
    }
    (*this).screen = abuse_jwindow_new_image((*this).l as i16, (*this).h as i16);
    (*this).l = iwidth((*this).screen);
    (*this).h = iheight((*this).screen);
    image_clear((*this).screen, (*this).backg as i16);
    (*this).next = null_mut();
    (*this).inm = abuse_jwindow_new_input_manager((*this).screen, wm, fields) as *mut c_void;

    if name_arg.is_null() {
        (*this).name = strcpy(jmalloc(2, c"jwindow::window name".as_ptr()) as *mut c_char, c" ".as_ptr());
    } else {
        let n = strlen(name_arg) as i32 + 1;
        (*this).name = strcpy(jmalloc(n, c"jwindow::window name".as_ptr()) as *mut c_char, name_arg);
    }
}

// jwindow.c:589 (jwindow::redraw)
#[export_name = "_ZN7jwindow6redrawEiiiP6JCFont"]
pub unsafe extern "C" fn jwindow_redraw_export(this: *mut jwindow, hi: i32, med: i32, low: i32, fnt: *mut JCFont) {
    jwindow_redraw(this, hi, med, low, fnt);
}

unsafe fn jwindow_redraw(this: *mut jwindow, hi: i32, med: i32, low: i32, fnt: *mut JCFont) {
    let scr = (*this).screen;
    let l = (*this).l;
    let h = (*this).h;
    let (hi8, med8, low8) = (hi as u8, med as u8, low as u8);

    if jw_right >= 3 {
        image_rectangle(scr, 0, 0, (l - 3) as i16, (h - 3) as i16, low8);
    }
    if jw_right >= 2 {
        image_rectangle(scr, 1, 1, (l - 2) as i16, (h - 2) as i16, med8);
    }
    if jw_right >= 1 {
        image_rectangle(scr, 2, 2, (l - 1) as i16, (h - 1) as i16, hi8);
    }

    image_wiget_bar(scr, 0, 0, (l - 1) as i16, 8, hi8, med8, low8);
    image_line(scr, 1, 1, (l - 2) as i16, 1, low8);
    image_line(scr, 1, 3, (l - 2) as i16, 3, low8);
    image_line(scr, 1, 5, (l - 2) as i16, 5, low8);
    image_line(scr, 1, 7, (l - 2) as i16, 7, low8);

    image_wiget_bar(scr, 4, 3, 10, 5, hi8, med8, low8);
    image_rectangle(scr, 3, 2, 11, 6, 0);

    image_line(scr, 0, 8, (l - 1) as i16, 8, 0);
    if jw_right >= 1 {
        image_wiget_bar(scr, 0, 9, (l - 1) as i16, (h - 1) as i16, hi8, med8, low8);
    }
    image_wiget_bar(scr, 0, 9, (l - 1) as i16, (h - 1) as i16, hi8, med8, low8);
    if jw_right >= 2 {
        image_wiget_bar(scr, 4, 13, (l - jw_right) as i16, (h - jw_right) as i16, low8, med8, hi8);
    }

    let name = (*this).name;
    if !name.is_null() && *name != 0 && (*name != b' ' as c_char || *name.add(1) != 0) {
        let mut cx1: i16 = 0;
        let mut cy1: i16 = 0;
        let mut cx2: i16 = 0;
        let mut cy2: i16 = 0;
        image_get_clip(scr, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
        image_set_clip(scr, 14, 1, (l - 2) as i16, (frame_top() - 4) as i16);
        // fnt->width()*strlen(name): int * size_t is unsigned
        let w = ((*fnt).tl as u32).wrapping_mul(strlen(name) as u32);
        image_bar(scr, 14, 1, 14u32.wrapping_add(w) as i16, (15 - 8) as i16, med8);
        jcfont_put_string(fnt, scr, 14, 1, name, low);
        image_set_clip(scr, cx1, cy1, cx2, cy2);
    }

    image_bar(scr, frame_left() as i16, frame_top() as i16,
              (l - frame_right() - 1) as i16, (h - frame_bottom() - 1) as i16, (*this).backg as u8);
    im_redraw((*this).inm as *mut input_manager);
}

#[export_name = "_ZN6ifieldD1Ev"]
pub unsafe extern "C" fn jwindow_ifield_dtor_d1(_f: *mut ifield) {
    abuse_jwindow_ifield_dtor(_f)
}

#[export_name = "_ZN14window_managerC1EP5imageP7paletteiiiP6JCFont"]
pub unsafe extern "C" fn wm_ctor_c1(this: *mut window_manager, Screen: *mut image, Pal: *mut palette, Hi: i32, Med: i32, Low: i32, Font: *mut JCFont) {
    abuse_jwindow_wm_ctor(this, Screen, Pal, Hi, Med, Low, Font)
}

#[export_name = "_ZN13input_managerC1EP5imageP14window_managerP6ifield"]
pub unsafe extern "C" fn im_ctor_c1(this: *mut input_manager, Screen: *mut image, WM: *mut window_manager, First: *mut ifield) {
    abuse_jwindow_im_ctor(this, Screen, WM, First)
}

#[export_name = "_ZN13input_managerD1Ev"]
pub unsafe extern "C" fn im_dtor_d1(this: *mut input_manager) {
    abuse_jwindow_im_dtor(this)
}

#[export_name = "_ZN7jwindowC1EiiiiP14window_managerP6ifieldPc"]
pub unsafe extern "C" fn jwindow_ctor_c1(this: *mut jwindow, X: i32, Y: i32, L: i32, H: i32, wm: *mut window_manager, fields: *mut ifield, name_arg: *mut c_char) {
    abuse_jwindow_ctor(this, X, Y, L, H, wm, fields, name_arg)
}

// ---- formerly shim/common/tramp_jwindow.cc. ifield virtuals by IfieldVt slot (area 0, draw_first 1, draw 2,
// handle_event 3, selectable 4, remap 5, find 7, unlink 8, D0 10); constructors through their C1 symbols; jwindow's
// destructor is inline (local_close, delete screen, delete inm, jfree(name)) and is written here.
extern "C" {
    #[link_name = "_ZN7jwindowC1EiiiiP14window_managerP6ifieldPc"]
    fn jwindow_ctor_c1_link(this: *mut c_void, x: i32, y: i32, l: i32, h: i32, wm: *mut window_manager, fields: *mut ifield, name: *mut c_char);
    #[link_name = "_ZN7jwindow11local_closeEv"]
    fn jwindow_local_close_link(this: *mut c_void);
    #[link_name = "_ZN13input_managerC1EP5imageP14window_managerP6ifield"]
    fn jwindow_input_manager_ctor(this: *mut c_void, screen: *mut image, wm: *mut window_manager, first: *mut ifield);
    #[link_name = "_ZN13input_managerD1Ev"]
    fn jwindow_input_manager_dtor(this: *mut c_void);
    #[link_name = "_ZN13event_handlerC1EP5imageP7palette"]
    fn jwindow_event_handler_ctor(this: *mut c_void, screen: *mut image, pal: *mut palette);
}
unsafe fn abuse_jwindow_ifield_area(f: *mut ifield, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, *mut c_void)>(f as *mut c_void, 0)(f as *mut c_void, x1, y1, x2, y2, wm as *mut c_void)
}
unsafe fn abuse_jwindow_ifield_draw_first(f: *mut ifield, screen: *mut image, wm: *mut window_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void)>(f as *mut c_void, 1)(f as *mut c_void, screen, wm as *mut c_void)
}
unsafe fn abuse_jwindow_ifield_draw(f: *mut ifield, active: i32, screen: *mut image, wm: *mut window_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void)>(f as *mut c_void, 2)(f as *mut c_void, active, screen, wm as *mut c_void)
}
unsafe fn abuse_jwindow_ifield_handle_event(f: *mut ifield, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut input_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut c_void, *mut c_void)>(f as *mut c_void, 3)(f as *mut c_void, ev, screen, wm as *mut c_void, im as *mut c_void)
}
unsafe fn abuse_jwindow_ifield_selectable(f: *mut ifield) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(f as *mut c_void, 4)(f as *mut c_void)
}
unsafe fn abuse_jwindow_ifield_remap(f: *mut ifield, fl: *mut crate::types::filter::filter) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut crate::types::filter::filter)>(f as *mut c_void, 5)(f as *mut c_void, fl)
}
unsafe fn abuse_jwindow_ifield_find(f: *mut ifield, id: i32) -> *mut ifield {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32) -> *mut ifield>(f as *mut c_void, 7)(f as *mut c_void, id)
}
unsafe fn abuse_jwindow_ifield_unlink(f: *mut ifield, id: i32) -> *mut ifield {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32) -> *mut ifield>(f as *mut c_void, 8)(f as *mut c_void, id)
}
/// `delete f` on an ifield: deleting destructor (slot 10); null is a no-op.
unsafe fn abuse_jwindow_delete_ifield(f: *mut ifield) {
    if !f.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(f as *mut c_void, 10)(f as *mut c_void) }
}
/// `new jwindow(X, Y, L, H, wm, fields, Name)`.
unsafe fn abuse_jwindow_new(x: i32, y: i32, l: i32, h: i32, wm: *mut window_manager, fields: *mut ifield, name: *mut c_char) -> *mut jwindow {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<jwindow>() as u32);
    jwindow_ctor_c1_link(p, x, y, l, h, wm, fields, name);
    p as *mut jwindow
}
/// `delete j`: ~jwindow() { local_close(); delete screen; delete inm; jfree(name); } then operator delete.
unsafe fn abuse_jwindow_delete(j: *mut jwindow) {
    if j.is_null() { return; }
    jwindow_local_close_link(j as *mut c_void);
    let screen = (*j).screen;
    if !screen.is_null() { abuse_jwindow_image_delete(screen) }
    let inm = (*j).inm;
    if !inm.is_null() { jwindow_input_manager_dtor(inm as *mut c_void); crate::ports::jmalloc::operator_delete(inm as *mut c_void) }
    crate::ports::jmalloc::jfree((*j).name as *mut c_void);
    crate::ports::jmalloc::operator_delete(j as *mut c_void);
}
/// `delete im` on an image: deleting destructor (slot 2).
unsafe fn abuse_jwindow_image_delete(im: *mut image) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im as *mut c_void, 2)(im as *mut c_void)
}
/// `new input_manager(screen, wm, first)`.
unsafe fn abuse_jwindow_new_input_manager(screen: *mut image, wm: *mut window_manager, first: *mut ifield) -> *mut input_manager {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<input_manager>() as u32);
    jwindow_input_manager_ctor(p, screen, wm, first);
    p as *mut input_manager
}
/// `new image(w, h, NULL, 2)`.
unsafe fn abuse_jwindow_new_image(w: i16, h: i16) -> *mut image {
    crate::ports::video::abuse_video_new_screen(w as u32, h as u32)
}
/// `new event_handler(screen, pal)`.
unsafe fn abuse_jwindow_new_event_handler(screen: *mut image, pal: *mut palette) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::event_handler::event_handler>() as u32);
    jwindow_event_handler_ctor(p, screen, pal);
    p
}
/// wm->has_mouse(): eh->has_mouse() -> mouse->exsist() (the `here` flag).
unsafe fn abuse_jwindow_has_mouse(wm: *mut window_manager) -> i32 {
    let eh = (*wm).eh as *mut crate::types::event_handler::event_handler;
    (*(*eh).mouse).here
}
/// the mouse sprite's visual and save images and the mouse's drawx/drawy (cx/cy offsets), as jwindow.hpp reads them.
unsafe fn abuse_jwindow_mouse_info(wm: *mut window_manager, pic: *mut *mut image, save: *mut *mut image, mx: *mut i32, my: *mut i32) {
    let eh = (*wm).eh as *mut crate::types::event_handler::event_handler;
    let m = (*eh).mouse;
    let sp = (*m).sp;
    *pic = (*sp).visual;
    *save = (*sp).save;
    *mx = (*m).mx - (*m).cx;
    *my = (*m).my - (*m).cy;
}
