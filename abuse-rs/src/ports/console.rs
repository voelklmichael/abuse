//! abuse/src/console.c -- literal port of console::* and shell_term::* (console.hpp).
//! Stay in C++ (shim/console.cc): the constructors, the destructor and the variadic console::printf. The shell_term
//! virtuals prompt (vtable slot 0) and execute (slot 1) are called through the vtable here. Trampolines:
//! shim/common/tramp_console.cc (plus tramp_chat.cc, tramp_help.cc).
#![allow(non_snake_case)]
use crate::types::console::console;
use crate::types::shell_term::shell_term;
use core::ffi::{c_char, c_void};
use core::ptr::null_mut;

/// shell_term::prompt() (virtual, vtable slot 0; shell_term has no destructor, so slot 1 is execute).
unsafe fn abuse_console_call_prompt(t: *mut shell_term) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(t as *mut c_void, 0)(t as *mut c_void)
}
/// shell_term::execute(char*) (virtual, vtable slot 1).
unsafe fn abuse_console_call_execute(t: *mut shell_term, st: *mut c_char) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_char)>(t as *mut c_void, 1)(t as *mut c_void, st)
}

const JK_BACKSPACE: i8 = 8;
const JK_ENTER: i8 = 13;
const EV_KEY: i32 = 4;

use crate::ports::jmalloc::jfree;
extern "C" {
    #[link_name = "_ZN5image8set_clipEssss"]
    fn image_set_clip(this: *mut c_void, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut c_void, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN6JCFont8put_charEP5imageiici"]
    fn jcfont_put_char(this: *mut c_void, screen: *mut c_void, x: i32, y: i32, ch: i8, color: i32);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(wm: *mut c_void);
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(wm: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(wm: *mut c_void, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *mut c_char) -> *mut c_void;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const c_char) -> *mut c_void;
    static mut xres: u32; // unsigned xres, yres (video.hpp)
    static mut yres: u32;
    static mut eh: *mut c_void; // window_manager *eh (console.c:7)
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;
    fn memmove(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn isprint(c: i32) -> i32;
    fn vsprintf(s: *mut c_char, fmt: *const c_char, ap: *mut c_char) -> i32;
    #[link_name = "_Z10frame_leftv"] fn frame_left() -> i32;
    #[link_name = "_Z11frame_rightv"] fn frame_right() -> i32;
    #[link_name = "_Z9frame_topv"] fn frame_top() -> i32;
    #[link_name = "_Z12frame_bottomv"] fn frame_bottom() -> i32;
    fn abuse_ev_type(ev: *mut c_void) -> i32;
    fn abuse_ev_key(ev: *mut c_void) -> i32;
    fn abuse_ev_window(ev: *mut c_void) -> *mut c_void;
}

// ---- inline helpers of console.hpp (console.c uses them as members) ----

unsafe fn wx(this: *mut console) -> i32 {
    abuse_console_jwin_x1((*this).con_win)
}

unsafe fn wy(this: *mut console) -> i32 {
    abuse_console_jwin_y1((*this).con_win)
}

/// the console base of a shell_term (base sits at offset 4, after the vptr)
unsafe fn base(this: *mut shell_term) -> *mut console {
    core::ptr::addr_of_mut!((*this).base)
}

/// `void console::put_string(char *st)`  // console.c:5
#[export_name = "_ZN7console10put_stringEPc"]
pub unsafe extern "C" fn console_put_string(this: *mut console, st: *mut c_char) {
    let mut st = st;
    while *st != 0 {
        console_put_char(this, *st);
        st = st.add(1);
    }
}

/// `void console::redraw()`  // console.c:12
pub unsafe extern "C" fn console_redraw(this: *mut console) {
    if !(*this).con_win.is_null() {
        abuse_console_jwin_clear((*this).con_win);
        let mut s = (*this).screen;
        let fnt = (*this).fnt;
        let xa = abuse_console_font_width(fnt);
        let ya = abuse_console_font_height(fnt);
        let mut j: i32 = 0;
        let mut dy = wy(this);
        while j < (*this).h {
            let mut i: i32 = 0;
            let mut dx = wx(this);
            while i < (*this).w {
                if *s != 0 {
                    abuse_console_font_put_char(fnt, abuse_console_jwin_screen((*this).con_win), dx, dy, *s as i32);
                }
                i += 1;
                s = s.add(1);
                dx = dx.wrapping_add(xa);
            }
            j += 1;
            dy = dy.wrapping_add(ya);
        }
        abuse_console_font_put_char(
            fnt,
            abuse_console_jwin_screen((*this).con_win),
            wx(this).wrapping_add((*this).cx.wrapping_mul(xa)),
            wy(this).wrapping_add((*this).cy.wrapping_mul(ya)),
            b'_' as i32,
        );
    }
}

/// `void console::show()`  // console.c:31
#[export_name = "_ZN7console4showEv"]
pub unsafe extern "C" fn console_show(this: *mut console) {
    if (*this).con_win.is_null() {
        let sw = abuse_console_screen_w(this);
        let sh = abuse_console_screen_h(this);
        (*this).con_win = wm_new_window((*this).wm, (*this).lastx, (*this).lasty, sw, sh, null_mut(), (*this).name);
        console_redraw(this);
        let cw = (*this).con_win;
        abuse_console_image_set_clip(
            abuse_console_jwin_screen(cw),
            abuse_console_jwin_x1(cw),
            abuse_console_jwin_y1(cw),
            abuse_console_jwin_x2(cw),
            abuse_console_jwin_y2(cw),
        );
    }
}

/// `void console::hide()`  // console.c:42
#[export_name = "_ZN7console4hideEv"]
pub unsafe extern "C" fn console_hide(this: *mut console) {
    if !(*this).con_win.is_null() {
        let cw = (*this).con_win;
        (*this).lastx = abuse_console_jwin_x(cw);
        (*this).lasty = abuse_console_jwin_y(cw);
        wm_close_window((*this).wm, cw);
        (*this).con_win = null_mut();
    }
}

/// `console::~console()`  // console.c:53 (called from the C++ destructor in shim/console.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_console_dtor(this: *mut console) {
    console_hide(this);
    jfree((*this).screen as *mut c_void);
    jfree((*this).name as *mut c_void);
}

/// `console::console(...)` body  // console.c:61 (called from the C++ constructor in shim/console.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_console_init(
    this: *mut console,
    wm: *mut c_void,
    font: *mut c_void,
    width: i32,
    height: i32,
    name: *mut c_char,
) {
    (*this).wm = wm;
    (*this).con_win = null_mut();
    (*this).w = width;
    (*this).h = height;
    (*this).screen = jmalloc(width.wrapping_mul(height), b"console screen\0".as_ptr() as *const c_char) as *mut c_char;
    memset((*this).screen as *mut c_void, b' ' as i32, width.wrapping_mul(height) as usize);
    (*this).cx = 0;
    (*this).cy = 0;
    (*this).fnt = font;
    // unsigned xres/yres mixed with int screen sizes: unsigned arithmetic, stored to int (as in chat.rs)
    let sw = abuse_console_screen_w(this);
    (*this).lastx = (xres / 2).wrapping_sub((sw / 2) as u32) as i32;
    let sh = abuse_console_screen_h(this);
    (*this).lasty = (yres / 2).wrapping_sub((sh / 2) as u32) as i32;
    (*this).name = strcpy(
        jmalloc(strlen(name).wrapping_add(1) as i32, b"console name\0".as_ptr() as *const c_char) as *mut c_char,
        name,
    );
}

/// `void console::draw_cursor()`  // console.c:85
pub unsafe extern "C" fn console_draw_cursor(this: *mut console) {
    if !(*this).con_win.is_null() {
        let fnt = (*this).fnt;
        let x = (*this).cx.wrapping_mul(abuse_console_font_width(fnt)).wrapping_add(wx(this));
        let y = (*this).cy.wrapping_mul(abuse_console_font_height(fnt)).wrapping_add(wy(this));
        abuse_console_font_put_char(fnt, abuse_console_jwin_screen((*this).con_win), x, y, b'_' as i32);
    }
}

/// `void console::draw_char(int x, int y, char ch)`  // console.c:93
pub unsafe extern "C" fn console_draw_char(this: *mut console, x: i32, y: i32, ch: i8) {
    if !(*this).con_win.is_null() {
        let fw = abuse_console_font_width((*this).fnt);
        let fh = abuse_console_font_height((*this).fnt);
        let dx = wx(this).wrapping_add(x.wrapping_mul(fw));
        let dy = wy(this).wrapping_add(y.wrapping_mul(fh));
        let scr = abuse_console_jwin_screen((*this).con_win);
        abuse_console_image_bar(
            scr,
            dx,
            dy,
            dx.wrapping_add(fw).wrapping_sub(1),
            dy.wrapping_add(fh).wrapping_sub(1),
            abuse_console_wm_black((*this).wm),
        );
        abuse_console_font_put_char((*this).fnt, scr, dx, dy, ch as i32);
    }
}

/// `void console::do_cr()`  // console.c:103
pub unsafe extern "C" fn console_do_cr(this: *mut console) {
    let w = (*this).w;
    let h = (*this).h;
    if (*this).cx < w && (*this).cy < h {
        let ch = *(*this).screen.offset((*this).cy.wrapping_mul(w).wrapping_add((*this).cx) as isize);
        console_draw_char(this, (*this).cx, (*this).cy, ch);
    }
    (*this).cx = 0;
    (*this).cy = (*this).cy.wrapping_add(1);
    if (*this).cy >= h {
        (*this).cy = h.wrapping_sub(1);
        if !(*this).con_win.is_null() {
            let s = (*this).screen;
            memmove(
                s as *mut c_void,
                s.add(w as usize) as *const c_void,
                w.wrapping_mul(h.wrapping_sub(1)) as usize,
            );
            memset(
                s.add(w.wrapping_mul(h.wrapping_sub(1)) as usize) as *mut c_void,
                b' ' as i32,
                w as usize,
            );
            console_redraw(this);
            wm_flush_screen(eh); // eh->flush_screen() (global event window manager)
        }
    } else {
        console_draw_cursor(this);
    }
}

/// `void console::put_char(char ch)`  // console.c:127
pub unsafe extern "C" fn console_put_char(this: *mut console, ch: i8) {
    match ch {
        JK_BACKSPACE => {
            if (*this).cx != 0 {
                if !(*this).con_win.is_null() {
                    let c = *(*this).screen.offset((*this).cy.wrapping_mul((*this).w).wrapping_add((*this).cx) as isize);
                    console_draw_char(this, (*this).cx, (*this).cy, c);
                }
                (*this).cx = (*this).cx.wrapping_sub(1);
                if !(*this).con_win.is_null() {
                    console_draw_cursor(this);
                }
            }
        }
        10 | JK_ENTER => {
            console_do_cr(this);
        }
        _ => {
            *(*this).screen.offset((*this).cy.wrapping_mul((*this).w).wrapping_add((*this).cx) as isize) = ch;
            if !(*this).con_win.is_null() {
                console_draw_char(this, (*this).cx, (*this).cy, ch);
            }
            (*this).cx = (*this).cx.wrapping_add(1);
            if (*this).cx >= (*this).w {
                console_do_cr(this);
            } else if !(*this).con_win.is_null() {
                console_draw_cursor(this);
            }
        }
    }
}

/// body of `console::printf(const char *format, ...)`  // console.c:154; the variadic shim passes its va_list
#[no_mangle]
pub unsafe extern "C" fn abuse_console_printf_v(this: *mut console, format: *const c_char, ap: *mut c_char) {
    let mut st = [0 as c_char; 300];
    vsprintf(st.as_mut_ptr(), format, ap);
    console_put_string(this, st.as_mut_ptr());
}

// `console::printf(const char *format, ...)` (C++ member, _ZN7console6printfEPKcz): i386 cdecl trampoline,
// this@4(%esp), format@8(%esp), first variadic argument at 12(%esp). Replaces shim/common/tramp_console.c.
core::arch::global_asm!(
    ".pushsection .text,\"ax\",@progbits",
    ".globl _ZN7console6printfEPKcz",
    ".type _ZN7console6printfEPKcz,@function",
    ".p2align 4",
    "_ZN7console6printfEPKcz:",
    "movl 4(%esp), %eax",           // this
    "movl 8(%esp), %ecx",           // format
    "leal 12(%esp), %edx",          // va_list
    "subl $12, %esp",               // 16-byte aligned call
    "movl %eax, 0(%esp)",
    "movl %ecx, 4(%esp)",
    "movl %edx, 8(%esp)",
    "call abuse_console_printf_v",
    "addl $12, %esp",
    "ret",
    ".size _ZN7console6printfEPKcz, .-_ZN7console6printfEPKcz",
    ".popsection",
    options(att_syntax)
);

/// `shell_term::shell_term(...)` body  // console.c:166 (after the console base ctor, in shim/console.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_shell_term_init(this: *mut shell_term) {
    (*this).shcmd[0] = 0;
    abuse_console_call_prompt(this); // prompt() (virtual)
}

/// `void shell_term::prompt()`  // console.c:175
#[no_mangle]
pub unsafe extern "C" fn abuse_shell_term_prompt(this: *mut shell_term) {
    console_put_string(base(this), b"(?=help)>\0".as_ptr() as *mut c_char);
}

/// `void shell_term::execute(char *st)`  // console.c:181
#[no_mangle]
pub unsafe extern "C" fn abuse_shell_term_execute(this: *mut shell_term, st: *mut c_char) {
    console_put_string(base(this), st);
    console_put_string(base(this), b" : unhandled\n\0".as_ptr() as *mut c_char);
}

/// `int shell_term::handle_event(event &ev, window_manager *wm)`  // console.c:187
#[export_name = "_ZN10shell_term12handle_eventER5eventP14window_manager"]
pub unsafe extern "C" fn shell_term_handle_event(this: *mut shell_term, ev: *mut c_void, _wm: *mut c_void) -> i32 {
    let cw = (*base(this)).con_win;
    if abuse_ev_window(ev) == cw && !cw.is_null() {
        if abuse_ev_type(ev) == EV_KEY {
            let key = abuse_ev_key(ev);
            match key {
                8 => {
                    // JK_BACKSPACE
                    if (*this).shcmd[0] != 0 {
                        let n = strlen((*this).shcmd.as_ptr());
                        // shcmd[strlen(shcmd)-1]=0; raw store: no bounds check, as in the C++
                        *core::ptr::addr_of_mut!((*this).shcmd).cast::<i8>().wrapping_add(n.wrapping_sub(1)) = 0;
                        console_put_char(base(this), key as i8);
                    }
                }
                13 => {
                    // JK_ENTER
                    console_put_char(base(this), key as i8);
                    abuse_console_call_execute(this, (*this).shcmd.as_mut_ptr());
                    abuse_console_call_prompt(this);
                    (*this).shcmd[0] = 0;
                }
                _ => {
                    if key < 256 && isprint(key) != 0 {
                        // shcmd[x+1]=0; shcmd[x]=ev.key;  raw stores with no bounds check: with x = 299 (a
                        // 299-char line) the first store is shcmd[300], one byte past the array (console.c:215)
                        let x = strlen((*this).shcmd.as_ptr()) as i32;
                        let sh = core::ptr::addr_of_mut!((*this).shcmd).cast::<i8>();
                        *sh.wrapping_add(x.wrapping_add(1) as usize) = 0;
                        *sh.wrapping_add(x as usize) = key as i8;
                        console_put_char(base(this), key as i8);
                    }
                }
            }
        }
        return 1;
    }
    0
}

// ---- accessors (were shim/common/tramp_console.cc, PLAN 4.5; call_prompt/call_execute stay C++ until vtables) ----
use crate::types::fonts::JCFont;
use crate::types::jwindow::jwindow;
use crate::types::window_manager::window_manager;

#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_x1(j: *mut c_void) -> i32 { let _ = j; frame_left() }
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_y1(j: *mut c_void) -> i32 { let _ = j; frame_top() }
/// jwindow::x2() = l - WINDOW_FRAME_RIGHT - 1
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_x2(j: *mut c_void) -> i32 { (*(j as *mut jwindow)).l - frame_right() - 1 }
/// jwindow::y2() = h - WINDOW_FRAME_BOTTOM - 1
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_y2(j: *mut c_void) -> i32 { (*(j as *mut jwindow)).h - frame_bottom() - 1 }
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_x(j: *mut c_void) -> i32 { (*(j as *mut jwindow)).x }
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_y(j: *mut c_void) -> i32 { (*(j as *mut jwindow)).y }
/// jwindow::clear(int color=0) -> screen->bar(x1(), y1(), x2(), y2(), color)
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_clear(j: *mut c_void) {
    let j = j as *mut jwindow;
    let x1 = frame_left();
    let y1 = frame_top();
    let x2 = (*j).l - frame_right() - 1;
    let y2 = (*j).h - frame_bottom() - 1;
    image_bar((*j).screen as *mut c_void, x1 as i16, y1 as i16, x2 as i16, y2 as i16, 0);
}
#[no_mangle]
pub unsafe extern "C" fn abuse_console_jwin_screen(j: *mut c_void) -> *mut c_void { (*(j as *mut jwindow)).screen as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_console_wm_black(wm: *mut c_void) -> i32 { (*(wm as *mut window_manager)).bk }
#[no_mangle]
pub unsafe extern "C" fn abuse_console_font_width(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).tl }
#[no_mangle]
pub unsafe extern "C" fn abuse_console_font_height(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).th }
/// JCFont::put_char(im, x, y, (char)ch) with the default color -1
#[no_mangle]
pub unsafe extern "C" fn abuse_console_font_put_char(f: *mut c_void, im: *mut c_void, x: i32, y: i32, ch: i32) {
    jcfont_put_char(f, im, x, y, ch as i8, -1);
}
#[no_mangle]
pub unsafe extern "C" fn abuse_console_image_bar(im: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32, c: i32) {
    image_bar(im, x1 as i16, y1 as i16, x2 as i16, y2 as i16, c as u8);
}
#[no_mangle]
pub unsafe extern "C" fn abuse_console_image_set_clip(im: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32) {
    image_set_clip(im, x1 as i16, y1 as i16, x2 as i16, y2 as i16);
}

/// console::screen_w() = w*fnt->width(); (was shim/common/tramp_chat.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_console_screen_w(c: *mut console) -> i32 {
    (*c).w.wrapping_mul((*((*c).fnt as *mut crate::types::fonts::JCFont)).tl)
}
/// console::screen_h() = h*fnt->height(); (was shim/common/tramp_chat.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_console_screen_h(c: *mut console) -> i32 {
    (*c).h.wrapping_mul((*((*c).fnt as *mut crate::types::fonts::JCFont)).th)
}

// ---- console and shell_term constructors/destructors, shell_term's vtable and entry points (were in
// shim/console.cc). console is not virtual; shell_term's vptr is at 0 and its console base at 4. ----
pub(crate) unsafe extern "C" fn console_ctor_c2(this: *mut console, wm: *mut c_void, font: *mut c_void, width: i32, height: i32, name: *mut c_char) {
    abuse_console_init(this, wm, font, width, height, name)
}
pub unsafe extern "C" fn console_ctor_c1(this: *mut console, wm: *mut c_void, font: *mut c_void, width: i32, height: i32, name: *mut c_char) {
    abuse_console_init(this, wm, font, width, height, name)
}
pub unsafe extern "C" fn console_dtor_d2(this: *mut console) {
    abuse_console_dtor(this)
}
#[export_name = "_ZN7consoleD1Ev"]
pub unsafe extern "C" fn console_dtor_d1(this: *mut console) {
    abuse_console_dtor(this)
}

/// shell_term's vtable: prompt, execute (its only virtuals; console has none).
#[repr(C)]
pub struct ShellTermVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub prompt: unsafe extern "C" fn(*mut c_void),
    pub execute: unsafe extern "C" fn(*mut c_void, *mut c_char),
}
unsafe impl Sync for ShellTermVt {}
impl ShellTermVt {
    pub fn vptr(&'static self) -> *const c_void {
        (self as *const ShellTermVt as *const u8).wrapping_add(8) as *const c_void
    }
}
unsafe extern "C" fn shell_prompt_slot(this: *mut c_void) {
    abuse_shell_term_prompt(this as *mut shell_term)
}
unsafe extern "C" fn shell_execute_slot(this: *mut c_void, st: *mut c_char) {
    abuse_shell_term_execute(this as *mut shell_term, st)
}
pub static SHELL_TERM_VT: ShellTermVt = ShellTermVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    prompt: shell_prompt_slot,
    execute: shell_execute_slot,
};

/// `shell_term::shell_term(WM, font, width, height, Name) : console(...)`: the console base at offset 4, then the vptr.
pub unsafe extern "C" fn shell_term_ctor_c2(this: *mut shell_term, wm: *mut c_void, font: *mut c_void, width: i32, height: i32, name: *mut c_char) {
    console_ctor_c2(&raw mut (*this).base, wm, font, width, height, name);
    (*this).vptr = SHELL_TERM_VT.vptr();
    abuse_shell_term_init(this)
}
pub unsafe extern "C" fn shell_term_ctor_c1(this: *mut shell_term, wm: *mut c_void, font: *mut c_void, width: i32, height: i32, name: *mut c_char) {
    shell_term_ctor_c2(this, wm, font, width, height, name)
}
pub unsafe extern "C" fn shell_term_prompt_x(this: *mut shell_term) {
    abuse_shell_term_prompt(this)
}
pub unsafe extern "C" fn shell_term_execute_x(this: *mut shell_term, st: *mut c_char) {
    abuse_shell_term_execute(this, st)
}

