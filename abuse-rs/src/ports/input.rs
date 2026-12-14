//! imlib/input.c -- literal port (button, button_box, text_field, info_field).
//! The constructors, the destructor of button_box and every virtual method are forwarders in shim/input.cc
//! (their vtables are emitted there, as in input.o); their bodies are the abuse_input_* functions here.
//! Virtual calls on ifield made from here go through shim/common/tramp_input.cc (abuse_input_v_*), so the C++
//! dispatch is the original's. Non-virtual methods are exported under their mangled names. Mirrors:
//! types/ifield.rs, button.rs, button_box.rs, text_field.rs, info_field.rs, event.rs, filter.rs, image.rs,
//! window_manager.rs (fnt/hi/med/low/bk read directly, as the inline accessors do), fonts.rs (tl/th).
//! Arithmetic: C++ `int` with -fwrapv, and `size_t` (strlen) compares: the `strlen(format)-1` comparisons are
//! unsigned in C++ and are written with usize here. C++ bugs preserved: text_field::change_data reallocs to
//! strlen(new_data) without room for the NUL (strcpy writes one byte past the block; the selftest keeps new
//! text within the format, so the realloc branch is not run there); button(text) and the other ctors leave
//! fields uninitialised exactly where C++ does (button::act_pict in the visual ctor).
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use crate::types::button::button;
use crate::types::button_box::button_box;
use crate::types::event::event;
use crate::types::filter::filter;
use crate::types::fonts::JCFont;
use crate::types::ifield::ifield;
use crate::types::image::image;
use crate::types::info_field::info_field;
use crate::types::text_field::text_field;
use crate::types::window_manager::window_manager;
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;

// event.hpp
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;
// keys.hpp
const JK_BACKSPACE: i32 = 8;
const JK_LEFT: i32 = 258;
const JK_RIGHT: i32 = 259;
const JK_HOME: i32 = 268;
const JK_END: i32 = 269;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, name: *const c_char) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> i32;

    #[link_name = "_ZN6filter5applyEP5image"]
    fn filter_apply(this: *mut filter, im: *mut image);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image4lineEssssh"]
    fn image_line(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9rectangleEssssh"]
    fn image_rectangle(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN5image9wiget_barEsssshhh"]
    fn image_wiget_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, light: u8, med: u8, dark: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: *mut JCFont, screen: *mut image, x: i32, y: i32, st: *mut c_char, color: i32);
    #[link_name = "_ZN6JCFont8put_charEP5imageiici"]
    fn font_put_char(this: *mut JCFont, screen: *mut image, x: i32, y: i32, ch: c_char, color: i32);

}

// ---- small helpers -------------------------------------------------------------------------------------

// window_manager::font()->width() / height() (inline in jwindow.hpp / fonts.hpp)
#[inline]
unsafe fn font_width(wm: *mut window_manager) -> i32 {
    (*(*wm).fnt).tl
}
#[inline]
unsafe fn font_height(wm: *mut window_manager) -> i32 {
    (*(*wm).fnt).th
}
// image::width() / height() return (short)w / (short)h
#[inline]
unsafe fn img_width(im: *mut image) -> i32 {
    (*im).w as i32
}
#[inline]
unsafe fn img_height(im: *mut image) -> i32 {
    (*im).h as i32
}
#[inline]
fn s16(v: i32) -> i16 {
    v as i16
}
#[inline]
fn u8c(v: i32) -> u8 {
    v as u8
}
#[inline]
unsafe fn as_ifield_button(b: *mut button) -> *mut ifield {
    b as *mut ifield
}
// button *b=(button *)b->next
#[inline]
unsafe fn next_button(b: *mut button) -> *mut button {
    (*b).base.next as *mut button
}
// *((int *)b->read())==0 for a button or button_box child (read() returns &up)
#[inline]
unsafe fn is_up_zero(b: *mut button) -> bool {
    *(abuse_input_v_read(as_ifield_button(b)) as *const i32) == 0
}

// button::push (input.c:350); non-virtual, called from here and from button_box
#[export_name = "_ZN6button4pushEv"]
pub unsafe extern "C" fn button_push(this: *mut button) {
    (*this).up = ((*this).up == 0) as i32; // up=!up
}

// ---- button --------------------------------------------------------------------------------------------

// input.c:5 button::remap
pub unsafe extern "C" fn abuse_input_button_remap(this: *mut button, f: *mut filter) {
    if !(*this).visual.is_null() {
        filter_apply(f, (*this).visual);
        if !(*this).pressed.is_null() {
            filter_apply(f, (*this).pressed);
        }
    }
}

// input.c:172 button::change_visual (CHECK is empty under NO_CHECK)
#[export_name = "_ZN6button13change_visualEP5image"]
pub unsafe extern "C" fn button_change_visual(this: *mut button, new_visual: *mut image) {
    (*this).visual = new_visual;
}

// input.c:178 button::area
pub unsafe extern "C" fn abuse_input_button_area(this: *mut button, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    let x = (*this).base.x;
    let y = (*this).base.y;
    *x1 = x;
    *y1 = y;
    if !(*this).pressed.is_null() {
        *x2 = x.wrapping_add(img_width((*this).pressed)).wrapping_sub(1);
        *y2 = y.wrapping_add(img_height((*this).pressed)).wrapping_sub(1);
    } else if !(*this).text.is_null() {
        // wm->font()->width()*strlen(text) is unsigned in C++; the sum wraps the same way
        let w = (font_width(wm) as u32).wrapping_mul(strlen((*this).text) as u32);
        *x2 = (x as u32).wrapping_add(w).wrapping_add(6) as i32;
        *y2 = y.wrapping_add(font_height(wm)).wrapping_add(6);
    } else {
        *x2 = x.wrapping_add(6).wrapping_add(img_width((*this).visual));
        *y2 = y.wrapping_add(6).wrapping_add(img_height((*this).visual));
    }
}

// input.c:201 button::button(X,Y,ID,char *Text,Next)
#[export_name = "_ZN6buttonC2EiiiPcP6ifield"]
pub unsafe extern "C" fn abuse_input_button_ctor_text(this: *mut button, x: i32, y: i32, id: i32, text: *const c_char, next: *mut ifield) {
    (*this).base.vptr = BUTTON_VT.vptr();
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).act_id = -1;
    let n = strlen(text) as i32;
    (*this).text = strcpy(jmalloc(n.wrapping_add(1), b"input button\0".as_ptr() as *const c_char) as *mut c_char, text);
    (*this).up = 1;
    (*this).base.next = next;
    (*this).act = 0;
    (*this).visual = null_mut();
    (*this).pressed = null_mut();
}

// input.c:212 button::button(X,Y,ID,image *vis,Next). act_pict is not written (uninitialised in C++).
#[export_name = "_ZN6buttonC2EiiiP5imageP6ifield"]
pub unsafe extern "C" fn abuse_input_button_ctor_vis(this: *mut button, x: i32, y: i32, id: i32, vis: *mut image, next: *mut ifield) {
    (*this).base.vptr = BUTTON_VT.vptr();
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).text = null_mut();
    (*this).act_id = -1;
    (*this).visual = vis;
    (*this).up = 1;
    (*this).base.next = next;
    (*this).act = 0;
    (*this).pressed = null_mut();
}

// input.c:219 button::button(X,Y,ID,Depressed,Pressed,active,Next)
#[export_name = "_ZN6buttonC2EiiiP5imageS1_S1_P6ifield"]
pub unsafe extern "C" fn abuse_input_button_ctor_pressed(this: *mut button, x: i32, y: i32, id: i32, depressed: *mut image, pressed: *mut image, active: *mut image, next: *mut ifield) {
    (*this).base.vptr = BUTTON_VT.vptr();
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).text = null_mut();
    (*this).act_id = -1;
    (*this).visual = depressed;
    (*this).up = 1;
    (*this).base.next = next;
    (*this).act = 0;
    (*this).pressed = pressed;
    (*this).act_pict = active;
}

// input.c:367 button::draw
pub unsafe extern "C" fn abuse_input_button_draw(this: *mut button, active: i32, screen: *mut image, wm: *mut window_manager) {
    let color = if active != 0 { (*wm).hi } else { (*wm).med };
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    abuse_input_v_area(as_ifield_button(this), &mut x1, &mut y1, &mut x2, &mut y2, wm);
    if active != (*this).act && (*this).act_id != -1 && active != 0 {
        abuse_input_push_event(wm, (*this).act_id, null_mut());
    }
    let x = (*this).base.x;
    let y = (*this).base.y;
    if !(*this).pressed.is_null() {
        if (*this).up != 0 {
            if active == 0 {
                image_put_image((*this).visual, screen, s16(x), s16(y), 0);
            } else {
                image_put_image((*this).pressed, screen, s16(x), s16(y), 0);
            }
        } else {
            image_put_image((*this).act_pict, screen, s16(x), s16(y), 0);
        }
    } else {
        image_rectangle(screen, s16(x1.wrapping_add(2)), s16(y1.wrapping_add(2)), s16(x2.wrapping_sub(2)), s16(y2.wrapping_sub(2)), u8c(color));
        (*this).act = active;
    }
}

// input.c:391 button::draw_first
pub unsafe extern "C" fn abuse_input_button_draw_first(this: *mut button, screen: *mut image, wm: *mut window_manager) {
    if !(*this).pressed.is_null() {
        abuse_input_v_draw(as_ifield_button(this), 0, screen, wm);
        return;
    }
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    abuse_input_v_area(as_ifield_button(this), &mut x1, &mut y1, &mut x2, &mut y2, wm);
    let x = (*this).base.x;
    let y = (*this).base.y;
    let font = (*wm).fnt;
    if (*this).up != 0 {
        image_rectangle(screen, s16(x1), s16(y1), s16(x2), s16(y2), u8c((*wm).bk));
        image_wiget_bar(screen, s16(x1.wrapping_add(1)), s16(y1.wrapping_add(1)), s16(x2.wrapping_sub(1)), s16(y2.wrapping_sub(1)),
                        u8c((*wm).hi), u8c((*wm).med), u8c((*wm).low));
        if !(*this).text.is_null() {
            font_put_string(font, screen, x.wrapping_add(4), y.wrapping_add(5), (*this).text, (*wm).bk);
            font_put_string(font, screen, x.wrapping_add(3), y.wrapping_add(4), (*this).text, -1);
        } else {
            image_put_image((*this).visual, screen, s16(x.wrapping_add(3)), s16(y.wrapping_add(3)), 1);
        }
    } else {
        image_line(screen, s16(x1), s16(y1), s16(x2), s16(y1), u8c((*wm).low));
        image_line(screen, s16(x1), s16(y1), s16(x1), s16(y2), u8c((*wm).low));
        image_line(screen, s16(x2), s16(y1.wrapping_add(1)), s16(x2), s16(y2), u8c((*wm).hi));
        image_line(screen, s16(x1.wrapping_add(1)), s16(y2), s16(x2), s16(y2), u8c((*wm).hi));
        image_bar(screen, s16(x1.wrapping_add(1)), s16(y1.wrapping_add(1)), s16(x2.wrapping_sub(1)), s16(y2.wrapping_sub(1)), u8c((*wm).med));
        if !(*this).visual.is_null() {
            image_put_image((*this).visual, screen, s16(x1.wrapping_add(3)), s16(y1.wrapping_add(3)), 1);
        } else {
            font_put_string(font, screen, x.wrapping_add(4), y.wrapping_add(5), (*this).text, (*wm).bk);
            font_put_string(font, screen, x.wrapping_add(3), y.wrapping_add(4), (*this).text, -1);
        }
    }
}

// input.c:353 button::handle_event
pub unsafe extern "C" fn abuse_input_button_handle_event(this: *mut button, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    let _ = im;
    if ((*ev).ty == EV_KEY && (*ev).key == 13) || ((*ev).ty == EV_MOUSE_BUTTON && (*ev).mouse_button != 0) {
        let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
        abuse_input_v_area(as_ifield_button(this), &mut x1, &mut y1, &mut x2, &mut y2, wm);
        (*this).up = ((*this).up == 0) as i32;
        abuse_input_v_draw_first(as_ifield_button(this), screen, wm);
        abuse_input_v_draw(as_ifield_button(this), (*this).act, screen, wm);
        abuse_input_push_event(wm, (*this).base.id, this as *mut c_void);
    }
}

// ---- button_box ----------------------------------------------------------------------------------------

// input.c:5 (button_box::remap is input.c:19)
pub unsafe extern "C" fn abuse_input_button_box_remap(this: *mut button_box, f: *mut filter) {
    let mut b = (*this).buttons;
    while !b.is_null() {
        abuse_input_v_remap(as_ifield_button(b), f);
        b = next_button(b);
    }
}

// input.c:25 button_box::find (virtual, from ifield)
pub unsafe extern "C" fn abuse_input_button_box_find(this: *mut button_box, search_id: i32) -> *mut ifield {
    if search_id == (*this).base.id {
        return this as *mut ifield;
    }
    let mut i = (*this).buttons as *mut ifield;
    while !i.is_null() {
        if search_id == (*i).id {
            return i;
        }
        i = (*i).next;
    }
    null_mut()
}

// input.c:33 button_box::button_box
#[export_name = "_ZN10button_boxC2EiiiiP6buttonP6ifield"]
pub unsafe extern "C" fn abuse_input_button_box_ctor(this: *mut button_box, x: i32, y: i32, id: i32, maxdown: i32, buttons: *mut button, next: *mut ifield) {
    (*this).base.vptr = BUTTON_BOX_VT.vptr();
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).base.next = next;
    (*this).buttons = buttons;
    (*this).maxdown = maxdown;
    if !buttons.is_null() && maxdown != 0 {
        button_push(buttons); // the first button is automatically selected!
    }
}

// input.c:41 button_box::~button_box
pub unsafe extern "C" fn abuse_input_button_box_dtor(this: *mut button_box) {
    while !(*this).buttons.is_null() {
        let b = (*this).buttons;
        (*this).buttons = next_button(b);
        abuse_input_delete_button(b);
    }
}

// input.c:51 button_box::area
pub unsafe extern "C" fn abuse_input_button_box_area(this: *mut button_box, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    let mut b = (*this).buttons;
    if b.is_null() {
        return;
    }
    abuse_input_v_area(as_ifield_button(b), x1, y1, x2, y2, wm);
    let (mut xp1, mut yp1, mut xp2, mut yp2) = (0i32, 0i32, 0i32, 0i32);
    b = next_button(b);
    while !b.is_null() {
        abuse_input_v_area(as_ifield_button(b), &mut xp1, &mut yp1, &mut xp2, &mut yp2, wm);
        if xp1 < *x1 {
            *x1 = xp1;
        }
        if xp2 > *x2 {
            *x2 = xp2;
        }
        if yp1 < *y1 {
            *y1 = yp1;
        }
        if yp2 > *y2 {
            *y2 = yp2;
        }
        b = next_button(b);
    }
}

// input.c:70 button_box::draw_first
pub unsafe extern "C" fn abuse_input_button_box_draw_first(this: *mut button_box, screen: *mut image, wm: *mut window_manager) {
    let mut b = (*this).buttons;
    while !b.is_null() {
        abuse_input_v_draw_first(as_ifield_button(b), screen, wm);
        b = next_button(b);
    }
}

// input.c:76 button_box::draw (empty)
pub unsafe extern "C" fn abuse_input_button_box_draw(this: *mut button_box, active: i32, screen: *mut image, wm: *mut window_manager) {
}

// input.c:81 button_box::read
pub unsafe extern "C" fn abuse_input_button_box_read(this: *mut button_box) -> *mut c_char {
    let mut b = (*this).buttons;
    while !b.is_null() {
        if is_up_zero(b) {
            return b as *mut c_char;
        }
        b = next_button(b);
    }
    null_mut()
}

// input.c:91 button_box::handle_event
pub unsafe extern "C" fn abuse_input_button_box_handle_event(this: *mut button_box, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    if (*ev).ty != EV_MOUSE_BUTTON {
        return;
    }
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    let mut found = 0;
    let mut b = (*this).buttons;
    while found == 0 && !b.is_null() {
        abuse_input_v_area(as_ifield_button(b), &mut x1, &mut y1, &mut x2, &mut y2, wm);
        if (*ev).mouse_move_x >= x1 && (*ev).mouse_move_x <= x2 && (*ev).mouse_move_y >= y1 && (*ev).mouse_move_y <= y2 {
            abuse_input_v_handle_event(as_ifield_button(b), ev, screen, wm, im);

            let mut total = 0i32;
            let mut b2 = (*this).buttons;
            while !b2.is_null() {
                if is_up_zero(b2) {
                    total += 1;
                }
                b2 = next_button(b2);
            }

            if is_up_zero(b) {
                // did the user press or release the button
                if total > (*this).maxdown {
                    b2 = (*this).buttons;
                    while total > (*this).maxdown && !b2.is_null() {
                        if (b != b2 || (*this).maxdown == 0) && is_up_zero(b2) {
                            total -= 1;
                            button_push(b2);
                            abuse_input_v_draw_first(as_ifield_button(b2), screen, wm);
                        }
                        b2 = next_button(b2);
                    }
                }
                abuse_input_v_draw_first(as_ifield_button(b), screen, wm);
            } else if total == 0 && (*this).maxdown != 0 {
                // don't let the user de-press a button if non others are selected.
                button_push(b);
            }

            found = 1; // don't look at anymore buttons
        }
        b = next_button(b);
    }
}

// input.c:139 button_box::add_button (non-virtual)
#[export_name = "_ZN10button_box10add_buttonEP6button"]
pub unsafe extern "C" fn button_box_add_button(this: *mut button_box, b: *mut button) {
    (*b).base.next = (*this).buttons as *mut ifield;
    (*this).buttons = b;
}

// input.c:15 button_box::press_button (empty, non-virtual)
#[export_name = "_ZN10button_box12press_buttonEi"]
pub unsafe extern "C" fn button_box_press_button(this: *mut button_box, id: i32) {}

// input.c:146 button_box::arrange_left_right
#[export_name = "_ZN10button_box18arrange_left_rightEP14window_manager"]
pub unsafe extern "C" fn button_box_arrange_left_right(this: *mut button_box, wm: *mut window_manager) {
    let mut b = (*this).buttons;
    let mut x_on = (*this).base.x;
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    while !b.is_null() {
        abuse_input_v_area(as_ifield_button(b), &mut x1, &mut y1, &mut x2, &mut y2, wm);
        (*b).base.x = x_on;
        (*b).base.y = (*this).base.y;
        x_on = x_on.wrapping_add(x2.wrapping_sub(x1).wrapping_add(1)).wrapping_add(1);
        b = next_button(b);
    }
}

// input.c:159 button_box::arrange_up_down
#[export_name = "_ZN10button_box15arrange_up_downEP14window_manager"]
pub unsafe extern "C" fn button_box_arrange_up_down(this: *mut button_box, wm: *mut window_manager) {
    let mut b = (*this).buttons;
    let mut y_on = (*this).base.y;
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    while !b.is_null() {
        abuse_input_v_area(as_ifield_button(b), &mut x1, &mut y1, &mut x2, &mut y2, wm);
        (*b).base.y = y_on;
        (*b).base.x = (*this).base.x;
        y_on = y_on.wrapping_add(y2.wrapping_sub(y1).wrapping_add(1)).wrapping_add(1);
        b = next_button(b);
    }
}

// ---- text_field ----------------------------------------------------------------------------------------

// text_field::xstart / xend / yend (inline in input.hpp); C++ unsigned products wrap like these
#[inline]
unsafe fn xstart(this: *mut text_field, wm: *mut window_manager) -> i32 {
    ((*this).base.x as u32)
        .wrapping_add((font_width(wm) as u32).wrapping_mul((strlen((*this).prompt) as u32).wrapping_add(1)))
        .wrapping_add(3) as i32
}
#[inline]
unsafe fn xend(this: *mut text_field, wm: *mut window_manager) -> i32 {
    ((*this).base.x as u32)
        .wrapping_add((font_width(wm) as u32).wrapping_mul(
            (strlen((*this).prompt) as u32).wrapping_add(1).wrapping_add(strlen((*this).format) as u32)))
        .wrapping_add(7) as i32
}
#[inline]
unsafe fn yend(this: *mut text_field, wm: *mut window_manager) -> i32 {
    (*this).base.y.wrapping_add(font_height(wm)).wrapping_add(5)
}
// text_field::last_spot (inline)
#[inline]
unsafe fn last_spot(this: *mut text_field) -> i32 {
    let mut x = strlen((*this).data) as i32;
    while x != 0 && *(*this).data.offset((x - 1) as isize) == b' ' as c_char {
        x -= 1;
    }
    x
}
// text_field::draw_text (inline)
#[inline]
unsafe fn draw_text(this: *mut text_field, screen: *mut image, wm: *mut window_manager) {
    image_bar(screen, s16(xstart(this, wm).wrapping_add(1)), s16((*this).base.y.wrapping_add(1)),
              s16(xend(this, wm).wrapping_sub(1)), s16(yend(this, wm).wrapping_sub(1)), u8c((*wm).low));
    font_put_string((*wm).fnt, screen, xstart(this, wm).wrapping_add(1), (*this).base.y.wrapping_add(3), (*this).data, -1);
}

// input.c:231 text_field::draw_cur (non-virtual)
#[export_name = "_ZN10text_field8draw_curEiP5imageP14window_manager"]
pub unsafe extern "C" fn text_field_draw_cur(this: *mut text_field, color: i32, screen: *mut image, wm: *mut window_manager) {
    let fw = font_width(wm);
    let cur = (*this).cur;
    let xs = xstart(this, wm);
    let ye = yend(this, wm);
    image_bar(screen,
              s16(xs.wrapping_add(cur.wrapping_mul(fw)).wrapping_add(1)),
              s16(ye.wrapping_sub(2)),
              s16(xs.wrapping_add(cur.wrapping_add(1).wrapping_mul(fw))),
              s16(ye.wrapping_sub(1)),
              u8c(color));
}

// input.c:228 text_field::change_data (non-virtual). C++ bug kept: the realloc is to strlen(new_data) with no room
// for the NUL, so the strcpy below writes one byte past the block when the text is longer than the format.
#[export_name = "_ZN10text_field11change_dataEPciiP5imageP14window_manager"]
pub unsafe extern "C" fn text_field_change_data(this: *mut text_field, new_data: *mut c_char, new_cursor: i32, active: i32, screen: *mut image, wm: *mut window_manager) {
    if strlen((*this).format) < strlen(new_data) {
        (*this).data = jrealloc((*this).data as *mut c_void, strlen(new_data) as i32, b"text field input\0".as_ptr() as *const c_char) as *mut c_char;
    }
    strcpy((*this).data, new_data);
    if new_cursor != -1 {
        (*this).cur = new_cursor;
    }
    abuse_input_v_draw_first(this as *mut ifield, screen, wm);
    abuse_input_v_draw(this as *mut ifield, active, screen, wm);
}

// input.c:241 text_field::read
pub unsafe extern "C" fn abuse_input_text_field_read(this: *mut text_field) -> *mut c_char {
    let d = (*this).data;
    while *d != 0 {
        let n = strlen(d);
        if *d.add(n - 1) != b' ' as c_char {
            break;
        }
        *d.add(n - 1) = 0;
    }
    d
}

// input.c:251 text_field::handle_event
pub unsafe extern "C" fn abuse_input_text_field_handle_event(this: *mut text_field, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    let _ = im;
    if (*ev).ty != EV_KEY {
        return;
    }
    let bright = (*wm).hi;
    let dark = (*wm).low;
    let fl = strlen((*this).format); // strlen(format) is size_t
    let fl1 = fl.wrapping_sub(1); // strlen(format)-1, unsigned
    let data = (*this).data;
    match (*ev).key {
        JK_LEFT => {
            if (*this).cur != 0 {
                text_field_draw_cur(this, dark, screen, wm);
                (*this).cur -= 1;
                text_field_draw_cur(this, bright, screen, wm);
            }
        }
        JK_RIGHT => {
            if ((*this).cur as usize) < fl1 {
                text_field_draw_cur(this, dark, screen, wm);
                (*this).cur += 1;
                text_field_draw_cur(this, bright, screen, wm);
            }
        }
        JK_END => {
            if (*this).cur != last_spot(this) {
                text_field_draw_cur(this, dark, screen, wm);
                (*this).cur = last_spot(this);
                if ((*this).cur as usize) == fl1 {
                    (*this).cur -= 1;
                }
                text_field_draw_cur(this, bright, screen, wm);
            }
        }
        JK_HOME => {
            if (*this).cur != 0 {
                text_field_draw_cur(this, dark, screen, wm);
                (*this).cur = 0;
                text_field_draw_cur(this, bright, screen, wm);
            }
        }
        JK_BACKSPACE => {
            if (*this).cur != 0 {
                text_field_draw_cur(this, dark, screen, wm);
                (*this).cur -= 1;
                let mut xx = (*this).cur;
                while (xx as usize) < fl1 {
                    *data.offset(xx as isize) = *data.offset((xx + 1) as isize);
                    xx += 1;
                }
                *data.add(fl1) = b' ' as c_char; // data[strlen(format)-1]=' '
                draw_text(this, screen, wm);
                text_field_draw_cur(this, bright, screen, wm);
                abuse_input_push_event(wm, (*this).base.id, this as *mut c_void);
            }
        }
        key => {
            if key >= b' ' as i32 && key <= b'~' as i32 {
                text_field_draw_cur(this, dark, screen, wm);
                let mut xx = fl1 as i32; // xx=strlen(format)-1 (converted to int)
                while xx > (*this).cur && xx > 0 {
                    *data.offset(xx as isize) = *data.offset((xx - 1) as isize);
                    xx -= 1;
                }
                *data.offset((*this).cur as isize) = key as c_char;
                if ((*this).cur as usize) < fl1 {
                    (*this).cur += 1;
                }
                *data.add(fl) = 0; // data[strlen(format)]=0
                draw_text(this, screen, wm);
                text_field_draw_cur(this, bright, screen, wm);
                abuse_input_push_event(wm, (*this).base.id, this as *mut c_void);
            }
        }
    }
}

// input.c:299 text_field::draw
pub unsafe extern "C" fn abuse_input_text_field_draw(this: *mut text_field, active: i32, screen: *mut image, wm: *mut window_manager) {
    if active != 0 {
        image_rectangle(screen, s16(xstart(this, wm)), s16((*this).base.y), s16(xend(this, wm)), s16(yend(this, wm)), u8c((*wm).hi));
        text_field_draw_cur(this, (*wm).hi, screen, wm);
    } else {
        image_rectangle(screen, s16(xstart(this, wm)), s16((*this).base.y), s16(xend(this, wm)), s16(yend(this, wm)), u8c((*wm).low));
        text_field_draw_cur(this, (*wm).low, screen, wm);
    }
}

// input.c:313 text_field::area
pub unsafe extern "C" fn abuse_input_text_field_area(this: *mut text_field, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    *x1 = (*this).base.x;
    *y1 = (*this).base.y;
    *x2 = xend(this, wm);
    *y2 = yend(this, wm);
}

// input.c:320 text_field::text_field(X,Y,ID,Prompt,Format,char *Data,Next)
#[export_name = "_ZN10text_fieldC2EiiiPcS0_S0_P6ifield"]
pub unsafe extern "C" fn abuse_input_text_field_ctor_text(this: *mut text_field, x: i32, y: i32, id: i32, prompt: *const c_char, format: *const c_char, data: *const c_char, next: *mut ifield) {
    (*this).base.vptr = TEXT_FIELD_VT.vptr();
    let slen = (if strlen(format) > strlen(data) { strlen(format) } else { strlen(data) }) as i32;
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).prompt = strcpy(jmalloc((strlen(prompt) as i32).wrapping_add(1), b"text_field::prompt\0".as_ptr() as *const c_char) as *mut c_char, prompt);
    (*this).format = strcpy(jmalloc(slen.wrapping_add(1), b"text_field::format\0".as_ptr() as *const c_char) as *mut c_char, format);
    (*this).data = strcpy(jmalloc(slen.wrapping_add(1), b"text_field::data\0".as_ptr() as *const c_char) as *mut c_char, data);
    (*this).cur = strlen((*this).data) as i32;
    while (*this).cur != 0 && *(*this).data.offset(((*this).cur - 1) as isize) == b' ' as c_char {
        (*this).cur -= 1;
    }
    (*this).base.next = next;
}

// input.c:334 text_field::text_field(X,Y,ID,Prompt,Format,double Data,Next)
#[export_name = "_ZN10text_fieldC2EiiiPcS0_dP6ifield"]
pub unsafe extern "C" fn abuse_input_text_field_ctor_num(this: *mut text_field, x: i32, y: i32, id: i32, prompt: *const c_char, format: *const c_char, value: f64, next: *mut ifield) {
    (*this).base.vptr = TEXT_FIELD_VT.vptr();
    let mut num = [0 as c_char; 20];
    sprintf(num.as_mut_ptr(), b"%lg\0".as_ptr() as *const c_char, value);
    let slen = (if strlen(format) > strlen(num.as_ptr()) { strlen(format) } else { strlen(num.as_ptr()) }) as i32;
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).prompt = strcpy(jmalloc((strlen(prompt) as i32).wrapping_add(1), b"text_field::prompt\0".as_ptr() as *const c_char) as *mut c_char, prompt);
    (*this).format = strcpy(jmalloc(slen.wrapping_add(1), b"text_field::format\0".as_ptr() as *const c_char) as *mut c_char, format);
    (*this).data = strcpy(jmalloc(slen.wrapping_add(1), b"text_field::data\0".as_ptr() as *const c_char) as *mut c_char, num.as_ptr());
    (*this).cur = strlen(num.as_ptr()) as i32;
    while (*this).cur != 0 && *(*this).data.offset(((*this).cur - 1) as isize) == b' ' as c_char {
        (*this).cur -= 1;
    }
    (*this).base.next = next;
}

// input.c:426 text_field::draw_first
pub unsafe extern "C" fn abuse_input_text_field_draw_first(this: *mut text_field, screen: *mut image, wm: *mut window_manager) {
    font_put_string((*wm).fnt, screen, (*this).base.x, (*this).base.y.wrapping_add(3), (*this).prompt, -1);
    image_bar(screen, s16(xstart(this, wm)), s16((*this).base.y), s16(xend(this, wm)), s16(yend(this, wm)), u8c((*wm).low));
    font_put_string((*wm).fnt, screen, xstart(this, wm).wrapping_add(1), (*this).base.y.wrapping_add(3), (*this).data, -1);
}

// ---- info_field ----------------------------------------------------------------------------------------

// input.c:449 info_field::info_field
#[export_name = "_ZN10info_fieldC2EiiiPcP6ifield"]
pub unsafe extern "C" fn abuse_input_info_field_ctor(this: *mut info_field, x: i32, y: i32, id: i32, info: *const c_char, next: *mut ifield) {
    (*this).base.vptr = INFO_FIELD_VT.vptr();
    (*this).base.x = x;
    (*this).base.y = y;
    (*this).base.id = id;
    (*this).base.next = next;
    (*this).text = strcpy(jmalloc((strlen(info) as i32).wrapping_add(1), b"info_field\0".as_ptr() as *const c_char) as *mut c_char, info);
    (*this).w = -1;
}

// input.c:457 info_field::area
pub unsafe extern "C" fn abuse_input_info_field_area(this: *mut info_field, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    if (*this).w == -1 {
        // if we haven't calculated this yet
        let fw = font_width(wm);
        let fh = font_height(wm);
        let mut maxw = 0i32;
        let mut info = (*this).text;
        (*this).w = fw;
        (*this).h = fh.wrapping_add(1);
        while *info != 0 {
            if (*this).w > maxw {
                maxw = (*this).w;
            }
            if *info == b'\n' as c_char {
                (*this).h = (*this).h.wrapping_add(fh.wrapping_add(1));
                (*this).w = 1;
            } else {
                (*this).w = (*this).w.wrapping_add(fw);
            }
            info = info.add(1);
        }
        (*this).w = maxw;
    }
    *x1 = (*this).base.x;
    *y1 = (*this).base.y;
    *x2 = (*this).base.x.wrapping_add((*this).w);
    *y2 = (*this).base.y.wrapping_add((*this).h);
}

// input.c:481 info_field::put_para (private, non-virtual)
#[export_name = "_ZN10info_field8put_paraEP5imagePciiiiP6JCFonti"]
pub unsafe extern "C" fn info_field_put_para(this: *mut info_field, screen: *mut image, st: *mut c_char, dx0: i32, dy0: i32, xspace: i32, yspace: i32, font: *mut JCFont, color: i32) {
    let mut dx = dx0;
    let mut dy = dy0;
    let ox = dx;
    let mut st = st;
    while *st != 0 {
        if *st == b'\n' as c_char {
            dx = ox;
            dy = dy.wrapping_add(yspace);
        } else {
            font_put_char(font, screen, dx, dy, *st, color);
            dx = dx.wrapping_add(xspace);
        }
        st = st.add(1);
    }
}

// input.c:501 info_field::draw_first
pub unsafe extern "C" fn abuse_input_info_field_draw_first(this: *mut info_field, screen: *mut image, wm: *mut window_manager) {
    let fw = font_width(wm);
    let fh = font_height(wm);
    let font = (*wm).fnt;
    let x = (*this).base.x;
    let y = (*this).base.y;
    info_field_put_para(this, screen, (*this).text, x.wrapping_add(1), y.wrapping_add(1), fw, fh, font, (*wm).bk);
    info_field_put_para(this, screen, (*this).text, x, y, fw, fh, font, (*wm).hi);
}

// ---- vtables (PLAN 4.5b F5a). ifield's virtual slots in declaration order (jwindow.hpp:57-66), then ~ifield's
// D1 and D0. Each derived class's vtable is a Rust static; the vptr is the address point (table + 8).
// The slots the header defines inline (ifield::selectable/remap/find/unlink and the derived inline
// bodies) are Rust functions here. No typeinfo (-fno-rtti).
#[repr(C)]
pub struct IfieldVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub area: unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, *mut window_manager),
    pub draw_first: unsafe extern "C" fn(*mut c_void, *mut image, *mut window_manager),
    pub draw: unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut window_manager),
    pub handle_event: unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut window_manager, *mut c_void),
    pub selectable: unsafe extern "C" fn(*mut c_void) -> i32,
    pub remap: unsafe extern "C" fn(*mut c_void, *mut filter),
    pub read: unsafe extern "C" fn(*mut c_void) -> *mut c_char,
    pub find: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void,
    pub unlink: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void,
    pub d1: unsafe extern "C" fn(*mut c_void),
    pub d0: unsafe extern "C" fn(*mut c_void),
}
unsafe impl Sync for IfieldVt {}
impl IfieldVt {
    pub fn vptr(&'static self) -> *const c_void {
        (self as *const IfieldVt as *const u8).wrapping_add(8) as *const c_void
    }
}

extern "C" {
    #[link_name = "_ZdlPv"]
    fn op_delete_ifield(p: *mut c_void);
}

// ifield defaults (jwindow.hpp:61-65)
pub(crate) unsafe extern "C" fn ifield_selectable_default(_this: *mut c_void) -> i32 { 1 }
pub(crate) unsafe extern "C" fn ifield_remap_default(_this: *mut c_void, _f: *mut filter) {}
pub(crate) unsafe extern "C" fn ifield_find_default(this: *mut c_void, search_id: i32) -> *mut c_void {
    if (*(this as *mut ifield)).id == search_id { this } else { null_mut() }
}
pub(crate) unsafe extern "C" fn ifield_unlink_default(_this: *mut c_void, _id: i32) -> *mut c_void { null_mut() }
pub(crate) unsafe extern "C" fn ifield_dtor_body(this: *mut c_void) {
    crate::ports::jwindow::abuse_jwindow_ifield_dtor(this as *mut ifield);
}

// button (input.hpp:7-29). ~button: if (text) jfree(text); then ifield's dtor.
unsafe extern "C" fn button_area(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    abuse_input_button_area(this as *mut button, x1, y1, x2, y2, wm)
}
unsafe extern "C" fn button_draw_first_slot(this: *mut c_void, screen: *mut image, wm: *mut window_manager) {
    abuse_input_button_draw_first(this as *mut button, screen, wm)
}
unsafe extern "C" fn button_draw_slot(this: *mut c_void, active: i32, screen: *mut image, wm: *mut window_manager) {
    abuse_input_button_draw(this as *mut button, active, screen, wm)
}
unsafe extern "C" fn button_handle_event_slot(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    abuse_input_button_handle_event(this as *mut button, ev, screen, wm, im)
}
unsafe extern "C" fn button_remap_slot(this: *mut c_void, f: *mut filter) {
    abuse_input_button_remap(this as *mut button, f)
}
unsafe extern "C" fn button_read_slot(this: *mut c_void) -> *mut c_char {
    &raw mut (*(this as *mut button)).up as *mut c_char
}
unsafe extern "C" fn button_d1(this: *mut c_void) {
    let b = this as *mut button;
    if !(*b).text.is_null() {
        jfree((*b).text as *mut c_void);
    }
    ifield_dtor_body(this);
}
unsafe extern "C" fn button_d0(this: *mut c_void) {
    button_d1(this);
    op_delete_ifield(this);
}
#[export_name = "_ZTV6button"]
pub static BUTTON_VT: IfieldVt = IfieldVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: button_area,
    draw_first: button_draw_first_slot,
    draw: button_draw_slot,
    handle_event: button_handle_event_slot,
    selectable: ifield_selectable_default,
    remap: button_remap_slot,
    read: button_read_slot,
    find: ifield_find_default,
    unlink: ifield_unlink_default,
    d1: button_d1,
    d0: button_d0,
};

// button_box (input.hpp:31-49). ~button_box is out of line: abuse_input_button_box_dtor, then ifield's dtor.
unsafe extern "C" fn button_box_area(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    abuse_input_button_box_area(this as *mut button_box, x1, y1, x2, y2, wm)
}
unsafe extern "C" fn button_box_draw_first_slot(this: *mut c_void, screen: *mut image, wm: *mut window_manager) {
    abuse_input_button_box_draw_first(this as *mut button_box, screen, wm)
}
unsafe extern "C" fn button_box_draw_slot(this: *mut c_void, active: i32, screen: *mut image, wm: *mut window_manager) {
    abuse_input_button_box_draw(this as *mut button_box, active, screen, wm)
}
unsafe extern "C" fn button_box_handle_event_slot(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    abuse_input_button_box_handle_event(this as *mut button_box, ev, screen, wm, im)
}
unsafe extern "C" fn button_box_remap_slot(this: *mut c_void, f: *mut filter) {
    abuse_input_button_box_remap(this as *mut button_box, f)
}
unsafe extern "C" fn button_box_read_slot(this: *mut c_void) -> *mut c_char {
    abuse_input_button_box_read(this as *mut button_box)
}
unsafe extern "C" fn button_box_find_slot(this: *mut c_void, search_id: i32) -> *mut c_void {
    abuse_input_button_box_find(this as *mut button_box, search_id) as *mut c_void
}
unsafe extern "C" fn button_box_d1(this: *mut c_void) {
    abuse_input_button_box_dtor(this as *mut button_box);
    ifield_dtor_body(this);
}
unsafe extern "C" fn button_box_d0(this: *mut c_void) {
    button_box_d1(this);
    op_delete_ifield(this);
}
#[export_name = "_ZTV10button_box"]
pub static BUTTON_BOX_VT: IfieldVt = IfieldVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: button_box_area,
    draw_first: button_box_draw_first_slot,
    draw: button_box_draw_slot,
    handle_event: button_box_handle_event_slot,
    selectable: ifield_selectable_default,
    remap: button_box_remap_slot,
    read: button_box_read_slot,
    find: button_box_find_slot,
    unlink: ifield_unlink_default,
    d1: button_box_d1,
    d0: button_box_d0,
};

// text_field (input.hpp:51-81). ~text_field inline: jfree prompt, format, data; then ifield's dtor.
unsafe extern "C" fn text_field_area(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    abuse_input_text_field_area(this as *mut text_field, x1, y1, x2, y2, wm)
}
unsafe extern "C" fn text_field_draw_first_slot(this: *mut c_void, screen: *mut image, wm: *mut window_manager) {
    abuse_input_text_field_draw_first(this as *mut text_field, screen, wm)
}
unsafe extern "C" fn text_field_draw_slot(this: *mut c_void, active: i32, screen: *mut image, wm: *mut window_manager) {
    abuse_input_text_field_draw(this as *mut text_field, active, screen, wm)
}
unsafe extern "C" fn text_field_handle_event_slot(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    abuse_input_text_field_handle_event(this as *mut text_field, ev, screen, wm, im)
}
unsafe extern "C" fn text_field_read_slot(this: *mut c_void) -> *mut c_char {
    abuse_input_text_field_read(this as *mut text_field)
}
unsafe extern "C" fn text_field_d1(this: *mut c_void) {
    let t = this as *mut text_field;
    jfree((*t).prompt as *mut c_void);
    jfree((*t).format as *mut c_void);
    jfree((*t).data as *mut c_void);
    ifield_dtor_body(this);
}
unsafe extern "C" fn text_field_d0(this: *mut c_void) {
    text_field_d1(this);
    op_delete_ifield(this);
}
#[export_name = "_ZTV10text_field"]
pub static TEXT_FIELD_VT: IfieldVt = IfieldVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: text_field_area,
    draw_first: text_field_draw_first_slot,
    draw: text_field_draw_slot,
    handle_event: text_field_handle_event_slot,
    selectable: ifield_selectable_default,
    remap: ifield_remap_default,
    read: text_field_read_slot,
    find: ifield_find_default,
    unlink: ifield_unlink_default,
    d1: text_field_d1,
    d0: text_field_d0,
};

// info_field (input.hpp:83-98). draw, handle_event, read and selectable are inline in the header.
unsafe extern "C" fn info_field_area(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    abuse_input_info_field_area(this as *mut info_field, x1, y1, x2, y2, wm)
}
unsafe extern "C" fn info_field_draw_first_slot(this: *mut c_void, screen: *mut image, wm: *mut window_manager) {
    abuse_input_info_field_draw_first(this as *mut info_field, screen, wm)
}
unsafe extern "C" fn info_field_draw_slot(_this: *mut c_void, _active: i32, _screen: *mut image, _wm: *mut window_manager) {}
unsafe extern "C" fn info_field_handle_event_slot(_this: *mut c_void, _ev: *mut event, _screen: *mut image, _wm: *mut window_manager, _im: *mut c_void) {}
unsafe extern "C" fn info_field_selectable_slot(_this: *mut c_void) -> i32 { 0 }
unsafe extern "C" fn info_field_read_slot(this: *mut c_void) -> *mut c_char {
    (*(this as *mut info_field)).text
}
unsafe extern "C" fn info_field_d1(this: *mut c_void) {
    jfree((*(this as *mut info_field)).text as *mut c_void);
    ifield_dtor_body(this);
}
unsafe extern "C" fn info_field_d0(this: *mut c_void) {
    info_field_d1(this);
    op_delete_ifield(this);
}
#[export_name = "_ZTV10info_field"]
pub static INFO_FIELD_VT: IfieldVt = IfieldVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: info_field_area,
    draw_first: info_field_draw_first_slot,
    draw: info_field_draw_slot,
    handle_event: info_field_handle_event_slot,
    selectable: info_field_selectable_slot,
    remap: ifield_remap_default,
    read: info_field_read_slot,
    find: ifield_find_default,
    unlink: ifield_unlink_default,
    d1: info_field_d1,
    d0: info_field_d0,
};

// ---- Itanium names of the out-of-line constructors and of button_box's destructor (C1 = C2 here).
#[export_name = "_ZN6buttonC1EiiiPcP6ifield"]
pub unsafe extern "C" fn button_ctor_c1_text(this: *mut button, x: i32, y: i32, id: i32, text: *const c_char, next: *mut ifield) {
    abuse_input_button_ctor_text(this, x, y, id, text, next)
}
#[export_name = "_ZN6buttonC1EiiiP5imageP6ifield"]
pub unsafe extern "C" fn button_ctor_c1_vis(this: *mut button, x: i32, y: i32, id: i32, vis: *mut image, next: *mut ifield) {
    abuse_input_button_ctor_vis(this, x, y, id, vis, next)
}
#[export_name = "_ZN6buttonC1EiiiP5imageS1_S1_P6ifield"]
pub unsafe extern "C" fn button_ctor_c1_pressed(this: *mut button, x: i32, y: i32, id: i32, depressed: *mut image, pressed: *mut image, active: *mut image, next: *mut ifield) {
    abuse_input_button_ctor_pressed(this, x, y, id, depressed, pressed, active, next)
}
#[export_name = "_ZN10button_boxC1EiiiiP6buttonP6ifield"]
pub unsafe extern "C" fn button_box_ctor_c1(this: *mut button_box, x: i32, y: i32, id: i32, maxdown: i32, buttons: *mut button, next: *mut ifield) {
    abuse_input_button_box_ctor(this, x, y, id, maxdown, buttons, next)
}
#[export_name = "_ZN10button_boxD2Ev"]
pub unsafe extern "C" fn button_box_dtor_d2(this: *mut button_box) {
    button_box_d1(this as *mut c_void)
}
#[export_name = "_ZN10button_boxD1Ev"]
pub unsafe extern "C" fn button_box_dtor_d1(this: *mut button_box) {
    button_box_d1(this as *mut c_void)
}
#[export_name = "_ZN10button_boxD0Ev"]
pub unsafe extern "C" fn button_box_dtor_d0(this: *mut button_box) {
    button_box_d0(this as *mut c_void)
}
#[export_name = "_ZN10text_fieldC1EiiiPcS0_S0_P6ifield"]
pub unsafe extern "C" fn text_field_ctor_c1_text(this: *mut text_field, x: i32, y: i32, id: i32, prompt: *const c_char, format: *const c_char, data: *const c_char, next: *mut ifield) {
    abuse_input_text_field_ctor_text(this, x, y, id, prompt, format, data, next)
}
#[export_name = "_ZN10text_fieldC1EiiiPcS0_dP6ifield"]
pub unsafe extern "C" fn text_field_ctor_c1_num(this: *mut text_field, x: i32, y: i32, id: i32, prompt: *const c_char, format: *const c_char, value: f64, next: *mut ifield) {
    abuse_input_text_field_ctor_num(this, x, y, id, prompt, format, value, next)
}
#[export_name = "_ZN10info_fieldC1EiiiPcP6ifield"]
pub unsafe extern "C" fn info_field_ctor_c1(this: *mut info_field, x: i32, y: i32, id: i32, info: *const c_char, next: *mut ifield) {
    abuse_input_info_field_ctor(this, x, y, id, info, next)
}

// ---- ifield virtual calls and the button delete (formerly shim/common/tramp_input.cc). IfieldVt slots: area 0,
// draw_first 1, draw 2, handle_event 3, selectable 4, remap 5, read 6, find 7, unlink 8, D1 9, D0 10.
pub(crate) unsafe fn abuse_input_v_area(f: *mut ifield, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut window_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, *mut window_manager)>(f as *mut c_void, 0)(f as *mut c_void, x1, y1, x2, y2, wm)
}
pub(crate) unsafe fn abuse_input_v_draw_first(f: *mut ifield, screen: *mut image, wm: *mut window_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut window_manager)>(f as *mut c_void, 1)(f as *mut c_void, screen, wm)
}
pub(crate) unsafe fn abuse_input_v_draw(f: *mut ifield, active: i32, screen: *mut image, wm: *mut window_manager) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut window_manager)>(f as *mut c_void, 2)(f as *mut c_void, active, screen, wm)
}
pub(crate) unsafe fn abuse_input_v_handle_event(f: *mut ifield, ev: *mut event, screen: *mut image, wm: *mut window_manager, im: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut window_manager, *mut c_void)>(f as *mut c_void, 3)(f as *mut c_void, ev, screen, wm, im)
}
pub(crate) unsafe fn abuse_input_v_remap(f: *mut ifield, fl: *mut filter) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut filter)>(f as *mut c_void, 5)(f as *mut c_void, fl)
}
pub(crate) unsafe fn abuse_input_v_read(f: *mut ifield) -> *mut c_char {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> *mut c_char>(f as *mut c_void, 6)(f as *mut c_void)
}
/// `delete b` on a button: its deleting destructor (ifield slot 10); null is a no-op.
pub(crate) unsafe fn abuse_input_delete_button(b: *mut button) {
    if !b.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(b as *mut c_void, 10)(b as *mut c_void) }
}
/// wm->push_event(new event(id, data)) (game.rs abuse_game_push_new_event).
pub(crate) unsafe fn abuse_input_push_event(wm: *mut window_manager, id: i32, data: *mut c_void) {
    crate::ports::game::abuse_game_push_new_event(wm, id, data)
}
