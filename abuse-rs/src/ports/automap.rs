//! abuse/src/automap.c -- literal port of automap::draw, automap::toggle_window, automap::handle_event and
//! the constructor body. The C1/C2 constructor forwarder is shim/automap.cc; the accessors for inline methods of
//! jwindow, level, game, window_manager and event (were shim/common/tramp_automap.cc) are below; the field mirror
//! is types/automap.rs. Integer rules: every C `long` is i32; additions and multiplications that the C++ could
//! overflow use wrapping_*; division is plain `/` as in C++ (a zero f_wid traps in both builds).
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;
use crate::types::automap::automap;
use crate::types::foretile::foretile;
use crate::types::image::{image, image_descriptor};

const AUTOTILE_WIDTH: i32 = 6;    // items.hpp
const AUTOTILE_HEIGHT: i32 = 3;   // items.hpp
const EV_KEY: i32 = 4;            // event.hpp
const EV_CLOSE_WINDOW: i32 = 256; // event.hpp

extern "C" {
    static mut eh: *mut c_void;         // game.c: window_manager *eh
    static mut cash: u8;                // cache.c: cache_list cash, only its address is used
    static mut foretiles: *mut i32;     // loader2.c: int *foretiles
    static mut f_wid: i32;              // loader2.c
    static mut f_hi: i32;               // loader2.c

    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn window_manager_new_window(this: *mut c_void, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *mut c_char) -> *mut c_void;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn window_manager_close_window(this: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN10cache_list5foretEi"]
    fn cache_list_foret(this: *mut c_void, id: i32) -> *mut foretile;
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image8putpixelEssc"]
    fn image_putpixel(this: *mut image, x: i16, y: i16, color: i8);
    #[link_name = "_ZN5image8set_clipEssss"]
    fn image_set_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut c_void, screen: *mut image, x: i32, y: i32, st: *const c_char, color: i32);

}

/// `automap *current_automap=0;`  // automap.c:4
#[no_mangle]
pub static mut current_automap: *mut automap = null_mut();

#[inline]
unsafe fn cash_ptr() -> *mut c_void {
    core::ptr::addr_of_mut!(cash) as *mut c_void
}

// image::add_dirty (image.hpp:138): `if (special) special->add_dirty(x1,y1,x2,y2);`
#[inline]
unsafe fn add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*im).special.is_null() {
        image_descriptor_add_dirty((*im).special, x1, y1, x2, y2);
    }
}

// image::putpixel(x,y,c) with an int colour (255 becomes -1 as a signed char, as in C++)
#[inline]
unsafe fn putpixel(im: *mut image, x: i32, y: i32, c: i32) {
    image_putpixel(im, x as i16, y as i16, c as i8);
}

/// `void automap::draw()`  // automap.c:6
#[export_name = "_ZN7automap4drawEv"]
pub unsafe extern "C" fn automap_draw(this: *mut automap) {
    if (*this).automap_window.is_null() {
        return;
    }
    let screen = abuse_automap_win_screen((*this).automap_window);
    let w = (*this).w;
    let h = (*this).h;

    let x = abuse_automap_first_view_x();
    let y = abuse_automap_first_view_y();

    let window_xstart = abuse_automap_win_x1((*this).automap_window);
    let window_ystart = abuse_automap_win_y1((*this).automap_window);
    let window_xend = abuse_automap_win_x2((*this).automap_window);
    let window_yend = abuse_automap_win_y2((*this).automap_window);
    let centerx = window_xstart.wrapping_add(window_xend) / 2;
    let centery = window_ystart.wrapping_add(window_yend) / 2;

    let mut sx = (x / f_wid).wrapping_sub(w / 2); // start drawing with this foretile
    let mut sy = (y / f_hi).wrapping_sub(h / 2);
    let mut ex = sx.wrapping_add(w);
    let mut ey = sy.wrapping_add(h);

    let mut draw_xstart;
    let mut draw_ystart;
    if sx < 0 {
        // does the map scroll past the left side ?
        sx = 0; // yes, start drawing at 0
        draw_xstart = centerx.wrapping_sub(x.wrapping_mul(AUTOTILE_WIDTH) / f_wid);
    } else {
        draw_xstart = centerx.wrapping_sub(
            (x.wrapping_mul(AUTOTILE_WIDTH) / f_wid).wrapping_sub(sx.wrapping_mul(AUTOTILE_WIDTH)),
        );
    }

    if sy < 0 {
        sy = 0;
        draw_ystart = centery.wrapping_sub(y.wrapping_mul(AUTOTILE_HEIGHT) / f_hi);
    } else {
        draw_ystart = centery.wrapping_sub(
            (y.wrapping_mul(AUTOTILE_HEIGHT) / f_hi).wrapping_sub(sy.wrapping_mul(AUTOTILE_HEIGHT)),
        );
    }

    // if view position hasn't changed, only update the blinking dot and return
    if draw_xstart == (*this).old_dx && draw_ystart == (*this).old_dy {
        add_dirty(screen, centerx, centery, centerx, centery);
        let t = (*this).tick;
        (*this).tick = t.wrapping_add(1);
        if (t & 4) != 0 {
            putpixel(screen, centerx, centery, 255);
        } else {
            putpixel(screen, centerx, centery, 27);
        }
        return;
    }

    (*this).old_dx = draw_xstart;
    (*this).old_dy = draw_ystart;

    let fw = abuse_automap_fg_width((*this).cur_lev);
    let fh = abuse_automap_fg_height((*this).cur_lev);
    if ex >= fw {
        ex = fw.wrapping_sub(1);
    }
    if ey >= fh {
        ey = fh.wrapping_sub(1);
    }

    image_bar(screen, window_xstart as i16, window_ystart as i16, draw_xstart as i16, window_yend as i16, 0);
    image_bar(screen, window_xstart as i16, window_ystart as i16, window_xend as i16, draw_ystart as i16, 0);

    // we are going to redraw the whole map, so make the dirty rect work easier by marking everything dirty
    add_dirty(screen, window_xstart, window_ystart, window_xend, window_yend);

    // draw the tiles that will be around the border of the automap with put_image (handles clipping)
    image_set_clip(screen, window_xstart as i16, window_ystart as i16, window_xend as i16, window_yend as i16);

    // automap.c:88-102 (commented out in the C++): the border-only loops are not ported.

    let mut j = draw_ystart;
    let mut yy = sy;
    while yy <= ey {
        let mut fgline = abuse_automap_fgline((*this).cur_lev, yy).offset(sx as isize);
        let mut i = draw_xstart;
        let mut xx = sx;
        while xx <= ex {
            if (*fgline) & 0x8000 != 0 {
                let id = *foretiles.offset(((*fgline) & 0x7fff) as isize);
                if id >= 0 {
                    image_put_image((*cache_list_foret(cash_ptr(), id)).micro_image, screen, i as i16, j as i16, 0);
                } else {
                    image_put_image(
                        (*cache_list_foret(cash_ptr(), *foretiles)).micro_image,
                        screen,
                        i as i16,
                        j as i16,
                        0,
                    );
                }
            } else {
                image_bar(
                    screen,
                    i as i16,
                    j as i16,
                    i.wrapping_add(AUTOTILE_WIDTH - 1) as i16,
                    j.wrapping_add(AUTOTILE_HEIGHT - 1) as i16,
                    0,
                );
            }
            i = i.wrapping_add(AUTOTILE_WIDTH);
            xx += 1;
            fgline = fgline.add(1);
        }
        j = j.wrapping_add(AUTOTILE_HEIGHT);
        yy += 1;
    }

    // draw the person as a dot, no need to add a dirty because we marked the whole screen already
    let t = (*this).tick;
    (*this).tick = t.wrapping_add(1);
    if (t & 4) != 0 {
        putpixel(screen, centerx, centery, 255);
    } else {
        putpixel(screen, centerx, centery, 27);
    }

    // set the clip back to full window size because something else could mess with the area
    image_set_clip(screen, 0, 0, (*screen).w.wrapping_sub(1), (*screen).h.wrapping_sub(1));
}

/// `void automap::toggle_window()`  // automap.c:140
#[export_name = "_ZN7automap13toggle_windowEv"]
pub unsafe extern "C" fn automap_toggle_window(this: *mut automap) {
    if !(*this).automap_window.is_null() {
        window_manager_close_window(eh, (*this).automap_window);
        (*this).automap_window = null_mut();
    } else {
        (*this).old_dx = -1000; // make sure the map gets drawn the first time
        (*this).old_dy = -1000;

        (*this).automap_window = window_manager_new_window(
            eh,
            0,
            0,
            (*this).w.wrapping_mul(AUTOTILE_WIDTH),
            (*this).h.wrapping_mul(AUTOTILE_HEIGHT),
            null_mut(),
            null_mut(),
        );
        let scr = abuse_automap_win_screen((*this).automap_window);
        image_bar(scr, 17, 1, 17 + 8 * 6 + 3, 6, abuse_automap_eh_medium_color() as u8);
        jcfont_put_string(abuse_automap_eh_font(), scr, 20, 2, b"AUTOMAP\0".as_ptr() as *const c_char, -1);
        automap_draw(this);
    }
}

/// Body of `automap::automap(level *l, int width, int height)`  // automap.c:160; called from shim/automap.cc.
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_ctor(this: *mut automap, l: *mut c_void, width: i32, height: i32) {
    (*this).w = width;
    (*this).h = height;
    (*this).tick = 0;
    (*this).cur_lev = l;
    (*this).automap_window = null_mut();
    automap_toggle_window(this);
}

/// `void automap::handle_event(event &ev)`  // automap.c:171
#[export_name = "_ZN7automap12handle_eventER5event"]
pub unsafe extern "C" fn automap_handle_event(this: *mut automap, ev: *mut c_void) {
    // only respond to stuff in our window or on the main screen
    let evw = abuse_automap_ev_window(ev);
    if evw.is_null() || evw == (*this).automap_window {
        match abuse_automap_ev_type(ev) {
            EV_KEY => {
                match abuse_automap_ev_key(ev) {
                    // case 'A' / case 'a'
                    65 | 97 => automap_toggle_window(this),
                    _ => {}
                }
            }
            EV_CLOSE_WINDOW => {
                window_manager_close_window(eh, (*this).automap_window);
                (*this).automap_window = null_mut();
            }
            _ => {}
        }
    }
}

// ---- accessors for inline methods of other classes (were shim/common/tramp_automap.cc, PLAN 4.5) ----
use crate::ports::game::the_game;
use crate::ports::game::eh as wm_eh;
use crate::types::jwindow::jwindow;
use crate::types::level::level;
use crate::types::event::event;
use crate::types::window_manager::window_manager;

extern "C" {
    #[link_name = "_Z10frame_leftv"] fn frame_left_c() -> i32;
    #[link_name = "_Z11frame_rightv"] fn frame_right_c() -> i32;
    #[link_name = "_Z9frame_topv"] fn frame_top_c() -> i32;
    #[link_name = "_Z12frame_bottomv"] fn frame_bottom_c() -> i32;
}

/// game.hpp: the_game->first_view->x_center()
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_first_view_x() -> i32 {
    crate::ports::view::view_x_center((*the_game).first_view)
}
/// game.hpp: the_game->first_view->y_center()
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_first_view_y() -> i32 {
    crate::ports::view::view_y_center((*the_game).first_view)
}
/// jwindow.hpp: `screen`
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_win_screen(j: *mut c_void) -> *mut crate::types::image::image {
    (*(j as *mut jwindow)).screen
}
/// jwindow.hpp: x1() = WINDOW_FRAME_LEFT
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_win_x1(_j: *mut c_void) -> i32 { frame_left_c() }
/// jwindow.hpp: y1() = WINDOW_FRAME_TOP
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_win_y1(_j: *mut c_void) -> i32 { frame_top_c() }
/// jwindow.hpp: x2() = l - WINDOW_FRAME_RIGHT - 1
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_win_x2(j: *mut c_void) -> i32 {
    (*(j as *mut jwindow)).l.wrapping_sub(frame_right_c()).wrapping_sub(1)
}
/// jwindow.hpp: y2() = h - WINDOW_FRAME_BOTTOM - 1
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_win_y2(j: *mut c_void) -> i32 {
    (*(j as *mut jwindow)).h.wrapping_sub(frame_bottom_c()).wrapping_sub(1)
}
/// level.hpp: foreground_width()
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_fg_width(l: *mut c_void) -> i32 { (*(l as *mut level)).fg_width as i32 }
/// level.hpp: foreground_height()
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_fg_height(l: *mut c_void) -> i32 { (*(l as *mut level)).fg_height as i32 }
/// level.hpp: get_fgline(y) = map_fg + y * fg_width (the CHECK is compiled out, as in the C++ build)
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_fgline(l: *mut c_void, y: i32) -> *mut u16 {
    let l = l as *mut level;
    (*l).map_fg.offset((y as isize).wrapping_mul((*l).fg_width as isize))
}
/// jwindow.hpp: window_manager::medium_color() = med
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_eh_medium_color() -> i32 {
    (*(wm_eh as *mut window_manager)).med
}
/// jwindow.hpp: window_manager::font() = fnt
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_eh_font() -> *mut c_void {
    (*(wm_eh as *mut window_manager)).fnt as *mut c_void
}
/// event.hpp: the event's window field
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_ev_window(e: *mut c_void) -> *mut c_void {
    (*(e as *mut event)).window
}
/// event.hpp: the event's type field
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_ev_type(e: *mut c_void) -> i32 { (*(e as *mut event)).ty }
/// event.hpp: the event's key field
#[no_mangle]
pub unsafe extern "C" fn abuse_automap_ev_key(e: *mut c_void) -> i32 { (*(e as *mut event)).key }

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN7automapC2EP5levelii"]
pub unsafe extern "C" fn automap_ctor_c2(this: *mut automap, l: *mut c_void, width: i32, height: i32) {
    abuse_automap_ctor(this, l, width, height)
}
#[export_name = "_ZN7automapC1EP5levelii"]
pub unsafe extern "C" fn automap_ctor_c1(this: *mut automap, l: *mut c_void, width: i32, height: i32) {
    abuse_automap_ctor(this, l, width, height)
}
