//! abuse/src/imlib/scroller.c -- literal port of scroller, spicker and pick_list (imlib/include/scroller.hpp).
//! The three ctors, the vtables and every virtual method are defined in shim/scroller.cc, which forwards to
//! the `abuse_scroller_*`, `abuse_spicker_*` and `abuse_pick_list_*` functions below. Virtual calls made from
//! here go through shim/common/tramp_scroller.cc. Non-virtual members and free functions are exported under
//! their C++ names. Inline C++ members (window_manager colours and font, JCFont sizes, the new event) are
//! one-line accessors in shim/scroller.cc.
//!
//! Notes on C++ behaviour kept as is:
//! - scroll_event, vertical case (plain scroller only; spicker and pick_list override scroll_event): the source
//!   sets `yo` twice and never sets `xo`; scroller.o reads an uninitialised stack slot there (disassembly: the
//!   vert path at 0x2d5 never stores the xo slot that the loop reads). The value is undefined and is not
//!   reproduced: the port uses x+5 (the horizontal value). The selftest compares only the state for that case.
//! - scroller::last_click is never read; the scroller ctor does not set it.
//! - spicker and pick_list read last_sel in handle_inside_event; the ctors do not set it, so callers draw first.
//! - show_icon: buf advances only on rows inside the clip; add_dirty uses y after the row loop (y0+ich).
//!   UNDEFINED AND NOT REPRODUCIBLE: the arrow LAST ROWS. draw_first calls show_icon with ich = bh-4 rows of
//!   icw = bw-4 bytes (horizontal: 9 rows of 10; vertical: 11 rows of 8), but the arrow bitmaps hold 80 bytes
//!   (8 rows of 10, or 10 rows of 8). The rows past 80/icw read the bytes after the bitmap: in the C++ baseline
//!   that is other objects' data (after hs_left_arrow: 6b 04 01 ...), so remap[0x6b] is read from the stack.
//!   The value depends on the link layout and on stack state, so no port can match it. The port reads its own
//!   neighbours there. Consumers must mask those rows (selftest: sc_mask_arrows, rows >= 80/icw of each arrow).
//! - set_x clamps `x>=t` to t-1 even when t==0 (x becomes -1); spicker::reconfigure clamps `sx>t` to t-1.
//! - scroller::handle_left and handle_up stop at sx==1 (not 0).
//! - pick_list stores the key as a C char in key_hist.
//! - no floating point and no call with two side-effecting arguments in this file (no g++ argument-order issue).
use crate::types::filter::filter;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::addr_of_mut;
use crate::types::event::event;
use crate::types::image::{image, image_descriptor};
use crate::types::scroller::{pick_list, scroller, spicker};

const EV_MOUSE_MOVE: i32 = 1;
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;
const JK_ENTER: i32 = 13;
const JK_UP: i32 = 256;
const JK_DOWN: i32 = 257;
const JK_LEFT: i32 = 258;
const JK_RIGHT: i32 = 259;

#[repr(C)]
pub struct pick_list_item {
    pub name: *mut c_char,
    pub number: i32,
}

extern "C" {
    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);

    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN5image8set_clipEssss"]
    fn image_set_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN5image9rectangleEssssh"]
    fn image_rectangle(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9wiget_barEsssshhh"]
    fn image_wiget_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, hi: u8, med: u8, low: u8);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: *mut c_void, screen: *mut image, x: i32, y: i32, st: *const c_char, color: i32);
    #[link_name = "_ZN13input_manager10grab_focusEP6ifield"]
    fn inm_grab_focus(this: *mut c_void, i: *mut c_void);
    #[link_name = "_ZN13input_manager13release_focusEv"]
    fn inm_release_focus(this: *mut c_void);

    // shim/scroller.cc: inline C++ members and the new event

}

// shim/common: the bitmaps of scroller.c (globals, unmangled)
#[no_mangle]
pub static mut hs_left_arrow: [u8; 80] = [
    0, 0, 0, 1, 1, 0, 0, 0, 0, 0,
    0, 0, 1, 1, 0, 0, 0, 0, 0, 0,
    0, 1, 1, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 2,
    0, 1, 1, 2, 2, 2, 2, 2, 2, 2,
    0, 0, 1, 1, 2, 0, 0, 0, 0, 0,
    0, 0, 0, 1, 1, 2, 0, 0, 0, 0
];
#[no_mangle]
pub static mut hs_right_arrow: [u8; 80] = [
    0, 0, 0, 0, 0, 1, 1, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 1, 1, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 1, 1, 0,
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    2, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    2, 2, 2, 2, 2, 2, 2, 1, 1, 0,
    0, 0, 0, 0, 0, 2, 1, 1, 0, 0,
    0, 0, 0, 0, 2, 1, 1, 0, 0, 0
];
#[no_mangle]
pub static mut vs_up_arrow: [u8; 80] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 1, 1, 2, 0, 0, 0, 0, 1, 1,
    1, 1, 2, 0, 0, 1, 2, 1, 1, 2,
    1, 2, 0, 0, 0, 1, 1, 2, 0, 0,
    0, 0, 0, 1, 1, 2, 0, 0, 0, 0,
    0, 1, 1, 2, 0, 0, 0, 0, 0, 1,
    1, 2, 0, 0, 0, 0, 0, 1, 1, 2,
    0, 0, 0, 0, 0, 0, 2, 2, 0, 0
];
#[no_mangle]
pub static mut vs_down_arrow: [u8; 80] = [
    0, 0, 0, 0, 2, 2, 0, 0, 0, 0,
    0, 1, 1, 2, 0, 0, 0, 0, 0, 1,
    1, 2, 0, 0, 0, 0, 0, 1, 1, 2,
    0, 0, 0, 0, 0, 1, 1, 2, 0, 0,
    0, 0, 0, 1, 1, 2, 0, 0, 0, 1,
    2, 1, 1, 2, 1, 2, 0, 0, 1, 1,
    1, 1, 2, 0, 0, 0, 0, 1, 1, 2,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0
];

// ---- scroller.c: helpers (inline in scroller.hpp) ----
#[inline]
unsafe fn bh(this: *mut scroller) -> i32 {
    if (*this).vert != 0 { 15 } else { 13 }
}

#[inline]
unsafe fn bw(this: *mut scroller) -> i32 {
    if (*this).vert != 0 { 12 } else { 14 }
}

#[inline]
unsafe fn b1x(this: *mut scroller) -> i32 {
    if (*this).vert != 0 { (*this).x + (*this).l } else { (*this).x }
}

#[inline]
unsafe fn b1y(this: *mut scroller) -> i32 {
    if (*this).vert != 0 { (*this).y } else { (*this).y + (*this).h }
}

#[inline]
unsafe fn b2x(this: *mut scroller) -> i32 {
    if (*this).vert != 0 { (*this).x + (*this).l } else { (*this).x + (*this).l - bw(this) }
}

#[inline]
unsafe fn b2y(this: *mut scroller) -> i32 {
    if (*this).vert != 0 { (*this).y + (*this).h - bh(this) } else { (*this).y + (*this).h }
}

#[inline]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

#[inline]
unsafe fn vis(this: *mut spicker) -> i32 {
    if (*this).vert != 0 { (*this).r } else { (*this).c }
}

// image.hpp (inline): image::add_dirty(x1,y1,x2,y2) { if (special) special->add_dirty(x1,y1,x2,y2); }
#[inline]
unsafe fn image_add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*im).special.is_null() {
        image_descriptor_add_dirty((*im).special, x1, y1, x2, y2);
    }
}

// scroller.c:17 show_icon(image *screen, window_manager *wm, int x, int y, int icw, int ich, unsigned char *buf)
#[export_name = "_Z9show_iconP5imageP14window_manageriiiiPh"]
pub unsafe extern "C" fn show_icon(screen: *mut image, wm: *mut c_void, x: i32, mut y: i32,
                                   icw: i32, ich: i32, mut buf: *mut u8) {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let mut remap = [0u8; 3];
    remap[0] = abuse_scroller_wm_medium(wm) as u8;
    remap[1] = abuse_scroller_wm_bright(wm) as u8;
    remap[2] = abuse_scroller_wm_dark(wm) as u8;
    let rp = remap.as_ptr();

    let mut yc = ich;
    while yc != 0 {
        if y >= cy1 as i32 && y <= cy2 as i32 {
            let mut sl = scan_line(screen, y as i16).offset(x as isize);
            let mut xc = icw;
            let mut xo = x;
            while xc != 0 {
                if xo >= cx1 as i32 && xo <= cx2 as i32 {
                    *sl = *rp.offset(*buf as isize);
                }
                xc -= 1;
                xo += 1;
                sl = sl.offset(1);
                buf = buf.offset(1);
            }
        }
        yc -= 1;
        y += 1;
    }
    image_add_dirty(screen, x, y, x + icw - 1, y + ich - 1);
}

// ---- scroller ----

// scroller.c:  scroller::scroller (C1/C2 forwarded by shim/scroller.cc; the vptr is set by the C++ ctor)
#[no_mangle]
pub unsafe extern "C" fn abuse_scroller_ctor(this: *mut scroller, x: i32, y: i32, id: i32, l: i32, h: i32,
                                             vert: i32, total_items: i32, next: *mut c_void) {
    (*this).x = x;
    (*this).y = y;
    (*this).id = id;
    (*this).next = next;
    (*this).l = l;
    (*this).h = h;
    (*this).sx = 0;
    (*this).t = total_items;
    (*this).drag = -1;
    (*this).vert = vert;
}

// scroller.c:  int scroller::bh() / bw()
#[export_name = "_ZN8scroller2bhEv"]
pub unsafe extern "C" fn scroller_bh(this: *mut scroller) -> i32 {
    bh(this)
}

#[export_name = "_ZN8scroller2bwEv"]
pub unsafe extern "C" fn scroller_bw(this: *mut scroller) -> i32 {
    bw(this)
}

// scroller.c:  unsigned char *scroller::b1() / b2()
#[export_name = "_ZN8scroller2b1Ev"]
pub unsafe extern "C" fn scroller_b1(this: *mut scroller) -> *mut u8 {
    if (*this).vert != 0 { addr_of_mut!(vs_up_arrow) as *mut u8 } else { addr_of_mut!(hs_left_arrow) as *mut u8 }
}

#[export_name = "_ZN8scroller2b2Ev"]
pub unsafe extern "C" fn scroller_b2(this: *mut scroller) -> *mut u8 {
    if (*this).vert != 0 { addr_of_mut!(vs_down_arrow) as *mut u8 } else { addr_of_mut!(hs_right_arrow) as *mut u8 }
}

// scroller.c:  void scroller::area() -- virtual (shim forwards scroller::area here)
#[export_name = "abuse_scroller_area"]
pub unsafe extern "C" fn scroller_area(this: *mut scroller, x1: *mut i32, y1: *mut i32, x2: *mut i32,
                                       y2: *mut i32, wm: *mut c_void) {
    abuse_scroller_v_area_config(this, wm);
    *x1 = (*this).x - 1;
    *y1 = (*this).y - 1;
    if (*this).vert != 0 {
        *x2 = (*this).x + (*this).l + bw(this);
        *y2 = (*this).y + (*this).h;
    } else {
        *x2 = (*this).x + (*this).l;
        *y2 = (*this).y + (*this).h + bh(this);
    }
}

// scroller.c:  void scroller::dragger_area(int &x1, int &y1, int &x2, int &y2)
#[export_name = "_ZN8scroller12dragger_areaERiS0_S0_S0_"]
pub unsafe extern "C" fn scroller_dragger_area(this: *mut scroller, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32) {
    if (*this).vert != 0 {
        *x1 = (*this).x + (*this).l;
        *y1 = (*this).y + bh(this);
        *x2 = (*this).x + (*this).l + bw(this) - 1;
        *y2 = (*this).y + (*this).h - bh(this) - 1;
    } else {
        *x1 = (*this).x + bw(this);
        *y1 = (*this).y + (*this).h;
        *x2 = (*this).x + (*this).l - bw(this);
        *y2 = (*this).y + (*this).h + bh(this) - 1;
    }
}

// scroller.c:  void scroller::wig_area(int &x1, int &y1, int &x2, int &y2)
#[export_name = "_ZN8scroller8wig_areaERiS0_S0_S0_"]
pub unsafe extern "C" fn scroller_wig_area(this: *mut scroller, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32) {
    let (mut sx1, mut sy1, mut sx2, mut sy2) = (0i32, 0i32, 0i32, 0i32);
    scroller_dragger_area(this, &mut sx1, &mut sy1, &mut sx2, &mut sy2);
    if (*this).vert != 0 {
        *x1 = (*this).x + (*this).l + 1;
        if (*this).t < 2 {
            *y1 = (*this).y + bh(this) + 1;
        } else {
            *y1 = (*this).y + bh(this) + 1
                + ((*this).sx.wrapping_mul(sy2 - sy1 + 1 - bh(this))) / ((*this).t - 1);
        }
    } else {
        if (*this).t < 2 {
            *x1 = (*this).x + bw(this) + 1;
        } else {
            *x1 = (*this).x + bw(this) + 1
                + ((*this).sx.wrapping_mul(sx2 - sx1 + 1 - bw(this))) / ((*this).t - 1);
        }
        *y1 = (*this).y + (*this).h + 1;
    }
    *x2 = *x1 + bw(this) - 3;
    *y2 = *y1 + bh(this) - 3;
}

// scroller.c:  void scroller::draw_wiget(image *screen, window_manager *wm, int erase)
#[export_name = "_ZN8scroller10draw_wigetEP5imageP14window_manageri"]
pub unsafe extern "C" fn scroller_draw_wiget(this: *mut scroller, screen: *mut image, wm: *mut c_void, erase: i32) {
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    scroller_wig_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
    if erase != 0 {
        image_bar(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16, abuse_scroller_wm_medium(wm) as u8);
    } else {
        image_wiget_bar(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16,
                        abuse_scroller_wm_bright(wm) as u8, abuse_scroller_wm_medium(wm) as u8,
                        abuse_scroller_wm_dark(wm) as u8);
    }
}

// scroller.c:  void scroller::draw(int active, image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_scroller_draw"]
pub unsafe extern "C" fn scroller_draw(this: *mut scroller, active: i32, screen: *mut image, wm: *mut c_void) {
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    abuse_scroller_v_area(this, &mut x1, &mut y1, &mut x2, &mut y2, wm);
    let color = if active != 0 { abuse_scroller_wm_bright(wm) } else { abuse_scroller_wm_dark(wm) };
    image_rectangle(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16, color as u8);
}

// scroller.c:  void scroller::draw_first(image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_scroller_draw_first"]
pub unsafe extern "C" fn scroller_draw_first(this: *mut scroller, screen: *mut image, wm: *mut c_void) {
    if (*this).sx >= (*this).t {
        (*this).sx = (*this).t - 1;
    }
    abuse_scroller_v_draw(this, 0, screen, wm);
    let (bright, medium, dark) = (abuse_scroller_wm_bright(wm) as u8, abuse_scroller_wm_medium(wm) as u8,
                                  abuse_scroller_wm_dark(wm) as u8);
    image_wiget_bar(screen, b1x(this) as i16, b1y(this) as i16,
                    (b1x(this) + bw(this) - 1) as i16, (b1y(this) + bh(this) - 1) as i16, bright, medium, dark);
    image_wiget_bar(screen, b2x(this) as i16, b2y(this) as i16,
                    (b2x(this) + bw(this) - 1) as i16, (b2y(this) + bh(this) - 1) as i16, bright, medium, dark);
    show_icon(screen, wm, b1x(this) + 2, b1y(this) + 2, bw(this) - 4, bh(this) - 4, scroller_b1(this));
    show_icon(screen, wm, b2x(this) + 2, b2y(this) + 2, bw(this) - 4, bh(this) - 4, scroller_b2(this));

    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    scroller_dragger_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
    image_bar(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16, abuse_scroller_wm_black(wm) as u8);
    image_bar(screen, (x1 + 1) as i16, (y1 + 1) as i16, (x2 - 1) as i16, (y2 - 1) as i16, medium as u8);
    scroller_draw_wiget(this, screen, wm, 0);
    abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
}

// scroller.c:  int scroller::mouse_to_drag(int mx, int my)
#[export_name = "_ZN8scroller13mouse_to_dragEii"]
pub unsafe extern "C" fn scroller_mouse_to_drag(this: *mut scroller, mx: i32, my: i32) -> i32 {
    let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
    scroller_dragger_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
    if (*this).vert != 0 {
        let h = y2 - y1 + 1 - bh(this);
        if h != 0 {
            ((my - (*this).y - bh(this) - bh(this) / 2).wrapping_mul((*this).t - 1)) / h
        } else {
            0
        }
    } else {
        let w = x2 - x1 + 1 - bw(this);
        if w != 0 {
            ((mx - (*this).x - bw(this) - bw(this) / 2).wrapping_mul((*this).t - 1)) / w
        } else {
            0
        }
    }
}

// scroller.c:  void scroller::scroll_event(int newx, image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_scroller_scroll_event"]
pub unsafe extern "C" fn scroller_scroll_event(this: *mut scroller, newx: i32, screen: *mut image, wm: *mut c_void) {
    image_bar(screen, (*this).x as i16, (*this).y as i16, ((*this).x + (*this).l - 1) as i16,
              ((*this).y + (*this).h - 1) as i16, abuse_scroller_wm_black(wm) as u8);
    // xo: horizontal is x+5 (C++ stores it); vertical reads an uninitialised slot in C++ (module notes)
    let (xa, ya) = if (*this).vert != 0 { (0, 30) } else { (30, 0) };
    let mut xo = (*this).x + 5;
    let mut yo = (*this).y + 5;
    let font = abuse_scroller_wm_font(wm);
    let mut st = [0 as c_char; 10];
    let mut i = newx;
    let mut c = 0;
    while c < 30 && i < 100 {
        sprintf(st.as_mut_ptr(), b"%d\0".as_ptr() as *const c_char, i);
        font_put_string(font, screen, xo, yo, st.as_ptr(), abuse_scroller_wm_bright(wm));
        xo += xa;
        yo += ya;
        i += 1;
        c += 1;
    }
}

// scroller.c:  void scroller::draw_first ... see above.  handle_event (virtual):
#[export_name = "abuse_scroller_handle_event"]
pub unsafe extern "C" fn scroller_handle_event(this: *mut scroller, ev: *mut event, screen: *mut image,
                                               wm: *mut c_void, inm: *mut c_void) {
    let mx = (*ev).mouse_move_x;
    let my = (*ev).mouse_move_y;
    match (*ev).ty {
        EV_MOUSE_BUTTON => {
            if (*ev).mouse_button != 0 && (*this).drag == -1 {
                if mx >= b1x(this) && mx < b1x(this) + bw(this) && my >= b1y(this) - 2 && my < b1y(this) + bh(this) {
                    if (*this).sx > 0 {
                        scroller_draw_wiget(this, screen, wm, 1);
                        (*this).sx -= 1;
                        scroller_draw_wiget(this, screen, wm, 0);
                        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
                    }
                } else if mx >= b2x(this) && mx < b2x(this) + bw(this) && my >= b2y(this) && my <= b2y(this) + bh(this) {
                    if (*this).sx < (*this).t - 1 {
                        scroller_draw_wiget(this, screen, wm, 1);
                        (*this).sx += 1;
                        scroller_draw_wiget(this, screen, wm, 0);
                        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
                    }
                } else {
                    let (mut dx1, mut dy1, mut dx2, mut dy2) = (0i32, 0i32, 0i32, 0i32);
                    scroller_dragger_area(this, &mut dx1, &mut dy1, &mut dx2, &mut dy2);
                    if mx >= dx1 && mx <= dx2 && my >= dy1 && my <= dy2 {
                        let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
                        scroller_wig_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
                        if mx >= x1 && mx <= x2 && my >= y1 && my <= y2 {
                            (*this).drag = (*this).sx;
                            inm_grab_focus(inm, this as *mut c_void);
                        } else if (*this).t > 1 {
                            let nx = scroller_mouse_to_drag(this, mx, my);
                            if nx != (*this).sx && nx >= 0 && nx < (*this).t {
                                scroller_draw_wiget(this, screen, wm, 1);
                                (*this).sx = nx;
                                scroller_draw_wiget(this, screen, wm, 0);
                                abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
                            }
                        }
                    } else {
                        abuse_scroller_v_handle_inside_event(this, ev, screen, wm, inm);
                    }
                }
            } else if (*ev).mouse_button == 0 && (*this).drag != -1 {
                inm_release_focus(inm);
                (*this).drag = -1;
            }
        }
        EV_MOUSE_MOVE => {
            if (*this).drag != -1 {
                let mut nx = scroller_mouse_to_drag(this, mx, my);
                if nx < 0 {
                    nx = 0;
                } else if nx >= (*this).t {
                    nx = (*this).t - 1;
                }
                if nx != (*this).sx {
                    scroller_draw_wiget(this, screen, wm, 1);
                    (*this).sx = nx;
                    scroller_draw_wiget(this, screen, wm, 0);
                    abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
                }
            } else if abuse_scroller_v_activate_on_mouse_move(this) != 0 {
                let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
                scroller_wig_area(this, &mut x1, &mut y1, &mut x2, &mut y2);
                if mx >= (*this).x && mx <= (*this).x + (*this).l - 1 && my >= (*this).y && my <= (*this).y + (*this).h - 1 {
                    abuse_scroller_v_handle_inside_event(this, ev, screen, wm, inm);
                }
            }
        }
        EV_KEY => match (*ev).key {
            JK_LEFT => abuse_scroller_v_handle_left(this, screen, wm, inm),
            JK_RIGHT => abuse_scroller_v_handle_right(this, screen, wm, inm),
            JK_UP => abuse_scroller_v_handle_up(this, screen, wm, inm),
            JK_DOWN => abuse_scroller_v_handle_down(this, screen, wm, inm),
            _ => abuse_scroller_v_handle_inside_event(this, ev, screen, wm, inm),
        },
        _ => {}
    }
}

// scroller.c:  handle_right / handle_left / handle_up / handle_down (virtual)
#[export_name = "abuse_scroller_handle_right"]
pub unsafe extern "C" fn scroller_handle_right(this: *mut scroller, screen: *mut image, wm: *mut c_void, _inm: *mut c_void) {
    if (*this).vert == 0 && (*this).sx < (*this).t - 1 {
        scroller_draw_wiget(this, screen, wm, 1);
        (*this).sx += 1;
        scroller_draw_wiget(this, screen, wm, 0);
        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
    }
}

#[export_name = "abuse_scroller_handle_left"]
pub unsafe extern "C" fn scroller_handle_left(this: *mut scroller, screen: *mut image, wm: *mut c_void, _inm: *mut c_void) {
    if (*this).vert == 0 && (*this).sx > 1 {
        scroller_draw_wiget(this, screen, wm, 1);
        (*this).sx -= 1;
        scroller_draw_wiget(this, screen, wm, 0);
        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
    }
}

#[export_name = "abuse_scroller_handle_up"]
pub unsafe extern "C" fn scroller_handle_up(this: *mut scroller, screen: *mut image, wm: *mut c_void, _inm: *mut c_void) {
    if (*this).vert != 0 && (*this).sx > 1 {
        scroller_draw_wiget(this, screen, wm, 1);
        (*this).sx -= 1;
        scroller_draw_wiget(this, screen, wm, 0);
        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
    }
}

#[export_name = "abuse_scroller_handle_down"]
pub unsafe extern "C" fn scroller_handle_down(this: *mut scroller, screen: *mut image, wm: *mut c_void, _inm: *mut c_void) {
    if (*this).vert != 0 && (*this).sx < (*this).t - 1 {
        scroller_draw_wiget(this, screen, wm, 1);
        (*this).sx += 1;
        scroller_draw_wiget(this, screen, wm, 0);
        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
    }
}

// scroller.c:  void scroller::set_x(int x, image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_scroller_set_x"]
pub unsafe extern "C" fn scroller_set_x(this: *mut scroller, mut x: i32, screen: *mut image, wm: *mut c_void) {
    if x < 0 {
        x = 0;
    }
    if x >= (*this).t {
        x = (*this).t - 1;
    }
    if x != (*this).sx {
        scroller_draw_wiget(this, screen, wm, 1);
        (*this).sx = x;
        scroller_draw_wiget(this, screen, wm, 0);
        abuse_scroller_v_scroll_event(this, (*this).sx, screen, wm);
    }
}

// ---- spicker ----

// scroller.c: spicker::spicker -- the scroller base is set by shim/scroller.cc; the body is here
#[no_mangle]
pub unsafe extern "C" fn abuse_spicker_ctor(this: *mut spicker, rows: i32, cols: i32, multi_select: i32) {
    (*this).l = -1;
    (*this).last_click = -1;
    (*this).r = rows;
    (*this).c = cols;
    (*this).m = multi_select;
    (*this).select = core::ptr::null_mut();
}

// scroller.c:  void spicker::set_select(int x, int on)
#[export_name = "_ZN7spicker10set_selectEii"]
pub unsafe extern "C" fn spicker_set_select(this: *mut spicker, x: i32, on: i32) {
    if (*this).m != 0 {
        let p = (*this).select.offset((x / 8) as isize);
        if on != 0 {
            *p = ((*p as i32) | (1 << (x & 7))) as u8;
        } else {
            *p = ((*p as i32) & (0xff - (1 << (x & 7)))) as u8;
        }
    } else {
        (*this).cur_sel = x;
    }
}

// scroller.c:  int spicker::get_select(int x)
#[export_name = "_ZN7spicker10get_selectEi"]
pub unsafe extern "C" fn spicker_get_select(this: *mut spicker, x: i32) -> i32 {
    if (*this).m != 0 {
        (*(*this).select.offset((x / 8) as isize) as i32) & (1 << (x & 7))
    } else {
        (x == (*this).cur_sel) as i32
    }
}

// scroller.c:  int spicker::first_selected()
#[export_name = "_ZN7spicker14first_selectedEv"]
pub unsafe extern "C" fn spicker_first_selected(this: *mut spicker) -> i32 {
    if (*this).m != 0 {
        for i in 0..(*this).t {
            if spicker_get_select(this, i) != 0 {
                return i;
            }
        }
        -1
    } else {
        (*this).cur_sel
    }
}

// scroller.c:  void spicker::reconfigure()
#[export_name = "_ZN7spicker11reconfigureEv"]
pub unsafe extern "C" fn spicker_reconfigure(this: *mut spicker) {
    if !(*this).select.is_null() {
        jfree((*this).select as *mut c_void);
    }
    (*this).select = core::ptr::null_mut();

    (*this).t = abuse_spicker_v_total(this);
    if (*this).sx > (*this).t {
        (*this).sx = (*this).t - 1;
    }
    if (*this).m != 0 {
        (*this).select = jmalloc(((*this).t + 7) / 8, b"selection bit array\0".as_ptr() as *const c_char) as *mut u8;
        memset((*this).select as *mut c_void, 0, (((*this).t + 7) / 8) as usize);
    } else {
        (*this).cur_sel = 0;
    }
}

// scroller.c:  void spicker::draw_background(window_manager *wm, image *screen) -- virtual
#[export_name = "abuse_spicker_draw_background"]
pub unsafe extern "C" fn spicker_draw_background(this: *mut spicker, wm: *mut c_void, screen: *mut image) {
    image_bar(screen, (*this).x as i16, (*this).y as i16, ((*this).x + (*this).l - 1) as i16,
              ((*this).y + (*this).h - 1) as i16, abuse_scroller_wm_dark(wm) as u8);
}

// scroller.c:  void spicker::area_config(window_manager *wm) -- virtual
#[export_name = "abuse_spicker_area_config"]
pub unsafe extern "C" fn spicker_area_config(this: *mut spicker, wm: *mut c_void) {
    if (*this).vert != 0 {
        (*this).l = abuse_spicker_v_item_width(this, wm) + 4;
    } else {
        (*this).l = abuse_spicker_v_item_width(this, wm) * (*this).c + 4;
    }
    if (*this).vert != 0 {
        (*this).h = abuse_spicker_v_item_height(this, wm) * (*this).r + 4;
    } else {
        (*this).h = abuse_spicker_v_item_height(this, wm) + 4;
    }
}

// scroller.c:  void spicker::set_x(int x, image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_spicker_set_x"]
pub unsafe extern "C" fn spicker_set_x(this: *mut spicker, x: i32, screen: *mut image, wm: *mut c_void) {
    (*this).cur_sel = x;
    (*this).sx = x;
    abuse_scroller_v_scroll_event(this as *mut scroller, x, screen, wm);
}

// scroller.c:  void spicker::scroll_event(int newx, image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_spicker_scroll_event"]
pub unsafe extern "C" fn spicker_scroll_event(this: *mut spicker, newx: i32, screen: *mut image, wm: *mut c_void) {
    (*this).last_sel = newx;
    let xo0 = (*this).x + 2;
    let yo0 = (*this).y + 2;
    let (xa, ya) = if (*this).vert != 0 {
        (0, abuse_spicker_v_item_height(this, wm))
    } else {
        (abuse_spicker_v_item_width(this, wm), 0)
    };
    let (mut xo, mut yo) = (xo0, yo0);
    abuse_spicker_v_draw_background(this, wm, screen);

    let mut i = newx;
    while i < newx + vis(this) {
        if i < (*this).t {
            if (*this).m != 0 {
                abuse_spicker_v_draw_item(this, wm, screen, xo, yo, i, spicker_get_select(this, i));
            } else {
                abuse_spicker_v_draw_item(this, wm, screen, xo, yo, i, (i == (*this).cur_sel) as i32);
            }
        }
        xo += xa;
        yo += ya;
        i += 1;
    }
}

// scroller.c:  void spicker::handle_inside_event(event &ev, image *screen, window_manager *wm, input_manager *inm) -- virtual
#[export_name = "abuse_spicker_handle_inside_event"]
pub unsafe extern "C" fn spicker_handle_inside_event(this: *mut spicker, ev: *mut event, screen: *mut image,
                                                     wm: *mut c_void, inm: *mut c_void) {
    let sc = this as *mut scroller;
    match (*ev).ty {
        EV_MOUSE_MOVE => {
            if abuse_scroller_v_activate_on_mouse_move(sc) != 0 {
                let me = if (*this).vert != 0 {
                    (*this).last_sel + ((*ev).mouse_move_y - (*this).y) / abuse_spicker_v_item_height(this, wm)
                } else {
                    (*this).last_sel + ((*ev).mouse_move_x - (*this).x) / abuse_spicker_v_item_width(this, wm)
                };
                if me < (*this).t && me >= 0 && (*this).cur_sel != me {
                    (*this).cur_sel = me;
                    abuse_scroller_v_scroll_event(sc, (*this).last_sel, screen, wm);
                    abuse_spicker_v_note_new_current(this, wm, screen, inm, me);
                }
            }
        }
        EV_MOUSE_BUTTON => {
            let me = if (*this).vert != 0 {
                (*this).last_sel + ((*ev).mouse_move_y - (*this).y) / abuse_spicker_v_item_height(this, wm)
            } else {
                (*this).last_sel + ((*ev).mouse_move_x - (*this).x) / abuse_spicker_v_item_width(this, wm)
            };
            if me < (*this).t && me >= 0 {
                if (*this).m != 0 {
                    if (*ev).mouse_button != 0 {
                        if abuse_spicker_v_ok_to_select(this, me) != 0 {
                            spicker_set_select(this, me, (spicker_get_select(this, me) == 0) as i32);
                            abuse_scroller_v_scroll_event(sc, (*this).last_sel, screen, wm);
                            inm_grab_focus(inm, this as *mut c_void);
                        }
                    } else {
                        (*this).last_click = -1;
                    }
                } else if abuse_spicker_v_ok_to_select(this, me) != 0 {
                    if (*this).cur_sel == me {
                        abuse_spicker_v_note_selection(this, wm, screen, inm, me);
                    } else {
                        (*this).cur_sel = me;
                        abuse_scroller_v_scroll_event(sc, (*this).last_sel, screen, wm);
                        abuse_spicker_v_note_new_current(this, wm, screen, inm, me);
                    }
                }
            }
        }
        _ => {}
    }
}

// scroller.c:  void spicker::handle_up(...) -- virtual
#[export_name = "abuse_spicker_handle_up"]
pub unsafe extern "C" fn spicker_handle_up(this: *mut spicker, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    let sc = this as *mut scroller;
    if (*this).vert != 0 && (*this).cur_sel > 0 {
        (*this).cur_sel -= 1;
        if (*this).cur_sel < (*this).sx {
            scroller_draw_wiget(sc, screen, wm, 1);
            (*this).last_sel = (*this).cur_sel;
            (*this).sx = (*this).cur_sel;
            scroller_draw_wiget(sc, screen, wm, 0);
        }
        abuse_scroller_v_scroll_event(sc, (*this).last_sel, screen, wm);
        abuse_spicker_v_note_new_current(this, wm, screen, inm, (*this).cur_sel);
    }
}

// scroller.c:  void spicker::handle_down(...) -- virtual
#[export_name = "abuse_spicker_handle_down"]
pub unsafe extern "C" fn spicker_handle_down(this: *mut spicker, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    let sc = this as *mut scroller;
    if (*this).vert != 0 && (*this).cur_sel < (*this).t - 1 {
        (*this).cur_sel += 1;
    } else {
        return;
    }
    if (*this).cur_sel > (*this).sx + (*this).r - 1 {
        scroller_draw_wiget(sc, screen, wm, 1);
        (*this).last_sel = (*this).cur_sel - (*this).r + 1;
        (*this).sx = (*this).last_sel;
        scroller_draw_wiget(sc, screen, wm, 0);
    }
    abuse_scroller_v_scroll_event(sc, (*this).sx, screen, wm);
    abuse_spicker_v_note_new_current(this, wm, screen, inm, (*this).cur_sel);
}

// scroller.c:  spicker::handle_left / handle_right are empty (virtual)
#[export_name = "abuse_spicker_handle_left"]
pub unsafe extern "C" fn spicker_handle_left(_this: *mut spicker, _screen: *mut image, _wm: *mut c_void, _inm: *mut c_void) {}

#[export_name = "abuse_spicker_handle_right"]
pub unsafe extern "C" fn spicker_handle_right(_this: *mut spicker, _screen: *mut image, _wm: *mut c_void, _inm: *mut c_void) {}

// ---- pick_list ----

// scroller.c:  int lis_sort(void const *a, void const *b)
#[export_name = "_Z8lis_sortPKvS0_"]
pub unsafe extern "C" fn lis_sort(a: *const c_void, b: *const c_void) -> c_int {
    let a1 = a as *const pick_list_item;
    let a2 = b as *const pick_list_item;
    strcmp((*a1).name, (*a2).name)
}

// scroller.c: pick_list::pick_list -- the scroller base is set by shim/scroller.cc; the body is here
#[no_mangle]
pub unsafe extern "C" fn abuse_pick_list_ctor(this: *mut pick_list, height: i32, list: *mut *mut c_char,
                                              num_entries: i32, start_yoffset: i32, texture: *mut image) {
    (*this).th = height;
    (*this).tex = texture as *mut c_void;
    (*this).t = num_entries;
    (*this).wid = 0;
    (*this).key_hist_total = 0;
    let lis = jmalloc((8u32.wrapping_mul(num_entries as u32)) as i32, b"pick list\0".as_ptr() as *const c_char)
        as *mut pick_list_item;
    (*this).lis = lis as *mut c_void;
    let mut i = 0;
    while i < num_entries {
        (*lis.offset(i as isize)).name = *list.offset(i as isize);
        (*lis.offset(i as isize)).number = i;
        i += 1;
    }
    qsort(lis as *mut c_void, num_entries as u32 as usize, 8, lis_sort);

    i = 0;
    while i < (*this).t {
        let len = strlen(*list.offset(i as isize));
        if len > (*this).wid as u32 as usize {
            (*this).wid = len as i32;
        }
        i += 1;
    }
    (*this).cur_sel = start_yoffset;
    (*this).sx = start_yoffset;
}

// scroller.c:  void pick_list::area_config(window_manager *wm) -- virtual
#[export_name = "abuse_pick_list_area_config"]
pub unsafe extern "C" fn pick_list_area_config(this: *mut pick_list, wm: *mut c_void) {
    let font = abuse_scroller_wm_font(wm);
    (*this).l = (*this).wid * abuse_scroller_font_width(font);
    (*this).h = (*this).th * (abuse_scroller_font_height(font) + 1);
}

// scroller.c:  void pick_list::handle_inside_event(...) -- virtual
#[export_name = "abuse_pick_list_handle_inside_event"]
pub unsafe extern "C" fn pick_list_handle_inside_event(this: *mut pick_list, ev: *mut event, screen: *mut image,
                                                       wm: *mut c_void, inm: *mut c_void) {
    let sc = this as *mut scroller;
    let _ = inm;
    if (*ev).ty == EV_MOUSE_MOVE && abuse_scroller_v_activate_on_mouse_move(sc) != 0 {
        let fh = abuse_scroller_font_height(abuse_scroller_wm_font(wm));
        let sel = (*this).last_sel + ((*ev).mouse_move_y - (*this).y) / (fh + 1);
        if sel != (*this).cur_sel && sel < (*this).t && sel >= 0 {
            (*this).cur_sel = sel;
            abuse_scroller_v_scroll_event(sc, (*this).last_sel, screen, wm);
        }
    } else if (*ev).ty == EV_MOUSE_BUTTON {
        let fh = abuse_scroller_font_height(abuse_scroller_wm_font(wm));
        let sel = (*this).last_sel + ((*ev).mouse_move_y - (*this).y) / (fh + 1);
        if sel < (*this).t && sel >= 0 {
            if sel == (*this).cur_sel {
                abuse_scroller_push_list_event(wm, (*this).id, this as *mut c_void);
            } else {
                (*this).cur_sel = sel;
                abuse_scroller_v_scroll_event(sc, (*this).last_sel, screen, wm);
            }
        }
    } else if (*ev).ty == EV_KEY && (*ev).key == JK_ENTER {
        abuse_scroller_push_list_event(wm, (*this).id, this as *mut c_void);
    } else if (*ev).ty == EV_KEY {
        let mut found: i32 = -1;
        if (*this).key_hist_total < 20 {
            (*this).key_hist[(*this).key_hist_total as usize] = (*ev).key as i8;
            (*this).key_hist_total += 1;
        }
        let mut i = 0;
        while i < (*this).t && found == -1 {
            let name = (*(*this).lis.cast::<pick_list_item>().offset(i as isize)).name;
            let kht = (*this).key_hist_total;
            if strlen(name) >= kht as u32 as usize
                && memcmp(name as *const c_void, (*this).key_hist.as_ptr() as *const c_void, kht as u32 as usize) == 0
            {
                found = i;
            }
            i += 1;
        }
        if found != -1 {
            (*this).sx = found;
            (*this).cur_sel = found;
            abuse_scroller_v_scroll_event(sc, (*this).sx, screen, wm);
        } else {
            (*this).key_hist_total = 0;
        }
    }
}

// scroller.c:  void pick_list::handle_up(...) -- virtual
#[export_name = "abuse_pick_list_handle_up"]
pub unsafe extern "C" fn pick_list_handle_up(this: *mut pick_list, screen: *mut image, wm: *mut c_void, _inm: *mut c_void) {
    let sc = this as *mut scroller;
    if (*this).cur_sel > 0 {
        (*this).cur_sel -= 1;
    } else {
        return;
    }
    if (*this).cur_sel < (*this).sx {
        scroller_draw_wiget(sc, screen, wm, 1);
        (*this).sx = (*this).cur_sel;
        scroller_draw_wiget(sc, screen, wm, 0);
    }
    abuse_scroller_v_scroll_event(sc, (*this).sx, screen, wm);
}

// scroller.c:  void pick_list::handle_down(...) -- virtual
#[export_name = "abuse_pick_list_handle_down"]
pub unsafe extern "C" fn pick_list_handle_down(this: *mut pick_list, screen: *mut image, wm: *mut c_void, _inm: *mut c_void) {
    let sc = this as *mut scroller;
    if (*this).cur_sel < (*this).t - 1 {
        (*this).cur_sel += 1;
    } else {
        return;
    }
    if (*this).cur_sel > (*this).sx + (*this).th - 1 {
        scroller_draw_wiget(sc, screen, wm, 1);
        (*this).sx = (*this).cur_sel - (*this).th + 1;
        scroller_draw_wiget(sc, screen, wm, 0);
    }
    abuse_scroller_v_scroll_event(sc, (*this).sx, screen, wm);
}

// scroller.c:  void pick_list::scroll_event(int newx, image *screen, window_manager *wm) -- virtual
#[export_name = "abuse_pick_list_scroll_event"]
pub unsafe extern "C" fn pick_list_scroll_event(this: *mut pick_list, newx: i32, screen: *mut image, wm: *mut c_void) {
    (*this).last_sel = newx;
    let tex = (*this).tex as *mut image;
    let font = abuse_scroller_wm_font(wm);
    if !tex.is_null() {
        let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
        image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
        image_set_clip(screen, (*this).x as i16, (*this).y as i16,
                       ((*this).x + (*this).l - 1) as i16, ((*this).y + (*this).h - 1) as i16);
        let tw = ((*this).l + (*tex).w as i32 - 1) / (*tex).w as i32;
        let th = ((*this).h + (*tex).h as i32 - 1) / (*tex).h as i32;
        let mut dy = (*this).y;
        let mut j = 0;
        while j < th {
            let mut dx = (*this).x;
            let mut i = 0;
            while i < tw {
                image_put_image(tex, screen, dx as i16, dy as i16, 0);
                i += 1;
                dx += (*tex).w as i32;
            }
            j += 1;
            dy += (*tex).h as i32;
        }
        image_set_clip(screen, cx1, cy1, cx2, cy2);
    } else {
        image_bar(screen, (*this).x as i16, (*this).y as i16, ((*this).x + (*this).l - 1) as i16,
                  ((*this).y + (*this).h - 1) as i16, abuse_scroller_wm_black(wm) as u8);
    }

    let mut dy = (*this).y;
    let mut i = 0;
    while i < (*this).th {
        let fh = abuse_scroller_font_height(font);
        if i + newx == (*this).cur_sel {
            image_bar(screen, (*this).x as i16, dy as i16,
                      ((*this).x + (*this).wid * abuse_scroller_font_width(font) - 1) as i16,
                      (dy + abuse_scroller_font_height(font)) as i16, abuse_scroller_wm_dark(wm) as u8);
        }
        if i + newx < (*this).t {
            let name = (*(*this).lis.cast::<pick_list_item>().offset((i + newx) as isize)).name;
            font_put_string(font, screen, (*this).x, dy, name, abuse_scroller_wm_bright(wm));
        }
        i += 1;
        dy += fh + 1;
    }
}

// ---- vtables and Itanium entry points for scroller, spicker and pick_list (were in shim/scroller.cc) ----
// scroller's slots: ifield's 11 (area, draw_first, draw, handle_event, selectable, remap, read, find, unlink, D1, D0),
// then scroller's new virtuals in declaration order: activate_on_mouse_move, handle_inside_event, scroll_event,
// handle_up, handle_down, handle_left, handle_right, area_config, set_x. spicker appends its own new virtuals after
// those: draw_background, draw_item, total, item_width, item_height, note_selection, note_new_current, ok_to_select.
#[repr(C)]
pub struct ScrollerVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub area: unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, *mut c_void),
    pub draw_first: unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void),
    pub draw: unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void),
    pub handle_event: unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut c_void, *mut c_void),
    pub selectable: unsafe extern "C" fn(*mut c_void) -> i32,
    pub remap: unsafe extern "C" fn(*mut c_void, *mut filter),
    pub read: unsafe extern "C" fn(*mut c_void) -> *mut c_char,
    pub find: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void,
    pub unlink: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void,
    pub d1: unsafe extern "C" fn(*mut c_void),
    pub d0: unsafe extern "C" fn(*mut c_void),
    pub activate_on_mouse_move: unsafe extern "C" fn(*mut c_void) -> i32,
    pub handle_inside_event: unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut c_void, *mut c_void),
    pub scroll_event: unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void),
    pub handle_up: unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void),
    pub handle_down: unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void),
    pub handle_left: unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void),
    pub handle_right: unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void),
    pub area_config: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub set_x: unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void),
}
unsafe impl Sync for ScrollerVt {}
impl ScrollerVt {
    pub fn vptr(&'static self) -> *mut c_void {
        (self as *const ScrollerVt as *const u8).wrapping_add(8) as *mut c_void
    }
}

#[repr(C)]
pub struct SpickerVt {
    pub s: ScrollerVt,
    pub draw_background: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image),
    pub draw_item: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image, i32, i32, i32, i32),
    pub total: unsafe extern "C" fn(*mut c_void) -> i32,
    pub item_width: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32,
    pub item_height: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32,
    pub note_selection: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image, *mut c_void, i32),
    pub note_new_current: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image, *mut c_void, i32),
    pub ok_to_select: unsafe extern "C" fn(*mut c_void, i32) -> i32,
}
unsafe impl Sync for SpickerVt {}
impl SpickerVt {
    pub fn vptr(&'static self) -> *mut c_void {
        self.s.vptr()
    }
}

extern "C" {
    fn abort() -> !;
    #[link_name = "_ZdlPv"]
    fn scroller_op_delete(p: *mut c_void);
}
pub(crate) unsafe extern "C" fn scroller_pure_slot() { abort() }
pub(crate) unsafe extern "C" fn scroller_pure_slot_i(_this: *mut c_void, _a: i32) -> i32 { abort() }
pub(crate) unsafe extern "C" fn scroller_pure_slot_w(_this: *mut c_void, _wm: *mut c_void) -> i32 { abort() }
pub(crate) unsafe extern "C" fn scroller_pure_slot_draw_item(_this: *mut c_void, _wm: *mut c_void, _s: *mut image, _x: i32, _y: i32, _n: i32, _a: i32) { abort() }

pub(crate) unsafe extern "C" fn sc_area(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut c_void) {
    scroller_area(this as *mut scroller, x1, y1, x2, y2, wm)
}
pub(crate) unsafe extern "C" fn sc_draw_first(this: *mut c_void, screen: *mut image, wm: *mut c_void) {
    scroller_draw_first(this as *mut scroller, screen, wm)
}
pub(crate) unsafe extern "C" fn sc_draw(this: *mut c_void, active: i32, screen: *mut image, wm: *mut c_void) {
    scroller_draw(this as *mut scroller, active, screen, wm)
}
pub(crate) unsafe extern "C" fn sc_handle_event(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    scroller_handle_event(this as *mut scroller, ev, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sc_read(this: *mut c_void) -> *mut c_char {
    // scroller::read() { return (char *)&sx; }
    addr_of_mut!((*(this as *mut scroller)).sx) as *mut c_char
}
pub(crate) unsafe extern "C" fn sc_activate_on_mouse_move(_this: *mut c_void) -> i32 { 1 }
pub(crate) unsafe extern "C" fn sc_handle_inside_event_noop(_this: *mut c_void, _ev: *mut event, _s: *mut image, _wm: *mut c_void, _inm: *mut c_void) {}
pub(crate) unsafe extern "C" fn sc_scroll_event(this: *mut c_void, newx: i32, screen: *mut image, wm: *mut c_void) {
    scroller_scroll_event(this as *mut scroller, newx, screen, wm)
}
pub(crate) unsafe extern "C" fn sc_handle_up(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    scroller_handle_up(this as *mut scroller, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sc_handle_down(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    scroller_handle_down(this as *mut scroller, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sc_handle_left(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    scroller_handle_left(this as *mut scroller, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sc_handle_right(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    scroller_handle_right(this as *mut scroller, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sc_area_config_noop(_this: *mut c_void, _wm: *mut c_void) {}
pub(crate) unsafe extern "C" fn sc_set_x(this: *mut c_void, x: i32, screen: *mut image, wm: *mut c_void) {
    scroller_set_x(this as *mut scroller, x, screen, wm)
}
pub(crate) unsafe extern "C" fn sc_d1(this: *mut c_void) {
    crate::ports::input::ifield_dtor_body(this)
}
pub(crate) unsafe extern "C" fn sc_d0(this: *mut c_void) {
    sc_d1(this);
    scroller_op_delete(this);
}
pub(crate) unsafe extern "C" fn sc_selectable(this: *mut c_void) -> i32 { crate::ports::input::ifield_selectable_default(this) }
pub(crate) unsafe extern "C" fn sc_remap(this: *mut c_void, f: *mut filter) { crate::ports::input::ifield_remap_default(this, f) }
pub(crate) unsafe extern "C" fn sc_find(this: *mut c_void, id: i32) -> *mut c_void { crate::ports::input::ifield_find_default(this, id) }
pub(crate) unsafe extern "C" fn sc_unlink(this: *mut c_void, id: i32) -> *mut c_void { crate::ports::input::ifield_unlink_default(this, id) }

#[export_name = "_ZTV8scroller"]
pub static SCROLLER_VT: ScrollerVt = ScrollerVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: sc_area,
    draw_first: sc_draw_first,
    draw: sc_draw,
    handle_event: sc_handle_event,
    selectable: sc_selectable,
    remap: sc_remap,
    read: sc_read,
    find: sc_find,
    unlink: sc_unlink,
    d1: sc_d1,
    d0: sc_d0,
    activate_on_mouse_move: sc_activate_on_mouse_move,
    handle_inside_event: sc_handle_inside_event_noop,
    scroll_event: sc_scroll_event,
    handle_up: sc_handle_up,
    handle_down: sc_handle_down,
    handle_left: sc_handle_left,
    handle_right: sc_handle_right,
    area_config: sc_area_config_noop,
    set_x: sc_set_x,
};

// spicker: overrides of scroller's slots, then its own new virtuals.
pub(crate) unsafe extern "C" fn sp_draw_background(this: *mut c_void, wm: *mut c_void, s: *mut image) {
    spicker_draw_background(this as *mut spicker, wm, s)
}
pub(crate) unsafe extern "C" fn sp_area_config(this: *mut c_void, wm: *mut c_void) {
    spicker_area_config(this as *mut spicker, wm)
}
pub(crate) unsafe extern "C" fn sp_scroll_event(this: *mut c_void, newx: i32, screen: *mut image, wm: *mut c_void) {
    spicker_scroll_event(this as *mut spicker, newx, screen, wm)
}
pub(crate) unsafe extern "C" fn sp_handle_inside_event(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    spicker_handle_inside_event(this as *mut spicker, ev, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sp_handle_up(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    spicker_handle_up(this as *mut spicker, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sp_handle_down(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    spicker_handle_down(this as *mut spicker, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sp_handle_left(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    spicker_handle_left(this as *mut spicker, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sp_handle_right(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    spicker_handle_right(this as *mut spicker, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn sp_set_x(this: *mut c_void, x: i32, screen: *mut image, wm: *mut c_void) {
    spicker_set_x(this as *mut spicker, x, screen, wm)
}
pub(crate) unsafe extern "C" fn sp_note_noop(_this: *mut c_void, _wm: *mut c_void, _s: *mut image, _inm: *mut c_void, _x: i32) {}
pub(crate) unsafe extern "C" fn sp_ok_to_select(_this: *mut c_void, _n: i32) -> i32 { 1 }
pub(crate) unsafe extern "C" fn sp_d1(this: *mut c_void) {
    let sp = this as *mut spicker;
    if !(*sp).select.is_null() {
        jfree((*sp).select as *mut c_void);
    }
    crate::ports::input::ifield_dtor_body(this)
}
pub(crate) unsafe extern "C" fn sp_d0(this: *mut c_void) {
    sp_d1(this);
    scroller_op_delete(this);
}

#[export_name = "_ZTV7spicker"]
pub static SPICKER_VT: SpickerVt = SpickerVt {
    s: ScrollerVt {
        off_to_top: 0,
        typeinfo: core::ptr::null(),
        area: sc_area,
        draw_first: sc_draw_first,
        draw: sc_draw,
        handle_event: sc_handle_event,
        selectable: sc_selectable,
        remap: sc_remap,
        read: sc_read,
        find: sc_find,
        unlink: sc_unlink,
        d1: sp_d1,
        d0: sp_d0,
        activate_on_mouse_move: sc_activate_on_mouse_move,
        handle_inside_event: sp_handle_inside_event,
        scroll_event: sp_scroll_event,
        handle_up: sp_handle_up,
        handle_down: sp_handle_down,
        handle_left: sp_handle_left,
        handle_right: sp_handle_right,
        area_config: sp_area_config,
        set_x: sp_set_x,
    },
    draw_background: sp_draw_background,
    draw_item: scroller_pure_slot_draw_item,
    total: scroller_pure_slot_total,
    item_width: scroller_pure_slot_w,
    item_height: scroller_pure_slot_w,
    note_selection: sp_note_noop,
    note_new_current: sp_note_noop,
    ok_to_select: sp_ok_to_select,
};
pub(crate) unsafe extern "C" fn scroller_pure_slot_total(_this: *mut c_void) -> i32 { abort() }

// pick_list: overrides read (returns the object itself), handle_inside_event, scroll_event, area_config, handle_up,
// handle_down; no new virtuals.
pub(crate) unsafe extern "C" fn pl_read(this: *mut c_void) -> *mut c_char { this as *mut c_char }
pub(crate) unsafe extern "C" fn pl_handle_inside_event(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    pick_list_handle_inside_event(this as *mut pick_list, ev, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn pl_scroll_event(this: *mut c_void, newx: i32, screen: *mut image, wm: *mut c_void) {
    pick_list_scroll_event(this as *mut pick_list, newx, screen, wm)
}
pub(crate) unsafe extern "C" fn pl_area_config(this: *mut c_void, wm: *mut c_void) {
    pick_list_area_config(this as *mut pick_list, wm)
}
pub(crate) unsafe extern "C" fn pl_handle_up(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    pick_list_handle_up(this as *mut pick_list, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn pl_handle_down(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    pick_list_handle_down(this as *mut pick_list, screen, wm, inm)
}
pub(crate) unsafe extern "C" fn pl_d1(this: *mut c_void) {
    let pl = this as *mut pick_list;
    jfree((*pl).lis as *mut c_void);
    crate::ports::input::ifield_dtor_body(this)
}
pub(crate) unsafe extern "C" fn pl_d0(this: *mut c_void) {
    pl_d1(this);
    scroller_op_delete(this);
}

#[export_name = "_ZTV9pick_list"]
pub static PICK_LIST_VT: ScrollerVt = ScrollerVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    area: sc_area,
    draw_first: sc_draw_first,
    draw: sc_draw,
    handle_event: sc_handle_event,
    selectable: sc_selectable,
    remap: sc_remap,
    read: pl_read,
    find: sc_find,
    unlink: sc_unlink,
    d1: pl_d1,
    d0: pl_d0,
    activate_on_mouse_move: sc_activate_on_mouse_move,
    handle_inside_event: pl_handle_inside_event,
    scroll_event: pl_scroll_event,
    handle_up: pl_handle_up,
    handle_down: pl_handle_down,
    handle_left: sc_handle_left,
    handle_right: sc_handle_right,
    area_config: pl_area_config,
    set_x: sc_set_x,
};

// ---- constructors and destructors (C2 and C1 are the same body) ----
#[export_name = "_ZN8scrollerC2EiiiiiiiP6ifield"]
pub unsafe extern "C" fn scroller_ctor_c2(this: *mut scroller, x: i32, y: i32, id: i32, l: i32, h: i32, vert: i32, total: i32, next: *mut c_void) {
    (*this).vptr = SCROLLER_VT.vptr();
    abuse_scroller_ctor(this, x, y, id, l, h, vert, total, next)
}
#[export_name = "_ZN8scrollerC1EiiiiiiiP6ifield"]
pub unsafe extern "C" fn scroller_ctor_c1(this: *mut scroller, x: i32, y: i32, id: i32, l: i32, h: i32, vert: i32, total: i32, next: *mut c_void) {
    scroller_ctor_c2(this, x, y, id, l, h, vert, total, next)
}
#[export_name = "_ZN8scrollerD2Ev"]
pub unsafe extern "C" fn scroller_dtor_d2(this: *mut scroller) {
    sc_d1(this as *mut c_void)
}
#[export_name = "_ZN8scrollerD1Ev"]
pub unsafe extern "C" fn scroller_dtor_d1(this: *mut scroller) {
    sc_d1(this as *mut c_void)
}

/// spicker's constructor: the scroller base constructor (2x2 items), then the spicker vptr, then the body.
#[export_name = "_ZN7spickerC2EiiiiiiiP6ifield"]
pub unsafe extern "C" fn spicker_ctor_c2(this: *mut spicker, x: i32, y: i32, id: i32, rows: i32, cols: i32, vert: i32, multi: i32, next: *mut c_void) {
    scroller_ctor_c2(this as *mut scroller, x, y, id, 2, 2, vert, 0, next);
    (*this).vptr = SPICKER_VT.vptr();
    abuse_spicker_ctor(this, rows, cols, multi)
}
#[export_name = "_ZN7spickerC1EiiiiiiiP6ifield"]
pub unsafe extern "C" fn spicker_ctor_c1(this: *mut spicker, x: i32, y: i32, id: i32, rows: i32, cols: i32, vert: i32, multi: i32, next: *mut c_void) {
    spicker_ctor_c2(this, x, y, id, rows, cols, vert, multi, next)
}
#[export_name = "_ZN7spickerD2Ev"]
pub unsafe extern "C" fn spicker_dtor_d2(this: *mut spicker) {
    sp_d1(this as *mut c_void)
}
#[export_name = "_ZN7spickerD1Ev"]
pub unsafe extern "C" fn spicker_dtor_d1(this: *mut spicker) {
    sp_d1(this as *mut c_void)
}

/// pick_list's constructor: the scroller base (1 column), then the pick_list vptr, then the body.
#[export_name = "_ZN9pick_listC2EiiiiPPciiP6ifieldP5image"]
pub unsafe extern "C" fn pick_list_ctor_c2(this: *mut pick_list, x: i32, y: i32, id: i32, height: i32, list: *mut *mut c_char,
                                           num: i32, start_yoffset: i32, next: *mut c_void, texture: *mut image) {
    scroller_ctor_c2(this as *mut scroller, x, y, id, 2, 2, 1, 0, next);
    (*this).vptr = PICK_LIST_VT.vptr();
    abuse_pick_list_ctor(this, height, list, num, start_yoffset, texture)
}
#[export_name = "_ZN9pick_listC1EiiiiPPciiP6ifieldP5image"]
pub unsafe extern "C" fn pick_list_ctor_c1(this: *mut pick_list, x: i32, y: i32, id: i32, height: i32, list: *mut *mut c_char,
                                           num: i32, start_yoffset: i32, next: *mut c_void, texture: *mut image) {
    pick_list_ctor_c2(this, x, y, id, height, list, num, start_yoffset, next, texture)
}
#[export_name = "_ZN9pick_listD2Ev"]
pub unsafe extern "C" fn pick_list_dtor_d2(this: *mut pick_list) {
    pl_d1(this as *mut c_void)
}
#[export_name = "_ZN9pick_listD1Ev"]
pub unsafe extern "C" fn pick_list_dtor_d1(this: *mut pick_list) {
    pl_d1(this as *mut c_void)
}

// Itanium names the C++ selftest harness calls (the virtual members of scroller and spicker, dispatched directly).
#[export_name = "_ZN8scroller4areaERiS0_S0_S0_P14window_manager"]
pub unsafe extern "C" fn x_scroller_area(this: *mut c_void, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut c_void) {
    sc_area(this, x1, y1, x2, y2, wm)
}
#[export_name = "_ZN8scroller10draw_firstEP5imageP14window_manager"]
pub unsafe extern "C" fn x_scroller_draw_first(this: *mut c_void, screen: *mut image, wm: *mut c_void) {
    sc_draw_first(this, screen, wm)
}
#[export_name = "_ZN8scroller4drawEiP5imageP14window_manager"]
pub unsafe extern "C" fn x_scroller_draw(this: *mut c_void, active: i32, screen: *mut image, wm: *mut c_void) {
    sc_draw(this, active, screen, wm)
}
#[export_name = "_ZN8scroller12handle_eventER5eventP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_scroller_handle_event(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sc_handle_event(this, ev, screen, wm, inm)
}
#[export_name = "_ZN8scroller9handle_upEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_scroller_handle_up(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sc_handle_up(this, screen, wm, inm)
}
#[export_name = "_ZN8scroller11handle_downEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_scroller_handle_down(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sc_handle_down(this, screen, wm, inm)
}
#[export_name = "_ZN8scroller11handle_leftEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_scroller_handle_left(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sc_handle_left(this, screen, wm, inm)
}
#[export_name = "_ZN8scroller12handle_rightEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_scroller_handle_right(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sc_handle_right(this, screen, wm, inm)
}
#[export_name = "_ZN8scroller5set_xEiP5imageP14window_manager"]
pub unsafe extern "C" fn x_scroller_set_x(this: *mut c_void, x: i32, screen: *mut image, wm: *mut c_void) {
    sc_set_x(this, x, screen, wm)
}
#[export_name = "_ZN7spicker11area_configEP14window_manager"]
pub unsafe extern "C" fn x_spicker_area_config(this: *mut c_void, wm: *mut c_void) {
    sp_area_config(this, wm)
}
#[export_name = "_ZN7spicker15draw_backgroundEP14window_managerP5image"]
pub unsafe extern "C" fn x_spicker_draw_background(this: *mut c_void, wm: *mut c_void, screen: *mut image) {
    sp_draw_background(this, wm, screen)
}
#[export_name = "_ZN7spicker12scroll_eventEiP5imageP14window_manager"]
pub unsafe extern "C" fn x_spicker_scroll_event(this: *mut c_void, newx: i32, screen: *mut image, wm: *mut c_void) {
    sp_scroll_event(this, newx, screen, wm)
}
#[export_name = "_ZN7spicker19handle_inside_eventER5eventP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_spicker_handle_inside_event(this: *mut c_void, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sp_handle_inside_event(this, ev, screen, wm, inm)
}
#[export_name = "_ZN7spicker9handle_upEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_spicker_handle_up(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sp_handle_up(this, screen, wm, inm)
}
#[export_name = "_ZN7spicker11handle_downEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_spicker_handle_down(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sp_handle_down(this, screen, wm, inm)
}
#[export_name = "_ZN7spicker11handle_leftEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_spicker_handle_left(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sp_handle_left(this, screen, wm, inm)
}
#[export_name = "_ZN7spicker12handle_rightEP5imageP14window_managerP13input_manager"]
pub unsafe extern "C" fn x_spicker_handle_right(this: *mut c_void, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    sp_handle_right(this, screen, wm, inm)
}
#[export_name = "_ZN7spicker5set_xEiP5imageP14window_manager"]
pub unsafe extern "C" fn x_spicker_set_x(this: *mut c_void, x: i32, screen: *mut image, wm: *mut c_void) {
    sp_set_x(this, x, screen, wm)
}


// ---- calls through the scroller and spicker vtables and the window_manager/JCFont accessors (formerly
// shim/common/tramp_scroller.cc). ScrollerVt slots: area 0, draw_first 1, draw 2, handle_event 3, selectable 4, remap 5,
// read 6, find 7, unlink 8, D1 9, D0 10, activate_on_mouse_move 11, handle_inside_event 12, scroll_event 13, handle_up 14,
// handle_down 15, handle_left 16, handle_right 17, area_config 18, set_x 19; SpickerVt adds draw_background 20,
// draw_item 21, total 22, item_width 23, item_height 24, note_selection 25, note_new_current 26, ok_to_select 27.
pub(crate) unsafe fn abuse_scroller_v_area(o: *mut scroller, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, *mut c_void)>(o as *mut c_void, 0)(o as *mut c_void, x1, y1, x2, y2, wm)
}
pub(crate) unsafe fn abuse_scroller_v_area_config(o: *mut scroller, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void)>(o as *mut c_void, 18)(o as *mut c_void, wm)
}
pub(crate) unsafe fn abuse_scroller_v_draw(o: *mut scroller, active: i32, screen: *mut image, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void)>(o as *mut c_void, 2)(o as *mut c_void, active, screen, wm)
}
pub(crate) unsafe fn abuse_scroller_v_scroll_event(o: *mut scroller, newx: i32, screen: *mut image, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32, *mut image, *mut c_void)>(o as *mut c_void, 13)(o as *mut c_void, newx, screen, wm)
}
pub(crate) unsafe fn abuse_scroller_v_handle_inside_event(o: *mut scroller, ev: *mut event, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut event, *mut image, *mut c_void, *mut c_void)>(o as *mut c_void, 12)(o as *mut c_void, ev, screen, wm, inm)
}
pub(crate) unsafe fn abuse_scroller_v_activate_on_mouse_move(o: *mut scroller) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(o as *mut c_void, 11)(o as *mut c_void)
}
pub(crate) unsafe fn abuse_scroller_v_handle_left(o: *mut scroller, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void)>(o as *mut c_void, 16)(o as *mut c_void, screen, wm, inm)
}
pub(crate) unsafe fn abuse_scroller_v_handle_right(o: *mut scroller, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void)>(o as *mut c_void, 17)(o as *mut c_void, screen, wm, inm)
}
pub(crate) unsafe fn abuse_scroller_v_handle_up(o: *mut scroller, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void)>(o as *mut c_void, 14)(o as *mut c_void, screen, wm, inm)
}
pub(crate) unsafe fn abuse_scroller_v_handle_down(o: *mut scroller, screen: *mut image, wm: *mut c_void, inm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void, *mut c_void)>(o as *mut c_void, 15)(o as *mut c_void, screen, wm, inm)
}
pub(crate) unsafe fn abuse_spicker_v_total(o: *mut spicker) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(o as *mut c_void, 22)(o as *mut c_void)
}
pub(crate) unsafe fn abuse_spicker_v_item_width(o: *mut spicker, wm: *mut c_void) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(o as *mut c_void, 23)(o as *mut c_void, wm)
}
pub(crate) unsafe fn abuse_spicker_v_item_height(o: *mut spicker, wm: *mut c_void) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(o as *mut c_void, 24)(o as *mut c_void, wm)
}
pub(crate) unsafe fn abuse_spicker_v_draw_item(o: *mut spicker, wm: *mut c_void, screen: *mut image, x: i32, y: i32, num: i32, active: i32) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image, i32, i32, i32, i32)>(o as *mut c_void, 21)(o as *mut c_void, wm, screen, x, y, num, active)
}
pub(crate) unsafe fn abuse_spicker_v_draw_background(o: *mut spicker, wm: *mut c_void, screen: *mut image) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image)>(o as *mut c_void, 20)(o as *mut c_void, wm, screen)
}
pub(crate) unsafe fn abuse_spicker_v_ok_to_select(o: *mut spicker, num: i32) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, i32) -> i32>(o as *mut c_void, 27)(o as *mut c_void, num)
}
pub(crate) unsafe fn abuse_spicker_v_note_selection(o: *mut spicker, wm: *mut c_void, screen: *mut image, inm: *mut c_void, x: i32) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image, *mut c_void, i32)>(o as *mut c_void, 25)(o as *mut c_void, wm, screen, inm, x)
}
pub(crate) unsafe fn abuse_spicker_v_note_new_current(o: *mut spicker, wm: *mut c_void, screen: *mut image, inm: *mut c_void, x: i32) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut image, *mut c_void, i32)>(o as *mut c_void, 26)(o as *mut c_void, wm, screen, inm, x)
}
pub(crate) unsafe fn abuse_scroller_wm_black(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).bk }
pub(crate) unsafe fn abuse_scroller_wm_bright(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).hi }
pub(crate) unsafe fn abuse_scroller_wm_medium(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).med }
pub(crate) unsafe fn abuse_scroller_wm_dark(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).low }
pub(crate) unsafe fn abuse_scroller_wm_font(wm: *mut c_void) -> *mut c_void { (*(wm as *mut crate::types::window_manager::window_manager)).fnt as *mut c_void }
pub(crate) unsafe fn abuse_scroller_font_width(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).tl }
pub(crate) unsafe fn abuse_scroller_font_height(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).th }
/// wm->push_event(new event(id, data)) (see game.rs abuse_game_push_new_event).
pub(crate) unsafe fn abuse_scroller_push_list_event(wm: *mut c_void, id: i32, data: *mut c_void) {
    crate::ports::game::abuse_game_push_new_event(wm as *mut crate::types::window_manager::window_manager, id, data)
}
