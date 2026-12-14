//! abuse/src/menu.c -- literal port of tint_area, darken_area, dark_wiget, men_str, menu, draw_vol (and its
//! sfx/music wrappers), create_volume_window, save_difficulty, show_sell, menu_handler, load_icon,
//! make_default_buttons, make_conditional_buttons and main_menu. The global `volume_window` and `current_demo`
//! live here. C++ objects created or destroyed here (image, time_marker, ico_button, ico_switch_button,
//! info_field, input_manager, net_configuration) are built by shim/common/tramp_menu.cc; inline members of
//! window_manager, JCFont, the_game and net_configuration are read through trampolines or the mirrors in
//! types/. Non-inline C++ methods are called by their mangled names.
//! Integer rules: `long` is i32; `xres`/`yres` are unsigned, so `xres/2-20` wraps as u32 and is then converted
//! to int as the C++ does; `strlen` is size_t (u32). Argument order: g++ -m32 evaluates call arguments right to
//! left (checked with objdump on menu.o: the nested load_icon calls of make_default_buttons run 10, 9, 8, 3).
//! x87: time_marker::diff_time returns its double in st(0) unrounded, and menu.o uses it in two places without
//! storing it: `(int)(diff*1000)` (fmuls + fistpl, chop) in menu() and `diff > 10` (fcomip against 10.0f) in
//! main_menu(). Both are done in asm (diff_mul1000_trunc, diff_gt_10) so the value stays on the x87 stack.
//! C++ bugs kept: create_volume_window builds u_d with the "u_u" name (the down-arrow reuses the up image);
//! menu_handler's EV_CLOSE_WINDOW case compares ev.window with volume_window, so a NULL event window matches
//! when no volume window is open and then calls close_window(NULL) (crash in both builds, not reachable in the
//! game); men_str calls exit(0) on a non-string option; menu() with ESC sets choice=-1 and then, in the same
//! iteration, the colour-cycle branch calls nth(-1, args): a Lisp error (lbreak) in both builds whenever that
//! branch runs (the selftest therefore never sends ESC to menu()).
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use core::arch::asm;
use core::ffi::{c_char, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::cons_cell::cons_cell;
use crate::types::event::event;
use crate::types::filter::color_filter;
use crate::types::ico_button::ico_button;
use crate::types::ico_switch_button::ico_switch_button;
use crate::types::ifield::ifield;
use crate::types::image::{image, image_descriptor, palette};
use crate::types::jwindow::jwindow;
use crate::types::time_marker::time_marker;
use crate::types::view::view;
use crate::types::window_manager::window_manager;

// event.hpp / keys.hpp / lisp.hpp / specs.hpp / sound.hpp / game.hpp / netcfg.hpp / demo.hpp / id.hpp (values probed with g++ -m32)
const EV_MOUSE_MOVE: i32 = 1;
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;
const EV_CLOSE_WINDOW: i32 = 256;
const EV_MESSAGE: i32 = 1024;
const EV_SPURIOUS: i32 = 32;
const JK_ENTER: i32 = 13;
const JK_ESC: i32 = 27;
const JK_UP: i32 = 256;
const JK_DOWN: i32 = 257;
const L_CONS_CELL: i32 = 1;
const L_STRING: i32 = 6;
const PERM_SPACE: i32 = 0;
const SPEC_IMAGE: i32 = 4;
const SPEC_EXTERN_SFX: i32 = 11;
const SFX_INITIALIZED: i32 = 1;
const RUN_STATE: i32 = 0;
const SCENE_STATE: i32 = 7;
const NET_SERVER: i32 = 1;
const NET_CLIENT: i32 = 2;
const DEMO_PLAYING: i32 = 2;
const ID_NULL: i32 = 0;
const ID_LIGHT_OFF: i32 = 3393;
const ID_RETURN: i32 = 3314;
const ID_START_GAME: i32 = 3387;
const ID_LOAD_PLAYER_GAME: i32 = 3200;
const ID_VOLUME: i32 = 3299;
const ID_MEDIUM: i32 = 3389;
const ID_HARD: i32 = 3390;
const ID_EXTREME: i32 = 3391;
const ID_EASY: i32 = 3388;
const ID_NETWORKING: i32 = 3316;
const ID_SHOW_SELL: i32 = 3315;
const ID_QUIT: i32 = 3312;
const ID_SFX_UP: i32 = 3300;
const ID_SFX_DOWN: i32 = 3301;
const ID_MUSIC_UP: i32 = 3302;
const ID_MUSIC_DOWN: i32 = 3303;

/// `jwindow *volume_window=NULL;`  // menu.c:22
#[no_mangle]
pub static mut volume_window: *mut jwindow = null_mut();

/// `void *current_demo=NULL;`  // menu.c:580
#[no_mangle]
pub static mut current_demo: *mut c_void = null_mut();

extern "C" {
    #[link_name = "_ZN13event_handler13event_waitingEv"] fn ev_waiting(this: *mut c_void) -> i32;
    static mut screen: *mut image;                 // video.c
    static mut pal: *mut palette;                  // loader2.c
    static mut color_table: *mut color_filter;     // loader2.c
    static mut eh: *mut window_manager;            // game.c
    static mut the_game: *mut c_void;              // game.c (game *)
    static mut prop: *mut c_void;                  // loader2.c (property_manager *)
    static mut player_list: *mut view;             // view.c
    static mut current_level: *mut c_void;         // level.hpp (level *)
    static mut current_song: *mut c_void;          // loader2.c (song *)
    static mut current_space: i32;                 // lisp.c
    static mut sfx_volume: i32;                    // loader2.c
    static mut music_volume: i32;
    static mut sound_avail: i32;
    static mut title_screen: i32;                  // loader2.hpp
    static mut c_normal: i32;
    static mut registered: i32;                    // clisp.c
    static mut xres: u32;                          // video.hpp
    static mut yres: u32;
    static mut level_file: [c_char; 100];          // dev.c
    static mut cash: u8;                           // cache.c: cache_list cash, only its address is used
    static mut demo_man: u8;                       // demo.c: demo_manager demo_man, only its address is used
    static mut main_net_cfg: *mut c_void;          // netcfg.hpp (net_configuration *)
    static mut prot: *mut c_void;                  // net_protocol *prot
    static mut l_difficulty: *mut c_void;          // lisp.c
    static mut l_extreme: *mut c_void;
    static mut l_hard: *mut c_void;
    static mut l_easy: *mut c_void;
    static mut l_medium: *mut c_void;
    static mut l_undefined: *mut c_void;

    fn printf(fmt: *const c_char, ...) -> i32;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> i32;
    fn fprintf(fp: *mut c_void, fmt: *const c_char, ...) -> i32;
    fn fclose(fp: *mut c_void) -> i32;
    fn strlen(s: *const c_char) -> usize;
    fn exit(code: i32) -> !;

    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const c_char, ...);
    #[link_name = "_Z9open_FILEPcS_"]
    fn open_file(filename: *const c_char, mode: *const c_char) -> *mut c_void;
    #[link_name = "_Z10milli_waitj"]
    fn milli_wait(ms: u32);
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_Z12frame_bottomv"]
    fn frame_bottom() -> i32;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z11frame_rightv"]
    fn frame_right() -> i32;
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *const c_char) -> *mut c_char;
    #[link_name = "_Z12confirm_quitv"]
    fn confirm_quit() -> i32;
    #[link_name = "_Z14show_load_iconv"]
    fn show_load_icon() -> i32;
    #[link_name = "_Z9load_gameiPc"]
    fn load_game(n: i32, name: *mut c_char) -> i32;
    #[link_name = "_Z13gamma_correctRP7palettei"]
    fn gamma_correct(p: *mut *mut palette, steps: i32);
    #[link_name = "_Z7fade_inP5imagei"]
    fn fade_in(im: *mut image, steps: i32);
    #[link_name = "_Z8fade_outi"]
    fn fade_out(steps: i32);

    // lisp (lisp.hpp / lisp2.hpp)
    #[link_name = "_Z4lcarPv"]
    fn lcar(x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z3nthiPv"]
    fn nth(n: i32, x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z11list_lengthPv"]
    fn list_length(x: *mut c_void) -> i32;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(x: *mut c_void) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(x: *mut c_void) -> *mut c_char;
    #[link_name = "_Z6lprintPv"]
    fn lprint(x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(x: *mut c_void) -> *mut c_void;
    #[link_name = "_Z16set_symbol_valuePvS_"]
    fn set_symbol_value(sym: *mut c_void, val: *mut c_void) -> *mut c_void;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *const c_char) -> *mut c_void;
    #[link_name = "_Z7compileRPc"]
    fn compile(prog: *mut *mut c_char) -> *mut c_void;

    // C++ methods, called by their mangled names (this first)
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN5image4lineEssssh"]
    fn image_line(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9rectangleEssssh"]
    fn image_rectangle(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN5image4copyEv"]
    fn image_copy(this: *mut image) -> *mut image;
    #[link_name = "_ZN5image8put_partEPS_ssssssc"]
    fn image_put_part(this: *mut image, dst: *mut image, x: i16, y: i16, x1: i16, y1: i16, x2: i16, y2: i16, transparent: i8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, dst: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut c_void, dst: *mut image, x: i32, y: i32, st: *mut c_char, color: i32);
    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: *mut c_void, filename: *const c_char, name: *const c_char, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut image;
    #[link_name = "_ZN10cache_list10reg_objectEPcPvii"]
    fn cache_reg_object(this: *mut c_void, filename: *const c_char, se: *mut c_void, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3sfxEi"]
    fn cache_sfx(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_ZN12sound_effect4playEiii"]
    fn sound_play(this: *mut c_void, volume: i32, pitch: i32, panpot: i32);
    #[link_name = "_ZN4song10set_volumeEi"]
    fn song_set_volume(this: *mut c_void, volume: i32);
    #[link_name = "_ZN16property_manager3getEPcd"]
    fn property_get(this: *mut c_void, name: *const c_char, def: f64) -> f64;
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn window_new_window(this: *mut window_manager, x: i32, y: i32, l: i32, h: i32, fields: *mut ifield, name: *mut c_char) -> *mut jwindow;
    #[link_name = "_ZN14window_manager10grab_focusEP7jwindow"]
    fn window_grab_focus(this: *mut window_manager, j: *mut jwindow);
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn window_close_window(this: *mut window_manager, j: *mut jwindow);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn window_flush_screen(this: *mut window_manager);
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn window_get_event(this: *mut window_manager, ev: *mut event);
    #[link_name = "_ZN13input_manager19allow_no_selectionsEv"]
    fn input_allow_no_selections(this: *mut c_void);
    #[link_name = "_ZN13input_manager13clear_currentEv"]
    fn input_clear_current(this: *mut c_void);
    #[link_name = "_ZN13input_manager6redrawEv"]
    fn input_redraw(this: *mut c_void);
    #[link_name = "_ZN13input_manager12handle_eventER5eventP7jwindowP14window_manager"]
    fn input_handle_event(this: *mut c_void, ev: *mut event, j: *mut jwindow, wm: *mut window_manager);
    #[link_name = "_ZN4game4drawEi"]
    fn game_draw(this: *mut c_void, scene: i32);
    #[link_name = "_ZN4game9set_stateEi"]
    fn game_set_state(this: *mut c_void, state: i32);
    #[link_name = "_ZN4game10load_levelEPc"]
    fn game_load_level(this: *mut c_void, name: *mut c_char);
    #[link_name = "_ZN4game11end_sessionEv"]
    fn game_end_session(this: *mut c_void);
    #[link_name = "_ZN4view12reset_playerEv"]
    fn view_reset_player(this: *mut view);
    #[link_name = "_ZN17net_configuration5inputEv"]
    fn net_input(this: *mut c_void) -> i32;
    #[link_name = "_ZN17net_configuration13restart_stateEv"]
    fn net_restart_state(this: *mut c_void) -> i32;
    #[link_name = "_ZN12demo_manager9set_stateENS_10demo_stateEPc"]
    fn demo_set_state(this: *mut c_void, state: i32, filename: *mut c_char) -> i32;
    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_marker_ctor(this: *mut time_marker);
    #[link_name = "_ZN11time_marker8get_timeEv"]
    fn time_marker_get_time(this: *mut time_marker);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn time_marker_diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;

}

// ---- small helpers -------------------------------------------------------------------------------------

#[inline]
unsafe fn cash_ptr() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}

#[inline]
unsafe fn cash_img(id: i32) -> *mut image {
    cache_img(cash_ptr(), id)
}

#[inline]
unsafe fn cash_reg(filename: &[u8], name: &[u8], ty: i32, rm: i32) -> i32 {
    cache_reg(cash_ptr(), filename.as_ptr() as *const c_char, name.as_ptr() as *const c_char, ty, rm)
}

// image::width()/height() return short; the int expressions widen them
#[inline]
unsafe fn width_of(im: *mut image) -> i32 {
    (*im).w as i32
}
#[inline]
unsafe fn height_of(im: *mut image) -> i32 {
    (*im).h as i32
}

// image::add_dirty (image.hpp): `if (special) special->add_dirty(x1,y1,x2,y2);`
#[inline]
unsafe fn add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*im).special.is_null() {
        image_descriptor_add_dirty((*im).special, x1, y1, x2, y2);
    }
}

// filter.hpp:33  color_filter::lookup_color (inline; color_table is the only member)
#[inline]
unsafe fn lookup_color(r: i32, g: i32, b: i32) -> u8 {
    let t = (*color_table).color_table;
    *t.offset(r.wrapping_mul(32 * 32).wrapping_add(g.wrapping_mul(32)).wrapping_add(b) as isize)
}

// window_manager::medium_color() / dark_color() / bright_color() / black() (jwindow.hpp: med, low, hi, bk)
#[inline]
unsafe fn med_color() -> i32 {
    (*eh).med
}
#[inline]
unsafe fn dark_color() -> i32 {
    (*eh).low
}
#[inline]
unsafe fn bright_color() -> i32 {
    (*eh).hi
}
#[inline]
unsafe fn black_color() -> i32 {
    (*eh).bk
}

// palette::addr() (palette.hpp:34) returns the colour table as bytes
#[inline]
unsafe fn pal_addr() -> *mut u8 {
    (*pal).pal as *mut u8
}

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL;  CAR/CDR are the cons_cell fields
#[inline]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}
#[inline]
unsafe fn car(c: *mut c_void) -> *mut c_void {
    (*(c as *mut cons_cell)).car
}
#[inline]
unsafe fn cdr(c: *mut c_void) -> *mut c_void {
    (*(c as *mut cons_cell)).cdr
}

// `prop->getd(name, def)` (property.hpp:14): `(int)get(name,def)`, the int default converted to double
#[inline]
unsafe fn getd(name: &[u8], def: i32) -> i32 {
    property_get(prop, name.as_ptr() as *const c_char, def as f64) as i32
}

// DEFINEDP(x) is `x != l_undefined`
#[inline]
unsafe fn defined(x: *mut c_void) -> bool {
    x != l_undefined
}

// ---- x87 helpers: diff_time's double stays in st(0), as menu.o uses it ---------------------------------

#[repr(C)]
struct DiffCtx {
    this: *mut time_marker,
    other: *mut time_marker,
    k: f32,   // 1000.0f (menu.o: fmuls 1000.0f) or 10.0f (main_menu: flds 10.0f)
    out: i32,
}

/// `(int)(this->diff_time(other)*1000)`  // menu.c:209 (menu.o: fmuls, fistpl with chop)
/// NaN, infinities and out-of-range values give 0x80000000 (fisttp, as fistpl).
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

/// `this->diff_time(other)>10`  // menu.c:735 (menu.o: flds 10.0f; fxch; fcomip; jbe) -- false for NaN
#[inline(always)]
unsafe fn diff_gt_10(this: *mut time_marker, other: *mut time_marker) -> bool {
    let mut c = DiffCtx { this, other, k: 10.0, out: 0 };
    let f = time_marker_diff_time as *const ();
    asm!(
        "push dword ptr [{c}+4]",
        "push dword ptr [{c}]",
        "call {f}",
        "add esp, 8",
        "fld dword ptr [{c}+8]",        // st0 = 10.0, st1 = diff
        "fxch st(1)",                   // st0 = diff, st1 = 10.0
        "fcomip st, st(1)",             // compare diff with 10.0, pop
        "fstp st(0)",                   // pop 10.0
        "seta byte ptr [{c}+12]",       // diff > 10 (CF=0 and ZF=0; unordered gives CF=1)
        c = in(reg) &mut c as *mut DiffCtx,
        f = in(reg) f,
        out("eax") _, out("ecx") _, out("edx") _,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
    );
    c.out != 0
}

// ---- tint_area / darken_area / dark_wiget ----------------------------------------------------------------

/// `void tint_area(int x1, int y1, int x2, int y2, int r_to, int g_to, int b_to, int percent)`  // menu.c:27
/// percent is 0..256
#[export_name = "_Z9tint_areaiiiiiiii"]
pub unsafe extern "C" fn tint_area(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, r_to: i32, g_to: i32, b_to: i32, mut percent: i32) {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if x1 < cx1 as i32 { x1 = cx1 as i32; }
    if y1 < cy1 as i32 { y1 = cy1 as i32; }
    if x2 > cx2 as i32 { x2 = cx2 as i32; }
    if y2 > cy2 as i32 { y2 = cy2 as i32; }
    if x2 < x1 || y2 < y1 { return; }

    percent = 256 - percent;

    let mut y = y1;
    while y <= y2 {
        // image::scan_line(short y) { return data+y*w; } (the argument is converted to short)
        let line = (*screen).data.offset((y as i16 as i32).wrapping_mul((*screen).w as i32) as isize);
        let mut sl = line.offset(x1 as isize);
        let mut x = x1;
        while x <= x2 {
            let paddr = pal_addr().offset((*sl as i32).wrapping_mul(3) as isize);
            let r = (((*paddr.offset(0) as i32) - r_to).wrapping_mul(percent) / 256 + r_to) as u8;
            let g = (((*paddr.offset(1) as i32) - g_to).wrapping_mul(percent) / 256 + g_to) as u8;
            let b = (((*paddr.offset(2) as i32) - b_to).wrapping_mul(percent) / 256 + b_to) as u8;
            *sl = lookup_color((r >> 3) as i32, (g >> 3) as i32, (b >> 3) as i32);
            x += 1;
            sl = sl.offset(1);
        }
        y += 1;
    }
    add_dirty(screen, x1, y1, x2, y2);
}

/// `void darken_area(int x1, int y1, int x2, int y2, int amount)`  // menu.c:55
#[export_name = "_Z11darken_areaiiiii"]
pub unsafe extern "C" fn darken_area(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32, amount: i32) {
    let mut cx1: i16 = 0;
    let mut cy1: i16 = 0;
    let mut cx2: i16 = 0;
    let mut cy2: i16 = 0;
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    if x1 < cx1 as i32 { x1 = cx1 as i32; }
    if y1 < cy1 as i32 { y1 = cy1 as i32; }
    if x2 > cx2 as i32 { x2 = cx2 as i32; }
    if y2 > cy2 as i32 { y2 = cy2 as i32; }
    if x2 < x1 || y2 < y1 { return; }

    let mut y = y1;
    while y <= y2 {
        let line = (*screen).data.offset((y as i16 as i32).wrapping_mul((*screen).w as i32) as isize);
        let mut sl = line.offset(x1 as isize);
        let mut x = x1;
        while x <= x2 {
            let paddr = pal_addr().offset((*sl as i32).wrapping_mul(3) as isize);
            let r = ((*paddr.offset(0) as i32).wrapping_mul(amount) / 256) as u8;
            let g = ((*paddr.offset(1) as i32).wrapping_mul(amount) / 256) as u8;
            let b = ((*paddr.offset(2) as i32).wrapping_mul(amount) / 256) as u8;
            *sl = lookup_color((r >> 3) as i32, (g >> 3) as i32, (b >> 3) as i32);
            x += 1;
            sl = sl.offset(1);
        }
        y += 1;
    }
    add_dirty(screen, x1, y1, x2, y2);
}

/// `void dark_wiget(int x1, int y1, int x2, int y2, int br, int dr, int amount)`  // menu.c:81
#[export_name = "_Z10dark_wigetiiiiiii"]
pub unsafe extern "C" fn dark_wiget(x1: i32, y1: i32, x2: i32, y2: i32, br: i32, dr: i32, amount: i32) {
    add_dirty(screen, x1, y1, x2, y2);
    image_line(screen, x1 as i16, y1 as i16, x1 as i16, y2 as i16, br as u8);
    image_line(screen, (x1 + 1) as i16, y1 as i16, x2 as i16, y1 as i16, br as u8);
    image_line(screen, x2 as i16, (y1 + 1) as i16, x2 as i16, y2 as i16, dr as u8);
    image_line(screen, (x1 + 1) as i16, y2 as i16, x2 as i16, y2 as i16, dr as u8);
    darken_area(x1 + 1, y1 + 1, x2 - 1, y2 - 1, amount);
}

// ---- men_str / menu ------------------------------------------------------------------------------------

/// `char *men_str(void *arg)`  // menu.c:91
#[export_name = "_Z7men_strPv"]
pub unsafe extern "C" fn men_str(arg: *mut c_void) -> *mut c_char {
    match item_type(arg) {
        L_STRING => {
            return lstring_value(arg);
        }
        L_CONS_CELL => {
            return lstring_value(car(arg));
        }
        _ => {
            lprint(arg);
            printf(b" is not a valid menu option\n\0".as_ptr() as *const c_char);
            exit(0);
        }
    }
    #[allow(unreachable_code)]
    null_mut()
}

/// `void main_menu();`  // menu.c:109, defined below

/// `int menu(void *args, JCFont *font)`  // menu.c:111  (returns -1 on esc)
#[export_name = "_Z4menuPvP6JCFont"]
pub unsafe extern "C" fn menu(mut args: *mut c_void, font: *mut c_void) -> i32 {
    main_menu();
    let mut title: *mut c_char = null_mut();
    if !(car(args).is_null()) {
        title = lstring_value(car(args));
    }
    let def = lcar(lcdr(lcdr(args)));
    args = car(cdr(args));

    let options = list_length(args);
    let mut maxw: i32 = 0;
    let mh = (abuse_menu_font_height(font) + 1).wrapping_mul(options).wrapping_add(10);

    let mut c = args;
    while !c.is_null() {
        if strlen(men_str(car(c))) > maxw as u32 as usize {
            maxw = strlen(men_str(car(c))) as u32 as i32;
        }
        c = cdr(c);
    }

    let mw = abuse_menu_font_width(font).wrapping_mul(maxw).wrapping_add(20);
    let mx = width_of(screen) / 2 - mw / 2;
    let my = height_of(screen) / 2 - mh / 2;

    add_dirty(screen, mx, my, mx + mw - 1, my + mh - 1);

    if !title.is_null() {
        let tl = (strlen(title) as u32).wrapping_mul(abuse_menu_font_width(font) as u32) as i32;
        let tx = width_of(screen) / 2 - tl / 2;
        dark_wiget(tx - 2, my - abuse_menu_font_height(font) - 4, tx + tl + 2, my - 2, med_color(), dark_color(), 180);
        jcfont_put_string(font, screen, tx + 1, my - abuse_menu_font_height(font) - 2, title, bright_color());
    }

    dark_wiget(mx, my, mx + mw - 1, my + mh - 1, med_color(), dark_color(), 200);

    let mut y = my + 5;
    c = args;
    while !c.is_null() {
        let ms = men_str(car(c));
        jcfont_put_string(font, screen, mx + 10 + 1, y + 1, ms, black_color());
        jcfont_put_string(font, screen, mx + 10, y, ms, bright_color());
        y += abuse_menu_font_height(font) + 1;
        c = cdr(c);
    }

    window_flush_screen(eh);
    let mut ev_buf = MaybeUninit::<event>::uninit();
    let ev = ev_buf.as_mut_ptr();
    (*ev).ty = EV_SPURIOUS;                       // event() { type=EV_SPURIOUS; }
    let mut choice: i32 = 0;
    let mut done: i32 = 0;
    let bh = abuse_menu_font_height(font) + 3;
    let save = abuse_menu_new_image((mw - 2) as i16, bh as i16);
    let mut color: i32 = 128;
    let mut cdir: i32 = 50;

    let mut last_color_time: *mut time_marker = null_mut();
    if !(def.is_null()) {
        choice = lnumber_value(def);
    }
    loop {
        window_flush_screen(eh);
        if abuse_menu_event_waiting() != 0 {
            window_get_event(eh, ev);
            if (*ev).ty == EV_KEY {
                match (*ev).key {
                    JK_ESC => {
                        choice = -1;
                        done = 1;
                    }
                    JK_ENTER => {
                        done = 1;
                    }
                    JK_DOWN => {
                        if choice < options - 1 {
                            choice += 1;
                        } else {
                            choice = 0;
                        }
                    }
                    JK_UP => {
                        if choice > 0 {
                            choice -= 1;
                        } else {
                            choice = options - 1;
                        }
                    }
                    _ => {}
                }
            } else if (*ev).ty == EV_MOUSE_BUTTON && (*ev).mouse_button != 0 {
                if (*ev).mouse_move_x > mx && (*ev).mouse_move_x < mx + mw && (*ev).mouse_move_y > my
                    && (*ev).mouse_move_y < my + mh
                {
                    let mut msel = ((*ev).mouse_move_y - my) / (abuse_menu_font_height(font) + 1);
                    if msel >= options {
                        msel = options - 1;
                    }
                    if msel == choice {
                        done = 1;
                    } else {
                        choice = msel;
                    }
                }
            }
        }

        let mut cur_buf = MaybeUninit::<time_marker>::uninit();
        let cur_time = cur_buf.as_mut_ptr();
        time_marker_ctor(cur_time);
        if last_color_time.is_null() || diff_mul1000_trunc(cur_time, last_color_time) > 120 {
            if !last_color_time.is_null() {
                abuse_menu_delete_time_marker(last_color_time);
            }
            last_color_time = abuse_menu_new_time_marker();

            let by1 = (abuse_menu_font_height(font) + 1).wrapping_mul(choice).wrapping_add(my + 5 - 2);
            let by2 = by1 + bh - 1;

            image_put_part(screen, save, 0, 0, (mx + 1) as i16, by1 as i16, (mx + mw - 2) as i16, by2 as i16, 0);
            tint_area(mx + 1, by1, mx + mw - 2, by2, 63, 63, 63, color);

            let cur = men_str(nth(choice, args));
            jcfont_put_string(font, screen, mx + 10 + 1, by1 + 3, cur, black_color());
            jcfont_put_string(font, screen, mx + 10, by1 + 2, cur, bright_color());
            image_rectangle(screen, (mx + 1) as i16, by1 as i16, (mx + mw - 2) as i16, by2 as i16, bright_color() as u8);

            color += cdir;

            if color < 12 || color > 256 {
                cdir = cdir.wrapping_neg();
                color += cdir;
            }
            window_flush_screen(eh);
            image_put_image(save, screen, (mx + 1) as i16, by1 as i16, 0);
        } else {
            milli_wait(10);
        }

        if done != 0 {
            break;
        }
    }
    if !last_color_time.is_null() {
        abuse_menu_delete_time_marker(last_color_time);
    }
    abuse_menu_delete_image(save);
    game_draw(the_game, (abuse_menu_game_state() == SCENE_STATE) as i32);

    if choice != -1 {
        let val = nth(choice, args);
        if item_type(val) == L_CONS_CELL {
            // is there another value that the user want us to return?
            return lnumber_value(lcdr(val));
        }
    }
    choice
}

// ---- volume window -------------------------------------------------------------------------------------

/// `static void draw_vol(image *screen, int x1, int y1, int x2, int y2, int t, int max, int c1, int c2, int slider)`  // menu.c:253
unsafe fn draw_vol(dst: *mut image, x1: i32, y1: i32, x2: i32, y2: i32, t: i32, max: i32, _c1: i32, c2: i32, slider: i32) {
    let mut dx = x1.wrapping_add(t.wrapping_mul(x2.wrapping_sub(x1)) / max);
    if t != 0 {
        image_put_image(cash_img(slider), dst, x1 as i16, y1 as i16, 0);
    } else {
        dx -= 1;
    }

    if dx < x2 {
        image_bar(dst, (dx + 1) as i16, y1 as i16, x2 as i16, y2 as i16, c2 as u8);
    }
}

/// `static void draw_sfx_vol(int slider)`  // menu.c:267
unsafe fn draw_sfx_vol(slider: i32) {
    let c2 = palette_find_closest(pal, 40, 0, 0);
    let c1 = palette_find_closest(pal, 200, 75, 19);
    draw_vol((*volume_window).screen, 6, 16, 34, 22, sfx_volume, 127, c1, c2, slider);
}

/// `static void draw_music_vol(int slider)`  // menu.c:273
unsafe fn draw_music_vol(slider: i32) {
    let c2 = palette_find_closest(pal, 40, 0, 0);
    let c1 = palette_find_closest(pal, 255, 0, 0);
    draw_vol((*volume_window).screen, 6, 61, 34, 67, music_volume, 127, c1, c2, slider);
}

/// `static void create_volume_window()`  // menu.c:279
unsafe fn create_volume_window() {
    let ff: &[u8] = b"art/frame.spe\0";
    let t = SPEC_IMAGE;
    let u_u = cash_reg(ff, b"u_u\0", t, 1);
    let u_d = cash_reg(ff, b"u_u\0", t, 1);     // C++ bug kept: the down arrow uses the "u_u" image
    let u_ua = cash_reg(ff, b"u_ua\0", t, 1);
    let u_da = cash_reg(ff, b"u_da\0", t, 1);

    let d_u = cash_reg(ff, b"d_u\0", t, 1);
    let d_d = cash_reg(ff, b"d_u\0", t, 1);     // same bug for the down button
    let d_ua = cash_reg(ff, b"d_ua\0", t, 1);
    let d_da = cash_reg(ff, b"d_da\0", t, 1);
    let slider = cash_reg(ff, b"volume_slide\0", t, 1);

    // The C++ arguments are evaluated right to left: the ifield chain first, then the frame sizes, then the
    // two prop->getd calls. The chain is built innermost first, the same order.
    let music_text = symbol_str(b"MUSICv\0".as_ptr() as *const c_char);
    let e = abuse_menu_new_info_field(10, 86, 0, music_text, null_mut()) as *mut ifield;
    let d = abuse_menu_new_ico_button_def(21, 72, ID_MUSIC_UP, u_u, u_d, u_ua, u_da, e) as *mut ifield;
    let c = abuse_menu_new_ico_button_def(10, 72, ID_MUSIC_DOWN, d_u, d_d, d_ua, d_da, d) as *mut ifield;
    let sfx_text = symbol_str(b"SFXv\0".as_ptr() as *const c_char);
    let b = abuse_menu_new_info_field(15, 42, 0, sfx_text, c) as *mut ifield;
    let a = abuse_menu_new_ico_button_def(21, 27, ID_SFX_UP, u_u, u_d, u_ua, u_da, b) as *mut ifield;
    let chain = abuse_menu_new_ico_button_def(10, 27, ID_SFX_DOWN, d_u, d_d, d_ua, d_da, a) as *mut ifield;

    let h_frame = 41 - frame_left() - frame_right() - 2;
    let v_frame = 101 - frame_top() - frame_bottom();
    let vy = getd(b"volume_y\0", (yres / 2).wrapping_sub(50) as i32);
    let vx = getd(b"volume_x\0", (xres / 2).wrapping_sub(20) as i32);
    volume_window = window_new_window(eh, vx, vy, h_frame, v_frame, chain, null_mut());

    let vc = cash_reg(ff, b"vcontrol\0", t, 1);
    image_put_image(cash_img(vc), (*volume_window).screen, 0, 0, 0);
    draw_music_vol(slider);
    draw_sfx_vol(slider);
    input_redraw((*volume_window).inm);
    window_grab_focus(eh, volume_window);
    window_flush_screen(eh);

    input_allow_no_selections((*volume_window).inm);
    input_clear_current((*volume_window).inm);

    let mut ev_buf = MaybeUninit::<event>::uninit();
    let ev = ev_buf.as_mut_ptr();
    (*ev).ty = EV_SPURIOUS;
    loop {
        loop {
            window_get_event(eh, ev);
            if !((*ev).ty == EV_MOUSE_MOVE && abuse_menu_event_waiting() != 0) {
                break;
            }
        }
        window_flush_screen(eh);
        if (*ev).ty == EV_MESSAGE {
            match (*ev).message_id {
                ID_SFX_UP => {
                    if !volume_window.is_null() {
                        sfx_volume += 16;
                        if sfx_volume > 127 {
                            sfx_volume = 127;
                        }
                        draw_sfx_vol(slider);
                        let s = b"sfx/ambtech1.wav\0";
                        if sound_avail & SFX_INITIALIZED != 0 {
                            let id = cash_reg(s, s, SPEC_EXTERN_SFX, 1);
                            sound_play(cache_sfx(cash_ptr(), id), sfx_volume, 128, 128);
                        }
                    }
                }
                ID_SFX_DOWN => {
                    if !volume_window.is_null() {
                        sfx_volume -= 16;
                        if sfx_volume < 0 {
                            sfx_volume = 0;
                        }
                        draw_sfx_vol(slider);
                        let s = b"sfx/ambtech1.wav\0";
                        if sound_avail & SFX_INITIALIZED != 0 {
                            let id = cash_reg(s, s, SPEC_EXTERN_SFX, 1);
                            sound_play(cache_sfx(cash_ptr(), id), sfx_volume, 128, 128);
                        }
                    }
                }
                ID_MUSIC_UP => {
                    if !volume_window.is_null() {
                        music_volume += 16;
                        if music_volume > 127 {
                            music_volume = 127;
                        }
                        draw_music_vol(slider);
                        if !current_song.is_null() {
                            song_set_volume(current_song, music_volume);
                        }
                    }
                }
                ID_MUSIC_DOWN => {
                    if !volume_window.is_null() {
                        music_volume -= 16;
                        if music_volume < 0 {
                            music_volume = 0;
                        }
                        draw_music_vol(slider);
                        if !current_song.is_null() {
                            song_set_volume(current_song, music_volume);
                        }
                    }
                }
                _ => {}
            }
        } else if (*ev).ty == EV_CLOSE_WINDOW || ((*ev).ty == EV_KEY && (*ev).key == JK_ESC) {
            window_close_window(eh, volume_window);
            volume_window = null_mut();
        }
        if volume_window.is_null() {
            break;
        }
    }
}

// ---- save / show_sell ----------------------------------------------------------------------------------

/// `void save_difficulty()`  // menu.c:399
#[export_name = "_Z15save_difficultyv"]
pub unsafe extern "C" fn save_difficulty() {
    let fp = open_file(b"hardness.lsp\0".as_ptr() as *const c_char, b"wb\0".as_ptr() as *const c_char);
    if fp.is_null() {
        dprintf(b"Unable to write to file hardness.lsp\n\0".as_ptr() as *const c_char);
    } else {
        fprintf(fp, b"(setf difficulty '\0".as_ptr() as *const c_char);
        if defined(symbol_value(l_difficulty)) {
            if symbol_value(l_difficulty) == l_extreme {
                fprintf(fp, b"extreme)\n\0".as_ptr() as *const c_char);
            } else if symbol_value(l_difficulty) == l_hard {
                fprintf(fp, b"hard)\n\0".as_ptr() as *const c_char);
            } else if symbol_value(l_difficulty) == l_easy {
                fprintf(fp, b"easy)\n\0".as_ptr() as *const c_char);
            } else {
                fprintf(fp, b"medium)\n\0".as_ptr() as *const c_char);
            }
        } else {
            fprintf(fp, b"medium)\n\0".as_ptr() as *const c_char);
        }
        fclose(fp);
    }
}

/// `void show_sell(int abortable)`  // menu.c:427
#[export_name = "_Z9show_selli"]
pub unsafe extern "C" fn show_sell(abortable: i32) {
    let mut ss = make_find_symbol(b"sell_screens\0".as_ptr() as *const c_char);
    if !defined(symbol_value(ss)) {
        let sp = current_space;
        current_space = PERM_SPACE;
        // menu.c:436 (the other two programs are commented out in the source)
        let mut prog: *mut c_char = b"((\"art/endgame.spe\" . \"credit\"))\0".as_ptr() as *mut c_char;
        set_symbol_value(ss, compile(&mut prog));
        current_space = sp;
    }

    if defined(symbol_value(ss)) {
        let blank = abuse_menu_new_image(2, 2);
        image_clear(blank, -1);                       // blank.clear()
        abuse_menu_set_mouse_shape(image_copy(blank), 0, 0);   // don't show mouse

        ss = symbol_value(ss);
        let mut quit = 0;
        while !ss.is_null() && quit == 0 {
            let im = cache_reg_object(cash_ptr(), b"art/help.spe\0".as_ptr() as *const c_char, car(ss), SPEC_IMAGE, 1);
            fade_in(cash_img(im), 16);

            let mut ev_buf = MaybeUninit::<event>::uninit();
            let ev = ev_buf.as_mut_ptr();
            (*ev).ty = EV_SPURIOUS;
            loop {
                window_flush_screen(eh);
                window_get_event(eh, ev);
                if (*ev).ty == EV_KEY {
                    break;
                }
            }
            if (*ev).key == JK_ESC && abortable != 0 {
                quit = 1;
            }
            fade_out(16);
            ss = cdr(ss);
        }
        abuse_menu_set_mouse_shape(image_copy(cash_img(c_normal)), 1, 1);
        abuse_menu_delete_image(blank);
    }
}

// ---- menu_handler --------------------------------------------------------------------------------------

/// `void menu_handler(event &ev, input_manager *inm)`  // menu.c:468
#[export_name = "_Z12menu_handlerR5eventP13input_manager"]
pub unsafe extern "C" fn menu_handler(ev: *mut event, inm: *mut c_void) {
    match (*ev).ty {
        EV_MESSAGE => {
            match (*ev).message_id {
                ID_LIGHT_OFF => {
                    if volume_window.is_null() {
                        gamma_correct(addr_of_mut!(pal), 1);
                    }
                }
                ID_RETURN => {
                    if volume_window.is_null() {
                        game_set_state(the_game, RUN_STATE);
                    }
                }
                ID_START_GAME => {
                    if volume_window.is_null() {
                        game_load_level(the_game, addr_of_mut!(level_file) as *mut c_char);
                        game_set_state(the_game, RUN_STATE);
                        let mut v = player_list;
                        while !v.is_null() {
                            if !(*v).focus.is_null() {
                                view_reset_player(v);
                            }
                            v = (*v).next;
                        }
                    }
                }
                ID_LOAD_PLAYER_GAME => {
                    if volume_window.is_null() {
                        let got_level = load_game(0, symbol_str(b"LOAD\0".as_ptr() as *const c_char));
                        abuse_menu_reset_keymap();
                        if got_level != 0 {
                            let mut name = [0 as c_char; 50];
                            sprintf(name.as_mut_ptr(), b"save%04d.spe\0".as_ptr() as *const c_char, got_level);
                            game_load_level(the_game, name.as_mut_ptr());
                            game_set_state(the_game, RUN_STATE);
                        }
                    }
                }
                ID_VOLUME => {
                    if volume_window.is_null() {
                        create_volume_window();
                    }
                }
                ID_MEDIUM => {
                    set_symbol_value(l_difficulty, l_medium);
                    save_difficulty();
                }
                ID_HARD => {
                    set_symbol_value(l_difficulty, l_hard);
                    save_difficulty();
                }
                ID_EXTREME => {
                    set_symbol_value(l_difficulty, l_extreme);
                    save_difficulty();
                }
                ID_EASY => {
                    set_symbol_value(l_difficulty, l_easy);
                    save_difficulty();
                }
                ID_NETWORKING => {
                    if volume_window.is_null() {
                        let cfg = abuse_menu_new_net_config();
                        if net_input(cfg) != 0 {
                            if !main_net_cfg.is_null() {
                                abuse_menu_delete_net_config(main_net_cfg);
                            }
                            main_net_cfg = cfg;
                        } else {
                            abuse_menu_delete_net_config(cfg);
                        }
                        game_draw(the_game, 0);
                        input_redraw(inm);
                    }
                }
                ID_SHOW_SELL => {
                    if volume_window.is_null() {
                        show_sell(1);
                        image_clear(screen, -1);      // screen->clear()
                        if title_screen >= 0 {
                            let tit = cash_img(title_screen);
                            image_put_image(tit, screen,
                                (width_of(screen) / 2 - width_of(tit) / 2) as i16,
                                (height_of(screen) / 2 - height_of(tit) / 2) as i16, 0);
                        }
                        input_redraw(inm);
                        fade_in(null_mut(), 8);
                        window_flush_screen(eh);
                    }
                }
                _ => {}
            }
        }
        EV_CLOSE_WINDOW => {
            if (*ev).window == volume_window as *mut c_void {
                window_close_window(eh, volume_window);
                volume_window = null_mut();
            }
        }
        _ => {}
    }
}

// ---- buttons and main_menu -----------------------------------------------------------------------------

/// `static ico_button *load_icon(int num, int id, int x, int y, int &h, ifield *next, char *key)`  // menu.c:582
unsafe fn load_icon(num: i32, id: i32, x: i32, y: i32, h: *mut i32, next: *mut ifield, key: *mut c_char) -> *mut ico_button {
    let mut name = [0 as c_char; 20];
    let fmt = b"%s%04d.pcx\0".as_ptr() as *const c_char;
    sprintf(name.as_mut_ptr(), fmt, b"newi\0".as_ptr() as *const c_char, num * 3 + 1);
    let a = cash_reg(b"art/icons.spe\0", core::slice::from_raw_parts(name.as_ptr() as *const u8, strlen(name.as_ptr()) + 1), SPEC_IMAGE, 1);

    sprintf(name.as_mut_ptr(), fmt, b"newi\0".as_ptr() as *const c_char, num * 3 + 2);
    let b = cash_reg(b"art/icons.spe\0", core::slice::from_raw_parts(name.as_ptr() as *const u8, strlen(name.as_ptr()) + 1), SPEC_IMAGE, 1);

    sprintf(name.as_mut_ptr(), fmt, b"newi\0".as_ptr() as *const c_char, num * 3 + 3);
    let c = cash_reg(b"art/icons.spe\0", core::slice::from_raw_parts(name.as_ptr() as *const u8, strlen(name.as_ptr()) + 1), SPEC_IMAGE, 1);

    *h = height_of(cash_img(a));

    abuse_menu_new_ico_button(x, y, id, b, b, a, c, next, -1, key) as *mut ico_button
}

/// `ico_button *make_default_buttons(int x,int &y, ico_button *append_list)`  // menu.c:601
#[export_name = "_Z20make_default_buttonsiRiP10ico_button"]
pub unsafe extern "C" fn make_default_buttons(x: i32, y: *mut i32, mut append_list: *mut ico_button) -> *mut ico_button {
    let mut h: i32 = 0;
    let diff_on: i32;

    if defined(symbol_value(l_difficulty)) {
        if symbol_value(l_difficulty) == l_extreme {
            diff_on = 3;
        } else if symbol_value(l_difficulty) == l_hard {
            diff_on = 2;
        } else if symbol_value(l_difficulty) == l_easy {
            diff_on = 0;
        } else {
            diff_on = 1;
        }
    } else {
        diff_on = 3;
    }

    let start = load_icon(0, ID_START_GAME, x, *y, &mut h, null_mut(), b"ic_start\0".as_ptr() as *mut c_char);
    *y += h;

    let mut set: *mut ico_switch_button = null_mut();
    if main_net_cfg.is_null() || (abuse_menu_net_state(main_net_cfg) != NET_SERVER && abuse_menu_net_state(main_net_cfg) != NET_CLIENT) {
        // g++ allocates the object, then evaluates the arguments right to left: the nested load_icon calls
        // run 10, 9, 8, 3 (checked in menu.o), each with the same y and the h of the call that runs last
        let e10 = load_icon(10, ID_EXTREME, x, *y, &mut h, null_mut(), b"ic_extreme\0".as_ptr() as *mut c_char);
        let e9 = load_icon(9, ID_HARD, x, *y, &mut h, e10 as *mut ifield, b"ic_hard\0".as_ptr() as *mut c_char);
        let e8 = load_icon(8, ID_MEDIUM, x, *y, &mut h, e9 as *mut ifield, b"ic_medium\0".as_ptr() as *mut c_char);
        let e3 = load_icon(3, ID_EASY, x, *y, &mut h, e8 as *mut ifield, b"ic_easy\0".as_ptr() as *mut c_char);
        set = abuse_menu_new_ico_switch(x, *y, ID_NULL, diff_on, e3 as *mut ifield, null_mut()) as *mut ico_switch_button;
        *y += h;
    }

    let color = load_icon(4, ID_LIGHT_OFF, x, *y, &mut h, null_mut(), b"ic_gamma\0".as_ptr() as *mut c_char);
    *y += h;
    let volume = load_icon(5, ID_VOLUME, x, *y, &mut h, null_mut(), b"ic_volume\0".as_ptr() as *mut c_char);
    *y += h;
    let mut sell: *mut ico_button = null_mut();

    if registered != 0 && !prot.is_null() {
        sell = load_icon(11, ID_NETWORKING, x, *y, &mut h, null_mut(), b"ic_networking\0".as_ptr() as *mut c_char);
        *y += h;
    } else {
        sell = load_icon(2, ID_SHOW_SELL, x, *y, &mut h, null_mut(), b"ic_sell\0".as_ptr() as *mut c_char);
        *y += h;
    }
    let quit = load_icon(6, ID_QUIT, x, *y, &mut h, null_mut(), b"ic_quit\0".as_ptr() as *mut c_char);
    *y += h;

    if !set.is_null() {
        (*start).base.next = set as *mut ifield;
        (*set).base.next = color as *mut ifield;
    } else {
        (*start).base.next = color as *mut ifield;
    }

    (*color).base.next = volume as *mut ifield;
    if !sell.is_null() {
        (*volume).base.next = sell as *mut ifield;
        (*sell).base.next = quit as *mut ifield;
    } else {
        (*volume).base.next = quit as *mut ifield;
    }

    let mut list = append_list;

    if !append_list.is_null() {
        while !(*append_list).base.next.is_null() {
            append_list = (*append_list).base.next as *mut ico_button;
        }
        (*append_list).base.next = start as *mut ifield;
    } else {
        list = start;
    }

    list
}

/// `ico_button *make_conditional_buttons(int x,int &y)`  // menu.c:676
#[export_name = "_Z24make_conditional_buttonsiRi"]
pub unsafe extern "C" fn make_conditional_buttons(x: i32, y: *mut i32) -> *mut ico_button {
    let mut start_list: *mut ico_button = null_mut();
    let mut h: i32 = 0;
    if !current_level.is_null() {
        // should we include a return icon?
        start_list = load_icon(7, ID_RETURN, x, *y, &mut h, null_mut(), b"ic_return\0".as_ptr() as *mut c_char);
        *y += h;
    }

    let load: *mut ico_button;
    if show_load_icon() != 0 {
        load = load_icon(1, ID_LOAD_PLAYER_GAME, x, *y, &mut h, null_mut(), b"ic_load\0".as_ptr() as *mut c_char);
        *y += h;
    } else {
        load = null_mut();
    }

    if !start_list.is_null() {
        (*start_list).base.next = load as *mut ifield;
    } else {
        start_list = load;
    }

    start_list
}

/// `void main_menu()`  // menu.c:697
#[export_name = "_Z9main_menuv"]
pub unsafe extern "C" fn main_menu() {
    let mut y: i32 = (yres / 2).wrapping_sub(100) as i32;
    let list = make_conditional_buttons(xres.wrapping_sub(33) as i32, &mut y);
    let list = make_default_buttons(xres.wrapping_sub(33) as i32, &mut y, list);

    let inm = abuse_menu_new_input_manager(screen, eh, list as *mut ifield);
    input_allow_no_selections(inm);
    input_clear_current(inm);

    let mut old_buf = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(old_buf.as_mut_ptr());

    add_dirty(screen, 0, 0, 319, 199);

    let mut ev_buf = MaybeUninit::<event>::uninit();
    let ev = ev_buf.as_mut_ptr();
    (*ev).ty = EV_SPURIOUS;

    let mut stop_menu = 0;
    let mut start_buf = MaybeUninit::<time_marker>::uninit();
    let start = start_buf.as_mut_ptr();
    time_marker_ctor(start);
    window_flush_screen(eh);
    loop {
        let mut new_buf = MaybeUninit::<time_marker>::uninit();
        let new_time = new_buf.as_mut_ptr();
        time_marker_ctor(new_time);

        if abuse_menu_event_waiting() != 0 {
            loop {
                window_get_event(eh, ev);
                if !((*ev).ty == EV_MOUSE_MOVE && abuse_menu_event_waiting() != 0) {
                    break;
                }
            }
            input_handle_event(inm, ev, null_mut(), eh);
            if (*ev).ty == EV_KEY && (*ev).key == JK_ESC {
                abuse_menu_push_quit();
            }

            menu_handler(ev, inm);
            time_marker_get_time(start);

            window_flush_screen(eh);
        }

        if diff_gt_10(new_time, start) {
            if !volume_window.is_null() {
                time_marker_get_time(start);
            } else {
                if current_demo.is_null() {
                    let d = make_find_symbol(b"demos\0".as_ptr() as *const c_char);
                    if defined(symbol_value(d)) {
                        current_demo = symbol_value(d);
                    }
                }
                if !current_demo.is_null() {
                    demo_set_state(addr_of_mut!(demo_man) as *mut c_void, DEMO_PLAYING, lstring_value(car(current_demo)));
                    stop_menu = 1;
                    current_demo = cdr(current_demo);
                }
            }
        }

        if !volume_window.is_null() {
            stop_menu = 0; // can't exit with colume window open
        } else if !main_net_cfg.is_null() && net_restart_state(main_net_cfg) != 0 {
            stop_menu = 1;
        } else if abuse_menu_game_state() == RUN_STATE {
            stop_menu = 1;
        } else if (*ev).ty == EV_MESSAGE {
            if (*ev).message_id == ID_START_GAME || (*ev).message_id == ID_RETURN {
                stop_menu = 1;
            } else if (*ev).message_id == ID_QUIT {
                if confirm_quit() != 0 {
                    stop_menu = 1;
                } else {
                    (*ev).ty = EV_SPURIOUS;
                    time_marker_get_time(start);
                }
            }
        }

        if stop_menu != 0 {
            break;
        }
    }

    abuse_menu_delete_input_manager(inm);

    if (*ev).ty == EV_MESSAGE && (*ev).message_id == ID_QUIT {
        // propogate the quit message
        game_end_session(the_game);
    }
}

// ---- accessors (menu.cc: mouse, font, event, net and game-state reads moved from shim/common/tramp_menu.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_menu_event_waiting() -> i32 { ev_waiting((*crate::ports::game::eh).eh) }

#[no_mangle]
pub unsafe extern "C" fn abuse_menu_font_height(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).th }

#[no_mangle]
pub unsafe extern "C" fn abuse_menu_font_width(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).tl }

#[no_mangle]
pub unsafe extern "C" fn abuse_menu_game_state() -> i32 { (*crate::ports::game::the_game).state }

#[no_mangle]
pub unsafe extern "C" fn abuse_menu_net_state(c: *mut c_void) -> i32 { (*(c as *mut crate::types::net_configuration::net_configuration)).state }

#[no_mangle]
pub unsafe extern "C" fn abuse_menu_set_mouse_shape(im: *mut image, x: i32, y: i32) { let ev = (*crate::ports::game::eh).eh as *mut crate::types::event_handler::event_handler; crate::ports::mouse::jcmouse_set_shape((*ev).mouse, im, -x, -y) }

// ---- constructors and deletes formerly in shim/common/tramp_menu.cc. Constructor defaults: act_id -1, help NULL,
// the one-argument ico_button form passes NULL for both.
extern "C" {
    #[link_name = "_ZN11time_markerC1Ev"]
    fn menu_time_marker_ctor(this: *mut c_void);
    #[link_name = "_ZN10ico_buttonC1EiiiiiiiP6ifieldiPc"]
    fn menu_ico_button_ctor(this: *mut c_void, x: i32, y: i32, id: i32, up: i32, down: i32, upa: i32, downa: i32, next: *mut ifield, act: i32, key: *mut c_char);
    #[link_name = "_ZN17ico_switch_buttonC1EiiiiP6ifieldS1_"]
    fn menu_ico_switch_ctor(this: *mut c_void, x: i32, y: i32, id: i32, start_on: i32, butts: *mut ifield, next: *mut ifield);
    #[link_name = "_ZN10info_fieldC1EiiiPcP6ifield"]
    fn menu_info_field_ctor(this: *mut c_void, x: i32, y: i32, id: i32, text: *mut c_char, next: *mut ifield);
    #[link_name = "_ZN13input_managerC1EP5imageP14window_managerP6ifield"]
    fn menu_input_manager_ctor(this: *mut c_void, screen: *mut image, wm: *mut window_manager, first: *mut ifield);
    #[link_name = "_ZN13input_managerD1Ev"]
    fn menu_input_manager_dtor(this: *mut c_void);
    #[link_name = "_ZN17net_configurationC1Ev"]
    fn menu_net_config_ctor(this: *mut c_void);
}
unsafe fn abuse_menu_new_image(w: i16, h: i16) -> *mut image {
    crate::ports::image::abuse_new_image(w, h)
}
unsafe fn abuse_menu_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im as *mut c_void, 2)(im as *mut c_void) }
}
unsafe fn abuse_menu_new_time_marker() -> *mut crate::types::time_marker::time_marker {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::time_marker::time_marker>() as u32);
    menu_time_marker_ctor(p);
    p as *mut crate::types::time_marker::time_marker
}
unsafe fn abuse_menu_delete_time_marker(t: *mut crate::types::time_marker::time_marker) {
    if !t.is_null() { crate::ports::jmalloc::operator_delete(t as *mut c_void) }
}
/// eh->push_event(new event(ID_QUIT, NULL))
unsafe fn abuse_menu_push_quit() {
    crate::ports::game::abuse_game_push_new_event(crate::ports::game::eh, ID_QUIT, core::ptr::null_mut())
}
unsafe fn abuse_menu_new_ico_button(x: i32, y: i32, id: i32, up: i32, down: i32, upa: i32, downa: i32, next: *mut ifield, act: i32, key: *mut c_char) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::ico_button::ico_button>() as u32);
    menu_ico_button_ctor(p, x, y, id, up, down, upa, downa, next, act, key);
    p
}
unsafe fn abuse_menu_new_ico_button_def(x: i32, y: i32, id: i32, up: i32, down: i32, upa: i32, downa: i32, next: *mut ifield) -> *mut c_void {
    abuse_menu_new_ico_button(x, y, id, up, down, upa, downa, next, -1, core::ptr::null_mut())
}
unsafe fn abuse_menu_new_ico_switch(x: i32, y: i32, id: i32, start_on: i32, butts: *mut ifield, next: *mut ifield) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::ico_switch_button::ico_switch_button>() as u32);
    menu_ico_switch_ctor(p, x, y, id, start_on, butts, next);
    p
}
unsafe fn abuse_menu_new_info_field(x: i32, y: i32, id: i32, text: *mut c_char, next: *mut ifield) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::info_field::info_field>() as u32);
    menu_info_field_ctor(p, x, y, id, text, next);
    p
}
unsafe fn abuse_menu_new_input_manager(scr: *mut image, wm: *mut window_manager, list: *mut ifield) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::input_manager::input_manager>() as u32);
    menu_input_manager_ctor(p, scr, wm, list);
    p
}
/// `delete inm`: input_manager's destructor is not virtual, so D1 then operator delete.
unsafe fn abuse_menu_delete_input_manager(inm: *mut c_void) {
    if !inm.is_null() { menu_input_manager_dtor(inm); crate::ports::jmalloc::operator_delete(inm) }
}
unsafe fn abuse_menu_new_net_config() -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::net_configuration::net_configuration>() as u32);
    menu_net_config_ctor(p);
    p
}
/// net_configuration has no destructor body: delete is operator delete.
unsafe fn abuse_menu_delete_net_config(c: *mut c_void) {
    if !c.is_null() { crate::ports::jmalloc::operator_delete(c) }
}
/// the_game->reset_keymap(): memset(keymap, 0, sizeof keymap), inline in game.hpp.
unsafe fn abuse_menu_reset_keymap() {
    (*crate::ports::game::the_game).keymap = [0; 64];
}
