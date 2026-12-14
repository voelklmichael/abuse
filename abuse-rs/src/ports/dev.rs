//! abuse/src/dev.c -- the part of the level editor that the game runs outside edit mode (PLAN.md step 4.2).
//!
//! Ported literally: `symbol_str`, `confirm_quit`, `dev_init`, `dev_cleanup`, the dev_controll constructor
//! (`abuse_dev_controll_ctor`, the C++ constructor is forwarded from shim/dev.cc), `load_dev_icons`,
//! `double_render`/`single_render`, the dev_term command entry, `do_command` (its Lisp branch and `quit`),
//! `handle_event` for the events the game sends to it outside edit mode, `set_state`, `load_stuff`,
//! `dev_draw`, `ok_to_scroll`, `need_plus_minus`, `need_arrows`, `repeat_key_mode`, `notify_deleted_light`,
//! `notify_deleted_object`, and every global that another object reads.
//!
//! Editor-only, stubbed (no-op or the value the caller expects; unreachable in the shipped game): all editor
//! windows (toggle_*, make_*_window, close_*_window, pal_win and its methods, the search, memory profiler,
//! ambient and area windows), the editor state machine (handle_event's DEV_* states and its key and
//! window-message arms), `do_command`'s level-editing commands, `toggle_edit_mode` and the `-edit`
//! option (refused, see dev_init), and show_object_number/find_light/get_char_mem/
//! get_omenu_item (only the editor calls them). The message-switch arms that the non-editor code can
//! reach are listed in PLAN.md 4.2 (only ID_QUIT, with its fall-through into ID_TOGGLE_MAP).
//! Every `int`/`long` is i32 (long is 32 bit here). C++ bugs preserved: ID_QUIT falls through into
//! ID_TOGGLE_MAP (dev.c:2190), so confirming a quit also toggles the map flag.
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_unsafe, static_mut_refs)]
#![allow(clippy::all)]
use crate::types::dev_controll::dev_controll;
use crate::types::event::event;
use crate::types::game::game;
use crate::types::image::image;
use core::ffi::{c_char, c_int, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};

// ---- constants (dev.c, id.hpp, specs.hpp, jwindow.hpp, input.hpp) ----
const EDIT_MODE: i32 = 1;
const MAP_MODE: i32 = 512;
const DRAW_LIGHTS: i32 = 64;
const RUN_STATE: i32 = 0;
const DEV_MOVE_OBJECT: i32 = 1;
const DEV_SELECT: i32 = 2;
const DEV_MOVE_LIGHT: i32 = 4;
const DEV_MODES: usize = 3;
const EV_MOUSE_MOVE: i32 = 1;
const EV_KEY: i32 = 4;
const EV_MESSAGE: i32 = 1024;
const EV_CLOSE_WINDOW: i32 = 256;
const JK_ESC: i32 = 27;
const JK_F2: i32 = 272;
const JK_F3: i32 = 273;
const JK_F5: i32 = 275;
const ID_NULL: i32 = 0;
const ID_CANCEL: i32 = 3367;
const ID_QUIT: i32 = 3312;
const ID_QUIT_OK: i32 = 3313;
const ID_TOGGLE_MAP: i32 = 3347;
const ID_DMODE_DRAW: i32 = 3372;
const ID_DMODE_PICK: i32 = 3373;
const ID_DMODE_AREA: i32 = 3378;
const SPEC_IMAGE: i32 = 4;
const LEVEL_FILE_LEN: usize = 100;
const PERM_SPACE: i32 = 0; // lisp2.hpp: enum { PERM_SPACE, ... }

// ---- globals defined by dev.c (the C++ names, so other objects and the Rust ports link to them) ----
#[no_mangle] pub static mut backw_on: i8 = 0;
#[no_mangle] pub static mut forew_on: i8 = 0;
#[no_mangle] pub static mut show_menu_on: i8 = 0;
#[no_mangle] pub static mut ledit_on: i8 = 0;
#[no_mangle] pub static mut pmenu_on: i8 = 0;
#[no_mangle] pub static mut omenu_on: i8 = 0;
#[no_mangle] pub static mut commandw_on: i8 = 0;
#[no_mangle] pub static mut tbw_on: i8 = 0;
#[no_mangle] pub static mut searchw_on: i8 = 0;
#[no_mangle] pub static mut small_render_on: i8 = 0;
#[no_mangle] pub static mut interpolate_draw: i8 = 0;
#[no_mangle] pub static mut disable_autolight: i8 = 0;
#[no_mangle] pub static mut fps_on: i8 = 0;
#[no_mangle] pub static mut profile_on: i8 = 0;
#[no_mangle] pub static mut show_names: i8 = 0;
#[no_mangle] pub static mut fg_reversed: i8 = 0;
#[no_mangle] pub static mut raise_all: i8 = 0;
#[no_mangle] pub static mut dev_menu: *mut c_void = null_mut();
#[no_mangle] pub static mut mess_win: *mut c_void = null_mut();
#[no_mangle] pub static mut warn_win: *mut c_void = null_mut();
#[no_mangle] pub static mut edit_object: *mut c_void = null_mut();
#[no_mangle] pub static mut dev_cont: *mut dev_controll = null_mut();
#[no_mangle] pub static mut small_render: *mut c_void = null_mut(); // image *
#[no_mangle] pub static mut scale_mult: i32 = 0;
#[no_mangle] pub static mut scale_div: i32 = 0;
#[no_mangle] pub static mut dlastx: i32 = 0;
#[no_mangle] pub static mut dlasty: i32 = 0;
#[no_mangle] pub static mut last_link_x: i32 = 0;
#[no_mangle] pub static mut last_link_y: i32 = 0;
#[no_mangle] pub static mut edit_mode: i32 = ID_DMODE_DRAW;
#[no_mangle] pub static mut last_created_type: i32 = -1;
#[no_mangle] pub static mut ldef_width: i32 = 0;
#[no_mangle] pub static mut ldef_height: i32 = 0;
#[no_mangle] pub static mut ldef_r1: i32 = 1;
#[no_mangle] pub static mut ldef_r2: i32 = 100;
#[no_mangle] pub static mut level_file: [u8; LEVEL_FILE_LEN] = {
    let mut a = [0u8; LEVEL_FILE_LEN];
    let s = b"levels/level00.spe";
    let mut i = 0;
    while i < s.len() {
        a[i] = s[i];
        i += 1;
    }
    a
};
#[no_mangle] pub static mut dev_console: *mut c_void = null_mut(); // dev_term *
#[no_mangle] pub static mut start_edit: i32 = 0;
#[no_mangle] pub static mut start_doubled: i32 = 0;
#[no_mangle] pub static mut start_mem: i32 = 0;
#[no_mangle] pub static mut start_nodelay: i32 = 0;
#[no_mangle] pub static mut open_fwin: i32 = 0;
#[no_mangle] pub static mut open_bwin: i32 = 0;
#[no_mangle] pub static mut open_owin: i32 = 0;
#[no_mangle] pub static mut screen_shot_on: i32 = 1;
#[no_mangle] pub static mut sshot_fcount: i32 = -1;
#[no_mangle] pub static mut total_listable: i32 = 0;
#[no_mangle] pub static mut listable_objs: *mut *mut c_char = null_mut();
#[no_mangle] pub static mut dev_mode_pict: [*mut c_void; DEV_MODES] = [null_mut(); DEV_MODES];
#[no_mangle] pub static mut dev_del: i32 = 0;
#[no_mangle] pub static mut dev_move: i32 = 0;
#[no_mangle] pub static mut dev_char_left: i32 = 0;
#[no_mangle] pub static mut dev_char_right: i32 = 0;
#[no_mangle] pub static mut dev_back: i32 = 0;
#[no_mangle] pub static mut dev_front: i32 = 0;
#[no_mangle] pub static mut dev_ok: i32 = 0;
#[no_mangle] pub static mut dev_copy: i32 = 0;
#[no_mangle] pub static mut dev_brain: i32 = 0;
#[no_mangle] pub static mut dev_lights: i32 = 0;
#[no_mangle] pub static mut dev_objects: i32 = 0;
#[no_mangle] pub static mut dev_ai: i32 = 0;
#[no_mangle] pub static mut dev_forward: i32 = 0;
#[no_mangle] pub static mut dev_backward: i32 = 0;
#[no_mangle] pub static mut dev_mode_icon: [i32; DEV_MODES] = [0; DEV_MODES];
#[no_mangle] pub static mut dev_mode_icon_names: [*const c_char; DEV_MODES] =
    [b"pixel_mode\0".as_ptr() as *const c_char, b"pick_mode\0".as_ptr() as *const c_char,
     b"area_select\0".as_ptr() as *const c_char];
#[no_mangle] pub static mut dev_mode_ids: [i32; DEV_MODES] = [ID_DMODE_DRAW, ID_DMODE_PICK, ID_DMODE_AREA];
static mut copy_object: *mut c_void = null_mut();

// ---- globals of the rest of the program used here ----
extern "C" {
    static mut the_game: *mut game;
    static mut eh: *mut c_void;                 // window_manager *
    static mut screen: *mut c_void;             // image *
    static mut pal: *mut c_void;                // palette *
    static mut current_level: *mut c_void;      // level *
    static mut dev: i32;
    static mut registered: i32;
    static mut xres: i32;
    static mut yres: i32;
    static mut demo_start: i32;
    static mut prop: *mut c_void;               // property_manager *
    static mut cash: u8;                        // cache_list cash (only its address is used)
    static mut crc_man: u8;                     // crc_manager (only its address is used)
    static mut mouse_scrolling: i8;
    static mut palettes_locked: i8;
    static mut view_shift_disabled: i8;
    static mut last_demo_mx: i32;
    static mut last_demo_my: i32;
    static mut console_font: *mut c_void;
    static mut lsf: [c_char; 256];
    static mut current_space: i32;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn puts(s: *const c_char) -> c_int;
    fn exit(code: c_int) -> !;
    fn atoi(s: *const c_char) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn toupper(c: c_int) -> c_int;
    fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    #[link_name = "_Z10get_optionPc"] fn get_option(name: *const c_char) -> c_int;
    #[link_name = "_Z16make_find_symbolPc"] fn make_find_symbol(name: *const c_char) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"] fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lstring_valuePv"] fn lstring_value(sym: *mut c_void) -> *mut c_char;
    #[link_name = "_Z7compileRPc"] fn compile(s: *mut *mut c_char) -> *mut c_void;
    #[link_name = "_Z4evalPv"] fn eval(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z10frame_leftv"] fn frame_left() -> c_int;
    #[link_name = "_Z9frame_topv"] fn frame_top() -> c_int;
    #[link_name = "_Z14profile_togglev"] fn profile_toggle();
    #[link_name = "_Z9write_PCXP5imageP7palettePc"] fn write_PCX(im: *mut c_void, p: *mut c_void, name: *const c_char);
    #[link_name = "_ZN4game9show_helpEPc"] fn game_show_help(this: *mut game, s: *const c_char);
    #[link_name = "_ZN4game11end_sessionEv"] fn game_end_session(this: *mut game);
    #[link_name = "_ZN4game12toggle_delayEv"] fn game_toggle_delay(this: *mut game);
    #[link_name = "_ZN4game4drawEi"] fn game_draw(this: *mut game, scene: i32);
    #[link_name = "_ZN4game10load_levelEPc"] fn game_load_level(this: *mut game, name: *mut c_char);
    #[link_name = "_ZN10cache_list3regEPcS0_ii"] fn cache_reg(this: *mut c_void, file: *const c_char, name: *const c_char, ty: i32, rm: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"] fn cache_img(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_ZN5image4copyEv"] fn image_copy(this: *mut c_void) -> *mut c_void;
    #[link_name = "_ZN7palette12find_closestEhhh"] fn palette_find_closest(this: *mut c_void, r: u8, g: u8, b: u8) -> u8;
    #[link_name = "_ZN16property_manager3getEPcd"] fn property_get(this: *mut c_void, name: *const c_char, def: f64) -> f64;
    #[link_name = "_ZN16property_manager3setEPcd"] fn property_set(this: *mut c_void, name: *const c_char, v: f64);
    #[link_name = "_ZN16property_manager4loadEPc"] fn property_load(this: *mut c_void, name: *const c_char) -> i32;
    #[link_name = "_ZN16property_manager4saveEPc"] fn property_save(this: *mut c_void, name: *const c_char) -> i32;
    #[link_name = "_ZN11crc_manager8clean_upEv"] fn crc_manager_clean_up(this: *mut c_void);
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"] fn wm_new_window(this: *mut c_void, x: i32, y: i32, w: i32, h: i32, f: *mut c_void, title: *const c_char) -> *mut c_void;
    #[link_name = "_ZN14window_manager10grab_focusEP7jwindow"] fn wm_grab_focus(this: *mut c_void, w: *mut c_void);
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"] fn wm_close_window(this: *mut c_void, w: *mut c_void);
    #[link_name = "_ZN14window_manager12flush_screenEv"] fn wm_flush_screen(this: *mut c_void);
    #[link_name = "_ZN14window_manager9get_eventER5event"] fn wm_get_event(this: *mut c_void, ev: *mut event);
    #[link_name = "_ZN10shell_term12handle_eventER5eventP14window_manager"] fn shell_term_handle_event(this: *mut c_void, ev: *mut event, wm: *mut c_void) -> i32;
    #[link_name = "_ZN7console10put_stringEPc"] fn console_put_string(this: *mut c_void, s: *mut c_char);
    #[link_name = "_ZN5pmenu12handle_eventER5eventP5imageP14window_manager"] fn pmenu_handle_event(this: *mut c_void, ev: *mut event, im: *mut c_void, wm: *mut c_void) -> i32;
    #[link_name = "_ZN5image9rectangleEssssh"] fn image_rectangle(this: *mut c_void, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZdlPv"] fn operator_delete(p: *mut c_void);
    #[link_name = "_Znwj"] fn operator_new(n: u32) -> *mut c_void;
    #[link_name = "_ZN5imageC1EssPhs"] fn image_new_ctor(p: *mut c_void, w: i16, h: i16, data: *mut u8, pal: i16) -> *mut c_void;
    #[link_name = "_ZN6buttonC1EiiiP5imageP6ifield"] fn button_ctor_img(this: *mut c_void, x: i32, y: i32, id: i32, img: *mut c_void, next: *mut c_void);
    #[link_name = "_ZN10info_fieldC1EiiiPcP6ifield"] fn info_field_ctor(this: *mut c_void, x: i32, y: i32, id: i32, text: *const c_char, next: *mut c_void);
}

/// Address of the cache object (cache.c `cash`); the only use here is as `this`.
/// `new dev_term(w, h, d)`: dev_term(w,h,dev) : shell_term(eh, console_font, w, h, "dev") { dv = dev; }.
/// The shell_term constructor sets its own vptr; the dev_term vptr (DEV_TERM_VT) is stored after it, as C++ does.
unsafe fn abuse_dev_new_term(w: i32, h: i32, d: *mut dev_controll) -> *mut c_void {
    use crate::types::shell_term::shell_term;
    let p = operator_new((core::mem::size_of::<shell_term>() + core::mem::size_of::<*mut c_void>()) as u32);
    crate::ports::console::shell_term_ctor_c1(
        p as *mut shell_term,
        crate::ports::game::eh as *mut c_void,
        crate::ports::loader2::console_font as *mut c_void,
        w,
        h,
        b"dev\0".as_ptr() as *mut c_char,
    );
    *(p as *mut *const c_void) = DEV_TERM_VT.vptr();
    *((p as *mut u8).add(core::mem::size_of::<shell_term>()) as *mut *mut dev_controll) = d;
    p
}
// formerly shim/common/tramp_dev.cc: the C++ `new`/`delete` expressions, written from the inline members.
/// `new property_manager` (inline ctor: first = 0).
unsafe fn abuse_dev_new_prop() -> *mut c_void {
    let p = operator_new(core::mem::size_of::<crate::types::property_manager::property_manager>() as u32);
    (*(p as *mut crate::types::property_manager::property_manager)).first = null_mut();
    p
}
/// `delete p` on a property_manager: the destructor (property.rs), then operator delete.
unsafe fn abuse_dev_delete_prop(p: *mut c_void) {
    crate::ports::property::property_manager_dtor_d1(p as *mut crate::types::property_manager::property_manager);
    operator_delete(p);
}
/// `new button(x, y, id, img, next)`.
unsafe fn abuse_dev_new_button_img(x: i32, y: i32, id: i32, img: *mut c_void, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<crate::types::button::button>() as u32);
    button_ctor_img(p, x, y, id, img, next);
    p
}
/// `new info_field(x, y, id, text, next)`.
unsafe fn abuse_dev_new_info(x: i32, y: i32, id: i32, text: *const c_char, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<crate::types::info_field::info_field>() as u32);
    info_field_ctor(p, x, y, id, text, next);
    p
}
/// `delete im` on an image: the virtual deleting destructor (vtable slot 2).
unsafe fn abuse_dev_delete_image(im: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im, 2)(im)
}

unsafe fn cash_ptr() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}

unsafe fn cstr(s: &[u8]) -> *const c_char {
    s.as_ptr() as *const c_char
}

/// game::need_refresh() (game.hpp): `refresh = 1`
unsafe fn need_refresh() {
    (*the_game).refresh = 1;
}

/// C `char *symbol_str(char *name)` (dev.c:30): the English string for a symbol, loading english.lsp if needed.
#[export_name = "_Z10symbol_strPc"]
pub unsafe extern "C" fn symbol_str_(name: *mut c_char) -> *mut c_char {
    let mut sym = make_find_symbol(name);
    if !symbol_value(sym).is_null() && item_type(symbol_value(sym)) == 6 {
        return lstring_value(symbol_value(sym));
    }
    // maybe english.lsp was not loaded yet, let's try to do that
    let sp = current_space;
    current_space = PERM_SPACE;
    let mut prog = [0u8; 50];
    let cs = prog.as_mut_ptr() as *mut c_char;
    strcpy(cs, cstr(b"(setq section 'game_section)\n\0") );
    let mut p = cs;
    eval(compile(&mut p));
    strcpy(cs, cstr(b"(load \"lisp/english.lsp\")\n\0"));
    p = cs;
    if eval(compile(&mut p)).is_null() {
        printf(cstr(b"unable to open file '%s'\n\0"), addr_of_mut!(lsf) as *const c_char);
        exit(0);
    }
    current_space = sp;

    // check again to see if the symbol is there
    sym = make_find_symbol(name);
    if !symbol_value(sym).is_null() && item_type(symbol_value(sym)) == 6 {
        return lstring_value(symbol_value(sym));
    }
    // check to see if there is a missing symbol definition
    sym = make_find_symbol(cstr(b"missing_sym\0") as *mut c_char);
    if !symbol_value(sym).is_null() && item_type(symbol_value(sym)) == 6 {
        return lstring_value(symbol_value(sym));
    }
    // last resort, return english string
    cstr(b"Missing language symbol!\0") as *mut c_char
}

/// `item_type(c)` (lisp.hpp): the type word of a lisp object, L_CONS_CELL (1) for NULL.
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() {
        1
    } else {
        *(c as *const i32)
    }
}

/// `symbol_str("name")` for a NUL-terminated byte string literal.
unsafe fn sym(s: &[u8]) -> *mut c_char {
    symbol_str_(s.as_ptr() as *mut c_char)
}

/// `cash.img(cash.reg(artf, name, SPEC_IMAGE, rm))` helpers (C++ inline wrappers, cache.hpp).
unsafe fn cash_reg(name: &[u8]) -> i32 {
    cache_reg(cash_ptr(), cstr(b"art/dev.spe\0"), name.as_ptr() as *const c_char, SPEC_IMAGE, 0)
}

/// `void load_dev_icons()` (dev.c:317)
#[export_name = "_Z14load_dev_iconsv"]
pub unsafe extern "C" fn load_dev_icons() {
    dev_del = cash_reg(b"dev_del\0");
    dev_move = cash_reg(b"dev_move\0");
    dev_char_left = cash_reg(b"dev_char_left\0");
    dev_char_right = cash_reg(b"dev_char_right\0");
    dev_back = cash_reg(b"dev_back\0");
    dev_front = cash_reg(b"dev_front\0");
    dev_ok = cash_reg(b"dev_ok\0");
    dev_copy = cash_reg(b"dev_copy\0");
    dev_brain = cash_reg(b"brain\0");
    dev_lights = cash_reg(b"lights\0");
    dev_objects = cash_reg(b"objects\0");
    dev_ai = cash_reg(b"ai\0");
    dev_forward = cash_reg(b"forward\0");
    dev_backward = cash_reg(b"backward\0");
    for i in 0..DEV_MODES {
        dev_mode_icon[i] = cache_reg(
            cash_ptr(),
            cstr(b"art/dev.spe\0"),
            dev_mode_icon_names[i],
            SPEC_IMAGE,
            0,
        );
    }
}

/// `void double_render()` (dev.c:213): the game renders at half size into `small_render` (option -2).
#[export_name = "_Z13double_renderv"]
pub unsafe extern "C" fn double_render() {
    small_render_on = 1;
    let v = (*the_game).first_view;
    (*v).cx2 = (*v).cx1 + ((*v).cx2 - (*v).cx1 + 1) / 2;
    (*v).cy2 = (*v).cy1 + ((*v).cy2 - (*v).cy1 + 1) / 2;
    let w = (*v).cx2 - (*v).cx1 + 1;
    let h = (*v).cy2 - (*v).cy1 + 1;
    let p = operator_new(core::mem::size_of::<crate::types::image::image>() as u32);
    small_render = image_new_ctor(p, w as i16, h as i16, null_mut(), 2);
}

/// `void single_render()` (dev.c:201)
#[export_name = "_Z13single_renderv"]
pub unsafe extern "C" fn single_render() {
    let v = (*the_game).first_view;
    (*v).cx2 = (*v).cx1 + ((*v).cx2 - (*v).cx1 + 1) * 2;
    (*v).cy2 = (*v).cy1 + ((*v).cy2 - (*v).cy1 + 1) * 2;
    abuse_dev_delete_image(small_render);
    small_render = null_mut();
    small_render_on = 0;
}

/// `int confirm_quit()` (dev.c:142): the modal "sure?" box shown before quitting from the menu.
#[export_name = "_Z12confirm_quitv"]
pub unsafe extern "C" fn confirm_quit() -> i32 {
    let ok_image = image_copy(cache_img(cash_ptr(), cash_reg_id(b"dev_ok\0", b"art/frame.spe\0")));
    let cancel_image = image_copy(cache_img(cash_ptr(), cash_reg_id(b"cancel\0", b"art/frame.spe\0")));

    let wl = frame_left();
    let wt = frame_top();
    let quitw = wm_new_window(
        eh,
        xres / 2 + 40,
        yres / 2,
        80,
        -1,
        abuse_dev_new_button_img(wl + 10, wt + 20, ID_QUIT_OK, ok_image,
            abuse_dev_new_button_img(wl + 38, wt + 20, ID_CANCEL, cancel_image,
                abuse_dev_new_info(wl, wt, ID_NULL, sym(b"sure?\0"), null_mut()))),
        sym(b"quit_title\0"),
    );
    wm_grab_focus(eh, quitw);
    let mut fin = 0;
    let mut quit = 0;
    loop {
        wm_flush_screen(eh);
        let mut ev: event = core::mem::zeroed();
        wm_get_event(eh, &mut ev);
        if ev.ty == EV_MESSAGE && ev.message_id == ID_QUIT_OK {
            fin = 1;
            quit = 1;
        } else if ev.ty == EV_MESSAGE && ev.message_id == ID_CANCEL {
            fin = 1;
        } else if ev.ty == EV_KEY && toupper(ev.key) == toupper(*sym(b"YES\0") as i32) {
            fin = 1;
            quit = 1;
        } else if ev.ty == EV_KEY && toupper(ev.key) == toupper(*sym(b"NO\0") as i32) {
            fin = 1;
        }
        if (ev.ty == EV_KEY && ev.key == JK_ESC) || ev.ty == EV_CLOSE_WINDOW {
            fin = 1;
        }
        if fin != 0 {
            break;
        }
    }
    abuse_dev_delete_image(ok_image);
    abuse_dev_delete_image(cancel_image);

    memset((*the_game).keymap.as_mut_ptr() as *mut c_void, 0, (*the_game).keymap.len());

    wm_close_window(eh, quitw);
    wm_flush_screen(eh);
    quit
}

/// `cash.reg(file, name, SPEC_IMAGE, 1)` (dev.c confirm_quit)
unsafe fn cash_reg_id(name: &[u8], file: &[u8]) -> i32 {
    cache_reg(cash_ptr(), file.as_ptr() as *const c_char, name.as_ptr() as *const c_char, SPEC_IMAGE, 1)
}

/// `void dev_init(int argc, char **argv)` (dev.c:835)
#[export_name = "_Z8dev_initiPPc"]
pub unsafe extern "C" fn dev_init(argc: i32, argv: *mut *mut c_char) {
    scale_mult = 1;
    scale_div = 1;
    dev = 0;
    prop = abuse_dev_new_prop();
    property_load(prop, cstr(b"defaults.prp\0"));

    let arg = |i: i32| -> *const c_char { *argv.offset(i as isize) };
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(arg(i), cstr(b"-edit\0")) == 0 {
            // The level editor is not part of the Rust build (PLAN.md 4.2): the option is refused.
            if registered == 0 {
                printf(cstr(b"%s\n\0"), sym(b"no_edit\0"));
            } else {
                printf(cstr(b"%s\n\0"), cstr(b"The level editor is not available in this build.\0"));
            }
        } else if strcmp(arg(i), cstr(b"-fwin\0")) == 0 {
            open_fwin = 1;
        } else if strcmp(arg(i), cstr(b"-show_mem\0")) == 0 {
            start_mem = 1;
        } else if strcmp(arg(i), cstr(b"-bwin\0")) == 0 {
            open_bwin = 1;
        } else if strcmp(arg(i), cstr(b"-owin\0")) == 0 {
            open_owin = 1;
        } else if strcmp(arg(i), cstr(b"-nodelay\0")) == 0 {
            start_nodelay = 1;
        } else if strcmp(arg(i), cstr(b"-scale\0")) == 0 {
            i += 1;
            scale_mult = atoi(arg(i));
            i += 1;
            scale_div = atoi(arg(i));
        } else if strcmp(arg(i), cstr(b"-f\0")) == 0 {
            i += 1;
            strcpy(addr_of_mut!(level_file) as *mut c_char, arg(i));
        } else if strcmp(arg(i), cstr(b"-2\0")) == 0 {
            start_doubled = 1;
        } else if strcmp(arg(i), cstr(b"-demo\0")) == 0 {
            demo_start = 1;
        }
        i += 1;
    }

    if get_option(cstr(b"-no_autolight\0")) != 0 {
        disable_autolight = 0;
    }
    if (get_option(cstr(b"-size\0")) != 0 || get_option(cstr(b"-vmode\0")) != 0) && start_edit == 0 {
        printf(cstr(b"%s\n\0"), sym(b"no_hirez\0"));
        exit(0);
    }
    fg_reversed = getd(b"fg_reversed\0", 0) as i8;
    mouse_scrolling = getd(b"mouse_scrolling\0", 0) as i8;
    palettes_locked = getd(b"palettes_locked\0", 0) as i8;
    view_shift_disabled = getd(b"view_shift_disabled\0", 0) as i8;
    fps_on = getd(b"fps_on\0", 0) as i8;
    show_names = getd(b"show_names\0", 0) as i8;
    raise_all = getd(b"raise_all\0", 0) as i8;
}

/// property_manager::getd (property.hpp: `(int)get(name,def)`)
unsafe fn getd(name: &[u8], def: i32) -> i32 {
    property_get(prop, name.as_ptr() as *const c_char, def as f64) as i32
}

/// `void dev_cleanup()` (dev.c:3433)
#[export_name = "_Z11dev_cleanupv"]
pub unsafe extern "C" fn dev_cleanup() {
    if start_edit != 0 {
        property_save(prop, cstr(b"defaults.prp\0"));
    }
    abuse_dev_delete_prop(prop);
    if !listable_objs.is_null() {
        jfree(listable_objs as *mut c_void);
        listable_objs = null_mut();
    }
    crc_manager_clean_up(addr_of_mut!(crc_man) as *mut c_void);
}

extern "C" {
    #[link_name = "_Z5jfreePv"] fn jfree(p: *mut c_void);
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32);
}

/// `dev_controll::dev_controll()` (dev.c:910): the C++ constructor is forwarded here by shim/dev.cc.
/// `start_edit` is never set (the editor is refused in dev_init), so the editor's level load and menu
/// are not built.
#[no_mangle]
pub unsafe extern "C" fn abuse_dev_controll_ctor(this: *mut dev_controll) {
    // member initialisation first (C++ order): last_area_click's time_marker() ctor (one get_time, +50 us on the
    // headless clock, which the oracle traces record)
    crate::ports::timing::abuse_time_marker_ctor(&raw mut (*this).last_area_click);
    let d = this;
    (*d).area_win = null_mut();
    (*d).current_area = null_mut();
    (*d).fg_w = 1;
    (*d).bg_w = 1;
    (*d).commandw = null_mut();
    (*d).bg_scale = 1;
    (*d).fg_scale = 1;
    (*d).pal_wins = null_mut();
    (*d).pwin_list = null_mut();
    (*d).total_pals = 0;
    (*d).state = DEV_SELECT;
    (*d).aiw = null_mut();
    (*d).edit_light = null_mut();
    (*d).selected_light = null_mut();
    (*d).tbw = null_mut();
    (*d).modew = null_mut();
    (*d).link_object = null_mut();
    (*d).selected_object = null_mut();
    (*d).edit_object = null_mut();
    (*d).ai_object = null_mut();
    (*d).search_object = null_mut();
    (*d).search_window = null_mut();
    (*d).memprof = null_mut();
    (*d).oedit = null_mut();
    (*d).forew = null_mut();
    (*d).backw = null_mut();
    (*d).omenu = null_mut();
    (*d).ledit = null_mut();
    (*d).pmenu = null_mut();
    (*d).lightw = null_mut();
    (*d).show_menu = null_mut();
    (*d).music_window = null_mut();
    (*d).ambw = null_mut();
    // last_area_click's time_marker() ctor runs in the C++ shim before this body (member initialisation)
    load_dev_icons();
    // -owin, -fwin, -bwin and -show_mem open editor windows: not in the Rust build (open_*/start_mem are ignored)
    if start_nodelay != 0 {
        game_toggle_delay(the_game);
    }
    (*d).yellow = palette_find_closest(pal, 255, 255, 0) as i32;
    dev_console = abuse_dev_new_term(50, 18, d);
    if get_option(cstr(b"-nolight\0")) != 0 {
        dev ^= DRAW_LIGHTS;
    }
}

/// `dev_controll::~dev_controll()` (dev.c:3644): pal_wins is empty outside the editor.
#[no_mangle]
pub unsafe extern "C" fn abuse_dev_controll_dtor(this: *mut dev_controll) {
    let _ = this;
}

/// `dev_term::execute(char *st)` (dev.c:304); `con` is the console base of the dev_term.
#[no_mangle]
pub unsafe extern "C" fn abuse_dev_term_execute(con: *mut c_void, dv: *mut dev_controll, st: *mut c_char) {
    if strcmp(st, cstr(b"?\0")) == 0 {
        console_put_string(con, cstr(b"unchop x y, size x y,\nload, esave, name\n\0") as *mut c_char);
    } else {
        let mut ev: event = core::mem::zeroed();
        dev_do_command(dv, st, &mut ev);
    }
}

/// `dev_controll::do_command(char *command, event &ev)` (dev.c:989). Outside the editor only the Lisp branch
/// and the `quit` command are reachable (the menu's quit goes through it). The level-editing commands
/// (active, reload, unchop, size, center, to_front, set_aitype, ...) are editor-only and are no-ops here.
#[export_name = "_ZN12dev_controll10do_commandEPcR5event"]
pub unsafe extern "C" fn dev_do_command_ext(this: *mut dev_controll, command: *mut c_char, ev: *mut event) {
    dev_do_command(this, command, ev);
}

unsafe fn dev_do_command(_this: *mut dev_controll, command: *mut c_char, _ev: *mut event) {
    if *command == b'(' as c_char {
        // is this a lisp command?
        let mut c = command;
        eval(compile(&mut c));
        return;
    }
    // first word (sscanf "%s": leading blanks skipped)
    let mut p = command as *const u8;
    while *p == b' ' || *p == b'\t' || *p == b'\n' {
        p = p.add(1);
    }
    let mut n = 0usize;
    let mut fword = [0u8; 50];
    while *p != 0 && *p != b' ' && *p != b'\t' && *p != b'\n' && n < 49 {
        fword[n] = *p;
        n += 1;
        p = p.add(1);
    }
    if fword[..n] == *b"quit" {
        game_end_session(the_game);
    }
}

/// `dev_controll::dev_draw(view *v)` (dev.c:438): everything it draws is editor-only; update_memprof is a stub.
#[export_name = "_ZN12dev_controll8dev_drawEP4view"]
pub unsafe extern "C" fn dev_draw(_this: *mut dev_controll, _v: *mut c_void) {}

/// `void dev_controll::set_state(int new_state)` (dev.c:966)
#[export_name = "_ZN12dev_controll9set_stateEi"]
pub unsafe extern "C" fn dev_set_state(_this: *mut dev_controll, new_state: i32) {
    if start_doubled != 0 && new_state == RUN_STATE && small_render.is_null() {
        double_render();
    }
}

/// `void dev_controll::load_stuff()` (dev.c:972): only loads the editor's Lisp code (EDIT_MODE).
#[export_name = "_ZN12dev_controll10load_stuffEv"]
pub unsafe extern "C" fn dev_load_stuff(_this: *mut dev_controll) {}

/// `int dev_controll::ok_to_scroll()` (dev.c:3638)
#[export_name = "_ZN12dev_controll12ok_to_scrollEv"]
pub unsafe extern "C" fn dev_ok_to_scroll(this: *mut dev_controll) -> i32 {
    if (*this).state == DEV_MOVE_LIGHT || (*this).state == DEV_MOVE_OBJECT || mouse_scrolling != 0 {
        1
    } else {
        0
    }
}

/// `int dev_controll::need_plus_minus()` (dev.c:421)
#[export_name = "_ZN12dev_controll15need_plus_minusEv"]
pub unsafe extern "C" fn dev_need_plus_minus(this: *mut dev_controll) -> i32 {
    ((*this).state == DEV_MOVE_LIGHT) as i32
}

/// `int dev_controll::need_arrows()` (dev.c:426)
#[export_name = "_ZN12dev_controll11need_arrowsEv"]
pub unsafe extern "C" fn dev_need_arrows(this: *mut dev_controll) -> i32 {
    ((*this).state == DEV_MOVE_LIGHT) as i32
}

/// `int dev_controll::repeat_key_mode()` (dev.c:431)
#[export_name = "_ZN12dev_controll15repeat_key_modeEv"]
pub unsafe extern "C" fn dev_repeat_key_mode(this: *mut dev_controll) -> i32 {
    ((*this).state == DEV_MOVE_LIGHT) as i32
}

/// `void dev_controll::notify_deleted_light(light_source *l)` (dev.c:1448)
#[export_name = "_ZN12dev_controll20notify_deleted_lightEP12light_source"]
pub unsafe extern "C" fn dev_notify_deleted_light(this: *mut dev_controll, l: *mut c_void) {
    if l == (*this).edit_light {
        // ledit is only created by the editor's light window (a stub here), so it is always NULL
        (*this).edit_light = null_mut();
    }
    if l == (*this).selected_light {
        (*this).selected_light = null_mut();
    }
}

/// `void dev_controll::notify_deleted_object(game_object *o)` (dev.c:1464)
#[export_name = "_ZN12dev_controll21notify_deleted_objectEP11game_object"]
pub unsafe extern "C" fn dev_notify_deleted_object(this: *mut dev_controll, o: *mut c_void) {
    if o == (*this).edit_object {
        (*this).state = DEV_SELECT;
        // close_oedit_window(): editor window, stub
    }
    if o == (*this).ai_object {
        // close_ai_window(): editor window, stub
    }
    if o == (*this).search_object {
        (*this).search_object = null_mut();
    }
    if o == (*this).link_object {
        (*this).link_object = null_mut();
    }
    if o == (*this).selected_object {
        (*this).selected_object = null_mut();
        (*this).state = DEV_SELECT;
    }
}

/// `void dev_controll::handle_event(event &ev)` (dev.c:1651). The game sends it every EV_MESSAGE, and the
/// keys and mouse events only in edit mode. Outside edit mode the DEV_SELECT message switch is the only
/// reachable part: the menu's ID_QUIT (menu.c) confirms the quit, runs `quit`, and falls through into
/// ID_TOGGLE_MAP (the C++ fall-through, dev.c:2190). Every other message id, the key and window arms of the
/// switch, and the editor states are editor-only and are no-ops here.
#[export_name = "_ZN12dev_controll12handle_eventER5event"]
pub unsafe extern "C" fn dev_handle_event(this: *mut dev_controll, ev: *mut event) {
    if !(*this).link_object.is_null() && (dlastx != last_link_x || dlasty != last_link_y) {
        last_link_x = dlastx;
        last_link_y = dlasty;
        need_refresh();
    }
    if !dev_menu.is_null() && pmenu_handle_event(dev_menu, ev, screen, eh) != 0 {
        return;
    }
    if current_level.is_null() {
        return;
    }
    // pal_wins: the list is empty outside the editor
    if (*ev).ty == EV_MOUSE_MOVE {
        dlastx = last_demo_mx;
        dlasty = last_demo_my;
    }
    if !dev_console.is_null() && shell_term_handle_event(dev_console, ev, eh) != 0 {
        return;
    }

    if (*ev).ty == EV_KEY && (*ev).key == JK_F2 {
        write_PCX(screen, pal, cstr(b"scrnshot.pcx\0"));
    } else if (*ev).ty == EV_KEY && (*ev).key == JK_F3 {
        let mut name = [0 as c_char; 100];
        sprintf(name.as_mut_ptr(), cstr(b"shot%04d.pcx\0"), screen_shot_on);
        screen_shot_on += 1;
        write_PCX(screen, pal, name.as_ptr());
    } else if (*ev).ty == EV_KEY && (*ev).key == JK_F5 {
        if sshot_fcount != -1 {
            sshot_fcount = -1;
            game_show_help(the_game, sym(b"seqs_off\0"));
        } else {
            sshot_fcount = 0;
            game_show_help(the_game, sym(b"seqs_on\0"));
        }
    }

    if dev_state_is_select(this) && (*ev).ty == EV_MESSAGE {
        // the DEV_SELECT message switch (dev.c:2014); only ID_QUIT is reachable outside edit mode
        if (*ev).message_id == ID_QUIT {
            if confirm_quit() != 0 {
                dev_do_command(this, cstr(b"quit\0") as *mut c_char, ev);
            }
            // no break in the C++ source: the case falls into ID_TOGGLE_MAP
            toggle_map_flag();
        }
    }
}

unsafe fn dev_state_is_select(this: *mut dev_controll) -> bool {
    (*this).state == DEV_SELECT
}

/// ID_TOGGLE_MAP arm (dev.c:2184)
unsafe fn toggle_map_flag() {
    if dev & MAP_MODE != 0 {
        dev -= MAP_MODE;
    } else {
        dev |= MAP_MODE;
    }
    need_refresh();
}

// ---- editor-only functions: no-ops in the Rust build (see the module comment) ----
#[export_name = "_ZN12dev_controll10is_pal_winEP7jwindow"]
pub unsafe extern "C" fn dev_is_pal_win(_this: *mut dev_controll, _win: *mut c_void) -> i32 { 0 }
#[export_name = "_ZN12dev_controll12make_ambientEv"]
pub unsafe extern "C" fn dev_make_ambient(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll14toggle_memprofEv"]
pub unsafe extern "C" fn dev_toggle_memprof(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll14update_memprofEv"]
pub unsafe extern "C" fn dev_update_memprof(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll8show_memEv"]
pub unsafe extern "C" fn dev_show_mem(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll13show_char_memEPc"]
pub unsafe extern "C" fn dev_show_char_mem(_this: *mut dev_controll, _name: *mut c_char) {}
#[export_name = "_ZN12dev_controll14toggle_toolbarEv"]
pub unsafe extern "C" fn dev_toggle_toolbar(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll16toggle_show_menuEv"]
pub unsafe extern "C" fn dev_toggle_show_menu(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll12toggle_omenuEv"]
pub unsafe extern "C" fn dev_toggle_omenu(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll12toggle_pmenuEv"]
pub unsafe extern "C" fn dev_toggle_pmenu(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll10toggle_fgwEv"]
pub unsafe extern "C" fn dev_toggle_fgw(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll10toggle_bgwEv"]
pub unsafe extern "C" fn dev_toggle_bgw(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll19toggle_music_windowEv"]
pub unsafe extern "C" fn dev_toggle_music_window(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll20toggle_search_windowEv"]
pub unsafe extern "C" fn dev_toggle_search_window(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll19toggle_light_windowEv"]
pub unsafe extern "C" fn dev_toggle_light_window(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll14search_forwardEv"]
pub unsafe extern "C" fn dev_search_forward(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll15search_backwardEv"]
pub unsafe extern "C" fn dev_search_backward(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll6snap_xEl"]
pub unsafe extern "C" fn dev_snap_x(_this: *mut dev_controll, x: i32) -> i32 { x }
#[export_name = "_ZN12dev_controll6snap_yEl"]
pub unsafe extern "C" fn dev_snap_y(_this: *mut dev_controll, y: i32) -> i32 { y }
#[export_name = "_ZN12dev_controll4saveEv"]
pub unsafe extern "C" fn dev_save(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll7fg_fillEiiiP7pal_win"]
pub unsafe extern "C" fn dev_fg_fill(_this: *mut dev_controll, _c: i32, _x: i32, _y: i32, _p: *mut c_void) {}
#[export_name = "_ZN12dev_controll11add_paletteEPv"]
pub unsafe extern "C" fn dev_add_palette(_this: *mut dev_controll, _args: *mut c_void) {}
#[export_name = "_ZN12dev_controll14make_ai_windowEP11game_object"]
pub unsafe extern "C" fn dev_make_ai_window(_this: *mut dev_controll, _o: *mut c_void) {}
#[export_name = "_ZN12dev_controll15close_ai_windowEv"]
pub unsafe extern "C" fn dev_close_ai_window(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll18close_oedit_windowEv"]
pub unsafe extern "C" fn dev_close_oedit_window(_this: *mut dev_controll) {}
#[export_name = "_ZN12dev_controll14close_area_winEi"]
pub unsafe extern "C" fn dev_close_area_win(_this: *mut dev_controll, _read: i32) {}
#[export_name = "_ZN12dev_controll17area_handle_inputER5event"]
pub unsafe extern "C" fn dev_area_handle_input(_this: *mut dev_controll, _ev: *mut event) {}
#[export_name = "_ZN12dev_controll17pick_handle_inputER5event"]
pub unsafe extern "C" fn dev_pick_handle_input(_this: *mut dev_controll, _ev: *mut event) {}
#[export_name = "_Z16toggle_edit_modev"]
pub unsafe extern "C" fn toggle_edit_mode() {}
#[export_name = "_Z18show_object_numberP11game_object"]
pub unsafe extern "C" fn show_object_number(_who: *mut c_void) {}
#[export_name = "_Z10find_lightll"]
pub unsafe extern "C" fn find_light(_x: i32, _y: i32) -> *mut c_void { null_mut() }
#[export_name = "_Z14get_omenu_itemi"]
pub unsafe extern "C" fn get_omenu_item(_x: i32) -> i32 { 0 }
#[export_name = "_Z12get_char_memii"]
pub unsafe extern "C" fn get_char_mem(_t: i32, _p: i32) -> i32 { 0 }
/// `void scale_put(image *im, image *scr, int x, int y, short new_width, short new_height)` (dev.c:340).
/// Not editor-only: statbar.c (status bar), endgame.c and devsel.c call it (scale_put_trans below too).
#[export_name = "_Z9scale_putP5imageS0_iiss"]
pub unsafe extern "C" fn scale_put(im: *mut image, scr: *mut image, x: i32, y: i32, new_width: i16, new_height: i16) {
    scale_blit(im, scr, x, y, new_width as i32, new_height as i32, false);
}

/// `void scale_put_trans(...)` (dev.c:379): as scale_put, but zero source pixels are skipped.
#[export_name = "_Z15scale_put_transP5imageS0_iiss"]
pub unsafe extern "C" fn scale_put_trans(im: *mut image, scr: *mut image, x: i32, y: i32, new_width: i16, new_height: i16) {
    scale_blit(im, scr, x, y, new_width as i32, new_height as i32, true);
}

/// Shared body of scale_put and scale_put_trans (dev.c:340-378, 379-420). Ints are 32 bit, as in C++.
unsafe fn scale_blit(im: *mut image, scr: *mut image, mut x: i32, mut y: i32,
                     mut new_width: i32, mut new_height: i32, trans: bool) {
    let xstep: i32 = (((*im).w as i32) << 16).wrapping_div(new_width);
    let ystep: i32 = (((*im).h as i32) << 16).wrapping_div(new_height);
    image_descriptor_add_dirty_img(scr, x, y, x + new_width - 1, y + new_height - 1);

    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    image_get_clip(scr, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let (cx1, cy1, cx2, cy2) = (cx1 as i32, cy1 as i32, cx2 as i32, cy2 as i32);
    if cx1 > cx2 || cy1 > cy2 || x > cx2 || y > cy2 || x + new_width <= cx1 || y + new_height <= cy1 {
        return;
    }
    let ix_start: i32;
    if x < cx1 {
        ix_start = (cx1 - x).wrapping_mul(xstep);
        new_width -= cx1 - x;
        x = cx1;
    } else {
        ix_start = 0;
    }
    if x + new_width >= cx2 {
        new_width -= x + new_width - 1 - cx2;
    }
    let iy_start: i32;
    if y < cy1 {
        iy_start = (cy1 - y).wrapping_mul(ystep);
        new_height -= cy1 - y;
        y = cy1;
    } else {
        iy_start = 0;
    }
    if y + new_height > cy2 {
        new_height -= y + new_height - cy2;
    }

    let mut iy = iy_start;
    while new_height > 0 {
        let sl1 = scan_line_of(im, iy >> 16);
        let mut sl2 = scan_line_of(scr, y).offset(x as isize);
        let mut ix = ix_start;
        for _sx in 0..new_width {
            let d = *sl1.offset((ix >> 16) as isize);
            if !trans || d != 0 {
                *sl2 = d;
            }
            ix = ix.wrapping_add(xstep);
            sl2 = sl2.add(1);
        }
        new_height -= 1;
        y += 1;
        iy = iy.wrapping_add(ystep);
    }
}

/// image::scan_line(y): data + y * width (image.hpp).
#[inline(always)]
unsafe fn scan_line_of(im: *mut image, y: i32) -> *mut u8 {
    (*im).data.offset((y * (*im).w as i32) as isize)
}

/// image::add_dirty (image.hpp): forwards to the descriptor only when one exists.
#[inline(always)]
unsafe fn image_descriptor_add_dirty_img(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*im).special.is_null() {
        image_descriptor_add_dirty((*im).special as *mut c_void, x1, y1, x2, y2);
    }
}

// pal_win (the editor's palette window): never constructed outside the editor
#[export_name = "_ZN7pal_win11open_windowEv"]
pub unsafe extern "C" fn pal_win_open_window(_this: *mut c_void) {}
#[export_name = "_ZN7pal_win12close_windowEv"]
pub unsafe extern "C" fn pal_win_close_window(_this: *mut c_void) {}
#[export_name = "_ZN7pal_win12handle_eventER5event"]
pub unsafe extern "C" fn pal_win_handle_event(_this: *mut c_void, _ev: *mut event) {}
#[export_name = "_ZN7pal_win4drawEv"]
pub unsafe extern "C" fn pal_win_draw(_this: *mut c_void) {}
#[export_name = "_ZN7pal_win4saveEP8_IO_FILE"]
pub unsafe extern "C" fn pal_win_save(_this: *mut c_void, _fp: *mut c_void) {}
#[export_name = "_ZN7pal_win6resizeEii"]
pub unsafe extern "C" fn pal_win_resize(_this: *mut c_void, _xa: i32, _ya: i32) {}
#[export_name = "_ZN7pal_winC1EPv"]
pub unsafe extern "C" fn pal_win_ctor(_this: *mut c_void, _args: *mut c_void) {}
#[export_name = "_ZN7pal_winC2EPv"]
pub unsafe extern "C" fn pal_win_ctor2(_this: *mut c_void, _args: *mut c_void) {}
#[export_name = "_ZN7pal_winD1Ev"]
pub unsafe extern "C" fn pal_win_dtor(_this: *mut c_void) {}
#[export_name = "_ZN7pal_winD2Ev"]
pub unsafe extern "C" fn pal_win_dtor2(_this: *mut c_void) {}

// ---- dev_controll constructor/destructor, dev_term's vtable and entry points (were in shim/dev.cc). dev_term is a
// shell_term (vptr at 0, console base at 4, shcmd) followed by `dev_controll *dv`. ----
#[export_name = "_ZN12dev_controllC2Ev"]
pub unsafe extern "C" fn dev_controll_ctor_c2(this: *mut dev_controll) {
    abuse_dev_controll_ctor(this)
}
#[export_name = "_ZN12dev_controllC1Ev"]
pub unsafe extern "C" fn dev_controll_ctor_c1(this: *mut dev_controll) {
    abuse_dev_controll_ctor(this)
}
#[export_name = "_ZN12dev_controllD2Ev"]
pub unsafe extern "C" fn dev_controll_dtor_d2(this: *mut dev_controll) {
    abuse_dev_controll_dtor(this)
}
#[export_name = "_ZN12dev_controllD1Ev"]
pub unsafe extern "C" fn dev_controll_dtor_d1(this: *mut dev_controll) {
    abuse_dev_controll_dtor(this)
}

unsafe extern "C" fn dt_prompt(this: *mut c_void) {
    crate::ports::console::abuse_shell_term_prompt(this as *mut crate::types::shell_term::shell_term)
}
/// `void dev_term::execute(char *st) { abuse_dev_term_execute((console *)this, dv, st); }`
unsafe fn dev_term_execute_body(this: *mut c_void, st: *mut c_char) {
    let dv = *((this as *mut u8).add(core::mem::size_of::<crate::types::shell_term::shell_term>()) as *mut *mut dev_controll);
    abuse_dev_term_execute((this as *mut u8).add(4) as *mut c_void, dv, st)
}
unsafe extern "C" fn dt_execute(this: *mut c_void, st: *mut c_char) {
    dev_term_execute_body(this, st)
}
#[export_name = "_ZTV8dev_term"]
pub static DEV_TERM_VT: crate::ports::console::ShellTermVt = crate::ports::console::ShellTermVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    prompt: dt_prompt,
    execute: dt_execute,
};
#[export_name = "_ZN8dev_term7executeEPc"]
pub unsafe extern "C" fn dev_term_execute_x(this: *mut c_void, st: *mut c_char) {
    dev_term_execute_body(this, st)
}

