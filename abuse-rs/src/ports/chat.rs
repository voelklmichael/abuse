//! abuse/src/chat.c -- literal port of chat_console::clear/put_all/draw_user and the constructor body.
//! The constructor itself (base-class init) is in shim/chat.cc.
use core::ffi::c_void;
use crate::ports::console::{abuse_console_screen_h, abuse_console_screen_w};
use crate::types::console::console;
use core::ffi::c_char;

extern "C" {
    static mut xres: u32;
    static mut yres: u32;
    fn memset(p: *mut u8, c: i32, n: usize) -> *mut u8;
    fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8;
    fn memmove(d: *mut u8, s: *const u8, n: usize) -> *mut u8;
    fn strlen(s: *const c_char) -> usize;
    #[link_name = "_ZN7console6redrawEv"]
    fn console_redraw(this: *mut console);
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_Z12frame_bottomv"]
    fn frame_bottom() -> i32;
}

/// `chat_console *chat=NULL;`  // chat.c:10
#[no_mangle]
pub static mut chat: *mut console = core::ptr::null_mut();

/// `void chat_console::clear()`  // chat.c:17
#[export_name = "_ZN12chat_console5clearEv"]
pub unsafe extern "C" fn chat_console_clear(this: *mut console) {
    let w = (*this).w;
    let h = (*this).h;
    let s = (*this).screen as *mut u8;
    memset(s, b' ' as i32, w.wrapping_mul(h) as usize);
    memset(s.offset(w.wrapping_mul(h.wrapping_sub(2)) as isize), b'-' as i32, w as usize);
    console_redraw(this);
}

/// `void chat_console::put_all(char *st)`  // chat.c:24
#[export_name = "_ZN12chat_console7put_allEPc"]
pub unsafe extern "C" fn chat_console_put_all(this: *mut console, st: *mut c_char) {
    let w = (*this).w;
    let h = (*this).h;
    let s = (*this).screen as *mut u8;
    memmove(s, s.offset(w as isize), w.wrapping_mul(h.wrapping_sub(3)) as usize);
    memset(s.offset(w.wrapping_mul(h.wrapping_sub(3)) as isize), b' ' as i32, w as usize);
    memcpy(
        s.offset(w.wrapping_mul(h.wrapping_sub(3)) as isize),
        st as *const u8,
        strlen(st),
    );
    console_redraw(this);
}

/// `void chat_console::draw_user(char *st)`  // chat.c:33
#[export_name = "_ZN12chat_console9draw_userEPc"]
pub unsafe extern "C" fn chat_console_draw_user(this: *mut console, st: *mut c_char) {
    let w = (*this).w;
    let h = (*this).h;
    let s = (*this).screen as *mut u8;
    memset(s.offset(w.wrapping_mul(h.wrapping_sub(1)) as isize), b' ' as i32, w as usize);
    memcpy(
        s.offset(w.wrapping_mul(h.wrapping_sub(1)) as isize),
        st as *const u8,
        strlen(st),
    );
    (*this).cx = strlen(st) as i32;
    (*this).cy = h - 1;
    console_redraw(this);
}

/// Body of `chat_console::chat_console(...)` (chat.c:8); called from shim/chat.cc after the base init.
#[no_mangle]
pub unsafe extern "C" fn abuse_chat_console_init(this: *mut console) {
    chat_console_clear(this);
    (*this).cx = 0;
    (*this).cy = (*this).h - 1;
    // C++ mixes unsigned xres/yres with int screen sizes: unsigned arithmetic, stored to int.
    let sw = abuse_console_screen_w(this);
    (*this).lastx = (xres / 2).wrapping_sub((sw / 2) as u32) as i32;
    let sh = abuse_console_screen_h(this);
    (*this).lasty = yres
        .wrapping_sub(sh as u32)
        .wrapping_sub(frame_top() as u32)
        .wrapping_sub(frame_bottom() as u32) as i32;
}

// ---- chat_console's constructor (was shim/chat.cc): the console base with the "CHAT" title (height at least 4),
// then the chat init. chat_console has no virtuals. ----
extern "C" {
    #[link_name = "_Z10symbol_strPc"]
    fn chat_symbol_str(name: *mut c_char) -> *mut c_char;
}
#[export_name = "_ZN12chat_consoleC2EP14window_managerP6JCFontii"]
pub unsafe extern "C" fn chat_console_ctor_c2(this: *mut console, wm: *mut c_void, font: *mut c_void, width: i32, height: i32) {
    let h = if height < 4 { 4 } else { height };
    crate::ports::console::console_ctor_c2(this, wm, font, width, h, chat_symbol_str(b"CHAT\0".as_ptr() as *mut c_char));
    abuse_chat_console_init(this)
}
#[export_name = "_ZN12chat_consoleC1EP14window_managerP6JCFontii"]
pub unsafe extern "C" fn chat_console_ctor_c1(this: *mut console, wm: *mut c_void, font: *mut c_void, width: i32, height: i32) {
    chat_console_ctor_c2(this, wm, font, width, height)
}

