//! abuse/src/director.c -- literal port. The class director's ctor, the global `scene_director`
//! and the C++ forwarders (time_marker new/delete, game, window manager, events) live in
//! shim/common/tramp_director.cc (now in this file); the field mirrors are types/director.rs and types/time_marker.rs.
//!
//! x87 note (director.o: `fmuls .LC2`, `fistpl` with truncating rounding): `(int)(diff*1000)` multiplies the
//! double that time_marker::diff_time left in st(0) (unrounded) by 1000 in extended precision and truncates.
//! `diff_mul1000_trunc` makes the diff_time call in asm for that reason (see its comment).
use core::arch::asm;
use core::ffi::c_void;
use crate::types::director::director;
use crate::types::fonts::JCFont;
use crate::types::image::image;
use crate::types::time_marker::time_marker;
use crate::types::view::view;

extern "C" {
    static mut screen: *mut image;        // headless video.c
    static mut white_light: *mut u8;      // light.c

    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut u8) -> *mut c_void;

    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_marker_ctor(this: *mut time_marker);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn time_marker_diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;

    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN5image7in_clipEssss"]
    fn image_in_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN5image8set_clipEssss"]
    fn image_set_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN6JCFont8put_charEP5imageiici"]
    fn jcfont_put_char(this: *mut JCFont, screen: *mut image, x: i32, y: i32, ch: i8, color: i32);

}

// keys.hpp, event.hpp
const EV_KEY: i32 = 4;
const JK_ENTER: i32 = 13;
const JK_ESC: i32 = 27;
const JK_UP: i32 = 256;
const JK_DOWN: i32 = 257;
const JK_LEFT: i32 = 258;
const JK_RIGHT: i32 = 259;

/// Operands of diff_mul1000_trunc, in one block so the asm needs only two registers.
#[repr(C)]
struct DiffCtx {
    this: *mut time_marker,
    other: *mut time_marker,
    k: f32,   // 1000.0f: `*1000` compiles to fmuls of 1000.0f (exact)
    out: i32,
}

/// `(int)(cur_time.diff_time(other)*1000)`  // director.c:127 and :153
/// diff_time (timing.c) returns its double in st(0) without rounding it to 64 bits, and director.o multiplies
/// that extended value by 1000 (`fmuls`) and stores it truncated (`fistpl`, chop). A Rust `f64` return would
/// round the diff to 64 bits first, which changes the result at exact millisecond diffs (review: 1 ms gives 0
/// in C++, 1 in the f64 port), so the call is made in asm and the product stays on the x87 stack.
/// NaN, infinities and out-of-range values give the integer indefinite 0x80000000 (fisttp, as fistpl).
#[inline(always)]
unsafe fn diff_mul1000_trunc(this: *mut time_marker, other: *mut time_marker) -> i32 {
    let mut c = DiffCtx { this, other, k: 1000.0, out: 0 };
    let f = time_marker_diff_time as *const ();
    asm!(
        "push dword ptr [{c}+4]",       // other
        "push dword ptr [{c}]",         // this
        "call {f}",                     // cdecl; st(0) = diff_time result, unrounded
        "add esp, 8",
        "fmul dword ptr [{c}+8]",
        "fisttp dword ptr [{c}+12]",
        c = in(reg) &mut c as *mut DiffCtx,
        f = in(reg) f,
        out("eax") _, out("ecx") _, out("edx") _,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
    );
    c.out
}

/// `director::director()` body  // director.c:12 (called from the C++ ctor in shim/director.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_director_ctor(this: *mut director) {
    let d = &mut *this;
    d.tleft = 0;
    d.ttop = 0;
    d.tright = 0;
    d.tbottom = 0;
    d.pan_xv = 0;
    d.pan_yv = 0;
    d.text_step = -2;
    d.frame_speed = 100;
    d.scroll_speed = 60;
    d.pan_speed = 60;
    d.scene_abort = 0;
}

/// `void director::scroll_text(char*)`  // director.c:4
#[export_name = "_ZN8director11scroll_textEPc"]
pub unsafe extern "C" fn director_scroll_text(this: *mut director, text: *mut i8) {
    (*this).text = text;
    let v = abuse_director_first_view();
    (*this).text_y = (*v).cy2.wrapping_sub((*v).cy1).wrapping_add(1);
}

/// `int text_draw(int y, int x1, int y1, int x2, int y2, char *buf, JCFont *font, uchar *cmap, char color)`
/// // director.c:30. `color` is not used by the C++ body.
#[export_name = "_Z9text_drawiiiiiPcP6JCFontPhc"]
pub unsafe extern "C" fn text_draw(mut y: i32, x1: i32, y1: i32, x2: i32, y2: i32, mut buf: *mut i8,
                                   font: *mut JCFont, cmap: *mut u8, _color: i8) -> i32 {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    let mut word_size: i16;
    let mut word_len: i16;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    image_in_clip(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16);
    let h = (*font).th.wrapping_add(2);       // font->height()+2
    let w = (*font).tl;                        // font->width()
    let mut x = x1;
    let mut dist: i32;
    let mut word_start: *mut i8;
    y = y.wrapping_add(y1);

    while !buf.is_null() && *buf != 0 {
        loop {
            if *buf == b'\\' as i8 && *buf.add(1) == b'n' as i8 {
                x = x1;
                y = y.wrapping_add(h.wrapping_mul(2));
                buf = buf.add(2);
            }

            // skip space
            if *buf == b' ' as i8 || *buf == b'\r' as i8 || *buf == b'\n' as i8 || *buf == b'\t' as i8 {
                x = x.wrapping_add(w);
                while *buf == b' ' as i8 || *buf == b'\r' as i8 || *buf == b'\n' as i8 || *buf == b'\t' as i8 {
                    buf = buf.add(1);
                }
            }

            word_start = buf;
            word_len = 0;
            word_size = 0;
            while *buf != 0 && *buf != b' ' as i8 && *buf != b'\r' as i8 && *buf != b'\n' as i8
                && *buf != b'\t' as i8 && (*buf != b'\\' as i8 || *buf.add(1) != b'n' as i8)
            {
                buf = buf.add(1);
                word_size = (word_size as i32).wrapping_add(w) as i16;
                word_len = word_len.wrapping_add(1);
            }

            if (word_size as i32) < x2.wrapping_sub(x1) {   // make sure the word can fit on the screen
                if (word_size as i32).wrapping_add(x) > x2 {  // does word not fit on line?
                    y = y.wrapping_add(h);                  // go to next line
                    x = x1;
                }
            }

            if y.wrapping_add(h) < y1 {   // word on screen yet?
                x = x.wrapping_add(word_size as i32);
            }

            if !(*buf != 0 && y.wrapping_add(h) < y1) {   // if not on screen yet, fetch next word
                break;
            }
        }

        dist = 31;
        if y.wrapping_sub(y1) < dist {
            if y.wrapping_sub(y1) < 1 { dist = 0; } else { dist = y.wrapping_sub(y1); }
        }

        if y2.wrapping_sub(y) < dist {
            if y2.wrapping_sub(y) < 1 { dist = 0; } else { dist = y2.wrapping_sub(y); }
        }

        let c = *cmap.offset(dist as isize) as i32;
        if y > y2 {
            buf = core::ptr::null_mut();
        } else {
            // while (word_len--)
            while word_len != 0 {
                word_len = word_len.wrapping_sub(1);
                jcfont_put_char(font, screen, x.wrapping_add(1), y.wrapping_add(1), *word_start, 0);
                jcfont_put_char(font, screen, x, y, *word_start, c);
                word_start = word_start.add(1);
                x = x.wrapping_add(w);
            }
        }
    }
    image_set_clip(screen, cx1, cy1, cx2, cy2);
    (y <= y1) as i32
}

/// `void director::wait(void*)`  // director.c:78
#[export_name = "_ZN8director4waitEPv"]
pub unsafe extern "C" fn director_wait(this: *mut director, arg: *mut c_void) {
    let d = this;
    if (*d).scene_abort != 0 {
        return;
    }
    (*d).pan_time = core::ptr::null_mut();
    (*d).frame_time = core::ptr::null_mut();
    (*d).text_time = core::ptr::null_mut();
    let mut done: i32 = 0;
    let pan_symbol = make_find_symbol(b"pan\0".as_ptr() as *mut u8);
    let text_symbol = make_find_symbol(b"text\0".as_ptr() as *mut u8);

    let font = abuse_director_eh_font();

    loop {
        abuse_director_draw_map();
        let mut cur_time = core::mem::MaybeUninit::<time_marker>::uninit();
        let cur = cur_time.as_mut_ptr();
        time_marker_ctor(cur);

        if (*d).pan_steps != 0 {
            if !(*d).pan_time.is_null() {
                if diff_mul1000_trunc(cur, (*d).pan_time) > (*d).pan_speed {
                    abuse_director_pan((*d).pan_xv, (*d).pan_yv);
                    (*d).pan_steps = (*d).pan_steps.wrapping_sub(1);
                    abuse_director_delete_time_marker((*d).pan_time);
                    if (*d).pan_steps != 0 {
                        (*d).pan_time = abuse_director_new_time_marker();
                    } else {
                        (*d).pan_time = core::ptr::null_mut();
                    }
                }
            } else {
                (*d).pan_time = abuse_director_new_time_marker();
            }
        } else if arg == pan_symbol {
            done = 1;
        }

        if !(*d).text.is_null() {
            let v = abuse_director_first_view();
            if text_draw((*d).text_y,
                         (*v).cx1.wrapping_add((*d).tleft),
                         (*v).cy1.wrapping_add((*d).ttop),
                         (*v).cx2.wrapping_sub((*d).tright),
                         (*v).cy2.wrapping_sub((*d).tbottom),
                         (*d).text, font,
                         white_light.add(32 * 256),
                         abuse_director_eh_bright_color() as i8) != 0
            {
                (*d).text = core::ptr::null_mut();
            }
            if !(*d).text_time.is_null() {
                if diff_mul1000_trunc(cur, (*d).text_time) > (*d).scroll_speed {
                    (*d).text_y = (*d).text_y.wrapping_add((*d).text_step);
                    abuse_director_delete_time_marker((*d).text_time);
                    if !(*d).text.is_null() {
                        (*d).text_time = abuse_director_new_time_marker();
                    } else {
                        (*d).text_time = core::ptr::null_mut();
                    }
                }
            } else {
                (*d).text_time = abuse_director_new_time_marker();
            }
        } else if arg == text_symbol {
            done = 1;
        }

        abuse_director_eh_flush_screen();
        while abuse_director_eh_event_waiting() != 0 {
            let mut ev_type: i32 = 0;
            let mut ev_key: i32 = 0;
            abuse_director_get_event(&mut ev_type, &mut ev_key);
            if ev_type == EV_KEY {
                match ev_key {
                    JK_UP | JK_LEFT => {
                        if (*d).scroll_speed >= 20 {
                            (*d).scroll_speed -= 20;
                        } else {
                            (*d).text_step = (*d).text_step.wrapping_sub(1);
                        }
                    }
                    JK_RIGHT | JK_DOWN => {
                        if (*d).text_step < -2 {
                            (*d).text_step = (*d).text_step.wrapping_add(1);
                        } else if (*d).scroll_speed < 200 {
                            (*d).scroll_speed += 20;
                        }
                    }
                    // these two labels sit inside the JK_RIGHT/JK_DOWN block in director.c:124-126
                    JK_ESC => {
                        (*d).scene_abort = 1;
                        done = 1;
                    }
                    JK_ENTER => {
                        done = 1;
                    }
                    _ => {}
                }
            }
        }
        if done != 0 {
            break;
        }
    }
    if !(*d).pan_time.is_null() {
        abuse_director_delete_time_marker((*d).pan_time);
    }
    if !(*d).frame_time.is_null() {
        abuse_director_delete_time_marker((*d).frame_time);
    }
    if !(*d).text_time.is_null() {
        abuse_director_delete_time_marker((*d).text_time);
    }
}

// ---- Itanium entry point and global for the C++ callers (was shim/director.cc) ----
#[export_name = "_ZN8directorC2Ev"]
pub unsafe extern "C" fn director_ctor_c2(this: *mut director) {
    abuse_director_ctor(this)
}
#[export_name = "_ZN8directorC1Ev"]
pub unsafe extern "C" fn director_ctor_c1(this: *mut director) {
    abuse_director_ctor(this)
}

/// The C++ global `director scene_director` (was shim/director.cc). Built by `static_init` in game_main.
#[no_mangle]
pub static mut scene_director: director = unsafe { core::mem::zeroed() };

pub unsafe fn static_init() {
    abuse_director_ctor(&raw mut scene_director);
}

// ---- formerly shim/common/tramp_director.cc: time_marker new/delete, game and window_manager accessors.
unsafe fn abuse_director_new_time_marker() -> *mut time_marker {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<time_marker>() as u32) as *mut time_marker;
    time_marker_ctor(p);
    p
}
unsafe fn abuse_director_delete_time_marker(t: *mut time_marker) {
    if !t.is_null() { crate::ports::jmalloc::operator_delete(t as *mut c_void) }
}
unsafe fn abuse_director_first_view() -> *mut view {
    (*crate::ports::game::the_game).first_view
}
unsafe fn abuse_director_draw_map() {
    crate::ports::game::game_draw_map(crate::ports::game::the_game, (*crate::ports::game::the_game).first_view, 0)
}
unsafe fn abuse_director_pan(xv: i32, yv: i32) {
    crate::ports::game::game_pan(crate::ports::game::the_game, xv, yv)
}
unsafe fn abuse_director_eh_font() -> *mut JCFont {
    (*crate::ports::game::eh).fnt
}
unsafe fn abuse_director_eh_bright_color() -> i32 {
    (*crate::ports::game::eh).hi
}
unsafe fn abuse_director_eh_flush_screen() {
    crate::ports::endgame::abuse_endgame_eh_flush_screen()
}
unsafe fn abuse_director_eh_event_waiting() -> i32 {
    crate::ports::endgame::abuse_endgame_eh_event_waiting()
}
/// `event ev; eh->get_event(ev); *type = ev.type; *key = ev.key;`
unsafe fn abuse_director_get_event(ty: *mut i32, key: *mut i32) {
    let mut ev: crate::types::event::event = core::mem::zeroed();
    crate::ports::endgame::abuse_endgame_eh_get_event(&mut ev);
    *ty = ev.ty as i32;
    *key = ev.key as i32;
}
