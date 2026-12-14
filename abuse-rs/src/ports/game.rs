//! abuse/src/game.c -- literal port (all of game.c: the `game` class methods, the file-level helpers and
//! `main`). The constructor and destructor of `game` stay in C++ (shim/game.cc forwards them to
//! abuse_game_ctor / abuse_game_dtor below). C++ `new`/`delete` of classes whose layout stays in C++ and
//! inline accessors of C++ headers go through the one-line trampolines in shim/game.cc (abuse_game_*).
//! Stack objects of C++ classes (spec_directory, time_marker, event) are MaybeUninit storage with the
//! C++ constructor/destructor called explicitly. Every `int`/`long` is i32 (long is 32 bit here).
//! C++ bugs preserved: see the comments at each site (e.g. joy_calb passes b2 twice, get_option, ...).
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_unsafe, static_mut_refs)]
#![allow(clippy::all)]
use crate::types::event::event;
use crate::types::fonts::JCFont;
use crate::types::game::game;
use crate::types::image::{image, palette};
use crate::types::jwindow::jwindow;
use crate::types::level::level;
use crate::types::time_marker::time_marker;
use crate::types::view::view;
use crate::types::window_manager::window_manager;
use core::ffi::{c_char, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};

// ---- constants (game.hpp, dev.hpp, id.hpp, netcfg.hpp, demo.hpp, input/event headers) ----
pub const SHIFT_RIGHT_DEFAULT: i32 = 0;
pub const SHIFT_DOWN_DEFAULT: i32 = 30;
const RUN_STATE: i32 = 0;
const PAUSE_STATE: i32 = 1;
const HELP_STATE: i32 = 2;
const INTRO_START_STATE: i32 = 3;
const INTRO_MORPH_STATE: i32 = 4;
const JOY_CALB_STATE: i32 = 5;
const MENU_STATE: i32 = 6;
const SCENE_STATE: i32 = 7;
const START_STATE: i32 = 8;
const BLACK: usize = 0;
const DEV_MOUSE_RELEASE: i32 = 3;
const MAP_MODE: i32 = 512;
const EDIT_MODE: i32 = 1;
const DRAW_LIGHTS: i32 = 64;
const DRAW_LINKS: i32 = 1024;
const DRAW_FG_LAYER: i32 = 2;
const DRAW_BG_LAYER: i32 = 4;
const DRAW_PEOPLE_LAYER: i32 = 8;
const DRAW_HELP_LAYER: i32 = 16;
const DRAW_FG_BOUND_LAYER: i32 = 128;
const PERFORMANCE_TEST_MODE: i32 = 32;
const SFX_INITIALIZED: i32 = 1;
const MUSIC_INITIALIZED: i32 = 2;
const AUTOTILE_WIDTH: i32 = 6;
const AUTOTILE_HEIGHT: i32 = 3;
const EV_SPURIOUS: i32 = 32;
const EV_KEY: i32 = 4;
const EV_KEYRELEASE: i32 = 128;
const EV_MOUSE_MOVE: i32 = 1;
const EV_MESSAGE: i32 = 1024;
const EV_CLOSE_WINDOW: i32 = 256;
const EV_RESIZE: i32 = 64;
const EV_REDRAW: i32 = 16;
const JK_LEFT: i32 = 258;
const JK_RIGHT: i32 = 259;
const JK_UP: i32 = 256;
const JK_DOWN: i32 = 257;
const JK_ESC: i32 = 27;
const JK_ALT_L: i32 = 262;
const JK_ALT_R: i32 = 263;
const JK_SPACE: i32 = 32;
const JK_ENTER: i32 = 13;
const JK_TAB: i32 = 9;
const JK_BACKSPACE: i32 = 8;
const JK_F10: i32 = 280;
const ID_QUIT_OK: i32 = 3313;
const ID_NULL: i32 = 0;
const JOY_OK: i32 = 3274;
const DEV_NULL: i32 = 3276;
const DO_VOLUME: i32 = 3265;
const ID_LEVEL_SAVE: i32 = 3323;
const CALB_JOY: i32 = 3271;
const TOP_MENU: i32 = 3270;
const DEV_QUIT: i32 = 3207;
const RAISE_SFX: i32 = 3266;
const LOWER_SFX: i32 = 3267;
const RAISE_MUSIC: i32 = 3268;
const LOWER_MUSIC: i32 = 3269;
const ID_DMODE_DRAW: i32 = 3372;
const SCMD_CHAT_KEYPRESS: u8 = 10;
const SCMD_KEYPRESS: u8 = 6;
const SCMD_EXT_KEYPRESS: u8 = 8;
const SCMD_KEYRELEASE: u8 = 7;
const SCMD_EXT_KEYRELEASE: u8 = 9;
const SCMD_SYNC: u8 = 11;
const SCMD_RELOAD: u8 = 5;
const INPUT_PROCESSING: i32 = 1;
const NET_SERVER: i32 = 1;
const NET_CLIENT: i32 = 2;
const DEMO_NORMAL: i32 = 0;
const DEMO_RECORDING: i32 = 1;
const DEMO_PLAYING: i32 = 2;
const TTINTS: usize = 9;
const WINDOW_FRAME_LEFT_OFS: i32 = 0; // WINDOW_FRAME_LEFT/TOP are frame_left()/frame_top() calls

// ---- C library ----
extern "C" {
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> i32;
    fn strlen(s: *const c_char) -> usize;
    fn strstr(h: *const c_char, n: *const c_char) -> *mut c_char;
    fn strtok(s: *mut c_char, d: *const c_char) -> *mut c_char;
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> i32;
    fn printf(fmt: *const c_char, ...) -> i32;
    fn fprintf(f: *mut c_void, fmt: *const c_char, ...) -> i32;
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fgets(buf: *mut c_char, n: i32, f: *mut c_void) -> *mut c_char;
    fn feof(f: *mut c_void) -> i32;
    fn fputs(s: *const c_char, f: *mut c_void) -> i32;
    fn getenv(s: *const c_char) -> *mut c_char;
    fn atoi(s: *const c_char) -> i32;
    fn abs(x: i32) -> i32;
    fn toupper(c: i32) -> i32;
    fn exit(code: i32) -> !;
    fn gets(s: *mut c_char) -> *mut c_char;
    static mut stderr: *mut c_void;
    static mut stdin: *mut c_void;
}

// ---- C++ free functions (the mangled names are the contract; see nm of game.o) ----
extern "C" {
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const c_char, ...);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const c_char) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, name: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Znwj"]
    fn operator_new(size: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z9get_eventR5eventP14window_manager"]
    fn get_event(ev: *mut event, wm: *mut window_manager);
    #[link_name = "_Z13event_waitingP14window_manager"]
    fn event_waiting(wm: *mut window_manager) -> i32;
    #[link_name = "_Z14close_graphicsv"]
    fn close_graphics();
    #[link_name = "_Z12image_uninitv"]
    fn image_uninit();
    #[link_name = "_Z10image_initv"]
    fn image_init();
    #[link_name = "_Z10milli_waitj"]
    fn milli_wait(t: u32);
    #[link_name = "_Z19get_filename_prefixv"]
    fn get_filename_prefix() -> *mut c_char;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *mut c_char, mode: *mut c_char) -> *mut c_void;
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut c_char) -> *mut c_char;
    #[link_name = "_Z15symbol_functionPv"]
    fn symbol_function(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *const c_char) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(sym: *mut c_void) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(sym: *mut c_void) -> *mut c_char;
    #[link_name = "_Z4evalPv"]
    fn eval(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function(sym: *mut c_void, args: *mut c_void) -> *mut c_void;
    #[link_name = "_Z9clear_tmpv"]
    fn clear_tmp();
    #[link_name = "_Z12light_screenP5imagellPht"]
    fn light_screen(screen: *mut image, xoff: i32, yoff: i32, white: *mut u8, amb: u16);
    #[link_name = "_Z19double_light_screenP5imagellPhtS0_ll"]
    fn double_light_screen(screen: *mut image, xoff: i32, yoff: i32, white: *mut u8, amb: u16, old: *mut image, ox1: i32, oy1: i32);
    #[link_name = "_Z11draw_panimsP4view"]
    fn draw_panims(v: *mut view);
    #[link_name = "_Z9draw_helpv"]
    fn draw_help();
    #[link_name = "_Z14profile_updatev"]
    fn profile_update();
    #[link_name = "_Z9profilingv"]
    fn profiling() -> i32;
    #[link_name = "_Z12confirm_quitv"]
    fn confirm_quit() -> i32;
    #[link_name = "_Z13gamma_correctRP7palettei"]
    fn gamma_correct(p: *mut *mut palette, n: i32);
    #[link_name = "_Z13joy_calibratev"]
    fn joy_calibrate();
    #[link_name = "_Z10joy_statusRiS_S_S_S_"]
    fn joy_status(b1: *mut i32, b2: *mut i32, b3: *mut i32, x: *mut i32, y: *mut i32);
    #[link_name = "_Z8joy_initiPPc"]
    fn joy_init(argc: i32, argv: *mut *mut c_char) -> i32;
    #[link_name = "_Z12show_verinfoiPPc"]
    fn show_verinfo(argc: i32, argv: *mut *mut c_char);
    #[link_name = "_Z10sound_initiPPc"]
    fn sound_init(argc: i32, argv: *mut *mut c_char) -> i32;
    #[link_name = "_Z12sound_uninitv"]
    fn sound_uninit();
    #[link_name = "_Z10timer_initv"]
    fn timer_init();
    #[link_name = "_Z12timer_uninitv"]
    fn timer_uninit();
    #[link_name = "_Z19set_filename_prefixPc"]
    fn set_filename_prefix(p: *mut c_char);
    #[link_name = "_Z24set_save_filename_prefixPc"]
    fn set_save_filename_prefix(p: *mut c_char);
    #[link_name = "_Z10jrand_initv"]
    fn jrand_init();
    #[link_name = "_Z15hl_selftest_runiPPc"]
    fn hl_selftest_run(argc: i32, argv: *mut *mut c_char);
    #[link_name = "_Z13hl_trace_stepv"]
    fn hl_trace_step();
    #[link_name = "_Z18set_spec_main_filePci"]
    fn set_spec_main_file(name: *mut c_char, n: i32);
    #[link_name = "_Z12set_dprinterPFvPcE"]
    fn set_dprinter(f: unsafe extern "C" fn(*mut c_char));
    #[link_name = "_Z11set_dgetterPFvPciE"]
    fn set_dgetter(f: unsafe extern "C" fn(*mut c_char, i32));
    #[link_name = "_Z20set_no_space_handlerPFvvE"]
    fn set_no_space_handler(f: unsafe extern "C" fn());
    #[link_name = "_Z15set_file_openerPFP5bFILEPcS1_E"]
    fn set_file_opener(f: unsafe extern "C" fn(*mut c_char, *mut c_char) -> *mut c_void);
    #[link_name = "_Z13open_nfs_filePcS_"]
    fn open_nfs_file(name: *mut c_char, mode: *mut c_char) -> *mut c_void;
    #[link_name = "_Z8net_initiPPc"]
    fn net_init(argc: i32, argv: *mut *mut c_char) -> i32;
    #[link_name = "_Z15set_file_serverPc"]
    fn set_file_server_name(name: *mut c_char) -> i32;
    #[link_name = "_Z15set_file_serverP11net_address"]
    fn set_file_server_addr(addr: *mut c_void) -> i32;
    #[link_name = "_Z10net_uninitv"]
    fn net_uninit();
    #[link_name = "_Z9net_startv"]
    fn net_start() -> i32;
    #[link_name = "_Z10net_reloadv"]
    fn net_reload();
    #[link_name = "_Z20request_server_entryv"]
    fn request_server_entry() -> i32;
    #[link_name = "_Z13become_serverPc"]
    fn become_server(name: *mut c_char) -> i32;
    #[link_name = "_Z16wait_min_playersv"]
    fn wait_min_players();
    #[link_name = "_Z9make_syncv"]
    fn make_sync() -> i16;
    #[link_name = "_Z18send_local_requestv"]
    fn send_local_request();
    #[link_name = "_Z13client_numberv"]
    fn client_number() -> i32;
    #[link_name = "_Z22get_inputs_from_serverPh"]
    fn get_inputs_from_server(buf: *mut u8) -> i32;
    #[link_name = "_Z23process_packet_commandsPhi"]
    fn process_packet_commands(buf: *mut u8, size: i32);
    #[link_name = "_Z19service_net_requestv"]
    fn service_net_request();
    #[link_name = "_Z12server_checkv"]
    fn server_check();
    #[link_name = "_Z9main_menuv"]
    fn main_menu();
    #[link_name = "_Z9share_endv"]
    fn share_end();
    #[link_name = "_Z8show_endv"]
    fn show_end();
    #[link_name = "_Z9show_selli"]
    fn show_sell(abortable: i32);
    #[link_name = "_Z5setupiPPc"]
    fn setup(argc: i32, argv: *mut *mut c_char);
    #[link_name = "_Z8dev_initiPPc"]
    fn dev_init(argc: i32, argv: *mut *mut c_char);
    #[link_name = "_Z11dev_cleanupv"]
    fn dev_cleanup();
    #[link_name = "_Z16toggle_edit_modev"]
    fn toggle_edit_mode();
    #[link_name = "_Z9load_dataiPPc"]
    fn load_data(argc: i32, argv: *mut *mut c_char);
    #[link_name = "_Z16get_key_bindingsv"]
    fn get_key_bindings();
    #[link_name = "_Z16calc_light_tableP7palette"]
    fn calc_light_table(p: *mut palette);
    #[link_name = "_Z23recalc_local_view_spacev"]
    fn recalc_local_view_space();
    #[link_name = "_Z8set_modeiiPPc"]
    fn set_mode(a: i32, argc: i32, argv: *mut *mut c_char);
    #[link_name = "_Z14set_frame_sizei"]
    fn set_frame_size(a: i32);
    #[link_name = "_Z17delete_all_lightsv"]
    fn delete_all_lights();
    #[link_name = "_Z15compiled_uninitv"]
    fn compiled_uninit();
    #[link_name = "_Z11lisp_uninitv"]
    fn lisp_uninit();
    #[link_name = "_Z9lisp_initll"]
    fn lisp_init(a: i32, b: i32);
    #[link_name = "_Z7compileRPc"]
    fn compile(s: *mut *mut c_char) -> *mut c_void;
    #[link_name = "_Z6lprintPv"]
    fn lprint(v: *mut c_void);
    #[link_name = "_Z15set_file_serverPc"]
    fn set_file_server_str(name: *mut c_char) -> i32;
    #[link_name = "_Z10mem_reportPc"]
    fn mem_report(name: *const c_char);
    #[link_name = "_Z12free_pframesv"]
    fn free_pframes();
    #[link_name = "_Z14config_cleanupv"]
    fn config_cleanup();
    #[link_name = "_Z9text_drawiiiiiPcP6JCFontPhc"]
    fn text_draw(y: i32, x1: i32, y1: i32, x2: i32, y2: i32, buf: *mut c_char, font: *mut JCFont, cmap: *mut u8, color: i8) -> i32;
    #[link_name = "_Z12jmalloc_initl"]
    fn jmalloc_init(size: i32);
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function2(sym: *mut c_void, args: *mut c_void) -> *mut c_void;
    #[link_name = "_Z15hl_selftest_runiPPc"]
    fn hl_selftest_run2(argc: i32, argv: *mut *mut c_char);
    #[link_name = "_ZN4viewC1EP11game_objectPS_i"]
    fn view_ctor(this: *mut view, focus: *mut c_void, next: *mut view, lock: i32);
    #[link_name = "_ZN4view4xoffEv"]
    fn view_xoff(this: *mut view) -> i32;
    #[link_name = "_ZN4view4yoffEv"]
    fn view_yoff(this: *mut view) -> i32;
    #[link_name = "_ZN4view17interpolated_xoffEv"]
    fn view_interpolated_xoff(this: *mut view) -> i32;
    #[link_name = "_ZN4view17interpolated_yoffEv"]
    fn view_interpolated_yoff(this: *mut view) -> i32;
    #[link_name = "_ZN4view8drawableEv"]
    fn view_drawable(this: *mut view) -> i32;
    #[link_name = "_ZN4view12local_playerEv"]
    fn view_local_player(this: *mut view) -> i32;
    #[link_name = "_ZN4view8x_centerEv"]
    fn view_x_center(this: *mut view) -> i32;
    #[link_name = "_ZN4view8y_centerEv"]
    fn view_y_center(this: *mut view) -> i32;
    #[link_name = "_ZN4view12handle_eventER5event"]
    fn view_handle_event(this: *mut view, ev: *mut event) -> i32;
    #[link_name = "_ZN4view13update_scrollEv"]
    fn view_update_scroll(this: *mut view);
    #[link_name = "_ZN4view21draw_character_damageEv"]
    fn view_draw_character_damage(this: *mut view);
    #[link_name = "_ZN4view9get_inputEv"]
    fn view_get_input(this: *mut view);
    #[link_name = "_ZN4viewD1Ev"]
    fn view_dtor(this: *mut view);
}


// ---- file-level globals of game.c (defined here: this port replaces game.o) ----
#[no_mangle]
pub static mut the_game: *mut game = null_mut();
#[no_mangle]
pub static mut eh: *mut window_manager = null_mut();   // window_manager *eh (game.c:54)
#[no_mangle]
pub static mut dev: i32 = 0;
#[no_mangle]
pub static mut shift_down: i32 = 30;                  // SHIFT_DOWN_DEFAULT
#[no_mangle]
pub static mut shift_right: i32 = 0;                  // SHIFT_RIGHT_DEFAULT
#[no_mangle]
pub static mut sum_diffs: f64 = 1.0;
#[no_mangle]
pub static mut total_diffs: f64 = 12.0;
#[no_mangle]
pub static mut total_active: i32 = 0;
#[no_mangle]
pub static mut map_xoff: i32 = 0;                     // long in C++ (32 bit here)
#[no_mangle]
pub static mut map_yoff: i32 = 0;
#[no_mangle]
pub static mut current_vxadd: i32 = 0;
#[no_mangle]
pub static mut current_vyadd: i32 = 0;
#[no_mangle]
pub static mut frame_panic: i32 = 0;
#[no_mangle]
pub static mut massive_frame_panic: i32 = 0;
#[no_mangle]
pub static mut demo_start: i32 = 0;
#[no_mangle]
pub static mut idle_ticks: i32 = 0;
#[no_mangle]
pub static mut req_end: i32 = 0;
#[no_mangle]
pub static mut start_argv: *mut *mut c_char = null_mut();
#[no_mangle]
pub static mut start_argc: i32 = 0;
#[no_mangle]
pub static mut has_joystick: i32 = 0;
#[no_mangle]
pub static mut registered: i32 = 0;
#[no_mangle]
pub static mut led_last_time: *mut time_marker = null_mut();
#[no_mangle]
pub static mut fps_mark_start: *mut time_marker = null_mut();
#[no_mangle]
pub static mut avg_fps: f64 = 15.0;
#[no_mangle]
pub static mut possible_fps: f64 = 15.0;

// ---- C++ objects with out-of-line methods (the object addresses are the contract) ----
extern "C" {
    static mut player_list: *mut view;
    static mut screen: *mut image;
    static mut pal: *mut palette;
    static mut old_pal: *mut palette;
    static mut xres: u32;
    static mut yres: u32;
    static mut current_level: *mut level;
    static mut current_automap: *mut c_void;
    static mut current_song: *mut c_void;
    static mut current_demo: *mut c_void;
    static mut dev_cont: *mut c_void;
    static mut dev_console: *mut c_void;
    static mut dev_menu: *mut c_void;
    static mut chat: *mut c_void;
    static mut chatting_enabled: u8;
    static mut color_table: *mut c_void;
    static mut stat_man: *mut c_void;
    static mut main_net_cfg: *mut c_void;
    static mut net_crcs: *mut c_void;
    static mut net_server: *mut c_void;
    static mut base: *mut c_void;
    static mut small_render: *mut image;
    static mut edit_mode: i32;
    static mut fps_on: i8;
    static mut interpolate_draw: i8;
    static mut figures: *mut *mut c_void;
    static mut object_names: *mut *mut c_char;
    static mut total_objects: i32;
    static mut total_weapons: i32;
    static mut weapon_types: *mut i32;
    static mut backtiles: *mut i32;
    static mut foretiles: *mut i32;
    static mut nbacktiles: i32;
    static mut nforetiles: i32;
    static mut f_wid: i32;
    static mut f_hi: i32;
    static mut b_wid: i32;
    static mut b_hi: i32;
    static mut bg_xmul: i32;
    static mut bg_xdiv: i32;
    static mut bg_ymul: i32;
    static mut bg_ydiv: i32;
    static mut border_tile: i32;
    static mut window_colors: i32;
    static mut vmm_image: i32;
    static mut pause_image: i32;
    static mut title_screen: i32;
    static mut c_normal: i32;
    static mut c_target: i32;
    static mut cdc_logo: i32;
    static mut big_font_pict: i32;
    static mut small_font_pict: i32;
    static mut console_font_pict: i32;
    static mut big_font: *mut JCFont;
    static mut console_font: *mut JCFont;
    static mut sfx_volume: i32;
    static mut music_volume: i32;
    static mut sound_avail: i32;
    static mut start_doubled: i32;
    static mut start_edit: i32;
    static mut start_running: i32;
    static mut light_connection_color: i32;
    static mut morph_sel_frame_color: i32;
    static mut white_light: *mut u8;
    static mut white_light_initial: *mut u8;
    static mut tints: [*mut u8; TTINTS];
    static mut total_help_screens: i32;
    static mut help_screens: *mut i32;
    static mut joy_picts: [i32; 18];
    static mut ambient_ramp: i16;
    static mut rand_on: u16;
    static mut verify_file_fun: *mut c_void;
    static mut jmalloc_min_low_size: i32;
    static mut level_file: [c_char; 100];
    static mut l_default_font: *mut c_void;
    static mut l_post_render: *mut c_void;
    static mut l_undefined: *mut c_void;
    static mut last_demo_mx: i32;
    static mut last_demo_my: i32;
    static mut cash: [u8; 0];
    static mut sbar: [u8; 0];
    static mut demo_man: [u8; 0];
    static mut scene_director: [u8; 0];
    static mut l_user_stack: [u8; 0];
    static mut l_ptr_stack: [u8; 0];
}
#[inline(always)]
unsafe fn cash_p() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}
#[inline(always)]
unsafe fn sbar_p() -> *mut c_void {
    addr_of_mut!(sbar) as *mut c_void
}
#[inline(always)]
unsafe fn demo_man_p() -> *mut c_void {
    addr_of_mut!(demo_man) as *mut c_void
}
#[inline(always)]
unsafe fn scene_director_p() -> *mut c_void {
    addr_of_mut!(scene_director) as *mut c_void
}
#[inline(always)]
unsafe fn l_user_stack_p() -> *mut c_void {
    addr_of_mut!(l_user_stack) as *mut c_void
}
#[inline(always)]
unsafe fn l_ptr_stack_p() -> *mut c_void {
    addr_of_mut!(l_ptr_stack) as *mut c_void
}

// cache.hpp: class cache_list (out-of-line methods; cash is one global object)
extern "C" {
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, i: i32) -> *mut image;
    #[link_name = "_ZN10cache_list3sfxEi"]
    fn cache_sfx(this: *mut c_void, i: i32) -> *mut c_void;
    #[link_name = "_ZN10cache_list5backtEi"]
    fn cache_backt(this: *mut c_void, i: i32) -> *mut backtile;
    #[link_name = "_ZN10cache_list5foretEi"]
    fn cache_foret(this: *mut c_void, i: i32) -> *mut foretile;
    #[link_name = "_ZN10cache_list13prof_poll_endEv"]
    fn cache_prof_poll_end(this: *mut c_void);
    #[link_name = "_ZN10cache_list15prof_poll_startEv"]
    fn cache_prof_poll_start(this: *mut c_void);
    #[link_name = "_ZN10cache_list5emptyEv"]
    fn cache_empty(this: *mut c_void);
}

use crate::types::backtile::backtile;
use crate::types::foretile::foretile;

// window_manager / jwindow / image / trans_image / sound / song methods (out-of-line)
extern "C" {
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: *mut window_manager);
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn wm_get_event(this: *mut window_manager, ev: *mut event);
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut window_manager, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *mut c_char) -> *mut jwindow;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: *mut window_manager, j: *mut jwindow);
    #[link_name = "_ZN14window_manager12show_windowsEv"]
    fn wm_show_windows(this: *mut window_manager);
    #[link_name = "_ZN14window_manager12hide_windowsEv"]
    fn wm_hide_windows(this: *mut window_manager);
    #[link_name = "_ZN7palette4loadEv"]
    fn palette_load(this: *mut palette);
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(this: *mut palette) -> *mut palette;
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> u8;
    #[link_name = "_ZN7palette5shiftEi"]
    fn palette_shift(this: *mut palette, n: i32);
    #[link_name = "_ZN5image4copyEv"]
    fn image_copy(this: *mut image) -> *mut image;
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image4lineEssssh"]
    fn image_line(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, c: i16);
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN5image8set_clipEssss"]
    fn image_set_clip(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, t: i8);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN11trans_image9put_imageEP5imageii"]
    fn trans_put_image(this: *mut c_void, screen: *mut image, x: i32, y: i32);
    #[link_name = "_ZN11trans_image18put_image_offsetedEP5imagePh"]
    fn trans_put_image_offseted(this: *mut c_void, screen: *mut image, s: *mut u8);
    #[link_name = "_ZN11trans_image16put_image_filledEP5imageiih"]
    fn trans_put_image_filled(this: *mut c_void, screen: *mut image, x: i32, y: i32, c: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut JCFont, screen: *mut image, x: i32, y: i32, s: *mut c_char, color: i32);
    #[link_name = "_ZN12dev_controll10load_stuffEv"]
    fn dev_load_stuff(this: *mut c_void);
    #[link_name = "_ZN12dev_controll9set_stateEi"]
    fn dev_set_state(this: *mut c_void, s: i32);
    #[link_name = "_ZN12dev_controll8dev_drawEP4view"]
    fn dev_dev_draw(this: *mut c_void, v: *mut view);
    #[link_name = "_ZN12dev_controll12handle_eventER5event"]
    fn dev_handle_event(this: *mut c_void, ev: *mut event);
    #[link_name = "_ZN12dev_controll12ok_to_scrollEv"]
    fn dev_ok_to_scroll(this: *mut c_void) -> i32;
    #[link_name = "_ZN12dev_controll11need_arrowsEv"]
    fn dev_need_arrows(this: *mut c_void) -> i32;
    #[link_name = "_ZN12dev_controll14toggle_toolbarEv"]
    fn dev_toggle_toolbar(this: *mut c_void);
    #[link_name = "_ZN4song4playEh"]
    fn song_play(this: *mut c_void, vol: u8);
    #[link_name = "_ZN4song4stopEl"]
    fn song_stop(this: *mut c_void, x: i32);
    #[link_name = "_ZN4song7playingEv"]
    fn song_playing(this: *mut c_void) -> i32;
    #[link_name = "_ZN4song10set_volumeEi"]
    fn song_set_volume(this: *mut c_void, v: i32);
    #[link_name = "_ZN12sound_effect4playEiii"]
    fn sfx_play(this: *mut c_void, v: i32, pitch: i32, pan: i32);
    #[link_name = "_ZN7automap4drawEv"]
    fn automap_draw(this: *mut c_void);
    #[link_name = "_ZN7automap12handle_eventER5event"]
    fn automap_handle_event(this: *mut c_void, ev: *mut event);
    #[link_name = "_ZN7console10put_stringEPc"]
    fn console_put_string(this: *mut c_void, s: *mut c_char);
    #[link_name = "_ZN7console4showEv"]
    fn console_show(this: *mut c_void);
    #[link_name = "_ZN7console4hideEv"]
    fn console_hide(this: *mut c_void);
    #[link_name = "_ZN17net_configuration12notify_resetEv"]
    fn net_notify_reset(this: *mut c_void) -> i32;
    #[link_name = "_ZN17net_configuration13restart_stateEv"]
    fn net_restart_state(this: *mut c_void) -> i32;
    #[link_name = "_ZN11crc_manager8clean_upEv"]
    fn crc_clean_up(this: *mut c_void);
    #[link_name = "_ZN14spec_directoryC1EP5bFILE"]
    fn spec_dir_ctor(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN14spec_directoryD1Ev"]
    fn spec_dir_dtor(this: *mut c_void);
    #[link_name = "_ZN14spec_directory4findEPc"]
    fn spec_dir_find(this: *mut c_void, name: *const c_char) -> *mut c_void;
    #[link_name = "_ZN14spec_directory4findEi"]
    fn spec_dir_find_i(this: *mut c_void, n: i32) -> *mut c_void;
    #[link_name = "_ZN5level10draw_areasEP4view"]
    fn level_draw_areas(this: *mut level, v: *mut view);
    #[link_name = "_ZN5level11add_activesEllll"]
    fn level_add_actives(this: *mut level, x1: i32, y1: i32, x2: i32, y2: i32) -> i32;
    #[link_name = "_ZN5level12draw_objectsEP4view"]
    fn level_draw_objects(this: *mut level, v: *mut view);
    #[link_name = "_ZN5level24interpolate_draw_objectsEP4view"]
    fn level_interpolate_draw_objects(this: *mut level, v: *mut view);
    #[link_name = "_ZN5level13add_drawablesEllll"]
    fn level_add_drawables(this: *mut level, x1: i32, y1: i32, x2: i32, y2: i32) -> i32;
    #[link_name = "_ZN5level14unactivate_allEv"]
    fn level_unactivate_all(this: *mut level);
    #[link_name = "_ZN5level19level_loaded_notifyEv"]
    fn level_loaded_notify(this: *mut level);
    #[link_name = "_ZN5level4tickEv"]
    fn level_tick(this: *mut level);
    #[link_name = "_ZN5levelC1EiiPc"]
    fn level_ctor_name(this: *mut level, w: i32, h: i32, name: *mut c_char);
    #[link_name = "_ZN5levelC1EP14spec_directoryP5bFILEPc"]
    fn level_ctor_sd(this: *mut level, sd: *mut c_void, fp: *mut c_void, name: *mut c_char);
    #[link_name = "_ZN5level13delete_objectEP11game_object"]
    fn level_delete_object(this: *mut level, o: *mut c_void);
    #[link_name = "_ZN6button4pushEv"]
    fn button_push(this: *mut c_void);
    #[link_name = "_ZN10status_bar4stepEv"]
    fn sbar_step(this: *mut c_void);
    #[link_name = "_ZN10status_bar11draw_updateEv"]
    fn sbar_draw_update(this: *mut c_void);
    #[link_name = "_ZN10status_bar6redrawEP5image"]
    fn sbar_redraw(this: *mut c_void, screen: *mut image);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn time_diff(this: *mut time_marker, other: *mut time_marker) -> f64;
    #[link_name = "_ZN11time_marker8get_timeEv"]
    fn time_get(this: *mut time_marker);
    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_ctor(this: *mut time_marker);
}


const SPEC_PALETTE: i32 = 2;

#[no_mangle]
pub static mut req_name: [c_char; 100] = [0; 100];

// ---- small helpers that replace inline C++ accessors (game.hpp / jwindow.hpp / image.hpp) ----
#[inline(always)]
unsafe fn ftile_width() -> i32 {
    f_wid
}
#[inline(always)]
unsafe fn ftile_height() -> i32 {
    f_hi
}
#[inline(always)]
unsafe fn btile_width() -> i32 {
    b_wid
}
#[inline(always)]
unsafe fn btile_height() -> i32 {
    b_hi
}
#[inline(always)]
unsafe fn img_width(im: *mut image) -> i16 {
    (*im).w
}
#[inline(always)]
unsafe fn img_height(im: *mut image) -> i16 {
    (*im).h
}
#[inline(always)]
unsafe fn img_scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32 * (*im).w as i32) as isize)
}
// image.hpp: dirt_on/dirt_off/add_dirty/dirt_on touch the image_descriptor only when it exists
#[inline(always)]
unsafe fn img_dirt_off(im: *mut image) {
    let s = (*im).special;
    if !s.is_null() && (*s).keep_dirt != 0 {
        (*s).keep_dirt = 0;
    }
}
#[inline(always)]
unsafe fn img_dirt_on(im: *mut image) {
    let s = (*im).special;
    if !s.is_null() {
        (*s).keep_dirt = 1;
    }
}
#[inline(always)]
unsafe fn img_add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    let s = (*im).special;
    if !s.is_null() {
        image_descriptor_add_dirty(s as *mut c_void, x1, y1, x2, y2);
    }
}
#[inline(always)]
unsafe fn wm_font(wm: *mut window_manager) -> *mut JCFont {
    (*wm).fnt
}
#[inline(always)]
unsafe fn cache_img_(i: i32) -> *mut image {
    cache_img(cash_p(), i)
}
#[inline(always)]
unsafe fn cache_in_use() -> i32 {
    abuse_game_cash_in_use()
}
#[inline(always)]
pub(crate) unsafe fn get_bg_(g: *mut game, x: i32) -> *mut backtile {
    if x < 0 || x >= nbacktiles || *backtiles.offset(x as isize) < 0 {
        cache_backt(cash_p(), *backtiles.add(BLACK))
    } else {
        cache_backt(cash_p(), *backtiles.offset(x as isize))
    }
}
#[inline(always)]
pub(crate) unsafe fn get_fg_(g: *mut game, x: i32) -> *mut foretile {
    if x < 0 || x >= nforetiles || *foretiles.offset(x as isize) < 0 {
        cache_foret(cash_p(), *foretiles.add(BLACK))
    } else {
        cache_foret(cash_p(), *foretiles.offset(x as isize))
    }
}
#[inline(always)]
unsafe fn key_down_(g: *mut game, key: i32) -> i32 {
    ((*g).keymap[(key / 8) as usize] & (1 << (key % 8))) as i32
}
#[inline(always)]
unsafe fn set_key_down_(g: *mut game, key: i32, x: i32) {
    let k = (key / 8) as usize;
    let bit = 1u8 << (key % 8);
    if x != 0 {
        (*g).keymap[k] |= bit;
    } else {
        (*g).keymap[k] &= !bit;
    }
}
#[inline(always)]
unsafe fn reset_keymap_(g: *mut game) {
    memset((*g).keymap.as_mut_ptr() as *mut c_void, 0, 512 / 8);
}
#[inline(always)]
unsafe fn set_delay_(g: *mut game, on: i32) {
    (*g).no_delay = (on == 0) as i32;
}

// ---- lines 84-105 ----
#[export_name = "_Z9open_FILEPcS_"]
pub unsafe extern "C" fn open_FILE(filename: *mut c_char, mode: *mut c_char) -> *mut c_void {
    let mut tmp_name = [0 as c_char; 200];
    if !get_filename_prefix().is_null() && *filename.add(0) != b'/' as c_char {
        sprintf(tmp_name.as_mut_ptr(), b"%s%s\0".as_ptr() as *const c_char, get_filename_prefix(), filename);
    } else {
        strcpy(tmp_name.as_mut_ptr(), filename);
    }
    fopen(tmp_name.as_ptr(), mode)
}

// ---- lines 108-135 ----
#[export_name = "_Z15handle_no_spacev"]
pub unsafe extern "C" fn handle_no_space() {
    let no_space_msg: *const c_char = b"\nYou are out of disk space or the game\nwas unable to write to disk for some reason\nThe game cannot continue, please check this out\nand try again.\n\0".as_ptr() as *const c_char;
    if !eh.is_null() {
        let wm = eh;
        let btn = abuse_game_new_button(frame_left(), frame_top(), ID_QUIT_OK, b"Quit\0".as_ptr() as *mut c_char,
            abuse_game_new_info_field(frame_left(), frame_top() + (*wm_font(wm)).th * 2, ID_NULL,
                no_space_msg as *mut c_char, null_mut()));
        let no_space = wm_new_window(wm, 0, 0, -1, -1, btn, b"ERROR\0".as_ptr() as *mut c_char);
        let mut ev = MaybeUninit::<event>::uninit();
        let evp = ev.as_mut_ptr();
        abuse_game_event_init(evp);
        loop {
            wm_flush_screen(wm);
            wm_get_event(wm, evp);
            if (*evp).ty == EV_MESSAGE && (*evp).message_id == ID_QUIT_OK {
                break;
            }
        }
        wm_close_window(wm, no_space);
        close_graphics();
        exit(1);
    } else {
        fprintf(stderr, b"%s\n\0".as_ptr() as *const c_char, no_space_msg);
        exit(0);
    }
}

// ---- lines 137-170 ----
#[export_name = "_ZN4game10play_soundEiill"]
pub unsafe extern "C" fn game_play_sound(this: *mut game, id: i32, vol: i32, x: i32, y: i32) {
    if sound_avail & SFX_INITIALIZED != 0 {
        if vol < 15 {
            return;
        }
        if player_list.is_null() {
            return;
        }
        let mut mdist: u32 = 0xffffffff;
        let mut cd: *mut view = null_mut();
        let mut f = player_list;
        while !f.is_null() {
            if view_local_player(f) != 0 {
                let cx: i32 = abs(view_x_center(f).wrapping_sub(x));
                let cy: i32 = abs(view_y_center(f).wrapping_sub(y));
                let d: i32 = if cx < cy {
                    cx.wrapping_add(cy).wrapping_sub(cx >> 1)
                } else {
                    cx.wrapping_add(cy).wrapping_sub(cy >> 1)
                };
                if (d as u32) < mdist {
                    cd = f;
                    mdist = d as u32;
                }
            }
            f = (*f).next;
        }
        if mdist > 500 || cd.is_null() {
            return;
        }
        if mdist < 100 {
            mdist = 0;
        } else {
            mdist = mdist.wrapping_sub(100);
        }
        // (400-mdist)*sfx_volume/400-(127-vol): unsigned arithmetic in C++, converted to int at the end
        let v: i32 = ((400u32.wrapping_sub(mdist)).wrapping_mul(sfx_volume as u32) / 400)
            .wrapping_sub((127i32.wrapping_sub(vol)) as u32) as i32;
        if v > 0 && (sound_avail & SFX_INITIALIZED) != 0 {
            sfx_play(cache_sfx(cash_p(), id), v, 128, 128);
        }
    }
}

// ---- lines 172-180 ----
#[export_name = "_Z10get_optionPc"]
pub unsafe extern "C" fn get_option(name: *mut c_char) -> i32 {
    let mut i: i32 = 1;
    while i < start_argc {
        if strcmp(*start_argv.offset(i as isize), name) == 0 {
            return i;
        }
        i += 1;
    }
    0
}

// ---- lines 182-202 ----
#[export_name = "_Z16make_screen_sizeii"]
pub unsafe extern "C" fn make_screen_size(mut w: i32, mut h: i32) {
    let mut f = player_list;
    while !f.is_null() {
        if view_local_player(f) != 0 {
            // xres/yres are unsigned in C++: the comparisons and (xres+1)/2 etc. are unsigned
            if (w as u32) >= xres.wrapping_sub(1) {
                w = xres.wrapping_sub(2) as i32;
            }
            if (h as u32) >= yres.wrapping_sub(1) {
                h = yres.wrapping_sub(2) as i32;
            }
            let xh: i32 = (xres.wrapping_add(1) / 2) as i32;
            (*f).suggest.cx1 = xh.wrapping_sub(w / 2);
            (*f).suggest.cx2 = xh.wrapping_add(w / 2);
            let yh: i32 = (yres.wrapping_sub(31) / 2) as i32;
            (*f).suggest.cy1 = yh.wrapping_add(5).wrapping_sub(h / 2);
            let yh2: i32 = (yres.wrapping_sub(51) / 2) as i32;
            (*f).suggest.cy2 = yh2.wrapping_add(5).wrapping_add(h / 2);
            (*f).suggest.shift_down = (*f).shift_down;
            (*f).suggest.shift_right = (*f).shift_right;
            (*f).suggest.pan_x = (*f).pan_x;
            (*f).suggest.pan_y = (*f).pan_y;
            (*f).suggest.send_view = 1;
        }
        f = (*f).next;
    }
}

// ---- lines 204-235 ----
#[export_name = "_ZN4game10grow_viewsEi"]
pub unsafe extern "C" fn game_grow_views(this: *mut game, amount: i32) {
    let mut f = (*this).first_view;
    while !f.is_null() {
        if view_local_player(f) != 0 {
            (*f).suggest.cx1 = (*f).cx1.wrapping_sub(amount);
            (*f).suggest.cy1 = (*f).cy1.wrapping_sub(amount / 2);
            (*f).suggest.cx2 = (*f).cx2.wrapping_add(amount);
            (*f).suggest.cy2 = (*f).cy2.wrapping_add(amount / 2);
            (*f).suggest.shift_down = (*f).shift_down;
            (*f).suggest.shift_right = (*f).shift_right;
            (*f).suggest.pan_x = (*f).pan_x;
            (*f).suggest.pan_y = (*f).pan_y;
            (*f).suggest.send_view = 1;
        }
        f = (*f).next;
    }

    f = (*this).first_view;
    while !f.is_null() {
        if view_local_player(f) != 0 {
            if (*f).suggest.cx2.wrapping_sub((*f).suggest.cx1) < 20
                || (*f).suggest.cy2.wrapping_sub((*f).suggest.cy1) < 15
                || (*f).suggest.cx1 < 0
                || (*f).suggest.cy1 < 0
            {
                (*f).suggest.send_view = 0;
            }
            if !(*f).next.is_null() && view_local_player((*f).next) != 0 && (*f).suggest.cy2 >= (*(*f).next).cy1 {
                (*f).suggest.send_view = 0;
            }
        }
        f = (*f).next;
    }
}

// ---- lines 237-249 ----
#[export_name = "_ZN4game3panEii"]
pub unsafe extern "C" fn game_pan(this: *mut game, xv: i32, yv: i32) {
    (*(*this).first_view).pan_x = (*(*this).first_view).pan_x.wrapping_add(xv);
    (*(*this).first_view).pan_y = (*(*this).first_view).pan_y.wrapping_add(yv);
}

#[export_name = "_ZN4game7view_inEii"]
pub unsafe extern "C" fn game_view_in(this: *mut game, mousex: i32, mousey: i32) -> *mut view {
    let mut f = (*this).first_view;
    while !f.is_null() {
        if view_drawable(f) != 0 && mousex >= (*f).cx1 && mousey >= (*f).cy1 && mousex <= (*f).cx2 && mousey <= (*f).cy2 {
            return f;
        }
        f = (*f).next;
    }
    null_mut()
}

#[export_name = "_Z13playing_statei"]
pub unsafe extern "C" fn playing_state(state: i32) -> i32 {
    if state == RUN_STATE || state == PAUSE_STATE {
        1
    } else {
        0
    }
}

// ---- lines 257-289 ----
#[export_name = "_ZN4game8ftile_onEiiRlS0_"]
pub unsafe extern "C" fn game_ftile_on(this: *mut game, screenx: i32, screeny: i32, x: *mut i32, y: *mut i32) {
    game_mouse_to_game(this, screenx, screeny, x, y, null_mut());
    *x = (*x).wrapping_div(ftile_width());
    *y = (*y).wrapping_div(ftile_height());
}

#[export_name = "_ZN4game8btile_onEiiRlS0_"]
pub unsafe extern "C" fn game_btile_on(this: *mut game, screenx: i32, screeny: i32, x: *mut i32, y: *mut i32) {
    let f = game_view_in(this, screenx, screeny);
    if !f.is_null() {
        let xo = view_xoff(f).wrapping_mul(bg_xmul).wrapping_div(bg_xdiv);
        *x = (screenx.wrapping_sub((*f).cx1).wrapping_add(xo)).wrapping_div(b_wid);
        let yo = view_yoff(f).wrapping_mul(bg_ymul).wrapping_div(bg_ydiv);
        *y = (screeny.wrapping_sub((*f).cy1).wrapping_add(yo)).wrapping_div(b_hi);
    } else {
        *x = -1;
        *y = -1;
    }
}

// ---- lines 291-349 ----
#[export_name = "_ZN4game13mouse_to_gameEllRlS0_P4view"]
pub unsafe extern "C" fn game_mouse_to_game(this: *mut game, x: i32, y: i32, gamex: *mut i32, gamey: *mut i32, f0: *mut view) {
    let mut f = f0;
    if f.is_null() {
        f = game_view_in(this, x, y);
        if f.is_null() {
            f = player_list; // if not in a view use the first on
        }
    }
    if !f.is_null() {
        if dev & MAP_MODE != 0 {
            *gamex = (x.wrapping_sub((*f).cx1).wrapping_mul(ftile_width()) / AUTOTILE_WIDTH)
                .wrapping_add(map_xoff.wrapping_mul(ftile_width()));
            *gamey = (y.wrapping_sub((*f).cy1).wrapping_mul(ftile_height()) / AUTOTILE_HEIGHT)
                .wrapping_add(map_yoff.wrapping_mul(ftile_height()));
        } else {
            *gamex = x.wrapping_sub((*f).cx1).wrapping_add(view_xoff(f));
            *gamey = y.wrapping_sub((*f).cy1).wrapping_add(view_yoff(f));
        }
    }
}

#[export_name = "_ZN4game13game_to_mouseEllP4viewRlS2_"]
pub unsafe extern "C" fn game_game_to_mouse(this: *mut game, gamex: i32, gamey: i32, which: *mut view, x: *mut i32, y: *mut i32) {
    if dev & MAP_MODE != 0 {
        let mut x1: i32;
        let mut y1: i32;
        if dev & EDIT_MODE != 0 {
            x1 = map_xoff;
            y1 = map_yoff;
        } else {
            if !(*which).focus.is_null() {
                let focus = (*which).focus as *mut crate::types::simple_object::game_object;
                x1 = (*focus).base.x.wrapping_div(ftile_width())
                    .wrapping_sub(((*which).cx2.wrapping_sub((*which).cx1)) / AUTOTILE_WIDTH / 2);
                y1 = (*focus).base.y.wrapping_div(ftile_height())
                    .wrapping_sub(((*which).cy2.wrapping_sub((*which).cy1)) / AUTOTILE_HEIGHT / 2);
            } else {
                x1 = 0;
                y1 = 0;
            }
        }
        if x1 < 0 {
            x1 = 0;
        }
        if y1 < 0 {
            y1 = 0;
        }

        *x = gamex.wrapping_mul(AUTOTILE_WIDTH).wrapping_div(ftile_width())
            .wrapping_sub(x1.wrapping_mul(AUTOTILE_WIDTH))
            .wrapping_add((*which).cx1);
        if x1 > 0 {
            let focus = (*which).focus as *mut crate::types::simple_object::game_object;
            *x = (*x).wrapping_sub(((*focus).base.x.wrapping_mul(AUTOTILE_WIDTH) / ftile_width()) % AUTOTILE_WIDTH);
        }

        *y = gamey.wrapping_mul(AUTOTILE_HEIGHT).wrapping_div(ftile_height())
            .wrapping_sub(y1.wrapping_mul(AUTOTILE_HEIGHT))
            .wrapping_add((*which).cy1);
        if y1 > 0 {
            let focus = (*which).focus as *mut crate::types::simple_object::game_object;
            *y = (*y).wrapping_sub(((*focus).base.y.wrapping_mul(AUTOTILE_HEIGHT) / ftile_height()) % AUTOTILE_HEIGHT);
        }
    } else {
        *x = gamex.wrapping_sub(view_xoff(which)).wrapping_add((*which).cx1);
        *y = gamey.wrapping_sub(view_yoff(which)).wrapping_add((*which).cy1);
    }
}

// ---- lines 351-368 ----
#[export_name = "_Z12window_statei"]
pub unsafe extern "C" fn window_state(state: i32) -> i32 {
    match state {
        RUN_STATE | PAUSE_STATE | JOY_CALB_STATE => 1,
        INTRO_START_STATE | HELP_STATE | INTRO_MORPH_STATE | MENU_STATE | SCENE_STATE => 0,
        _ => 1,
    }
}

// ---- lines 372-442 ----
#[export_name = "_ZN4game9set_stateEi"]
pub unsafe extern "C" fn game_set_state(this: *mut game, new_state: i32) {
    let mut d = 0;
    reset_keymap_(this); // we think all the keys are up right now
    if playing_state(new_state) != 0 && playing_state((*this).state) == 0 {
        if !(*this).first_view.is_null() && (*this).first_view != player_list {
            while !(*this).first_view.is_null() {
                let tmp = (*this).first_view;
                (*this).first_view = (*tmp).next;
                abuse_game_delete_view(tmp);
            }
            (*this).first_view = (*this).old_view;
            (*this).old_view = null_mut();
        }
        (*this).first_view = player_list;
        d = 1;
    } else if playing_state(new_state) == 0 && (playing_state((*this).state) != 0 || (*this).state == START_STATE) {
        if !player_list.is_null() {
            (*this).first_view = abuse_game_new_view((*player_list).focus, null_mut(), -1);
            (*(*this).first_view).pan_x = view_xoff(player_list);
            (*(*this).first_view).pan_y = view_yoff(player_list);
        } else {
            (*this).first_view = abuse_game_new_view(null_mut(), null_mut(), 0);
        }
        let fv = (*this).first_view;
        (*fv).cx1 = ((xres.wrapping_add(1)) / 2) as i32 - 155;
        (*fv).cy1 = ((yres.wrapping_add(1)) / 2) as i32 - 95;
        (*fv).cx2 = ((xres.wrapping_add(1)) / 2) as i32 + 155;
        if total_weapons != 0 {
            (*fv).cy2 = ((yres.wrapping_add(1)) / 2) as i32 + 68;
        } else {
            (*fv).cy2 = ((yres.wrapping_add(1)) / 2) as i32 + 95;
        }
        d = 1;
    }

    // switching to/from scene mode cause the screen size to change and the border to change
    // so we need to redraw.
    if window_state(new_state) != 0 && window_state((*this).state) == 0 {
        wm_show_windows(eh);
    } else if window_state(new_state) == 0 && window_state((*this).state) != 0 {
        wm_hide_windows(eh);
    }

    let old_state = (*this).state;
    (*this).state = new_state;

    palette_load(pal); // restore old palette

    if playing_state((*this).state) != 0 && (dev & EDIT_MODE) == 0 {
        abuse_game_set_mouse_shape(eh, image_copy(cache_img_(c_target)), 8, 8);
    } else {
        abuse_game_set_mouse_shape(eh, image_copy(cache_img_(c_normal)), 1, 1);
    }

    if old_state == SCENE_STATE && new_state != SCENE_STATE {
        d = 1;
        abuse_game_scene_set_abort(0); // don't skip any more scene stuff
    } else if new_state == SCENE_STATE && old_state != SCENE_STATE {
        d = 1;
    }

    if d != 0 {
        game_draw(this, ((*this).state == SCENE_STATE) as i32);
    }

    dev_set_state(dev_cont, new_state);
}

// ---- lines 444-471 ----
#[export_name = "_ZN4game8joy_calbER5event"]
pub unsafe extern "C" fn game_joy_calb(this: *mut game, ev: *mut event) {
    if !(*this).joy_win.is_null() {
        // make sure the joy stick calibration window is open
        if (*ev).ty == EV_SPURIOUS {
            // spurious means we should update your status
            // C++ leaves b1, x, y uninitialised; joy_status sets them (headless: virtual joystick)
            let mut b1: i32 = 0;
            let mut b2: i32 = 0;
            let b3: i32 = 0;
            let mut x: i32 = 0;
            let mut y: i32 = 0;
            let pb2 = &mut b2 as *mut i32;
            // C++ passes b2 for both b2 and b3 here (preserved)
            joy_status(&mut b1, pb2, pb2, &mut x, &mut y);
            let mut but = b1 | b2 | b3;
            if x > 0 {
                x = 1;
            } else if x < 0 {
                x = -1;
            }
            if y > 0 {
                y = 1;
            } else if y < 0 {
                y = -1;
            }
            if but != 0 {
                but = 1;
            }
            let dx = frame_left() + 20;
            let dy = frame_top() + 5;
            let jim = cache_img_(joy_picts[(but * 9 + (y + 1) * 3 + x + 1) as usize]);
            let jw = (*(*this).joy_win).screen;
            image_bar(
                jw,
                dx as i16,
                dy as i16,
                (dx + img_width(jim) as i32 + 6) as i16,
                (dy + img_height(jim) as i32 + 6) as i16,
                (*eh).bk as u8,
            );
            image_put_image(jim, (*(*this).joy_win).screen, (dx + 3) as i16, (dy + 3) as i16, 0);

            if but != 0 {
                joy_calibrate();
            }
        } else if (*ev).ty == EV_MESSAGE && (*ev).message_id == JOY_OK {
            wm_close_window(eh, (*this).joy_win);
            (*this).joy_win = null_mut();
            game_set_state(this, MENU_STATE);
        }
    }
}

// ---- lines 473-482 ----
#[export_name = "_ZN4game11menu_selectER5event"]
pub unsafe extern "C" fn game_menu_select(this: *mut game, ev: *mut event) {
    (*this).state = DEV_MOUSE_RELEASE;
    // (the body that pushed the menu selection is commented out in the C++ source)
}

// ---- lines 485-490 ----
#[export_name = "_ZN4game9show_helpEPc"]
pub unsafe extern "C" fn game_show_help(this: *mut game, st: *mut c_char) {
    strcpy((*this).help_text.as_mut_ptr(), st);
    (*this).help_text_frames = 0;
    (*this).refresh = 1;
}

// ---- lines 492-496 ----
#[export_name = "_ZN4game10draw_valueEP5imageiiiiii"]
pub unsafe extern "C" fn game_draw_value(this: *mut game, scr: *mut image, x: i32, y: i32, w: i32, h: i32, val: i32, max: i32) {
    image_bar(scr, x as i16, y as i16, (x + w - 1) as i16, (y + h) as i16, (*eh).low as u8);
    image_bar(scr, x as i16, (y + 1) as i16, (x + w * val / max) as i16, (y + h - 1) as i16, (*eh).hi as u8);
}

// ---- lines 499-504 ----
#[export_name = "_ZN4game9set_levelEP5level"]
pub unsafe extern "C" fn game_set_level(this: *mut game, nl: *mut level) {
    if !current_level.is_null() {
        abuse_game_delete_level(current_level);
    }
    current_level = nl;
}

// ---- lines 506-542 ----
#[export_name = "_ZN4game10load_levelEPc"]
pub unsafe extern "C" fn game_load_level(this: *mut game, name: *mut c_char) {
    if !current_level.is_null() {
        abuse_game_delete_level(current_level);
    }

    let fp = open_file(name, b"rb\0".as_ptr() as *mut c_char);

    if abuse_game_bfile_open_failure(fp) != 0 {
        abuse_game_delete_bfile(fp);
        current_level = abuse_game_new_level_name(100, 100, name);
        let mut msg = [0 as c_char; 100];
        sprintf(msg.as_mut_ptr(), symbol_str(b"no_file\0".as_ptr() as *mut c_char) as *const c_char, name);
        game_show_help(this, msg.as_mut_ptr());
    } else {
        let mut sd = MaybeUninit::<crate::types::specs::spec_directory>::uninit();
        let sdp = sd.as_mut_ptr() as *mut c_void;
        spec_dir_ctor(sdp, fp);

        let e = spec_dir_find(sdp, b"Copyright 1995 Crack dot Com, All Rights reserved\0".as_ptr() as *const c_char);
        if e.is_null() {
            game_show_help(the_game, symbol_str(b"missing_c\0".as_ptr() as *mut c_char));
            current_level = abuse_game_new_level_name(100, 100, b"untitled\0".as_ptr() as *mut c_char);
            (*the_game).refresh = 1; // need_refresh()
        } else {
            current_level = abuse_game_new_level_sd(sdp, fp, name);
        }
        abuse_game_delete_bfile(fp);
        spec_dir_dtor(sdp);
    }

    abuse_game_base_set_current_tick((abuse_game_level_tick_counter(current_level) & 0xff) as u8);

    level_loaded_notify(current_level);
    (*the_game).help_text_frames = 0;
}

// ---- lines 544-548 ----
#[export_name = "_ZN4game4doneEv"]
pub unsafe extern "C" fn game_done(this: *mut game) -> i32 {
    ((*this).finished != 0 || (!main_net_cfg.is_null() && net_restart_state(main_net_cfg) != 0)) as i32
}

// ---- lines 550-558 ----
#[export_name = "_ZN4game11end_sessionEv"]
pub unsafe extern "C" fn game_end_session(this: *mut game) {
    (*this).finished = 1;
    if !main_net_cfg.is_null() {
        abuse_game_delete_net_config(main_net_cfg);
        main_net_cfg = null_mut();
    }
}

// ---- lines 560-577 ----
#[export_name = "_ZN4game12put_block_fgEiiP11trans_image"]
pub unsafe extern "C" fn game_put_block_fg(this: *mut game, x: i32, y: i32, im: *mut c_void) {
    let mut f = (*this).first_view;
    while !f.is_null() {
        if view_drawable(f) != 0 {
            let xoff = view_xoff(f);
            let yoff = view_yoff(f);
            let (viewx1, viewy1, viewx2, viewy2) = ((*f).cx1, (*f).cy1, (*f).cx2, (*f).cy2);
            if xoff / ftile_width() > x
                || xoff / ftile_width() + (viewx2 - viewx1) / ftile_width() + 1 < x
                || yoff / ftile_height() > y
                || yoff / ftile_height() + (viewy2 - viewy1) / ftile_height() + 1 < y
            {
                return;
            }
            let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
            image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
            image_set_clip(screen, viewx1 as i16, viewy1 as i16, viewx2 as i16, viewy2 as i16);
            trans_put_image(
                im,
                screen,
                (x - xoff / ftile_width()) * ftile_width() + viewx1 - xoff % ftile_width(),
                (y - yoff / ftile_height()) * ftile_height() + viewy1 - yoff % ftile_height(),
            );
            image_set_clip(screen, cx1, cy1, cx2, cy2);
        }
        f = (*f).next;
    }
}

// ---- lines 579-599 ----
#[export_name = "_ZN4game12put_block_bgEiiP5image"]
pub unsafe extern "C" fn game_put_block_bg(this: *mut game, x: i32, y: i32, im: *mut image) {
    let mut f = (*this).first_view;
    while !f.is_null() {
        if view_drawable(f) != 0 {
            let xoff = view_xoff(f);
            let yoff = view_yoff(f);
            let (viewx1, viewy1, viewx2, viewy2) = ((*f).cx1, (*f).cy1, (*f).cx2, (*f).cy2);
            let xo = xoff.wrapping_mul(bg_xmul).wrapping_div(bg_xdiv);
            let yo = yoff.wrapping_mul(bg_ymul).wrapping_div(bg_ydiv);

            if xo / btile_width() > x
                || xo / btile_width() + (viewx2 - viewx1) / btile_width() + 1 < x
                || yo / btile_height() > y
                || yo / btile_height() + (viewy2 - viewy1) / btile_height() + 1 < y
            {
                return;
            }
            let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
            image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
            image_set_clip(screen, viewx1 as i16, viewy1 as i16, viewx2 as i16, viewy2 as i16);
            image_put_image(
                im,
                screen,
                ((x - xo / btile_width()) * btile_width() + viewx1 - xo % btile_width()) as i16,
                ((y - yo / btile_height()) * btile_height() + viewy1 - yo % btile_height()) as i16,
                0,
            );
            image_set_clip(screen, cx1, cy1, cx2, cy2);
        }
        f = (*f).next;
    }
}

// ---- line 601 ----
#[no_mangle]
pub static mut need_delay: i32 = 1;

// ---- lines 603-662 ----
#[export_name = "_ZN4game10dev_scrollEv"]
pub unsafe extern "C" fn game_dev_scroll(this: *mut game) {
    need_delay = 0;
    if dev != 0 {
        let (xmargin, ymargin) = if xres > 400 { (20, 10) } else { (10, 5) };
        let sw = img_width(screen) as i32;
        let sh = img_height(screen) as i32;

        let xs: i32;
        if (*this).mousex < xmargin && dev_ok_to_scroll(dev_cont) != 0 {
            xs = -18;
        } else if (*this).mousex > sw - xmargin && dev_ok_to_scroll(dev_cont) != 0 {
            xs = 18;
        } else if (*eh).key_state[JK_LEFT as usize] != 0 && (*this).last_input.is_null() && dev_need_arrows(dev_cont) == 0 {
            xs = -18;
        } else if (*eh).key_state[JK_RIGHT as usize] != 0 && (*this).last_input.is_null() && dev_need_arrows(dev_cont) == 0 {
            xs = 18;
        } else {
            xs = 0;
        }

        let ys: i32;
        if (*this).mousey < ymargin && dev_ok_to_scroll(dev_cont) != 0 {
            ys = -18;
        } else if (*this).mousey > sh - ymargin && dev_ok_to_scroll(dev_cont) != 0 {
            ys = 18;
        } else if (*eh).key_state[JK_UP as usize] != 0 && (*this).last_input.is_null() {
            ys = -18;
        } else if (*eh).key_state[JK_DOWN as usize] != 0 && (*this).last_input.is_null() {
            ys = 18;
        } else {
            ys = 0;
        }

        if xs != 0 || ys != 0 {
            need_delay = 1;
            if dev & MAP_MODE != 0 {
                map_xoff = map_xoff.wrapping_add(xs / 2);
                map_yoff = map_yoff.wrapping_add(ys / 2);
                if map_xoff < 0 {
                    map_xoff = 0;
                }
                if map_yoff < 0 {
                    map_yoff = 0;
                }
            } else {
                let mut v = (*this).first_view;
                while !v.is_null() {
                    if xs >= 0 || view_xoff(v) > 0 {
                        (*v).pan_x = (*v).pan_x.wrapping_add(xs);
                    }
                    if ys >= 0 || view_yoff(v) > 0 {
                        (*v).pan_y = (*v).pan_y.wrapping_add(ys);
                    }
                    v = (*v).next;
                }
            }
            (*this).refresh = 1;
        }
    }
}

// ---- lines 664-678 ----
#[export_name = "_Z10remap_areaP5imageiiiiPh"]
pub unsafe extern "C" fn remap_area(scr: *mut image, x1: i32, y1: i32, x2: i32, y2: i32, remap: *mut u8) {
    let mut sl = img_scan_line(scr, y1 as i16).offset(x1 as isize);
    let a = img_width(scr) as i32 - (x2 - x1 + 1);
    let mut y = y1;
    while y <= y2 {
        let mut x = x1;
        while x <= x2 {
            let c = *sl;
            *sl = *remap.add(c as usize);
            sl = sl.add(1);
            x += 1;
        }
        sl = sl.offset(a as isize);
        y += 1;
    }
}

// ---- lines 680-690 ----
#[export_name = "_Z11post_renderv"]
pub unsafe extern "C" fn post_render() {
    if symbol_function(l_post_render) != l_undefined {
        img_dirt_off(screen);
        clear_tmp();
        eval_function(l_post_render, null_mut());
        clear_tmp();
        img_dirt_on(screen);
    }
}

// ---- lines 692-1128 ----
#[export_name = "_ZN4game8draw_mapEP4viewi"]
pub unsafe extern "C" fn game_draw_map(this: *mut game, v: *mut view, interpolate: i32) {
    let (mut cx1, mut cy1, mut cx2, mut cy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);

    if current_level.is_null() || (*this).state == MENU_STATE {
        if title_screen >= 0 {
            if (*this).state == SCENE_STATE {
                image_set_clip(screen, (*v).cx1 as i16, (*v).cy1 as i16, (*v).cx2 as i16, (*v).cy2 as i16);
            }
            let tit = cache_img_(title_screen);
            image_put_image(
                tit,
                screen,
                (img_width(screen) as i32 / 2 - img_width(tit) as i32 / 2) as i16,
                (img_height(screen) as i32 / 2 - img_height(tit) as i32 / 2) as i16,
                0,
            );
            if (*this).state == SCENE_STATE {
                image_set_clip(screen, cx1, cy1, cx2, cy2);
            }
            wm_flush_screen(eh);
        }
        return;
    }

    (*this).refresh = 0;

    // save the dirty rect routines some work by markinging evrything in the
    // view area dirty alreadt
    if !small_render.is_null() {
        img_add_dirty(screen, (*v).cx1, (*v).cy1, ((*v).cx2 - (*v).cx1 + 1) * 2 + (*v).cx1, (*v).cy1 + ((*v).cy2 - (*v).cy1 + 1) * 2);
    } else {
        img_add_dirty(screen, (*v).cx1, (*v).cy1, (*v).cx2, (*v).cy2);
    }

    if (*v).draw_solid != -1 {
        // fill the screen and exit..
        let c = (*v).draw_solid;
        let mut y = (*v).cy1;
        while y <= (*v).cy2 {
            memset(img_scan_line(screen, y as i16).offset((*v).cx1 as isize) as *mut c_void, c, ((*v).cx2 - (*v).cx1 + 1) as usize);
            y += 1;
        }
        (*v).draw_solid = -1;
        return;
    }

    // if we do a small render, we need to restore these
    let mut old_cx1: i32 = 0;
    let mut old_cy1: i32 = 0;
    let mut old_cx2: i32 = 0;
    let mut old_cy2: i32 = 0;
    let mut old_screen: *mut image = null_mut();
    if !small_render.is_null() && (dev & DRAW_LIGHTS) != 0 {
        // cannot do this if we skip lighting
        old_cx1 = (*v).cx1;
        old_cy1 = (*v).cy1;
        old_cx2 = (*v).cx2;
        old_cy2 = (*v).cy2;

        (*v).cx1 = 0;
        (*v).cy1 = 0;
        (*v).cx2 = img_width(small_render) as i32 - 1;
        (*v).cy2 = img_height(small_render) as i32 - 1;

        old_screen = screen;
        screen = small_render;
    } else {
        img_dirt_off(screen);
    }

    let xoff: i32;
    let yoff: i32;
    if interpolate != 0 {
        xoff = view_interpolated_xoff(v);
        yoff = view_interpolated_yoff(v);
    } else {
        xoff = view_xoff(v);
        yoff = view_yoff(v);
    }

    current_vxadd = xoff.wrapping_sub((*v).cx1);
    current_vyadd = yoff.wrapping_sub((*v).cy1);

    image_set_clip(screen, (*v).cx1 as i16, (*v).cy1 as i16, (*v).cx2 as i16, (*v).cy2 as i16);

    let nxoff: i32 = xoff.wrapping_mul(bg_xmul).wrapping_div(bg_xdiv);
    let nyoff: i32 = yoff.wrapping_mul(bg_ymul).wrapping_div(bg_ydiv);

    let mut x1: i32 = nxoff / btile_width();
    let mut y1: i32 = nyoff / btile_height();
    let mut x2: i32 = x1 + ((*v).cx2 - (*v).cx1 + btile_width()) / btile_width();
    let mut y2: i32 = y1 + ((*v).cy2 - (*v).cy1 + btile_height()) / btile_height();

    let mut xo: i32 = (*v).cx1 - nxoff % btile_width();
    let mut yo: i32 = (*v).cy1 - nyoff % btile_height();

    let mut xinc: i32;
    let mut yinc: i32;
    let mut draw_x: i32;
    let mut draw_y: i32;
    let mut x: i32;
    let mut y: i32;

    if dev & MAP_MODE == 0 && (dev & DRAW_BG_LAYER) != 0 {
        xinc = btile_width();
        yinc = btile_height();

        let bh = (*current_level).bg_height as i32;
        let bw = (*current_level).bg_width as i32;
        let mut bl: *mut u16;
        draw_y = yo;
        y = y1;
        while y <= y2 {
            if y >= bh {
                bl = null_mut();
            } else {
                bl = abuse_game_level_get_bgline(current_level, y).offset(x1 as isize);
            }

            draw_x = xo;
            x = x1;
            while x <= x2 {
                let bt: *mut backtile;
                if x < bw && y < bh {
                    bt = get_bg_(this, *bl as i32);
                    bl = bl.add(1);
                } else {
                    bt = get_bg_(this, 0);
                }
                image_put_image((*bt).im, screen, draw_x as i16, draw_y as i16, 0);
                x += 1;
                draw_x += xinc;
            }
            y += 1;
            draw_y += yinc;
        }
    }

    let mut rescan: u8 = 0;

    let fw: i32;
    let fh: i32;

    if dev & MAP_MODE != 0 {
        fw = AUTOTILE_WIDTH;
        fh = AUTOTILE_HEIGHT;
        if dev & EDIT_MODE != 0 {
            x1 = map_xoff;
            y1 = map_yoff;
        } else {
            if !(*v).focus.is_null() {
                let focus = (*v).focus as *mut crate::types::simple_object::game_object;
                x1 = (*focus).base.x / ftile_width() - ((*v).cx2 - (*v).cx1) / fw / 2;
                y1 = (*focus).base.y / ftile_height() - ((*v).cy2 - (*v).cy1) / fh / 2;
            } else {
                x1 = 0;
                y1 = 0;
            }
        }
        if x1 > 0 {
            let focus = (*v).focus as *mut crate::types::simple_object::game_object;
            xo = (*v).cx1 - (((*focus).base.x * fw / ftile_width()) % fw);
        } else {
            xo = (*v).cx1;
        }
        if y1 > 0 {
            let focus = (*v).focus as *mut crate::types::simple_object::game_object;
            yo = (*v).cy1 - (((*focus).base.y * fh / ftile_height()) % fh);
        } else {
            yo = (*v).cy1;
        }
    } else {
        fw = ftile_width();
        fh = ftile_height();
        x1 = xoff / fw;
        y1 = yoff / fh;
        xo = (*v).cx1 - xoff % fw;
        yo = (*v).cy1 - yoff % fh;
    }
    if x1 < 0 {
        x1 = 0;
    }
    if y1 < 0 {
        y1 = 0;
    }

    x2 = x1 + ((*v).cx2 - (*v).cx1 + fw) / fw;
    y2 = y1 + ((*v).cy2 - (*v).cy1 + fh) / fh;
    if x2 >= (*current_level).fg_width as i32 {
        x2 = (*current_level).fg_width as i32 - 1;
    }
    if y2 >= (*current_level).fg_height as i32 {
        y2 = (*current_level).fg_height as i32 - 1;
    }

    xinc = fw;
    yinc = fh;

    if dev & DRAW_FG_LAYER != 0 {
        let (mut ncx1, mut ncy1, mut ncx2, mut ncy2): (i16, i16, i16, i16) = (0, 0, 0, 0);
        image_get_clip(screen, &mut ncx1, &mut ncy1, &mut ncx2, &mut ncy2);
        let (ncx1, ncy1, ncx2, ncy2) = (ncx1 as i32, ncy1 as i32, ncx2 as i32, ncy2 as i32);

        let scr_w = img_width(screen) as i32;
        if dev & MAP_MODE != 0 {
            if dev & EDIT_MODE != 0 {
                image_clear(screen, (*eh).hi as i16);
            } else {
                image_clear(screen, (*eh).bk as i16);
            }
            y = y1;
            draw_y = yo;
            while y <= y2 {
                if !(draw_y < ncy1 || draw_y + yinc >= ncy2) {
                    let mut cl = abuse_game_level_get_fgline(current_level, y).offset(x1 as isize);
                    let mut sl1 = img_scan_line(screen, draw_y as i16).wrapping_offset(xo as isize);
                    x = x1;
                    draw_x = xo;
                    while x <= x2 {
                        if !(draw_x < ncx1 || draw_x + xinc >= ncx2) {
                            let fort_num = (*cl & 0x3fff) as i32;

                            let mut sl2 = img_scan_line((*get_fg_(this, fort_num)).micro_image, 0);
                            let mut sl3 = sl1;
                            memcpy(sl3 as *mut c_void, sl2 as *const c_void, AUTOTILE_WIDTH as usize);
                            sl2 = sl2.add(AUTOTILE_WIDTH as usize);
                            sl3 = sl3.wrapping_offset(scr_w as isize);
                            memcpy(sl3 as *mut c_void, sl2 as *const c_void, AUTOTILE_WIDTH as usize);
                            sl2 = sl2.add(AUTOTILE_WIDTH as usize);
                            sl3 = sl3.wrapping_offset(scr_w as isize);
                            memcpy(sl3 as *mut c_void, sl2 as *const c_void, AUTOTILE_WIDTH as usize);
                        }
                        x += 1;
                        cl = cl.add(1);
                        sl1 = sl1.wrapping_offset(xinc as isize);
                        draw_x += xinc;
                    }
                }
                y += 1;
                draw_y += yinc;
            }

            if dev & EDIT_MODE != 0 {
                level_draw_areas(current_level, v);
            }
        } else {
            let fg_h = (*current_level).fg_height as i32;
            let fg_w = (*current_level).fg_width as i32;

            y = y1;
            draw_y = yo;
            while y <= y2 {
                let mut cl: *mut u16 = if y < fg_h {
                    abuse_game_level_get_fgline(current_level, y).offset(x1 as isize)
                } else {
                    null_mut()
                };
                let mut sl1: *mut u8 = if draw_y < ncy1 {
                    null_mut()
                } else {
                    img_scan_line(screen, draw_y as i16).wrapping_offset(xo as isize)
                };

                x = x1;
                draw_x = xo;
                while x <= x2 {
                    if x < fg_w && y < fg_h {
                        if (*cl & 0x4000) != 0 {
                            rescan = 1;
                        } else {
                            let fort_num = (*cl & 0x3fff) as i32;
                            if fort_num != BLACK as i32 {
                                let fg = get_fg_(this, fort_num);
                                if draw_y < ncy1 || draw_y + yinc >= ncy2 || draw_x < ncx1 || draw_x + xinc >= ncx2 {
                                    trans_put_image((*fg).im as *mut c_void, screen, draw_x, draw_y);
                                } else {
                                    trans_put_image_offseted((*fg).im as *mut c_void, screen, sl1);
                                }

                                if dev & EDIT_MODE == 0 {
                                    *cl |= 0x8000; // mark as has-been-seen
                                }
                            }
                        }
                    }
                    x += 1;
                    draw_x += xinc;
                    cl = cl.wrapping_add(1);
                    sl1 = sl1.wrapping_offset(xinc as isize);
                }
                y += 1;
                draw_y += yinc;
            }
        }
    }

    let ro: i32 = rand_on as i32;
    if dev & DRAW_PEOPLE_LAYER != 0 {
        if interpolate != 0 {
            level_interpolate_draw_objects(current_level, v);
        } else {
            level_draw_objects(current_level, v);
        }
    }

    if dev & MAP_MODE == 0 {
        draw_panims(v);

        let fg_h = (*current_level).fg_height as i32;
        let fg_w = (*current_level).fg_width as i32;

        if dev & DRAW_FG_LAYER != 0 && rescan != 0 {
            y = y1;
            draw_y = yo;
            while y <= y2 {
                let mut cl = abuse_game_level_get_fgline(current_level, y).offset(x1 as isize);
                x = x1;
                draw_x = xo;
                while x <= x2 {
                    if (*cl & 0x4000) != 0 {
                        let fort_num = (*cl & 0x3fff) as i32;
                        if fort_num != BLACK as i32 {
                            let fg = get_fg_(this, fort_num);
                            if dev & DRAW_BG_LAYER != 0 {
                                trans_put_image((*fg).im as *mut c_void, screen, draw_x, draw_y);
                            } else {
                                trans_put_image_filled((*fg).im as *mut c_void, screen, draw_x, draw_y, 0);
                            }

                            if dev & EDIT_MODE == 0 {
                                abuse_game_level_mark_seen(current_level, x, y);
                            } else {
                                image_line(screen, draw_x as i16, draw_y as i16, (draw_x + xinc) as i16, (draw_y + yinc) as i16, (*eh).hi as u8);
                                image_line(screen, (draw_x + xinc) as i16, draw_y as i16, draw_x as i16, (draw_y + yinc) as i16, (*eh).hi as u8);
                            }
                        }
                    }
                    x += 1;
                    draw_x += xinc;
                    cl = cl.add(1);
                }
                y += 1;
                draw_y += yinc;
            }
        }

        if dev & DRAW_FG_BOUND_LAYER != 0 {
            let b = (*eh).hi;

            y = y1;
            draw_y = yo;
            while y <= y2 {
                let mut cl: *mut u16 = if y < fg_h {
                    abuse_game_level_get_fgline(current_level, y).offset(x1 as isize)
                } else {
                    null_mut()
                };
                x = x1;
                draw_x = xo;
                while x <= x2 {
                    if x < fg_w && y < fg_h {
                        let fort_num = (*cl & 0x3fff) as i32;
                        if fort_num != BLACK as i32 {
                            let p = (*get_fg_(this, fort_num)).points;
                            let mut d = (*p).base.data;
                            if (*p).base.tot != 0 {
                                let mut i: i32 = 1;
                                while i < (*p).base.tot as i32 {
                                    d = d.add(2);
                                    image_line(
                                        screen,
                                        (draw_x + *d.offset(-2) as i32) as i16,
                                        (draw_y + *d.offset(-1) as i32) as i16,
                                        (draw_x + *d as i32) as i16,
                                        (draw_y + *d.add(1) as i32) as i16,
                                        b as u8,
                                    );
                                    i += 1;
                                }
                                image_line(
                                    screen,
                                    (draw_x + *d as i32) as i16,
                                    (draw_y + *d.offset(-1) as i32) as i16,
                                    (draw_x + *(*p).base.data as i32) as i16,
                                    (draw_y + *(*p).base.data.add(1) as i32) as i16,
                                    b as u8,
                                );
                            }
                        }
                    }
                    x += 1;
                    draw_x += xinc;
                    cl = cl.wrapping_add(1);
                }
                y += 1;
                draw_y += yinc;
            }
        }

        if dev & DRAW_HELP_LAYER != 0 && (*this).help_text_frames >= 0 {
            let color: i32 = if (*this).help_text_frames < 10 {
                2
            } else {
                2 + ((*this).help_text_frames - 10)
            };

            let hx1 = (*v).cx1;
            let hy1 = (*v).cy1;
            let hx2 = (*v).cx2;
            let hy2 = (*v).cy1 + (*(*eh).fnt).th + 10;

            remap_area(screen, hx1, hy1, hx2, hy2, white_light.add(40 * 256));
            image_bar(screen, hx1 as i16, hy1 as i16, hx2 as i16, hy1 as i16, color as u8);
            image_bar(screen, hx1 as i16, hy2 as i16, hx2 as i16, hy2 as i16, color as u8);

            jcfont_put_string((*eh).fnt, screen, hx1 + 5, hy1 + 5, (*this).help_text.as_mut_ptr(), color);
            if color > 30 {
                (*this).help_text_frames = -1;
            } else {
                (*this).help_text_frames += 1;
            }
        }

        if !dev_cont.is_null() {
            dev_dev_draw(dev_cont, v);
        }
        if cache_in_use() != 0 {
            // C++ calls cash.img(vmm_image) twice (object and height()); each call touches the LRU
            let y = (*v).cy2 - img_height(cache_img_(vmm_image)) as i32 + 1;
            image_put_image(cache_img_(vmm_image), screen, (*v).cx1 as i16, y as i16, 0);
        }

        if dev & DRAW_LIGHTS != 0 {
            if !small_render.is_null() {
                double_light_screen(screen, xoff, yoff, white_light, (*v).ambient as u16, old_screen, old_cx1, old_cy1);

                (*v).cx1 = old_cx1;
                (*v).cy1 = old_cy1;
                (*v).cx2 = old_cx2;
                (*v).cy2 = old_cy2;
                screen = old_screen;
            } else {
                img_dirt_on(screen);
                if xres.wrapping_mul(yres) <= 64000 {
                    light_screen(screen, xoff, yoff, white_light, (*v).ambient as u16);
                } else {
                    light_screen(screen, xoff, yoff, white_light, 63); // no lighting for hi-rez
                }
            }
        } else {
            img_dirt_on(screen);
        }
    } else {
        img_dirt_on(screen);
    }

    rand_on = ro as u16; // restore random start in case in draw funs moved it
                         // ... not every machine will draw the same thing

    post_render();

    image_set_clip(screen, cx1, cy1, cx2, cy2);

    // draw stuff outside the clipping region
    if playing_state((*this).state) != 0 {
        view_draw_character_damage(v);
    }

    if profiling() != 0 {
        profile_update();
    }

    sbar_draw_update(sbar_p());
}

// ---- lines 1130-1156 ----
#[export_name = "_ZN4game6put_fgEiii"]
pub unsafe extern "C" fn game_put_fg(this: *mut game, x: i32, y: i32, ty: i32) {
    if abuse_game_level_get_fg(current_level, x, y) as i32 != ty {
        abuse_game_level_put_fg(current_level, x, y, ty as u16);
        let mut f = (*this).first_view;
        while !f.is_null() {
            if view_drawable(f) != 0 {
                game_draw_map(this, f, 0);
            }
            f = (*f).next;
        }
    }
}

#[export_name = "_ZN4game6put_bgEiii"]
pub unsafe extern "C" fn game_put_bg(this: *mut game, x: i32, y: i32, ty: i32) {
    if abuse_game_level_get_bg(current_level, x, y) as i32 != ty {
        abuse_game_level_put_bg(current_level, x, y, ty as u16);
        let mut f = (*this).first_view;
        while !f.is_null() {
            if view_drawable(f) != 0 {
                game_draw_map(this, f, 0);
            }
            f = (*f).next;
        }
    }
}

// ---- lines 1158-1167 ----
#[export_name = "_ZN4game7in_areaER5eventiiii"]
pub unsafe extern "C" fn game_in_area(this: *mut game, ev: *mut event, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    (last_demo_mx >= x1 && last_demo_mx <= x2 && last_demo_my >= y1 && last_demo_my <= y2) as i32
}

#[export_name = "_ZN4game18request_level_loadEPc"]
pub unsafe extern "C" fn game_request_level_load(this: *mut game, name: *mut c_char) {
    strcpy(addr_of_mut!(req_name) as *mut c_char, name);
}

// ---- lines 1171-1200 ----
#[export_name = "_Z7fade_inP5imagei"]
pub unsafe extern "C" fn fade_in(im: *mut image, steps: i32) {
    let opal = palette_copy(pal);
    if !im.is_null() {
        image_clear(screen, -1);
        image_put_image(
            im,
            screen,
            ((xres.wrapping_add(1)) / 2) as i32 as i16 - img_width(im) / 2,
            ((yres.wrapping_add(1)) / 2) as i32 as i16 - img_height(im) / 2,
            0,
        );
    }

    let mut i: i32 = 0;
    while i < steps {
        let mut sl1 = (*pal).pal as *mut u8;
        let mut sl2 = (*opal).pal as *mut u8;
        let v = (i + 1) * 256 / steps;
        let mut j = 0;
        while j < 256 {
            *sl1 = ((*sl2 as i32) * v / 256) as u8;
            sl1 = sl1.add(1);
            sl2 = sl2.add(1);
            *sl1 = ((*sl2 as i32) * v / 256) as u8;
            sl1 = sl1.add(1);
            sl2 = sl2.add(1);
            *sl1 = ((*sl2 as i32) * v / 256) as u8;
            sl1 = sl1.add(1);
            sl2 = sl2.add(1);
            j += 1;
        }
        palette_load(pal);
        wm_flush_screen(eh);
        milli_wait(25);
        i += 1;
    }
    abuse_game_delete_palette(pal);
    pal = opal;
}

// ---- lines 1202-1229 ----
#[export_name = "_Z8fade_outi"]
pub unsafe extern "C" fn fade_out(steps: i32) {
    let opal = palette_copy(pal);
    let mut i: i32 = 0;
    while i < steps {
        let mut sl1 = (*pal).pal as *mut u8;
        let mut sl2 = (*opal).pal as *mut u8;
        let v = (steps - i) * 256 / steps;
        let mut j = 0;
        while j < 256 {
            *sl1 = ((*sl2 as i32) * v / 256) as u8;
            sl1 = sl1.add(1);
            sl2 = sl2.add(1);
            *sl1 = ((*sl2 as i32) * v / 256) as u8;
            sl1 = sl1.add(1);
            sl2 = sl2.add(1);
            *sl1 = ((*sl2 as i32) * v / 256) as u8;
            sl1 = sl1.add(1);
            sl2 = sl2.add(1);
            j += 1;
        }
        palette_load(pal);
        wm_flush_screen(eh);
        milli_wait(25);
        i += 1;
    }
    image_clear(screen, -1);
    wm_flush_screen(eh);
    abuse_game_delete_palette(pal);
    pal = opal;

    palette_load(pal);
}

// ---- lines 1233-1338 ----
#[export_name = "_Z8do_titlev"]
pub unsafe extern "C" fn do_title() {
    if cdc_logo != -1 {
        if sound_avail & MUSIC_INITIALIZED != 0 {
            if !current_song.is_null() {
                song_stop(current_song, 0);
                abuse_game_delete_song(current_song);
            }
            current_song = abuse_game_new_song(b"music/intro.hmi\0".as_ptr() as *mut c_char);
            song_play(current_song, music_volume as u8);
        }

        let logo_snd = symbol_value(make_find_symbol(b"LOGO_SND\0".as_ptr() as *const c_char));

        if logo_snd != l_undefined && (sound_avail & SFX_INITIALIZED) != 0 {
            sfx_play(cache_sfx(cash_p(), lnumber_value(logo_snd)), sfx_volume, 128, 128);
        }

        let blank = abuse_game_new_image_size(2, 2);
        image_clear(blank, -1);
        abuse_game_set_mouse_shape(eh, image_copy(blank), 0, 0); // don't show mouse
        fade_in(cache_img_(cdc_logo), 32);

        milli_wait(900);

        let space_snd = symbol_value(make_find_symbol(b"SPACE_SND\0".as_ptr() as *const c_char));

        fade_out(32);
        milli_wait(300);

        let mut i: i32;
        let abort: i32 = 0;
        let str_ = lstring_value(eval(make_find_symbol(b"plot_start\0".as_ptr() as *const c_char)));

        let fp = open_file(b"art/smoke.spe\0".as_ptr() as *mut c_char, b"rb\0".as_ptr() as *mut c_char);
        if abuse_game_bfile_open_failure(fp) == 0 {
            let mut sd = MaybeUninit::<crate::types::specs::spec_directory>::uninit();
            let sdp = sd.as_mut_ptr() as *mut c_void;
            spec_dir_ctor(sdp, fp);

            let prev_pal = pal;
            pal = abuse_game_new_palette_entry(spec_dir_find_i(sdp, SPEC_PALETTE), fp);
            palette_shift(pal, 1);

            let gray = abuse_game_new_image_entry(spec_dir_find(sdp, b"gray_pict\0".as_ptr() as *const c_char), fp);
            let mut smoke: [*mut image; 5] = [null_mut(); 5];

            let mut nm = [0 as c_char; 20];
            i = 0;
            while i < 5 {
                sprintf(nm.as_mut_ptr(), b"smoke%04d.pcx\0".as_ptr() as *const c_char, i + 1);
                smoke[i as usize] = abuse_game_new_image_entry(spec_dir_find(sdp, nm.as_ptr()), fp);
                i += 1;
            }

            image_clear(screen, -1);
            palette_load(pal);

            let dx = (xres.wrapping_add(1) / 2) as i32 - img_width(gray) as i32 / 2;
            let dy = (yres.wrapping_add(1) / 2) as i32 - img_height(gray) as i32 / 2;
            image_put_image(gray, screen, dx as i16, dy as i16, 0);
            image_put_image(smoke[0], screen, (dx + 24) as i16, (dy + 5) as i16, 0);

            fade_in(null_mut(), 16);
            let mut cmap = [0u8; 32];
            i = 0;
            while i < 32 {
                cmap[i as usize] = palette_find_closest(pal, (i * 256 / 32) as u8, (i * 256 / 32) as u8, (i * 256 / 32) as u8);
                i += 1;
            }

            let mut ev_store = MaybeUninit::<event>::uninit();
            let ev = ev_store.as_mut_ptr();
            abuse_game_event_init(ev);
            (*ev).ty = EV_SPURIOUS;
            let mut start_store = MaybeUninit::<time_marker>::uninit();
            let start = start_store.as_mut_ptr();
            time_ctor(start);

            i = 0;
            while i < 320 && (*ev).ty != EV_KEY {
                image_put_image(gray, screen, dx as i16, dy as i16, 0);
                image_put_image(smoke[(i % 5) as usize], screen, (dx + 24) as i16, (dy + 5) as i16, 0);
                text_draw(
                    205 - i,
                    dx + 15,
                    dy,
                    dx + 320 - 15,
                    dy + 199,
                    str_,
                    (*eh).fnt,
                    cmap.as_mut_ptr(),
                    (*eh).hi as i8,
                );
                wm_flush_screen(eh);
                let mut now_store = MaybeUninit::<time_marker>::uninit();
                let now = now_store.as_mut_ptr();
                time_ctor(now);
                while time_diff(now, start) < 0.18 {
                    time_get(now);
                }
                time_get(start);

                while event_waiting(eh) != 0 && (*ev).ty != EV_KEY {
                    wm_get_event(eh, ev);
                }
                if (i % 5) == 0 && space_snd != l_undefined && (sound_avail & SFX_INITIALIZED) != 0 {
                    sfx_play(cache_sfx(cash_p(), lnumber_value(space_snd)), sfx_volume * 90 / 127, 128, 128);
                }
                i += 1;
            }

            reset_keymap_(the_game);

            fade_out(16);

            i = 0;
            while i < 5 {
                abuse_game_delete_image(smoke[i as usize]);
                i += 1;
            }
            abuse_game_delete_image(gray);

            abuse_game_delete_palette(pal);
            pal = prev_pal;
            spec_dir_dtor(sdp); // C++ `sd` is destroyed at the end of its block (after the delete below)
        }
        abuse_game_delete_bfile(fp);

        i = 0;
        while i < 100 && abort == 0 {
            i += 1;
        }

        if title_screen >= 0 {
            fade_in(cache_img_(title_screen), 32);
        }

        abuse_game_set_mouse_shape(eh, image_copy(cache_img_(c_normal)), 1, 1);
        abuse_game_delete_image(blank);
    }
}

// ---- lines 1342-1345 ----
#[export_name = "_ZN4game11request_endEv"]
pub unsafe extern "C" fn game_request_end(this: *mut game) {
    req_end = 1;
}

// ---- more C++ entry points used by the rest of game.c ----
extern "C" {
    #[link_name = "_Z25fast_load_start_recordingPc"]
    fn fast_load_start_recording(name: *mut c_char);
    #[link_name = "_Z24fast_load_stop_recordingv"]
    fn fast_load_stop_recording();
    #[link_name = "_Z17help_handle_eventR5event"]
    fn help_handle_event(ev: *mut event);
    #[link_name = "_ZN5image5pixelEss"]
    fn image_pixel(this: *mut image, x: i16, y: i16) -> u8;
    #[link_name = "_ZN7console6printfEPKcz"]
    fn console_printf(this: *mut c_void, fmt: *const c_char, ...) -> i32;
    #[link_name = "_ZN12demo_manager10get_packetEPvRi"]
    fn demo_get_packet(this: *mut c_void, buf: *mut u8, size: *mut i32) -> i32;
    #[link_name = "_ZN12demo_manager11save_packetEPvi"]
    fn demo_save_packet(this: *mut c_void, buf: *mut u8, size: i32);
    #[link_name = "_ZN12demo_manager9do_inputsEv"]
    fn demo_do_inputs(this: *mut c_void);
    #[link_name = "_ZN4view9get_inputEv"]
    fn view_get_input_unused2(this: *mut view);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string2(this: *mut JCFont, screen: *mut image, x: i32, y: i32, s: *mut c_char, color: i32);
    #[link_name = "_ZN10status_bar4stepEv"]
    fn sbar_step2(this: *mut c_void);
    #[link_name = "_ZN14spec_directory4findEPc"]
    fn spec_dir_find2(this: *mut c_void, name: *const c_char) -> *mut c_void;
}

// ---- lines 1525-1545 ----
#[export_name = "_ZN4game12toggle_delayEv"]
pub unsafe extern "C" fn game_toggle_delay(this: *mut game) {
    (*this).no_delay = ((*this).no_delay == 0) as i32;
    if (*this).no_delay != 0 {
        game_show_help(this, symbol_str(b"delay_off\0".as_ptr() as *mut c_char));
    } else {
        game_show_help(this, symbol_str(b"delay_on\0".as_ptr() as *mut c_char));
    }
    avg_fps = 15.0;
    possible_fps = 15.0;
}

#[export_name = "_ZN4game9show_timeEv"]
pub unsafe extern "C" fn game_show_time(this: *mut game) {
    if !(*this).first_view.is_null() && fps_on != 0 {
        let mut st = [0 as c_char; 10];
        sprintf(st.as_mut_ptr(), b"%d\0".as_ptr() as *const c_char, (avg_fps * 10.0) as i32);
        jcfont_put_string(console_font, screen, (*(*this).first_view).cx1, (*(*this).first_view).cy1, st.as_mut_ptr(), -1);

        sprintf(st.as_mut_ptr(), b"%d\0".as_ptr() as *const c_char, total_active);
        jcfont_put_string(console_font, screen, (*(*this).first_view).cx1, (*(*this).first_view).cy1 + 10, st.as_mut_ptr(), -1);
    }
}

// ---- lines 1547-1602 ----
#[export_name = "_ZN4game13update_screenEv"]
pub unsafe extern "C" fn game_update_screen(this: *mut game) {
    if (*this).state == HELP_STATE {
        draw_help();
    } else if !current_level.is_null() {
        if dev & EDIT_MODE == 0 || (*this).refresh != 0 {
            let mut f = (*this).first_view;
            (*current_level).first_active = null_mut(); // clear_active_list()
            while !f.is_null() {
                if !(*f).focus.is_null() {
                    let w = (*f).cx2 - (*f).cx1 + 1;
                    let h = (*f).cy2 - (*f).cy1 + 1;
                    let add = level_add_drawables(
                        current_level,
                        view_xoff(f).wrapping_sub(w / 4),
                        view_yoff(f).wrapping_sub(h / 4),
                        view_xoff(f).wrapping_add(w).wrapping_add(w / 4),
                        view_yoff(f).wrapping_add(h).wrapping_add(h / 4),
                    );
                    total_active = total_active.wrapping_add(add);
                }
                f = (*f).next;
            }

            f = (*this).first_view;
            while !f.is_null() {
                if view_drawable(f) != 0 {
                    if interpolate_draw != 0 {
                        game_draw_map(this, f, 1);
                        wm_flush_screen(eh);
                    }
                    game_draw_map(this, f, 0);
                }
                f = (*f).next;
            }
            if !current_automap.is_null() {
                automap_draw(current_automap);
            }
        }
        if (*this).state == PAUSE_STATE {
            let mut f = (*this).first_view;
            while !f.is_null() {
                let pi = cache_img_(pause_image);
                image_put_image(
                    pi,
                    screen,
                    (((*f).cx1 + (*f).cx2) / 2 - img_width(cache_img_(pause_image)) as i32 / 2) as i16,
                    ((*f).cy1 + 5) as i16,
                    1,
                );
                f = (*f).next;
            }
        }

        game_show_time(this);
    }

    if (*this).state == RUN_STATE && abuse_game_cash_prof_is_on() != 0 {
        cache_prof_poll_end(cash_p());
    }

    wm_flush_screen(eh);
}

// ---- lines 1604-1607 ----
#[export_name = "_ZN4game8do_introEv"]
pub unsafe extern "C" fn game_do_intro(this: *mut game) {}

// ---- lines 1609-1663 ----
#[export_name = "_ZN4game10calc_speedEv"]
pub unsafe extern "C" fn game_calc_speed(this: *mut game) -> i32 {
    let mut ret = 0;
    if !fps_mark_start.is_null() {
        let mut t_store = MaybeUninit::<time_marker>::uninit();
        let t = t_store.as_mut_ptr();
        time_ctor(t);

        // find average fps for last 10 frames
        let mut td = time_diff(t, fps_mark_start);
        if td < 0.001 {
            // something is rotten in the state of demark
            td = 0.001;
        }

        avg_fps = avg_fps * 9.0 / 10.0 + 1.0 / (td * 10.0);
        possible_fps = possible_fps * 9.0 / 10.0 + 1.0 / (td * 10.0);

        if avg_fps > 14.0 {
            if massive_frame_panic > 20 {
                massive_frame_panic = 20;
            } else if massive_frame_panic != 0 {
                massive_frame_panic -= 1;
            }
        }

        if avg_fps > 15.0 && ((dev & EDIT_MODE) == 0 || need_delay != 0) {
            frame_panic = 0;
            let stime: i32 = ((1.0 / 15.0 - 1.0 / possible_fps) * 1000.0) as i32;
            if stime > 0 && (*this).no_delay == 0 {
                milli_wait(stime as u32);
                avg_fps -= 1.0 / (td * 10.0); // subtract out old estimate

                let mut t2_store = MaybeUninit::<time_marker>::uninit();
                let t2 = t2_store.as_mut_ptr();
                time_ctor(t2);

                // find average fps for last 10 frames
                let mut td2 = time_diff(t2, fps_mark_start);
                if td2 < 0.00001 {
                    // something is rotten in the state of demark
                    td2 = 0.00001;
                }

                avg_fps += 1.0 / (td2 * 10.0); // add in new estimate
            }
        } else if avg_fps < 14.0 {
            if avg_fps < 10.0 {
                massive_frame_panic += 1;
            }
            frame_panic += 1;
            ret = 1;
        }

        abuse_game_delete_time_marker(fps_mark_start);
    }
    fps_mark_start = abuse_game_new_time_marker();
    ret
}

// ---- lines 1670-1919 ----
#[export_name = "_ZN4game9get_inputEv"]
pub unsafe extern "C" fn game_get_input(this: *mut game) {
    let mut ev_store = MaybeUninit::<event>::uninit();
    let ev = ev_store.as_mut_ptr();
    abuse_game_event_init(ev); // event ev;
    idle_ticks += 1;
    while event_waiting(eh) != 0 {
        get_event(ev, eh);

        if (*ev).ty == EV_MOUSE_MOVE {
            (*this).last_input = (*ev).window as *mut jwindow;
        }
        // don't process repeated keys in the main window, it will slow down the game handle such
        // useless events. However in other windows it might be useful, such as in input windows
        // where you want to repeatedly scroll down..
        if (*ev).ty != EV_KEY || key_down_(this, (*ev).key) == 0 || !(*ev).window.is_null() || (dev & EDIT_MODE) != 0 {
            if (*ev).ty == EV_KEY {
                set_key_down_(this, (*ev).key, 1);
                if playing_state((*this).state) != 0 {
                    if (*ev).key < 256 {
                        if !chat.is_null() && abuse_game_chat_event(ev) != 0 {
                            abuse_game_base_write_byte(SCMD_CHAT_KEYPRESS);
                        } else {
                            abuse_game_base_write_byte(SCMD_KEYPRESS);
                        }
                    } else {
                        abuse_game_base_write_byte(SCMD_EXT_KEYPRESS);
                    }
                    abuse_game_base_write_byte(client_number() as u8);
                    if (*ev).key > 256 {
                        abuse_game_base_write_byte(((*ev).key - 256) as u8);
                    } else {
                        abuse_game_base_write_byte((*ev).key as u8);
                    }
                }
            } else if (*ev).ty == EV_KEYRELEASE {
                set_key_down_(this, (*ev).key, 0);
                if playing_state((*this).state) != 0 {
                    if (*ev).key < 256 {
                        abuse_game_base_write_byte(SCMD_KEYRELEASE);
                    } else {
                        abuse_game_base_write_byte(SCMD_EXT_KEYRELEASE);
                    }
                    abuse_game_base_write_byte(client_number() as u8);
                    if (*ev).key > 255 {
                        abuse_game_base_write_byte(((*ev).key - 256) as u8);
                    } else {
                        abuse_game_base_write_byte((*ev).key as u8);
                    }
                }
            }

            if (dev & EDIT_MODE) != 0 || start_edit != 0 || (*ev).ty == EV_MESSAGE {
                dev_handle_event(dev_cont, ev);
            }

            let mut v = (*this).first_view;
            while !v.is_null() {
                if view_local_player(v) != 0 && view_handle_event(v, ev) != 0 {
                    (*ev).ty = EV_SPURIOUS; // if the event was used by the view, gobble it up
                }
                v = (*v).next;
            }

            if !current_automap.is_null() {
                automap_handle_event(current_automap, ev);
            }

            help_handle_event(ev);
            (*this).mousex = last_demo_mx;
            (*this).mousey = last_demo_my;

            if (*ev).ty == EV_MESSAGE {
                match (*ev).message_id {
                    CALB_JOY => {
                        if (*this).joy_win.is_null() {
                            let wx = frame_left();
                            let wy = frame_top();
                            let btn = abuse_game_new_button(
                                wx + 70,
                                wy + 9,
                                JOY_OK,
                                b"OK\0".as_ptr() as *mut c_char,
                                abuse_game_new_info_field(
                                    wx,
                                    wy + 30,
                                    DEV_NULL,
                                    b" Center joystick and\npress the fire button\0".as_ptr() as *mut c_char,
                                    null_mut(),
                                ),
                            );
                            (*this).joy_win = wm_new_window(eh, 80, 50, -1, -1, btn, b"Joystick\0".as_ptr() as *mut c_char);
                            game_set_state(this, JOY_CALB_STATE);
                        }
                        // no break in the C++ source: CALB_JOY falls through to TOP_MENU
                        game_menu_select(this, ev);
                    }
                    TOP_MENU => {
                        game_menu_select(this, ev);
                    }
                    DEV_QUIT => {
                        (*this).finished = 1;
                    }
                    _ => {}
                }
            } else if (*ev).ty == EV_CLOSE_WINDOW && (*ev).window == (*this).top_menu as *mut c_void {
                wm_close_window(eh, (*this).top_menu);
                (*this).top_menu = null_mut();
            }

            match (*this).state {
                JOY_CALB_STATE => {
                    game_joy_calb(this, ev);
                }
                INTRO_START_STATE => {
                    game_do_intro(this);
                    if dev & EDIT_MODE != 0 {
                        game_set_state(this, RUN_STATE);
                    } else {
                        game_set_state(this, MENU_STATE);
                    }
                }
                PAUSE_STATE => {
                    if (*ev).ty == EV_KEY && ((*ev).key == JK_SPACE || (*ev).key == JK_ENTER) {
                        game_set_state(this, RUN_STATE);
                    }
                }
                RUN_STATE => {
                    if (*ev).window.is_null() {
                        match (*ev).ty {
                            EV_KEY => match (*ev).key {
                                109 => {
                                    // 'm'
                                    if dev & MAP_MODE != 0 {
                                        dev -= MAP_MODE;
                                    } else if (!player_list.is_null() && !(*player_list).next.is_null()) || dev & EDIT_MODE != 0 {
                                        dev |= MAP_MODE;
                                    }

                                    if dev & MAP_MODE == 0 {
                                        if abuse_game_dev_cont_tbw() != 0 {
                                            dev_toggle_toolbar(dev_cont);
                                        }
                                        edit_mode = ID_DMODE_DRAW;
                                    }
                                    (*this).refresh = 1; // need_refresh()
                                }
                                118 => {
                                    // 'v'
                                    abuse_game_push_new_event(eh, DO_VOLUME, null_mut());
                                }
                                112 => {
                                    // 'p'
                                    if dev & EDIT_MODE == 0 && (main_net_cfg.is_null() || {
                                        let s = abuse_game_net_state();
                                        s != NET_SERVER && s != NET_CLIENT
                                    }) {
                                        game_set_state(this, PAUSE_STATE);
                                    }
                                }
                                83 => {
                                    // 'S'
                                    if start_edit != 0 {
                                        abuse_game_push_new_event(eh, ID_LEVEL_SAVE, null_mut());
                                    }
                                }
                                JK_TAB => {
                                    if start_edit != 0 {
                                        toggle_edit_mode();
                                    }
                                    (*this).refresh = 1;
                                }
                                99 => {
                                    // 'c'
                                    if chatting_enabled != 0 && (dev & EDIT_MODE) == 0 && !chat.is_null() {
                                        abuse_game_chat_toggle();
                                    }
                                }
                                57 => {
                                    // '9'
                                    dev ^= PERFORMANCE_TEST_MODE;
                                    (*this).refresh = 1;
                                }
                                _ => {}
                            },
                            EV_RESIZE => {
                                // see if any views need to change size
                                let mut v = (*this).first_view;
                                while !v.is_null() {
                                    if view_local_player(v) != 0 {
                                        let div: u32 = if small_render.is_null() { 1 } else { 2 };
                                        let w = (xres.wrapping_sub(10) / div) as i32;
                                        let h = (yres.wrapping_sub(10) / div) as i32;

                                        (*v).suggest.send_view = 1;
                                        (*v).suggest.cx1 = 5;
                                        (*v).suggest.cx2 = 5 + w;
                                        (*v).suggest.cy1 = 5;
                                        (*v).suggest.cy2 = 5 + h;
                                        (*v).suggest.pan_x = (*v).pan_x;
                                        (*v).suggest.pan_y = (*v).pan_y;
                                        (*v).suggest.shift_down = (*v).shift_down;
                                        (*v).suggest.shift_right = (*v).shift_right;
                                    }
                                    v = (*v).next;
                                }
                                game_draw(this, 0);
                            }
                            EV_REDRAW => {
                                img_add_dirty(screen, (*ev).redraw_x1, (*ev).redraw_y1, (*ev).redraw_x2, (*ev).redraw_y2);
                            }
                            EV_MESSAGE => match (*ev).message_id {
                                RAISE_SFX | LOWER_SFX | RAISE_MUSIC | LOWER_MUSIC => {
                                    let id = (*ev).message_id;
                                    if id == RAISE_SFX && sfx_volume != 127 {
                                        sfx_volume = 127.min(sfx_volume + 16);
                                    }
                                    if id == LOWER_SFX && sfx_volume != 0 {
                                        sfx_volume = (sfx_volume - 16).max(0);
                                    }
                                    if id == RAISE_MUSIC && music_volume != 126 {
                                        music_volume = (music_volume + 16).min(127);
                                        if !current_song.is_null() && (sound_avail & MUSIC_INITIALIZED) != 0 {
                                            song_set_volume(current_song, music_volume);
                                        }
                                    }
                                    if id == LOWER_MUSIC && music_volume != 0 {
                                        music_volume = (music_volume - 16).max(0);
                                        if !current_song.is_null() && (sound_avail & MUSIC_INITIALIZED) != 0 {
                                            song_set_volume(current_song, music_volume);
                                        }
                                    }

                                    button_push((*ev).message_data as *mut c_void);
                                }
                                _ => {}
                            },
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

// ---- lines 1922-1958 ----
#[export_name = "_Z8net_sendi"]
pub unsafe extern "C" fn net_send(force: i32) {
    if (dev & EDIT_MODE) == 0 || force != 0 {
        if abuse_game_demo_state() == DEMO_PLAYING {
            abuse_game_base_set_input_state(INPUT_PROCESSING);
        } else {
            if (*player_list).focus.is_null() {
                dprintf(b"Players have not been created\ncall create_players\0".as_ptr() as *const c_char);
                exit(0);
            }

            let mut p = player_list;
            while !p.is_null() {
                if view_local_player(p) != 0 {
                    view_get_input(p);
                }
                p = (*p).next;
            }

            abuse_game_base_write_byte(SCMD_SYNC);
            abuse_game_base_write_short(make_sync());

            if !abuse_game_base_join_list().is_null() {
                abuse_game_base_write_byte(SCMD_RELOAD);
            }

            send_local_request();
        }
    }
}

// ---- lines 1960-1982 ----
#[export_name = "_Z11net_receivev"]
pub unsafe extern "C" fn net_receive() {
    if (dev & EDIT_MODE) == 0 && !current_level.is_null() {
        let mut buf = [0u8; 1024 + 1];
        let mut size: i32 = 0;

        if abuse_game_demo_state() == DEMO_PLAYING {
            if demo_get_packet(demo_man_p(), buf.as_mut_ptr(), &mut size) == 0 {
                size = 0;
            }
            abuse_game_base_packet_reset();
            abuse_game_base_set_mem_lock(0);
        } else {
            size = get_inputs_from_server(buf.as_mut_ptr());
            if abuse_game_demo_state() == DEMO_RECORDING {
                demo_save_packet(demo_man_p(), buf.as_mut_ptr(), size);
            }
        }

        process_packet_commands(buf.as_mut_ptr(), size);
    }
}

// ---- lines 1984-2042 ----
#[export_name = "_ZN4game4stepEv"]
pub unsafe extern "C" fn game_step(this: *mut game) {
    clear_tmp();
    if !current_level.is_null() {
        level_unactivate_all(current_level);
        total_active = 0;
        let mut f = (*this).first_view;
        while !f.is_null() {
            if !(*f).focus.is_null() {
                view_update_scroll(f);
                let w = (*f).cx2 - (*f).cx1 + 1;
                let h = (*f).cy2 - (*f).cy1 + 1;
                let add = level_add_actives(
                    current_level,
                    view_xoff(f).wrapping_sub(w / 4),
                    view_yoff(f).wrapping_sub(h / 4),
                    view_xoff(f).wrapping_add(w).wrapping_add(w / 4),
                    view_yoff(f).wrapping_add(h).wrapping_add(h / 4),
                );
                total_active = total_active.wrapping_add(add);
            }
            f = (*f).next;
        }
    }

    if (*this).state == RUN_STATE {
        if (dev & EDIT_MODE) != 0 || (!main_net_cfg.is_null() && {
            let s = abuse_game_net_state();
            s == NET_CLIENT || s == NET_SERVER
        }) {
            idle_ticks = 0;
        }

        if abuse_game_demo_current_state() == DEMO_NORMAL && idle_ticks > 420 && demo_start != 0 {
            idle_ticks = 0;
            game_set_state(this, MENU_STATE);
        } else if dev & EDIT_MODE == 0 {
            // if edit mode, then don't step anything
            if game_key_down(this, JK_ESC) != 0 {
                game_set_state(this, MENU_STATE);
                set_key_down_(this, JK_ESC, 0);
            }
            ambient_ramp = 0;
            let mut v = (*this).first_view;
            while !v.is_null() {
                view_update_scroll(v);
                v = (*v).next;
            }

            cache_prof_poll_start(cash_p());
            level_tick(current_level);
            sbar_step(sbar_p());
        } else {
            game_dev_scroll(this);
        }
    } else if (*this).state == JOY_CALB_STATE {
        let mut ev_store = MaybeUninit::<event>::uninit();
        let ev = ev_store.as_mut_ptr();
        abuse_game_event_init(ev);
        game_joy_calb(this, ev);
    } else if (*this).state == MENU_STATE {
        main_menu();
    }

    if game_key_down(this, b'x' as i32) != 0 && (game_key_down(this, JK_ALT_L) != 0 || game_key_down(this, JK_ALT_R) != 0) && confirm_quit() != 0 {
        (*this).finished = 1;
    }
}

#[inline(always)]
unsafe fn game_key_down(this: *mut game, key: i32) -> i32 {
    key_down_(this, key)
}

// ---- lines 2046-2123 (the destructor body; the C++ ~game() in shim/game.cc forwards here) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_game_dtor(this: *mut game) {
    current_demo = null_mut();
    if (*this).first_view == player_list {
        (*this).first_view = null_mut();
    }
    while !player_list.is_null() {
        let p = player_list;
        let o = (*p).focus as *mut c_void;
        player_list = (*player_list).next;
        abuse_game_delete_view(p);
        abuse_game_game_object_set_controller_null(o as *mut c_void);
        if !current_level.is_null() && !o.is_null() {
            level_delete_object(current_level, o as *mut c_void);
        } else {
            abuse_game_delete_game_object(o as *mut c_void);
        }
    }

    if !current_level.is_null() {
        abuse_game_delete_level(current_level);
        current_level = null_mut();
    }

    if (*this).first_view != player_list {
        while !player_list.is_null() {
            let p = player_list;
            player_list = (*player_list).next;
            abuse_game_delete_view(p);
        }
    }

    while !(*this).first_view.is_null() {
        let p = (*this).first_view;
        (*this).first_view = (*p).next;
        abuse_game_delete_view(p);
    }

    player_list = null_mut();

    if !(*this).old_view.is_null() {
        (*this).first_view = (*this).old_view;
        while !(*this).first_view.is_null() {
            let p = (*this).first_view;
            (*this).first_view = (*p).next;
            abuse_game_delete_view(p);
        }
    }
    (*this).old_view = null_mut();

    let mut i: i32 = 0;
    while i < total_objects {
        jfree(*object_names.offset(i as isize) as *mut c_void);
        abuse_game_delete_character_type(*figures.offset(i as isize));
        i += 1;
    }
    free_pframes();
    if !fps_mark_start.is_null() {
        abuse_game_delete_time_marker(fps_mark_start);
    }
    fps_mark_start = null_mut();
    abuse_game_delete_palette(pal);
    jfree(object_names as *mut c_void);
    jfree(figures as *mut c_void);

    jfree(backtiles as *mut c_void);
    jfree(foretiles as *mut c_void);
    if total_weapons != 0 {
        jfree(weapon_types as *mut c_void);
    }

    config_cleanup();
    abuse_game_delete_color_filter(color_table);
    abuse_game_delete_window_manager(eh);
    abuse_game_delete_jfont((*this).game_font);
    abuse_game_delete_jfont(big_font);
    abuse_game_delete_jfont(console_font);
    if total_help_screens != 0 {
        jfree(help_screens as *mut c_void);
    }

    close_graphics();
    image_uninit();
}

// ---- lines 2127-2165 ----
#[export_name = "_ZN4game4drawEi"]
pub unsafe extern "C" fn game_draw(this: *mut game, scene_mode: i32) {
    img_add_dirty(screen, 0, 0, xres as i32, yres as i32);
    // game.c:2126: the border tile lookup (touches the cache LRU) and the tile counts (unused here)
    let bt = cache_img_(border_tile);
    let tw = img_width(bt) as i32;
    let th = img_height(bt) as i32;
    let _xt = img_width(screen) as i32 / tw + 1;
    let _yt = img_height(screen) as i32 / th + 1;
    image_clear(screen, -1);

    if scene_mode != 0 {
        let helpstr = b"ARROW KEYS CHANGE TEXT SPEED\0".as_ptr() as *mut c_char;
        let len = strlen(helpstr as *const c_char) as i32;
        let fnt = (*eh).fnt;
        jcfont_put_string(
            fnt,
            screen,
            img_width(screen) as i32 / 2 - ((*fnt).tl * len) / 2 + 1,
            img_height(screen) as i32 - (*fnt).th - 5 + 1,
            helpstr,
            (*eh).low,
        );
        jcfont_put_string(
            fnt,
            screen,
            img_width(screen) as i32 / 2 - ((*fnt).tl * len) / 2,
            img_height(screen) as i32 - (*fnt).th - 5,
            helpstr,
            (*eh).hi,
        );
    }
    let mut f = (*this).first_view;
    while !f.is_null() {
        game_draw_map(this, f, 0);
        f = (*f).next;
    }

    sbar_redraw(sbar_p(), screen);
}

// ---- line 2167 ----
#[no_mangle]
pub static mut external_print: i32 = 0;

// ---- lines 2169-2190 ----
#[export_name = "_Z11start_soundiPPc"]
pub unsafe extern "C" fn start_sound(argc: i32, argv: *mut *mut c_char) {
    sfx_volume = 127;
    music_volume = 127;

    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), b"-sfx_volume\0".as_ptr() as *const c_char) == 0 {
            i += 1;
            if atoi(*argv.offset(i as isize)) >= 0 && atoi(*argv.offset(i as isize)) < 127 {
                sfx_volume = atoi(*argv.offset(i as isize));
            } else {
                printf(b"Bad sound effects volume level, use 0..127\n\0".as_ptr() as *const c_char);
            }
        } else if strcmp(*argv.offset(i as isize), b"-music_volume\0".as_ptr() as *const c_char) == 0 {
            i += 1;
            if atoi(*argv.offset(i as isize)) >= 0 && atoi(*argv.offset(i as isize)) < 127 {
                music_volume = atoi(*argv.offset(i as isize));
            } else {
                printf(b"Bad music volume level, use 0..127\n\0".as_ptr() as *const c_char);
            }
        }
        i += 1;
    }

    sound_avail = sound_init(argc, argv);
}

// ---- lines 2192-2199 ----
#[export_name = "_Z12game_printerPc"]
pub unsafe extern "C" fn game_printer(st: *mut c_char) {
    if !dev_console.is_null() && external_print == 0 {
        console_put_string(abuse_game_dev_console_base(), st);
    } else {
        fprintf(stderr, b"%s\0".as_ptr() as *const c_char, st);
    }
}

// ---- lines 2202-2249 ----
#[export_name = "_Z11game_getterPci"]
pub unsafe extern "C" fn game_getter(mut st: *mut c_char, mut max: i32) {
    if max == 0 {
        return;
    }
    max -= 1;
    *st = 0;
    if !dev_console.is_null() && external_print == 0 {
        console_show(abuse_game_dev_console_base());
        let mut t: i32 = 0;
        let mut ev_store = MaybeUninit::<event>::uninit();
        let ev = ev_store.as_mut_ptr();
        abuse_game_event_init(ev);
        loop {
            get_event(ev, eh);
            if (*ev).ty == EV_KEY {
                if (*ev).key == JK_BACKSPACE {
                    if t != 0 {
                        console_printf(abuse_game_dev_console_base(), b"%c\0".as_ptr() as *const c_char, (*ev).key);
                        t -= 1;
                        st = st.sub(1);
                        *st = 0;
                        max += 1;
                    }
                } else if (*ev).key >= b' ' as i32 && (*ev).key <= b'~' as i32 {
                    console_printf(abuse_game_dev_console_base(), b"%c\0".as_ptr() as *const c_char, (*ev).key);
                    *st = (*ev).key as c_char;
                    t += 1;
                    max -= 1;
                    st = st.add(1);
                    *st = 0;
                }
            }
            wm_flush_screen(eh);
            if !((*ev).ty != EV_KEY || (*ev).key != JK_ENTER) {
                break;
            }
        }
        dprintf(b"\n\0".as_ptr() as *const c_char);
    } else if !fgets(st, max, stdin).is_null() {
        if *st != 0 {
            *st.add(strlen(st as *const c_char) - 1) = 0;
        }
    }
}

// ---- lines 2252-2255 ----
#[export_name = "_Z12show_startupv"]
pub unsafe extern "C" fn show_startup() {
    show_verinfo(start_argc, start_argv);
}

// ---- lines 2257-2279 ----
#[export_name = "_Z8get_linei"]
pub unsafe extern "C" fn get_line(mut open_braces: i32) -> *mut c_char {
    let mut line = jmalloc(1000, b"lstring\0".as_ptr() as *const c_char) as *mut c_char;
    fgets(line, 1000, stdin);

    let mut prev: c_char = b' ' as c_char;
    let mut s = line;
    while *s != 0 && (prev != b' ' as c_char || *s != b';' as c_char) {
        prev = *s;
        if *s == b'(' as c_char {
            open_braces += 1;
        } else if *s == b')' as c_char {
            open_braces -= 1;
        }
        s = s.add(1);
    }
    if open_braces < 0 {
        fprintf(stderr, b"\nToo many )'s\n\0".as_ptr() as *const c_char);
    } else if open_braces > 0 {
        let s2 = get_line(open_braces);
        line = jrealloc(line as *mut c_void, strlen(line as *const c_char) as i32 + strlen(s2 as *const c_char) as i32 + 1, b"lstring\0".as_ptr() as *const c_char) as *mut c_char;
        strcat(line, s2 as *const c_char);
        jfree(s2 as *mut c_void);
    }
    line
}

// ---- lines 2281-2294 ----
#[export_name = "_Z17check_for_upgradeiPPc"]
pub unsafe extern "C" fn check_for_upgrade(argc: i32, argv: *mut *mut c_char) {
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), b"-upgrade\0".as_ptr() as *const c_char) == 0 {
            lisp_init(0xf000, 0x30000);
            let prog: *mut c_char = b"(load \"lisp/upgrade.lsp\")\0".as_ptr() as *mut c_char;
            let mut cs: *mut c_char = prog;
            if eval(compile(&mut cs)).is_null() {
                printf(b"file does not exists : lisp/upgrade.lsp, cannot upgrade\n\0".as_ptr() as *const c_char);
            }

            exit(0);
        }
        i += 1;
    }
}

// ---- lines 2296-2334 ----
#[export_name = "_Z14check_for_lispiPPc"]
pub unsafe extern "C" fn check_for_lisp(argc: i32, argv: *mut *mut c_char) {
    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), b"-lisp\0".as_ptr() as *const c_char) == 0 {
            lisp_init(0xf000, 0x30000);

            let eof_char = b"CTRL-D\0".as_ptr() as *const c_char;
            fprintf(
                stderr,
                b" CLIVE (C) 1995 Jonathan Clark, all rights reserved\n   (C LISP interpreter and various extentions)\nType (%s) to exit\n\0".as_ptr() as *const c_char,
                eof_char,
            );

            while feof(stdin) == 0 {
                fprintf(stderr, b"Lisp> \0".as_ptr() as *const c_char);
                let l = get_line(0);
                let mut s = l;
                while *s != 0 {
                    let prog = compile(&mut s);
                    abuse_game_l_user_stack_push(prog);
                    while *s == b' ' as c_char || *s == b'\t' as c_char || *s == b'\r' as c_char || *s == b'\n' as c_char {
                        s = s.add(1);
                    }
                    lprint(eval(prog));
                    abuse_game_l_user_stack_pop(1);
                }
                jfree(l as *mut c_void);
            }

            fprintf(stderr, b"End of input : bye\n\0".as_ptr() as *const c_char);
            exit(0);
        }
        i += 1;
    }
}

// ---- lines 2337-2361 ----
#[export_name = "_Z11music_checkv"]
pub unsafe extern "C" fn music_check() {
    if sound_avail & MUSIC_INITIALIZED != 0 {
        if !current_song.is_null() && song_playing(current_song) == 0 {
            song_play(current_song, 127);
            dprintf(b"song finished\n\0".as_ptr() as *const c_char);
        }
        if current_song.is_null() {
            current_song = abuse_game_new_song(b"music/intro.hmi\0".as_ptr() as *mut c_char);
            song_play(current_song, music_volume as u8);
        }
    }
}

// ---- lines 2378-2388 ----
#[export_name = "_Z13registered_okPcS_"]
pub unsafe extern "C" fn registered_ok(filename: *mut c_char, mode: *mut c_char) -> i32 {
    if registered != 0 {
        return 1;
    }

    let mut name = [0 as c_char; 256];
    let mut c: *mut c_char = name.as_mut_ptr();
    let mut f = filename;
    while *f != 0 {
        *c = *f;
        f = f.add(1);
        *c = toupper(*c as i32) as c_char;
        c = c.add(1);
    }
    *c = 0;
    if !strstr(name.as_ptr(), b"REGISTER\0".as_ptr() as *const c_char).is_null() {
        0
    } else {
        1
    }
}

// ---- lines 2390-2417 ----
#[export_name = "_Z13game_net_initiPPc"]
pub unsafe extern "C" fn game_net_init(argc: i32, argv: *mut *mut c_char) {
    let nonet = (net_init(argc, argv) == 0) as i32;
    if nonet != 0 {
        dprintf(b"No network driver, or network driver returned failure\n\0".as_ptr() as *const c_char);
    } else {
        set_file_opener(open_nfs_file);
        if !main_net_cfg.is_null() && abuse_game_net_state() == NET_CLIENT {
            if set_file_server_addr(net_server) != 0 {
                start_running = 1;
            } else {
                dprintf(b"Unable to attach to server, quiting\n\0".as_ptr() as *const c_char);
                exit(0);
            }
        } else {
            let mut i: i32 = 1;
            while i < argc - 1 {
                if strcmp(*argv.offset(i as isize), b"-fs\0".as_ptr() as *const c_char) == 0 {
                    if set_file_server_name(*argv.offset((i + 1) as isize)) == 0 {
                        dprintf(b"could not set defualt file server to %s\n\0".as_ptr() as *const c_char, *argv.offset((i + 1) as isize));
                    }
                }
                i += 1;
            }
        }
    }
}

// ---- game::game (game.c:1352): the constructor body. shim/game.cc forwards the C++ constructor here. ----
extern "C" {
    #[link_name = "_ZN17net_configuration12notify_resetEv"]
    fn net_cfg_notify_reset(this: *mut c_void) -> i32;
    #[link_name = "_ZN17net_configuration13restart_stateEv"]
    fn net_cfg_restart_state(this: *mut c_void) -> i32;
    #[link_name = "_ZN10cache_list5emptyEv"]
    fn cache_list_empty(this: *mut c_void);
    #[link_name = "_ZN5jFILE12open_failureEv"]
    fn jfile_open_failure(this: *mut c_void) -> i32;
}

#[no_mangle]
pub unsafe extern "C" fn abuse_game_ctor(this: *mut game, argc: i32, argv: *mut *mut c_char) {
    req_name[0] = 0;
    bg_xmul = 1;
    bg_ymul = 1;
    bg_xdiv = 8;
    bg_ydiv = 8;
    (*this).last_input = null_mut();
    current_automap = null_mut();
    current_level = null_mut();
    (*this).refresh = 1;
    the_game = this;
    (*this).top_menu = null_mut();
    (*this).joy_win = null_mut();
    (*this).old_view = null_mut();
    (*this).first_view = null_mut();
    (*this).nplayers = 1;

    (*this).help_text_frames = 0;
    (*this).help_text[0] = 0;

    let mut i: i32 = 1;
    while i < argc {
        if strcmp(*argv.offset(i as isize), b"-no_delay\0".as_ptr() as *const c_char) == 0 {
            (*this).no_delay = 1;
            dprintf(b"Frame delay off (-nodelay)\n\0".as_ptr() as *const c_char);
        }
        i += 1;
    }

    image_init();
    (*this).zoom = 15;
    (*this).no_delay = 0;

    if get_option(b"-use_joy\0".as_ptr() as *mut c_char) != 0 {
        (*this).has_joystick = joy_init(argc, argv);
        dprintf(b"Joystick : \0".as_ptr() as *const c_char);
        if (*this).has_joystick != 0 {
            dprintf(b"detected\n\0".as_ptr() as *const c_char);
        } else {
            dprintf(b"not detected\n\0".as_ptr() as *const c_char);
        }
    } else {
        (*this).has_joystick = 0;
    }

    fast_load_start_recording(b"fastload.dat\0".as_ptr() as *mut c_char);
    load_data(argc, argv);
    fast_load_stop_recording();

    get_key_bindings();

    reset_keymap_(this);
    (*this).finished = 0;

    calc_light_table(pal);

    if current_level.is_null() && net_start() != 0 {
        if request_server_entry() == 0 {
            exit(0);
        }
        net_reload();
    }

    set_mode(19, argc, argv);
    if get_option(b"-2\0".as_ptr() as *mut c_char) != 0 && (xres < 639 || yres < 399) {
        close_graphics();
        fprintf(stderr, b"Resolution must be > 640x400 to use -2 option\n\0".as_ptr() as *const c_char);
        exit(0);
    }
    palette_load(pal);

    recalc_local_view_space();

    (*this).dark_color = image_pixel(cache_img_(window_colors), 2, 0) as i32;
    (*this).bright_color = image_pixel(cache_img_(window_colors), 0, 0) as i32;
    (*this).med_color = image_pixel(cache_img_(window_colors), 1, 0) as i32;

    (*this).morph_dark_color = image_pixel(cache_img_(window_colors), 2, 1) as i32;
    (*this).morph_bright_color = image_pixel(cache_img_(window_colors), 0, 1) as i32;
    (*this).morph_med_color = image_pixel(cache_img_(window_colors), 1, 1) as i32;
    morph_sel_frame_color = palette_find_closest(pal, 255, 255, 0) as i32;
    light_connection_color = morph_sel_frame_color;

    if symbol_value(l_default_font).is_null() {
        printf(b"No font defined, set symbol default-font to an image name\n\0".as_ptr() as *const c_char);
        exit(0);
    }
    let font_pict: i32;
    if big_font_pict != -1 {
        if small_font_pict != -1 {
            if xres / (if start_doubled != 0 { 2 } else { 1 }) > 400 {
                font_pict = big_font_pict;
            } else {
                font_pict = small_font_pict;
            }
        } else {
            font_pict = big_font_pict;
        }
    } else {
        font_pict = small_font_pict;
    }

    if console_font_pict == -1 {
        console_font_pict = font_pict;
    }
    (*this).game_font = abuse_game_new_jcfont(cache_img_(font_pict));

    console_font = abuse_game_new_jcfont(cache_img_(console_font_pict));

    eh = abuse_game_new_window_manager(screen, pal, (*this).bright_color, (*this).med_color, (*this).dark_color, (*this).game_font);

    abuse_game_delete_stat_man(stat_man);
    let gstat = abuse_game_new_gui_status_manager(eh);
    abuse_game_gui_status_set_title(gstat, b"status\0".as_ptr() as *mut c_char);
    stat_man = gstat;

    chat = abuse_game_new_chat_console(eh, console_font, 50, 6);

    if abuse_game_has_mouse(eh) == 0 {
        close_graphics();
        image_uninit();
        printf(b"No mouse driver detected, please rectify.\n\0".as_ptr() as *const c_char);
        exit(0);
    }

    gamma_correct(addr_of_mut!(pal), 0);

    let net_state = if main_net_cfg.is_null() { -1 } else { abuse_game_net_state() };
    if main_net_cfg.is_null() || (net_state != NET_SERVER && net_state != NET_CLIENT) {
        if start_edit == 0 && net_start() == 0 {
            do_title();
        }
    } else if !main_net_cfg.is_null() && net_state == NET_SERVER {
        game_load_level(the_game, addr_of_mut!(level_file) as *mut c_char);
        start_running = 1;
    }

    dev |= DRAW_FG_LAYER | DRAW_BG_LAYER | DRAW_PEOPLE_LAYER | DRAW_HELP_LAYER | DRAW_LIGHTS | DRAW_LINKS;

    if dev & EDIT_MODE != 0 {
        set_frame_size(0);
    }
    (*this).state = START_STATE;

    if start_running != 0 {
        game_set_state(this, RUN_STATE);
    } else {
        image_clear(screen, -1);
        if title_screen >= 0 {
            let tit = cache_img_(title_screen);
            image_put_image(
                tit,
                screen,
                ((img_width(screen) as i32) / 2 - (img_width(tit) as i32) / 2) as i16,
                ((img_height(screen) as i32) / 2 - (img_height(tit) as i32) / 2) as i16,
                0,
            );
        }
        game_set_state(this, MENU_STATE);
    }
}

// ---- int main (game.c:2469): called by the Rust bin (src/main.rs) and by the C++ link (shim/common/main.cc)
#[export_name = "abuse_game_main"]
pub unsafe extern "C" fn game_main(argc: i32, argv: *mut *mut c_char) -> i32 {
    crate::ports::image::static_init(); // C++ static initialisers of the shims (image_list), PLAN 4.5b
    crate::ports::specs::static_init(); // C++ static initialisers of shim/specs.cc (spec_main_jfile, spec_main_sd)
    crate::ports::tcpip::static_init(); // C++ global `tcpip` of shim/tcpip.cc
    crate::ports::extend::static_init(); // C++ global default_simple (was shim/extend.cc)
    crate::ports::cache::static_init(); // C++ globals crc_man, cash (was shim/cache.cc)
    crate::ports::director::static_init(); // C++ global scene_director (was shim/director.cc)
    crate::ports::statbar::static_init(); // C++ static initialisers of the shims (sbar), PLAN 4.5b
    crate::ports::lisp_gc::abuse_lisp_gc_init_stacks(); // was the lisp_gc.cc static initialiser (F4)
    start_argc = argc;
    start_argv = argv;

    let mut i: i32 = 0;
    while i < argc {
        if strcmp(*argv.offset(i as isize), b"-cprint\0".as_ptr() as *const c_char) == 0 {
            external_print = 1;
        }
        if strcmp(*argv.offset(i as isize), b"-min_low\0".as_ptr() as *const c_char) == 0 {
            i += 1;
            jmalloc_min_low_size = atoi(*argv.offset(i as isize));
        }
        i += 1;
    }

    jmalloc_init(0x150000);

    set_dprinter(game_printer);
    set_dgetter(game_getter);
    set_no_space_handler(handle_no_space);

    setup(argc, argv);

    show_startup();

    start_sound(argc, argv);

    stat_man = abuse_game_new_text_status_manager();
    if get_option(b"-no_timer\0".as_ptr() as *mut c_char) == 0 {
        timer_init();
    }

    if !getenv(b"ABUSE_PATH\0".as_ptr() as *const c_char).is_null() {
        set_filename_prefix(getenv(b"ABUSE_PATH\0".as_ptr() as *const c_char));
    }

    if !getenv(b"ABUSE_SAVE_PATH\0".as_ptr() as *const c_char).is_null() {
        set_save_filename_prefix(getenv(b"ABUSE_SAVE_PATH\0".as_ptr() as *const c_char));
    }

    if get_option(b"-share\0".as_ptr() as *mut c_char) == 0 {
        let fp = abuse_game_new_jfile(
            b"register/micron.vcd\0".as_ptr() as *mut c_char,
            b"rb\0".as_ptr() as *mut c_char,
        );
        if jfile_open_failure(fp) == 0 {
            let mut sd = MaybeUninit::<crate::types::specs::spec_directory>::uninit();
            let sdp = sd.as_mut_ptr() as *mut c_void;
            spec_dir_ctor(sdp, fp);
            if !spec_dir_find(sdp, b"Copyright (C) 1995 Crack dot Com, All Rights reserved\0".as_ptr() as *const c_char).is_null() {
                registered = 1;
            }
            spec_dir_dtor(sdp);
        }
        abuse_game_delete_bfile(fp);
    }

    verify_file_fun = registered_ok as usize as *mut c_void;

    jrand_init();
    // jrand() (jrand.hpp, inline): its only effect here is rand_on++ (result discarded)
    rand_on = rand_on.wrapping_add(1);

    {
        let mut i: i32 = 1;
        while i < argc {
            if strcmp(*argv.offset(i as isize), b"-selftest\0".as_ptr() as *const c_char) == 0 {
                hl_selftest_run(argc, argv);
            }
            i += 1;
        }
    }

    set_spec_main_file(b"abuse.spe\0".as_ptr() as *mut c_char, 2);

    check_for_lisp(argc, argv);
    check_for_upgrade(argc, argv);

    loop {
        if !main_net_cfg.is_null() {
            if net_cfg_notify_reset(main_net_cfg) == 0 {
                if get_option(b"-no_timer\0".as_ptr() as *mut c_char) == 0 {
                    timer_uninit();
                }
                sound_uninit();
                exit(0);
            }
        }

        game_net_init(argc, argv);
        // step0: perm space 0x16000 -> 0x100000 (see game.c); collecting perm space is unsafe here
        lisp_init(0x100000, 0x94000);

        dev_init(argc, argv);

        let g = abuse_game_new_game(argc, argv);

        dev_cont = abuse_game_new_dev_controll();
        dev_load_stuff(dev_cont);

        game_get_input(g);

        let mut xx: i32 = 1;
        while xx < argc {
            if strcmp(*argv.offset(xx as isize), b"-server\0".as_ptr() as *const c_char) == 0 {
                xx += 1;
                if become_server(*argv.offset(xx as isize)) == 0 {
                    dprintf(b"unable to become a server\n\0".as_ptr() as *const c_char);
                    exit(0);
                }
                xx = argc + 1;
            }
            xx += 1;
        }

        if !main_net_cfg.is_null() {
            wait_min_players();
        }

        net_send(1);
        if net_start() != 0 {
            game_step(g);
            game_calc_speed(g);
            game_update_screen(g);
        }

        while game_done(g) == 0 {
            music_check();

            if req_end != 0 {
                abuse_game_delete_level(current_level);
                current_level = null_mut();

                if registered == 0 {
                    share_end();
                } else {
                    show_end();
                }

                game_set_state(the_game, MENU_STATE);
                req_end = 0;
            }

            if abuse_game_demo_current_state() == DEMO_NORMAL {
                net_receive();
            }

            if req_name[0] != 0 {
                game_load_level(g, addr_of_mut!(req_name) as *mut c_char);
                req_name[0] = 0;
                game_draw(g, ((*g).state == SCENE_STATE) as i32);
            }

            game_get_input(g);

            if abuse_game_demo_current_state() == DEMO_NORMAL {
                net_send(0);
            } else {
                demo_do_inputs(demo_man_p());
            }

            service_net_request();

            game_step(g);
            hl_trace_step();

            server_check();

            game_calc_speed(g);
            if req_name[0] == 0 {
                game_update_screen(g);
            }
        }

        net_uninit();

        if !net_crcs.is_null() {
            crc_clean_up(net_crcs);
            abuse_game_delete_crc(net_crcs);
            net_crcs = null_mut();
        }

        abuse_game_delete_chat(chat);

        if registered == 0 {
            show_sell(0);
        } else {
            milli_wait(500);
        }

        if !small_render.is_null() {
            abuse_game_delete_image(small_render);
            small_render = null_mut();
        }

        if !current_song.is_null() {
            song_stop(current_song, 0);
            abuse_game_delete_song(current_song);
            current_song = null_mut();
        }

        cache_list_empty(cash_p());

        if !dev_console.is_null() {
            abuse_game_delete_dev_term(dev_console);
            dev_console = null_mut();
        }

        if !dev_menu.is_null() {
            abuse_game_delete_pmenu(dev_menu);
            dev_menu = null_mut();
        }

        abuse_game_delete_game(g);
        if !old_pal.is_null() {
            abuse_game_delete_palette(old_pal);
        }
        old_pal = null_mut();
        compiled_uninit();
        delete_all_lights();
        jfree(white_light_initial as *mut c_void);

        let mut ti: i32 = 0;
        while ti < TTINTS as i32 {
            jfree(tints[ti as usize] as *mut c_void);
            ti += 1;
        }

        dev_cleanup();
        abuse_game_delete_dev_controll(dev_cont);
        dev_cont = null_mut();
        abuse_game_delete_stat_man(stat_man);
        stat_man = abuse_game_new_text_status_manager();

        if main_net_cfg.is_null() || net_cfg_restart_state(main_net_cfg) == 0 {
            let end_msg = make_find_symbol(b"end_msg\0".as_ptr() as *const c_char);
            if symbol_value(end_msg) != l_undefined {
                printf(b"%s\n\0".as_ptr() as *const c_char, lstring_value(symbol_value(end_msg)));
            }
        }

        lisp_uninit();

        abuse_game_base_packet_reset();
        mem_report(b"end.mem\0".as_ptr() as *const c_char);

        if !(!main_net_cfg.is_null() && net_cfg_restart_state(main_net_cfg) != 0) {
            break;
        }
    }

    abuse_game_delete_stat_man(stat_man);

    if !main_net_cfg.is_null() {
        abuse_game_delete_net_config(main_net_cfg);
        main_net_cfg = null_mut();
    }
    set_filename_prefix(null_mut());
    set_save_filename_prefix(null_mut());

    if get_option(b"-no_timer\0".as_ptr() as *mut c_char) == 0 {
        timer_uninit();
    }

    mem_report(b"end.mem\0".as_ptr() as *const c_char);

    abuse_game_l_user_stack_clean_up();
    abuse_game_l_ptr_stack_clean_up();

    sound_uninit();

    exit(0);
}

// ---- C++ helpers that shim/game.cc used to provide: game.c's `new`/`delete` expressions and inline members ----
// `new T(args)` is operator new (jmalloc) followed by the constructor; `delete p` is the destructor (complete or
// deleting, as the static type has it) followed by operator delete. Virtual destructors use the deleting entry.
extern "C" {
    #[link_name = "_ZN5jFILEC1EPcS0_"]
    fn g_jfile_ctor(this: *mut c_void, name: *mut c_char, mode: *mut c_char);
    #[link_name = "_ZN5bFILED0Ev"]
    fn g_bfile_d0(this: *mut c_void);
    #[link_name = "_ZN4songC1EPc"]
    fn g_song_ctor(this: *mut c_void, name: *mut c_char);
    #[link_name = "_ZN4songD1Ev"]
    fn g_song_d1(this: *mut c_void);
    #[link_name = "_ZN5imageC1EssPhs"]
    fn g_image_ctor_wh(this: *mut c_void, w: i16, h: i16, buf: *mut u8, desc: i16);
    #[link_name = "_ZN5imageC1EP10spec_entryP5bFILE"]
    fn g_image_ctor_spec(this: *mut c_void, e: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN5imageD0Ev"]
    fn g_image_d0(this: *mut c_void);
    #[link_name = "_ZN7paletteC1EP10spec_entryP5bFILE"]
    fn g_palette_ctor_spec(this: *mut c_void, e: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN7paletteD0Ev"]
    fn g_palette_d0(this: *mut c_void);
    #[link_name = "_ZN6JCFontC1EP5image"]
    fn g_jcfont_ctor(this: *mut c_void, im: *mut c_void);
    #[link_name = "_ZN6JCFontD1Ev"]
    fn g_jcfont_d1(this: *mut c_void);
    #[link_name = "_ZN14window_managerC1EP5imageP7paletteiiiP6JCFont"]
    fn g_wm_ctor(this: *mut c_void, screen: *mut c_void, p: *mut c_void, bright: i32, med: i32, dark: i32, font: *mut c_void);
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn g_wm_close_window(this: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN13event_handlerD1Ev"]
    fn g_event_handler_d1(this: *mut c_void);
    #[link_name = "_ZN18gui_status_managerC1EP14window_manager"]
    fn g_gui_status_ctor(this: *mut c_void, wm: *mut c_void);
    #[link_name = "_ZN19text_status_managerC1Ev"]
    fn g_text_status_ctor(this: *mut c_void);
    #[link_name = "_ZN12chat_consoleC1EP14window_managerP6JCFontii"]
    fn g_chat_ctor(this: *mut c_void, wm: *mut c_void, font: *mut c_void, a: i32, b: i32);
    #[link_name = "_ZN7consoleD1Ev"]
    fn g_console_d1(this: *mut c_void);
    #[link_name = "_ZN7console4hideEv"]
    fn g_console_hide(this: *mut c_void);
    #[link_name = "_ZN7console4showEv"]
    fn g_console_show(this: *mut c_void);
    #[link_name = "_ZN12dev_controllC1Ev"]
    fn g_dev_controll_ctor(this: *mut c_void);
    #[link_name = "_ZN12dev_controllD1Ev"]
    fn g_dev_controll_d1(this: *mut c_void);
    #[link_name = "_ZN5pmenuD1Ev"]
    fn g_pmenu_d1(this: *mut c_void);
    #[link_name = "_ZN5levelC1EiiPc"]
    fn g_level_ctor_wh(this: *mut c_void, w: i32, h: i32, name: *mut c_char);
    #[link_name = "_ZN5levelC1EP14spec_directoryP5bFILEPc"]
    fn g_level_ctor_sd(this: *mut c_void, sd: *mut c_void, fp: *mut c_void, name: *mut c_char);
    #[link_name = "_ZN5levelD1Ev"]
    fn g_level_d1(this: *mut c_void);
    #[link_name = "_ZN4viewC1EP11game_objectPS_i"]
    fn g_view_ctor(this: *mut c_void, focus: *mut c_void, next: *mut c_void, lock: i32);
    #[link_name = "_ZN4viewD1Ev"]
    fn g_view_d1(this: *mut c_void);
    #[link_name = "_ZN11game_objectD1Ev"]
    fn g_game_object_d1(this: *mut c_void);
    #[link_name = "_ZN14character_typeD1Ev"]
    fn g_character_type_d1(this: *mut c_void);
    #[link_name = "_ZN11time_markerC1Ev"]
    fn g_time_marker_ctor(this: *mut c_void);
    #[link_name = "_ZN7JCMouse9set_shapeEP5imageii"]
    fn g_mouse_set_shape(this: *mut c_void, im: *mut c_void, x: i32, y: i32);
    #[link_name = "_Z5jfreePv"]
    fn g_jfree(p: *mut c_void);
    #[link_name = "_Znwj"]
    fn g_operator_new(size: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn g_operator_delete(p: *mut c_void);
    #[link_name = "_ZN11linked_list7add_endEP11linked_node"]
    fn g_linked_list_add_end(this: *mut c_void, p: *mut c_void);
    fn strncpy(dst: *mut c_char, src: *const c_char, n: usize) -> *mut c_char;
}


/// `new T` storage: operator new of size_of::<T>()
#[inline]
unsafe fn g_alloc<T>() -> *mut c_void { g_operator_new(core::mem::size_of::<T>() as u32) }
#[inline]
unsafe fn g_del(p: *mut c_void) { g_operator_delete(p) }

/// the dev_term object's console base (shell_term at offset 0, console at offset 4) and its dev_controll member
const SHELL_TERM_SIZE_OFFSET_DEV: usize = core::mem::size_of::<crate::types::shell_term::shell_term>();

unsafe fn abuse_game_base_join_list() -> *mut c_void { (*crate::ports::innet::base).join_list }
// net_packet (netface.hpp) inline members on the packet's data array: 2-byte size, 1-byte tick, then the payload
const NP_MAX: i32 = 1024;
const NP_PREFIX: i32 = 5;
unsafe fn np_size(d: *mut u8) -> i32 { *(d as *const u16) as i32 }
unsafe fn np_set_size(d: *mut u8, x: i32) { *(d as *mut u16) = x as u16 }
/// add_to_packet(buf, size): appended only when it fits
unsafe fn np_add(d: *mut u8, buf: *const u8, size: i32) {
    if size != 0 && size + np_size(d) + NP_PREFIX < NP_MAX {
        core::ptr::copy_nonoverlapping(buf, d.add((np_size(d) + NP_PREFIX) as usize), size as usize);
        np_set_size(d, np_size(d) + size);
    }
}
unsafe fn abuse_game_base_packet_reset() { np_set_size((*crate::ports::innet::base).packet.data.as_mut_ptr(), 0) }
unsafe fn abuse_game_base_set_current_tick(v: u8) { (*crate::ports::innet::base).current_tick = v as i16; }
unsafe fn abuse_game_base_set_input_state(v: i32) { (*crate::ports::innet::base).input_state = v as i16; }
unsafe fn abuse_game_base_set_mem_lock(v: i32) { (*crate::ports::innet::base).mem_lock = v as i16; }
unsafe fn abuse_game_base_write_byte(v: u8) {
    let x = v;
    np_add((*crate::ports::innet::base).packet.data.as_mut_ptr(), &x as *const u8, 1);
}
unsafe fn abuse_game_base_write_short(v: i16) {
    let x = v as u16; // lstl: little-endian host, no swap
    np_add((*crate::ports::innet::base).packet.data.as_mut_ptr(), &x as *const u16 as *const u8, 2);
}
unsafe fn abuse_game_net_state() -> i32 { (*(main_net_cfg as *mut crate::types::net_configuration::net_configuration)).state }

unsafe fn abuse_game_new_jfile(name: *mut c_char, mode: *mut c_char) -> *mut c_void {
    let p = g_alloc::<crate::types::specs::jFILE>();
    g_jfile_ctor(p, name, mode);
    p
}
unsafe fn abuse_game_delete_bfile(fp: *mut c_void) { g_bfile_d0(fp) }
unsafe fn abuse_game_bfile_open_failure(fp: *mut c_void) -> i32 {
    crate::ports::cache::abuse_cache_open_failure(fp as *mut crate::types::bfile::bFILE)
}

unsafe fn cash_ptr() -> *mut crate::types::cache::cache_list { addr_of_mut!(cash) as *mut crate::types::cache::cache_list }
unsafe fn abuse_game_cash_in_use() -> i32 {
    let c = cash_ptr();
    if (*c).used != 0 { (*c).used = 0; 1 } else { 0 }
}
unsafe fn abuse_game_cash_prof_is_on() -> i32 { ((*cash_ptr()).prof_data != null_mut()) as i32 }

unsafe fn abuse_game_chat_event(ev: *mut event) -> i32 {
    let c = chat as *mut crate::types::console::console;
    if (*c).con_win.is_null() { 0 } else { ((*c).con_win == (*ev).window) as i32 }
}
unsafe fn abuse_game_chat_toggle() {
    let c = chat as *mut c_void;
    if !(*(c as *mut crate::types::console::console)).con_win.is_null() { g_console_hide(c) } else { g_console_show(c) }
}
unsafe fn abuse_game_dev_cont_tbw() -> i32 { ((*(dev_cont as *mut crate::types::dev_controll::dev_controll)).tbw != null_mut()) as i32 }
unsafe fn abuse_game_demo_state() -> i32 { crate::ports::demo::demo_man.state }
unsafe fn abuse_game_demo_current_state() -> i32 { crate::ports::demo::demo_man.state }

// lisp stacks (stack.hpp grow_stack)
unsafe fn abuse_game_l_user_stack_push(p: *mut c_void) { crate::ports::lisp_gc::stack_push(addr_of_mut!(crate::ports::lisp_gc::l_user_stack), p) }
unsafe fn abuse_game_l_user_stack_pop(n: i32) { crate::ports::lisp_gc::stack_pop(addr_of_mut!(crate::ports::lisp_gc::l_user_stack), n); }
unsafe fn grow_stack_clean_up(s: *mut crate::types::grow_stack::grow_stack) {
    if (*s).son != 0 { fprintf(stderr, b"Warning cleaning up stack and not empty\n\0".as_ptr() as *const c_char); }
    g_jfree((*s).sdata as *mut c_void);
    (*s).sdata = null_mut();
    (*s).son = 0;
}
unsafe fn abuse_game_l_user_stack_clean_up() { grow_stack_clean_up(addr_of_mut!(crate::ports::lisp_gc::l_user_stack)) }
unsafe fn abuse_game_l_ptr_stack_clean_up() { grow_stack_clean_up(addr_of_mut!(crate::ports::lisp_gc::l_ptr_stack)) }

unsafe fn abuse_game_new_button(x: i32, y: i32, id: i32, name: *mut c_char, next: *mut c_void) -> *mut c_void {
    let p = g_alloc::<crate::types::button::button>();
    crate::ports::input::abuse_input_button_ctor_text(p as *mut crate::types::button::button, x, y, id, name, next as *mut crate::types::ifield::ifield);
    p
}
unsafe fn abuse_game_new_info_field(x: i32, y: i32, id: i32, text: *mut c_char, next: *mut c_void) -> *mut c_void {
    let p = g_alloc::<crate::types::info_field::info_field>();
    crate::ports::input::info_field_ctor_c1(p as *mut crate::types::info_field::info_field, x, y, id, text, next as *mut crate::types::ifield::ifield);
    p
}
extern "C" {
    /// shim/common/tramp_event.cc: `new event`
    fn abuse_event_new() -> *mut event;
}
/// wm->push_event(new event(id, data)): event(int id, char *data) then the window manager's push_event
pub(crate) unsafe fn abuse_game_push_new_event(wm: *mut window_manager, id: i32, data: *mut c_void) {
    // event(int id, char *data): type EV_MESSAGE, message.id, message.data; then event_handler::push_event
    // `new event` (the C++ constructor sets the vptr, so get_event can delete it through its vtable)
    let e = abuse_event_new();
    (*e).ty = EV_MESSAGE;
    (*e).message_id = id;
    (*e).message_data = data as *mut u8;
    let evh = (*wm).eh as *mut crate::types::event_handler::event_handler;
    g_linked_list_add_end(addr_of_mut!((*evh).events) as *mut c_void, e as *mut c_void);
}
unsafe fn abuse_game_new_jcfont(im: *mut image) -> *mut JCFont {
    let p = g_alloc::<JCFont>();
    g_jcfont_ctor(p, im as *mut c_void);
    p as *mut JCFont
}
unsafe fn abuse_game_delete_jfont(p: *mut JCFont) { g_jcfont_d1(p as *mut c_void); g_del(p as *mut c_void) }
unsafe fn abuse_game_new_window_manager(scr: *mut image, p: *mut palette, bright: i32, med: i32, dark: i32, font: *mut JCFont) -> *mut window_manager {
    let w = g_alloc::<window_manager>();
    g_wm_ctor(w, scr as *mut c_void, p as *mut c_void, bright, med, dark, font as *mut c_void);
    w as *mut window_manager
}
/// ~window_manager() { delete eh; while (first) close_window(first); }
unsafe fn abuse_game_delete_window_manager(p: *mut window_manager) {
    let w = p as *mut c_void;
    let eh_ptr = (*p).eh;
    if !eh_ptr.is_null() { g_event_handler_d1(eh_ptr); g_del(eh_ptr); }
    while !(*p).first.is_null() { g_wm_close_window(w, (*p).first as *mut c_void); }
    g_del(w);
}
unsafe fn abuse_game_new_gui_status_manager(wm: *mut window_manager) -> *mut c_void {
    let g = g_alloc::<crate::types::gui_status_manager::gui_status_manager>();
    g_gui_status_ctor(g, wm as *mut c_void);
    g
}
/// gui_status_manager::set_window_title: strncpy(title, name, 39)
unsafe fn abuse_game_gui_status_set_title(g: *mut c_void, title: *mut c_char) {
    strncpy((*(g as *mut crate::types::gui_status_manager::gui_status_manager)).title.as_mut_ptr() as *mut c_char, title, 39);
}
unsafe fn abuse_game_new_text_status_manager() -> *mut c_void {
    let p = g_alloc::<crate::types::text_status_manager::text_status_manager>();
    g_text_status_ctor(p);
    p
}
/// status_manager has no virtual destructor: `delete (status_manager*)p` is operator delete
unsafe fn abuse_game_delete_stat_man(p: *mut c_void) { g_del(p) }
unsafe fn abuse_game_new_chat_console(wm: *mut window_manager, font: *mut JCFont, a: i32, b: i32) -> *mut c_void {
    // chat_console adds no data members to console (chat.hpp), so the sizes are equal
    let p = g_operator_new(core::mem::size_of::<crate::types::console::console>() as u32);
    g_chat_ctor(p, wm as *mut c_void, font as *mut c_void, a, b);
    p
}
/// delete (chat_console*)p: console's destructor, then operator delete
unsafe fn abuse_game_delete_chat(p: *mut c_void) { g_console_d1(p); g_del(p) }
unsafe fn abuse_game_delete_dev_term(p: *mut c_void) {
    // dev_term: members (dv, a dev_controll) are destroyed first, then the shell_term base (console at offset 4)
    g_dev_controll_d1((p as *mut u8).add(SHELL_TERM_SIZE_OFFSET_DEV) as *mut c_void);
    g_console_d1((p as *mut u8).add(4) as *mut c_void);
    g_del(p)
}
unsafe fn abuse_game_dev_console_base() -> *mut c_void { (dev_console as *mut u8).add(4) as *mut c_void }
unsafe fn abuse_game_delete_pmenu(p: *mut c_void) { g_pmenu_d1(p); g_del(p) }
unsafe fn abuse_game_delete_palette(p: *mut palette) { g_palette_d0(p as *mut c_void) }
unsafe fn abuse_game_delete_image(p: *mut image) { g_image_d0(p as *mut c_void) }
unsafe fn abuse_game_delete_song(p: *mut c_void) { g_song_d1(p); g_del(p) }
unsafe fn abuse_game_new_song(name: *mut c_char) -> *mut c_void {
    let p = g_alloc::<crate::types::sound::song>();
    g_song_ctor(p, name);
    p
}
/// net_configuration and crc_manager have no destructor body: delete is operator delete
unsafe fn abuse_game_delete_net_config(p: *mut c_void) { g_del(p) }
unsafe fn abuse_game_delete_crc(p: *mut c_void) { g_del(p) }
unsafe fn abuse_game_delete_dev_controll(p: *mut c_void) { g_dev_controll_d1(p); g_del(p) }
unsafe fn abuse_game_new_dev_controll() -> *mut c_void {
    let p = g_alloc::<crate::types::dev_controll::dev_controll>();
    g_dev_controll_ctor(p);
    p
}
/// ~color_filter() { jfree(color_table); }
unsafe fn abuse_game_delete_color_filter(p: *mut c_void) {
    g_jfree((*(p as *mut crate::types::filter::color_filter)).color_table as *mut c_void);
    g_del(p)
}
unsafe fn abuse_game_delete_character_type(t: *mut c_void) { g_character_type_d1(t); g_del(t) }
unsafe fn abuse_game_delete_game_object(o: *mut c_void) { g_game_object_d1(o); g_del(o) }
unsafe fn abuse_game_delete_time_marker(p: *mut time_marker) { g_del(p as *mut c_void) }
unsafe fn abuse_game_new_time_marker() -> *mut time_marker {
    let p = g_alloc::<time_marker>();
    g_time_marker_ctor(p);
    p as *mut time_marker
}
unsafe fn abuse_game_new_image_size(w: i32, h: i32) -> *mut image {
    let p = g_alloc::<image>();
    g_image_ctor_wh(p, w as i16, h as i16, null_mut(), 0);
    p as *mut image
}
unsafe fn abuse_game_new_image_entry(e: *mut c_void, fp: *mut c_void) -> *mut image {
    let p = g_alloc::<image>();
    g_image_ctor_spec(p, e, fp);
    p as *mut image
}
unsafe fn abuse_game_new_palette_entry(e: *mut c_void, fp: *mut c_void) -> *mut palette {
    let p = g_alloc::<palette>();
    g_palette_ctor_spec(p, e, fp);
    p as *mut palette
}
unsafe fn abuse_game_set_mouse_shape(wm: *mut window_manager, im: *mut image, x: i32, y: i32) {
    // window_manager::set_mouse_shape -> event_handler::set_mouse_shape -> mouse->set_shape(im, -x, -y)
    let ev = (*wm).eh as *mut crate::types::event_handler::event_handler;
    g_mouse_set_shape((*ev).mouse as *mut c_void, im as *mut c_void, -x, -y);
}
unsafe fn abuse_game_has_mouse(wm: *mut window_manager) -> i32 {
    let ev = (*wm).eh as *mut crate::types::event_handler::event_handler;
    ((*(*ev).mouse).here != 0) as i32
}
unsafe fn abuse_game_scene_set_abort(v: i32) { crate::ports::director::scene_director.scene_abort = v }
unsafe fn abuse_game_game_object_set_controller_null(o: *mut c_void) {
    (*(o as *mut crate::types::simple_object::simple_object)).Controller = null_mut();
}
unsafe fn abuse_game_level_mark_seen(l: *mut level, x: i32, y: i32) {
    let l = l as *mut crate::types::level::level;
    *(*l).map_fg.add((x + y * ((*l).fg_width as i32)) as usize) |= 0x8000;
}
unsafe fn abuse_game_level_get_fg(l: *mut level, x: i32, y: i32) -> u16 {
    let l = l as *mut crate::types::level::level;
    if x >= 0 && y >= 0 && x < ((*l).fg_width as i32) && y < ((*l).fg_height as i32) {
        *(*l).map_fg.add((x + y * ((*l).fg_width as i32)) as usize) & 0x3fff
    } else { 0 }
}
unsafe fn abuse_game_level_get_bg(l: *mut level, x: i32, y: i32) -> u16 {
    let l = l as *mut crate::types::level::level;
    if x >= 0 && y >= 0 && x < ((*l).bg_width as i32) && y < ((*l).bg_height as i32) {
        *(*l).map_bg.add((x + y * ((*l).bg_width as i32)) as usize)
    } else { 0 }
}
unsafe fn abuse_game_level_put_fg(l: *mut level, x: i32, y: i32, t: u16) {
    let l = l as *mut crate::types::level::level;
    *(*l).map_fg.add((x + y * ((*l).fg_width as i32)) as usize) = t;
}
unsafe fn abuse_game_level_put_bg(l: *mut level, x: i32, y: i32, t: u16) {
    let l = l as *mut crate::types::level::level;
    *(*l).map_bg.add((x + y * ((*l).bg_width as i32)) as usize) = t;
}
unsafe fn abuse_game_level_tick_counter(l: *mut level) -> u32 { (*(l as *mut crate::types::level::level)).ctick as u32 }
unsafe fn abuse_game_level_get_fgline(l: *mut level, y: i32) -> *mut u16 {
    let l = l as *mut crate::types::level::level;
    (*l).map_fg.add((y * ((*l).fg_width as i32)) as usize)
}
unsafe fn abuse_game_level_get_bgline(l: *mut level, y: i32) -> *mut u16 {
    let l = l as *mut crate::types::level::level;
    (*l).map_bg.add((y * ((*l).bg_width as i32)) as usize)
}
/// event() { type = EV_SPURIOUS; } (placement new)
unsafe fn abuse_game_event_init(ev: *mut event) { (*ev).ty = 32 }
unsafe fn abuse_game_new_view(focus: *mut c_void, next: *mut view, lock: i32) -> *mut view {
    let p = g_alloc::<view>();
    g_view_ctor(p, focus, next as *mut c_void, lock);
    p as *mut view
}
unsafe fn abuse_game_delete_view(v: *mut view) { g_view_d1(v as *mut c_void); g_del(v as *mut c_void) }
unsafe fn abuse_game_new_level_name(w: i32, h: i32, name: *mut c_char) -> *mut level {
    let p = g_alloc::<level>();
    g_level_ctor_wh(p, w, h, name);
    p as *mut level
}
unsafe fn abuse_game_new_level_sd(sd: *mut c_void, fp: *mut c_void, name: *mut c_char) -> *mut level {
    let p = g_alloc::<level>();
    g_level_ctor_sd(p, sd, fp, name);
    p as *mut level
}
unsafe fn abuse_game_delete_level(l: *mut level) { g_level_d1(l as *mut c_void); g_del(l as *mut c_void) }
unsafe fn abuse_game_new_game(argc: i32, argv: *mut *mut c_char) -> *mut game {
    let g = g_alloc::<game>();
    abuse_game_ctor(g as *mut game, argc, argv);
    g as *mut game
}
unsafe fn abuse_game_delete_game(g: *mut game) { abuse_game_dtor(g); g_del(g as *mut c_void) }
