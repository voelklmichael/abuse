//! clisp.c -- literal port of the Lisp <-> game glue: symbol registration (clisp_init), the
//! object-level builtins (l_caller, arguments not yet evaluated) and the evaluated-argument
//! builtins (c_caller). Game-level C++ is reached through mangled externs (non-inline members,
//! free functions) and through shim/common/tramp_clisp.cc (inline members, field accessors,
//! new/delete of classes that stay in C++).
//! Every `p_ref` local of clisp.c is a `PRef` guard at the same scope (lisp_gc.hpp).
//! i386 widths: `long`/`int` = i32, `short` = i16, `char` = i8, `uchar` = u8.
//! Preserved C++ quirks are marked `QUIRK` where they matter.
#![allow(non_upper_case_globals, non_snake_case, dead_code, static_mut_refs, clippy::all)]

use crate::ports::lisp_gc::PRef;
use crate::types::cons_cell::cons_cell;
use crate::types::simple_object::simple_object;
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};

// ---- lisp.hpp / chars.hpp / ability.hpp / game.hpp / specs.hpp / sound.hpp constants ----
const RUN_STATE: i32 = 0;
const PAUSE_STATE: i32 = 1;
const MENU_STATE: i32 = 6;
const SCENE_STATE: i32 = 7;
const MAX_STATE: i32 = 11; // (running+1), chars.hpp:25
const TOTAL_ABILITIES: i32 = 10; // (walk_top_speed+1), ability.hpp:18
const TOTAL_CFLAGS: i32 = 11; // chars.hpp:43
const L_SYMBOL: i32 = 3; // lisp.rs
const L_FIXED_POINT: i32 = 14;
const L_NUMBER: i32 = 2;
const PERM_SPACE: i32 = 0; // lisp.hpp
const EDIT_MODE: i32 = 1; // dev.hpp:251
const MUSIC_INITIALIZED: i32 = 2; // sound.hpp:7
const SPEC_EXTERN_SFX: i32 = 11; // specs.hpp:22
const SPEC_IMAGE: i32 = 4; // specs.hpp:15
const SPEC_PALETTE: i32 = 2; // specs.hpp:14
const SPEC_COLOR_TABLE: i32 = 1; // specs.hpp:13
const BLOCKED_LEFT: i32 = 1; // config/game headers: BLOCKED_* (game.hpp:17-20)
const BLOCKED_RIGHT: i32 = 2;
const BLOCKED_UP: i32 = 4;
const BLOCKED_DOWN: i32 = 8;
const OFUN_AI: i32 = 0; // chars.hpp:61
const OFUN_USER_FUN: i32 = 6;

// ---- globals defined in clisp.c (clisp.c:31-65, 184-185 and the lookup tables) ----
pub type Ptr = *mut c_void;

#[no_mangle] pub static mut l_difficulty: Ptr = null_mut();
#[no_mangle] pub static mut l_easy: Ptr = null_mut();
#[no_mangle] pub static mut l_hard: Ptr = null_mut();
#[no_mangle] pub static mut l_medium: Ptr = null_mut();
#[no_mangle] pub static mut l_main_menu: Ptr = null_mut();
#[no_mangle] pub static mut l_extreme: Ptr = null_mut();
#[no_mangle] pub static mut l_logo: Ptr = null_mut();
#[no_mangle] pub static mut l_state_art: Ptr = null_mut();
#[no_mangle] pub static mut l_abilities: Ptr = null_mut();
#[no_mangle] pub static mut l_state_sfx: Ptr = null_mut();
#[no_mangle] pub static mut l_song_list: Ptr = null_mut();
#[no_mangle] pub static mut l_filename: Ptr = null_mut();
#[no_mangle] pub static mut l_sfx_directory: Ptr = null_mut();
#[no_mangle] pub static mut l_max_hp: Ptr = null_mut();
#[no_mangle] pub static mut l_default_font: Ptr = null_mut();
#[no_mangle] pub static mut l_morph: Ptr = null_mut();
#[no_mangle] pub static mut l_max_power: Ptr = null_mut();
#[no_mangle] pub static mut l_default_abilities: Ptr = null_mut();
#[no_mangle] pub static mut l_default_ai_function: Ptr = null_mut();
#[no_mangle] pub static mut l_tile_files: Ptr = null_mut();
#[no_mangle] pub static mut l_empty_cache: Ptr = null_mut();
#[no_mangle] pub static mut l_range: Ptr = null_mut();
#[no_mangle] pub static mut l_hurt_all: Ptr = null_mut();
#[no_mangle] pub static mut l_death_handler: Ptr = null_mut();
#[no_mangle] pub static mut l_title_screen: Ptr = null_mut();
#[no_mangle] pub static mut l_console_font: Ptr = null_mut();
#[no_mangle] pub static mut l_fields: Ptr = null_mut();
#[no_mangle] pub static mut l_dist: Ptr = null_mut();
#[no_mangle] pub static mut l_pushx: Ptr = null_mut();
#[no_mangle] pub static mut l_pushy: Ptr = null_mut();
#[no_mangle] pub static mut l_object: Ptr = null_mut();
#[no_mangle] pub static mut l_tile: Ptr = null_mut();
#[no_mangle] pub static mut l_fire_object: Ptr = null_mut();
#[no_mangle] pub static mut l_FIRE: Ptr = null_mut();
#[no_mangle] pub static mut l_cop_dead_parts: Ptr = null_mut();
#[no_mangle] pub static mut l_restart_player: Ptr = null_mut();
#[no_mangle] pub static mut l_help_screens: Ptr = null_mut();
#[no_mangle] pub static mut l_player_draw: Ptr = null_mut();
#[no_mangle] pub static mut l_sneaky_draw: Ptr = null_mut();
#[no_mangle] pub static mut l_health_image: Ptr = null_mut();
#[no_mangle] pub static mut l_fly_image: Ptr = null_mut();
#[no_mangle] pub static mut l_sneaky_image: Ptr = null_mut();
#[no_mangle] pub static mut l_draw_fast: Ptr = null_mut();
#[no_mangle] pub static mut l_player_tints: Ptr = null_mut();
#[no_mangle] pub static mut l_save_order: Ptr = null_mut();
#[no_mangle] pub static mut l_next_song: Ptr = null_mut();
#[no_mangle] pub static mut l_level_load_start: Ptr = null_mut();
#[no_mangle] pub static mut l_level_load_end: Ptr = null_mut();
#[no_mangle] pub static mut l_cdc_logo: Ptr = null_mut();
#[no_mangle] pub static mut l_keep_backup: Ptr = null_mut();
#[no_mangle] pub static mut l_switch_to_powerful: Ptr = null_mut();
#[no_mangle] pub static mut l_mouse_can_switch: Ptr = null_mut();
#[no_mangle] pub static mut l_ask_save_slot: Ptr = null_mut();
#[no_mangle] pub static mut l_get_local_input: Ptr = null_mut();
#[no_mangle] pub static mut l_post_render: Ptr = null_mut();
#[no_mangle] pub static mut l_chat_input: Ptr = null_mut();
#[no_mangle] pub static mut l_player_text_color: Ptr = null_mut();
#[no_mangle] pub static mut l_level_loaded: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_ammo_x: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_ammo_y: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_ammo_w: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_ammo_h: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_ammo_bg_color: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_health_x: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_health_y: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_health_w: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_health_h: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_health_bg_color: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_logo_x: Ptr = null_mut();
#[no_mangle] pub static mut l_statbar_logo_y: Ptr = null_mut();
#[no_mangle] pub static mut chatting_enabled: u8 = 0;
#[no_mangle] pub static mut game_name: [u8; 50] = [0; 50];

// tables and globals defined elsewhere (see the symbol list of clisp.o)
extern "C" {
    #[link_name = "major_version"] static mut major_version: u8;
    #[link_name = "minor_version"] static mut minor_version: u8;
    static mut has_joystick: i32;
    static mut registered: i32;
    static mut current_object: Ptr;
    static mut current_level: Ptr;
    static mut current_view: Ptr;
    static mut current_space: i32;
    static mut current_song: Ptr;
    static mut current_start_type: u16;
    static mut player_list: Ptr;
    static mut the_game: Ptr;
    static mut eh: Ptr;
    static mut screen: Ptr;
    static mut pal: Ptr;
    static mut color_table: Ptr;
    static mut chat: Ptr;
    static mut main_net_cfg: Ptr;
    static mut dev_cont: Ptr;
    static mut figures: *mut Ptr;
    static mut object_names: *mut *mut u8;
    static mut state_names: [*mut u8; 11]; // char *state_names[MAX_STATE]
    static mut ability_names: [*mut u8; 10]; // char *ability_names[TOTAL_ABILITIES]
    static mut cflag_names: [*mut u8; 11]; // char *cflag_names[TOTAL_CFLAGS]
    static mut total_objects: i32;
    static mut total_weapons: i32;
    static mut weapon_types: *mut i32;
    static mut start_argc: i32;
    static mut start_argv: *mut *mut u8;
    static mut big_font: Ptr;
    static mut big_font_pict: i32;
    static mut small_font_pict: i32;
    static mut console_font_pict: i32;
    static mut c_target: i32;
    static mut level_file: [u8; 100];
    static mut dev: i32;
    static mut light_detail: i32;
    static mut morph_detail: i32;
    static mut ambient_ramp: i16;
    static mut rand_on: u16;
    static mut rtable: [u16; 1024];
    static mut frame_panic: i32;
    static mut bg_xmul: i32;
    static mut bg_xdiv: i32;
    static mut bg_ymul: i32;
    static mut bg_ydiv: i32;
    static mut demo_start: i32;
    static mut last_demo_mbut: i32;
    static mut last_demo_mx: i32;
    static mut last_demo_my: i32;
    static mut music_volume: i32; // loader2.hpp: extern int music_volume
    static mut sound_avail: i32;
    static mut true_symbol: Ptr;
    #[link_name = "cash"] static mut CASH: u8;
    #[link_name = "scene_director"] static mut SCENE_DIRECTOR: u8;
    #[link_name = "demo_man"] static mut DEMO_MAN: u8;
}

// ---- lisp / game C++ (mangled; declared in the order of the symbol list) ----
extern "C" {
    // lisp.c / lisp_gc.c (ported): values and symbols
    #[link_name = "_Z4evalPv"] fn eval(x: Ptr) -> Ptr;
    #[link_name = "_Z4lcarPv"] fn lcar(x: Ptr) -> Ptr;
    #[link_name = "_Z4lcdrPv"] fn lcdr(x: Ptr) -> Ptr;
    #[link_name = "_Z13lnumber_valuePv"] fn lnumber_value(x: Ptr) -> i32;
    #[link_name = "_Z13lstring_valuePv"] fn lstring_value(x: Ptr) -> *mut u8;
    #[link_name = "_Z14lpointer_valuePv"] fn lpointer_value(x: Ptr) -> Ptr;
    #[link_name = "_Z18lfixed_point_valuePv"] fn lfixed_point_value(x: Ptr) -> i32;
    #[link_name = "_Z15new_lisp_numberl"] fn new_lisp_number(n: i32) -> Ptr;
    #[link_name = "_Z15new_lisp_stringPc"] fn new_lisp_string(s: *const u8) -> Ptr;
    #[link_name = "_Z16new_lisp_pointerPv"] fn new_lisp_pointer(p: Ptr) -> Ptr;
    #[link_name = "_Z20new_lisp_fixed_pointl"] fn new_lisp_fixed_point(n: i32) -> Ptr;
    #[link_name = "_Z14push_onto_listPvRS_"] fn push_onto_list(object: Ptr, list: *mut Ptr);
    #[link_name = "_Z16make_find_symbolPc"] fn make_find_symbol(name: *const u8) -> Ptr;
    #[link_name = "_Z17set_symbol_numberPvl"] fn set_symbol_number(sym: Ptr, n: i32);
    #[link_name = "_Z16set_symbol_valuePvS_"] fn set_symbol_value(sym: Ptr, v: Ptr);
    #[link_name = "_Z12symbol_valuePv"] fn symbol_value(sym: Ptr) -> Ptr;
    #[link_name = "_Z11symbol_namePv"] fn symbol_name(sym: Ptr) -> Ptr;
    #[link_name = "_Z10symbol_strPc"] fn symbol_str(name: *const u8) -> *mut u8;
    #[link_name = "_Z14add_c_functionPcsss"] fn add_c_function(name: *const u8, min: i16, max: i16, fun: i16);
    #[link_name = "_Z14add_c_bool_funPcsss"] fn add_c_bool_fun(name: *const u8, min: i16, max: i16, fun: i16);
    #[link_name = "_Z17add_lisp_functionPcsss"] fn add_lisp_function(name: *const u8, min: i16, max: i16, fun: i16);
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"] fn eval_function(sym: Ptr, args: Ptr) -> Ptr;
    #[link_name = "_Z10eval_blockPv"] fn eval_block(block: Ptr) -> Ptr;
    #[link_name = "_Z9clear_tmpv"] fn clear_tmp();
    #[link_name = "_Z6lprintPv"] fn lprint(x: Ptr);
    #[link_name = "_Z10get_optionPc"] fn get_option(name: *mut u8) -> i32;
    #[link_name = "_Z9set_loginPc"] fn set_login(name: *mut u8);
    #[link_name = "_Z10lisp_atan2ll"] fn lisp_atan2(dy: i32, dx: i32) -> i32;
    #[link_name = "_Z8lisp_cosl"] fn lisp_cos(x: i32) -> i32;
    #[link_name = "_Z8lisp_sinl"] fn lisp_sin(x: i32) -> i32;
    #[link_name = "_Z10load_tilesPv"] fn load_tiles(args: Ptr);
    #[link_name = "_Z9open_filePcS_"] fn open_file(name: *mut u8, mode: *mut u8) -> Ptr;
    #[link_name = "_Z9write_PCXP5imageP7palettePc"] fn write_PCX(im: Ptr, p: Ptr, name: *mut u8);
    #[link_name = "_Z9load_gameiPc"] fn load_game(show_all: i32, title: *mut u8) -> i32;
    #[link_name = "_Z18last_savegame_namePc"] fn last_savegame_name(buf: *mut u8);
    #[link_name = "_Z10mem_reportPc"] fn mem_report(name: *mut u8);
    #[link_name = "_Z7dprintfPKcz"] fn dprintf(fmt: *const u8, ...);
    #[link_name = "_Z7jmalloclPc"] fn jmalloc(size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z8jreallocPvlPc"] fn jrealloc(p: *mut c_void, size: i32, what: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"] fn jfree(p: *mut c_void);
    fn lbreak(format: *const u8, ...);
    fn exit(code: i32) -> !;
    fn printf(fmt: *const u8, ...) -> i32;
    fn sprintf(s: *mut u8, fmt: *const u8, ...) -> i32;
    fn sscanf(s: *const u8, fmt: *const u8, ...) -> i32;
    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;
    fn strncpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8;
    fn strlen(s: *const u8) -> usize;
    fn getcwd(buf: *mut u8, size: usize) -> *mut u8;
    fn system(cmd: *const u8) -> i32;

    // dev/game/level/view/director/... (non-inline members and free functions)
    #[link_name = "_Z6createillii"] fn create(t: i32, x: i32, y: i32, skip: i32, aitype: i32) -> Ptr;
    #[link_name = "_Z16add_light_sourcecllllll"] fn add_light_source(t: i8, x: i32, y: i32, r1: i32, r2: i32, xs: i32, ys: i32) -> Ptr;
    #[link_name = "_Z17set_local_playersi"] fn set_local_players(n: i32);
    #[link_name = "_Z19total_local_playersv"] fn total_local_players() -> i32;
    #[link_name = "_Z11get_abilityi7ability"] fn get_ability(who: i32, a: i32) -> i32;
    #[link_name = "_Z11get_keycodePc"] fn get_keycode(s: *mut u8) -> i32;
    #[link_name = "_Z13become_serverPc"] fn become_server(name: *mut u8) -> i32;
    #[link_name = "_Z10change_dirPc"] fn change_dir(path: *mut u8) -> i32;
    #[link_name = "_Z9nice_copyPcS_S_"] fn nice_copy(t: *mut u8, s: *mut u8, d: *mut u8) -> i32;
    #[link_name = "_Z10nice_inputPcS_S_"] fn nice_input(t: *mut u8, p: *mut u8, d: *mut u8) -> Ptr;
    #[link_name = "_Z9nice_menuPvS_S_"] fn nice_menu(t: Ptr, mt: Ptr, list: Ptr) -> Ptr;
    #[link_name = "_Z11show_yes_noPvS_S_S_"] fn show_yes_no(t: Ptr, m: Ptr, y: Ptr, n: Ptr) -> Ptr;
    #[link_name = "_Z13get_directoryPcRPS_RiS1_S2_"]
    fn get_directory(path: *mut u8, files: *mut *mut *mut u8, tfiles: *mut i32, dirs: *mut *mut *mut u8, tdirs: *mut i32);
    #[link_name = "_Z10joy_statusRiS_S_S_S_"]
    fn joy_status(b1: *mut i32, b2: *mut i32, b3: *mut i32, xv: *mut i32, yv: *mut i32);
    #[link_name = "_Z4menuPvP6JCFont"] fn menu(args: Ptr, font: Ptr) -> i32;
    #[link_name = "_Z9add_panimilli"] fn add_panim(id: i32, x: i32, y: i32, dir: i32);
    #[link_name = "_Z10defun_pseqPv"] fn defun_pseq(args: Ptr) -> i32;
    #[link_name = "_Z12scatter_lineiiiiii"] fn scatter_line(x1: i32, y1: i32, x2: i32, y2: i32, c: i32, s: i32);
    #[link_name = "_Z13ascatter_lineiiiiiii"] fn ascatter_line(x1: i32, y1: i32, x2: i32, y2: i32, c1: i32, c2: i32, s: i32);
    #[link_name = "_Z10show_statsv"] fn show_stats();
    #[link_name = "_Z10show_killsv"] fn show_kills() -> Ptr;
    #[link_name = "_Z10score_drawv"] fn score_draw() -> Ptr;
    #[link_name = "_Z10respawn_aiv"] fn respawn_ai() -> Ptr;
    #[link_name = "_Z6ant_aiv"] fn ant_ai() -> Ptr;
    #[link_name = "_Z9sensor_aiv"] fn sensor_ai() -> Ptr;
    #[link_name = "_Z6top_aiv"] fn top_ai() -> Ptr;
    #[link_name = "_Z7sgun_aiv"] fn sgun_ai() -> Ptr;
    #[link_name = "_Z8mover_aiv"] fn mover_ai() -> Ptr;
    #[link_name = "_Z9ladder_aiv"] fn ladder_ai() -> Ptr;
    #[link_name = "_Z8top_drawv"] fn top_draw();
    #[link_name = "_Z11bottom_drawv"] fn bottom_draw();
    #[link_name = "_Z10laser_ufunPv"] fn laser_ufun(args: Ptr) -> Ptr;
    #[link_name = "_Z11plaser_ufunPv"] fn plaser_ufun(args: Ptr) -> Ptr;
    #[link_name = "_Z11lsaber_ufunPv"] fn lsaber_ufun(args: Ptr) -> Ptr;
    #[link_name = "_Z8top_ufunPv"] fn top_ufun(args: Ptr) -> Ptr;
    #[link_name = "_Z18player_rocket_ufunPv"] fn player_rocket_ufun(args: Ptr) -> Ptr;
    #[link_name = "_Z9cop_moveriii"] fn cop_mover(xm: i32, ym: i32, but: i32) -> Ptr;

    // object methods (game_object, simple_object base) -- non-inline
    #[link_name = "_ZN11game_object13picture_spaceERlS0_S0_S0_"]
    fn o_picture_space(this: Ptr, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN11game_object5bmoveERiPS_"] fn o_bmove(this: Ptr, whit: *mut i32, exclude: Ptr) -> Ptr;
    #[link_name = "_ZN11game_object8try_moveEllRlS0_i"]
    fn o_try_move(this: Ptr, x: i32, y: i32, xv: *mut i32, yv: *mut i32, checks: i32) -> Ptr;
    #[link_name = "_ZN11game_object10draw_aboveEP4view"] fn o_draw_above(this: Ptr, v: Ptr);
    #[link_name = "_ZN11game_object10draw_transEii"] fn o_draw_trans(this: Ptr, count: i32, max: i32);
    #[link_name = "_ZN11game_object9draw_tintEi"] fn o_draw_tint(this: Ptr, id: i32);
    #[link_name = "_ZN11game_object16draw_double_tintEii"] fn o_draw_double_tint(this: Ptr, a: i32, b: i32);
    #[link_name = "_ZN11game_object13draw_predatorEv"] fn o_draw_predator(this: Ptr);
    #[link_name = "_ZN11game_object6drawerEv"] fn o_drawer(this: Ptr);
    #[link_name = "_ZN11game_object10float_tickEv"] fn o_float_tick(this: Ptr) -> Ptr;
    #[link_name = "_ZN11game_object4tickEv"] fn o_tick(this: Ptr) -> i32;
    #[link_name = "_ZN11game_object12next_pictureEv"] fn o_next_picture(this: Ptr) -> i32;
    #[link_name = "_ZN11game_object4moveEiii"] fn o_move(this: Ptr, cx: i32, cy: i32, button: i32) -> i32;
    #[link_name = "_ZN11game_object5moverEiii"] fn o_mover(this: Ptr, cx: i32, cy: i32, button: i32) -> i32;
    #[link_name = "_ZN11game_object9set_stateE15character_statei"] fn o_set_state(this: Ptr, s: i32, dir: i32);
    #[link_name = "_ZN11game_object11change_typeEi"] fn o_change_type(this: Ptr, t: i32);
    #[link_name = "_ZN11game_object13change_aitypeEi"] fn o_change_aitype(this: Ptr, t: i32);
    #[link_name = "_ZN11game_object9add_powerEi"] fn o_add_power(this: Ptr, a: i32);
    #[link_name = "_ZN11game_object6add_hpEi"] fn o_add_hp(this: Ptr, a: i32);
    #[link_name = "_ZN11game_object10morph_intoEiPFviEii"]
    fn o_morph_into(this: Ptr, t: i32, f: Ptr, anneal: i32, frames: i32);
    #[link_name = "_ZN11game_object10damage_funEiPS_llll"]
    fn o_damage_fun(this: Ptr, am: i32, from: Ptr, hitx: i32, hity: i32, px: i32, py: i32);
    #[link_name = "_ZN11game_object9do_damageEiPS_llll"]
    fn o_do_damage(this: Ptr, am: i32, from: Ptr, hitx: i32, hity: i32, px: i32, py: i32);
    #[link_name = "_ZN13simple_object10add_objectEP11game_object"] fn o_add_object(this: Ptr, o: Ptr);
    #[link_name = "_ZN13simple_object13remove_objectEP11game_object"] fn o_remove_object(this: Ptr, o: Ptr);
    #[link_name = "_ZN13simple_object9add_lightEP12light_source"] fn o_add_light(this: Ptr, l: Ptr);
    #[link_name = "_ZN13simple_object12remove_lightEP12light_source"] fn o_remove_light(this: Ptr, l: Ptr);
    #[link_name = "_ZN14character_type12get_sequenceE15character_state"] fn ct_get_sequence(this: Ptr, s: i32) -> Ptr;

    // view / light / level / game / director / cache / images / fonts / palettes / songs
    #[link_name = "_ZN4view11give_weaponEi"] fn v_give_weapon(this: Ptr, w: i32);
    #[link_name = "_ZN4view12local_playerEv"] fn v_local_player(this: Ptr) -> i32;
    #[link_name = "_ZN4view12reset_playerEv"] fn v_reset_player(this: Ptr);
    #[link_name = "_ZN4view12weapon_totalEi"] fn v_weapon_total(this: Ptr, w: i32) -> i32;
    #[link_name = "_ZN4view8add_ammoEii"] fn v_add_ammo(this: Ptr, w: i32, total: i32);
    #[link_name = "_ZN12light_source10calc_rangeEv"] fn l_calc_range(this: Ptr);
    #[link_name = "_ZN5level10add_objectEP11game_object"] fn lv_add_object(this: Ptr, o: Ptr);
    #[link_name = "_ZN5level16add_object_afterEP11game_objectS1_"] fn lv_add_object_after(this: Ptr, o: Ptr, after: Ptr);
    #[link_name = "_ZN5level8attackerEP11game_object"] fn lv_attacker(this: Ptr, o: Ptr) -> Ptr;
    #[link_name = "_ZN5level12find_closestEiiiP11game_object"] fn lv_find_closest(this: Ptr, x: i32, y: i32, n: i32, o: Ptr) -> Ptr;
    #[link_name = "_ZN5level13find_xclosestEiiiP11game_object"] fn lv_find_xclosest(this: Ptr, x: i32, y: i32, n: i32, o: Ptr) -> Ptr;
    #[link_name = "_ZN5level11find_xrangeEiiii"] fn lv_find_xrange(this: Ptr, x: i32, y: i32, n1: i32, n2: i32) -> Ptr;
    #[link_name = "_ZN5level19find_object_in_areaEllllllPvP11game_object"]
    fn lv_find_object_in_area(this: Ptr, x: i32, y: i32, x1: i32, y1: i32, x2: i32, y2: i32, list: Ptr, o: Ptr) -> Ptr;
    #[link_name = "_ZN5level20find_object_in_angleEllllPvP11game_object"]
    fn lv_find_object_in_angle(this: Ptr, x: i32, y: i32, a1: i32, a2: i32, list: Ptr, o: Ptr) -> Ptr;
    #[link_name = "_ZN5level20foreground_intersectEllRlS0_"]
    fn lv_foreground_intersect(this: Ptr, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN5level16boundary_setbackEP11game_objectllRlS2_"]
    fn lv_boundary_setback(this: Ptr, o: Ptr, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN5level20all_boundary_setbackEP11game_objectllRlS2_"]
    fn lv_all_boundary_setback(this: Ptr, o: Ptr, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN5level4saveEPci"] fn lv_save(this: Ptr, fname: *mut u8, mode: i32);
    #[link_name = "_ZN5level7to_backEP11game_object"] fn lv_to_back(this: Ptr, o: Ptr);
    #[link_name = "_ZN5level8to_frontEP11game_object"] fn lv_to_front(this: Ptr, o: Ptr);
    #[link_name = "_ZN5level15push_charactersEP11game_objectii"] fn lv_push_characters(this: Ptr, o: Ptr, x: i32, y: i32) -> i32;
    #[link_name = "_ZN5level13platform_pushEP11game_objectii"] fn lv_platform_push(this: Ptr, o: Ptr, x: i32, y: i32) -> i32;
    #[link_name = "_ZN5level11hurt_radiusEllllP11game_objectS1_i"]
    fn lv_hurt_radius(this: Ptr, x: i32, y: i32, r: i32, m: i32, cur: Ptr, o: Ptr, mp: i32);
    #[link_name = "_ZN5level12remove_lightEP12light_source"] fn lv_remove_light(this: Ptr, l: Ptr);
    #[link_name = "_ZN4game13game_to_mouseEllP4viewRlS2_"]
    fn g_game_to_mouse(this: Ptr, x: i32, y: i32, v: Ptr, rx: *mut i32, ry: *mut i32);
    #[link_name = "_ZN4game13mouse_to_gameEllRlS0_P4view"]
    fn g_mouse_to_game(this: Ptr, x: i32, y: i32, rx: *mut i32, ry: *mut i32, v: Ptr);
    #[link_name = "_ZN4game18request_level_loadEPc"] fn g_request_level_load(this: Ptr, fname: *mut u8);
    #[link_name = "_ZN4game4drawEi"] fn g_draw(this: Ptr, scene_mode: i32);
    #[link_name = "_ZN4game9set_levelEP5level"] fn g_set_level(this: Ptr, l: Ptr);
    #[link_name = "_ZN4game9set_stateEi"] fn g_set_state(this: Ptr, s: i32);
    #[link_name = "_ZN4game9show_helpEPc"] fn g_show_help(this: Ptr, s: *mut u8);
    #[link_name = "_ZN4game10play_soundEiill"] fn g_play_sound(this: Ptr, id: i32, vol: i32, x: i32, y: i32);
    #[link_name = "_ZN4game11request_endEv"] fn g_request_end(this: Ptr);
    #[link_name = "_ZN8director11scroll_textEPc"] fn d_scroll_text(this: Ptr, s: *mut u8);
    #[link_name = "_ZN8director4waitEPv"] fn d_wait(this: Ptr, args: Ptr);
    #[link_name = "_ZN12dev_controll11add_paletteEPv"] fn dev_add_palette(this: Ptr, args: Ptr);
    #[link_name = "_ZN12dev_controll10do_commandEPcR5event"] fn dev_do_command(this: Ptr, s: *mut u8, ev: Ptr) -> i32;
    #[link_name = "_ZN12chat_console7put_allEPc"] fn chat_put_all(this: Ptr, s: *mut u8);
    #[link_name = "_ZN10cache_list3regEPcS0_ii"] fn cash_reg(this: Ptr, fname: *mut u8, name: *mut u8, kind: i32, flag: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"] fn cash_img(this: Ptr, id: i32) -> Ptr;
    #[link_name = "_ZN10cache_list3sfxEi"] fn cash_sfx(this: Ptr, id: i32) -> Ptr;
    #[link_name = "_ZN12sound_effect4playEiii"] fn sfx_play(this: Ptr, vol: i32, pitch: i32, pan: i32);
    #[link_name = "_ZN4songD1Ev"] fn song_dtor(this: Ptr);
    #[link_name = "_ZN4song4playEh"] fn song_play(this: Ptr, vol: u8);
    #[link_name = "_ZN4song4stopEl"] fn song_stop(this: Ptr, fadeout: i32);
    #[link_name = "_ZN4song7playingEv"] fn song_playing(this: Ptr) -> i32;
    #[link_name = "_ZN5image3barEssssh"] fn im_bar(this: Ptr, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image4lineEssssh"] fn im_line(this: Ptr, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image9rectangleEssssh"] fn im_rectangle(this: Ptr, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"] fn im_put_image(this: Ptr, dst: Ptr, x: i16, y: i16, c: i8);
    #[link_name = "_ZN5image4copyEv"] fn im_copy(this: Ptr) -> Ptr;
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"] fn font_put_string(this: Ptr, im: Ptr, x: i32, y: i32, s: *mut u8, color: i32);
    #[link_name = "_ZN7palette4copyEv"] fn pal_copy(this: Ptr) -> Ptr;
    #[link_name = "_ZN7palette4loadEv"] fn pal_load(this: Ptr);
    #[link_name = "_ZN7JCMouse9set_shapeEP5imageii"] fn mouse_set_shape(this: Ptr, im: Ptr, x: i32, y: i32);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"] fn tm_diff_time(this: Ptr, other: Ptr) -> f64;
    #[link_name = "_ZN14spec_directory4findEi"] fn sd_find(this: Ptr, kind: i32) -> Ptr;
}

// ---- trampolines (shim/common/tramp_clisp.cc): inline members and C++ new/delete ----
extern "C" {
    // game_object inline members (objects.hpp, extend.hpp)
    fn abuse_clisp_o_picture_height(o: Ptr) -> i32;

    // view fields and inline members (view.hpp)

    // light_source fields (light.hpp)

    // level inline members (level.hpp)

    // game / director / demo / event handler / cache / image / font / palette / net / chat (inline parts)
}

// ---- lisp.hpp macros ----
// C: #define CAR(x) ((cons_cell *)x)->car   /  CDR likewise
#[inline(always)]
unsafe fn CAR(x: Ptr) -> Ptr {
    (*(x as *mut cons_cell)).car
}

#[inline(always)]
unsafe fn CDR(x: Ptr) -> Ptr {
    (*(x as *mut cons_cell)).cdr
}

/// `item_type(c)` (lisp.hpp:127) on a plain variable: `(c) ? *(ltype*)c : L_CONS_CELL`.
/// clisp.c only applies it to variables, so the C++ double-evaluation quirk never fires here.
#[inline(always)]
unsafe fn item_type(c: Ptr) -> i32 {
    if c.is_null() {
        1 // L_CONS_CELL
    } else {
        *(c as *const i32)
    }
}

#[inline(always)]
unsafe fn so(p: Ptr) -> *mut simple_object {
    p as *mut simple_object
}

#[inline(always)]
unsafe fn cur() -> Ptr {
    current_object
}

// ---- clisp.c:74 ----
// view *lget_view(void *arg, char *msg)
// addresses of the C++ global objects (used as `this`)
#[inline(always)]
unsafe fn cash_ptr() -> Ptr {
    addr_of_mut!(CASH) as Ptr
}
#[inline(always)]
unsafe fn scene_director_ptr() -> Ptr {
    addr_of_mut!(SCENE_DIRECTOR) as Ptr
}
#[inline(always)]
unsafe fn demo_man_ptr() -> Ptr {
    addr_of_mut!(DEMO_MAN) as Ptr
}

#[export_name = "_Z9lget_viewPvPc"]
pub unsafe extern "C" fn lget_view(arg: Ptr, msg: *const u8) -> Ptr {
    let o = lpointer_value(arg);
    let c = abuse_clisp_o_controller(o);
    if c.is_null() {
        dprintf(b"%s : object does not have a view\n\0".as_ptr(), msg);
        lbreak(b"\0".as_ptr());
        exit(0);
    }
    c
}

/// `#define get_lprop_number` helper (clisp.c:2292)
#[export_name = "_Z16get_lprop_numberPvi"]
pub unsafe extern "C" fn get_lprop_number(symbol: Ptr, def: i32) -> i32 {
    let v = symbol_value(symbol);
    if !v.is_null() {
        let t = *(v as *const i32);
        match t {
            L_FIXED_POINT | L_NUMBER => lnumber_value(v),
            _ => def,
        }
    } else {
        def
    }
}

/// Helper: `add_c_function` table of the abuse globals in clisp.c, emitted in source order.
unsafe fn reg_c(name: &[u8], min: i16, max: i16, n: i16, boolean: bool) {
    if boolean {
        add_c_bool_fun(name.as_ptr(), min, max, n);
    } else {
        add_c_function(name.as_ptr(), min, max, n);
    }
}

// clisp.c:90 -- call by lisp_init, defines symbols and functions to interface with c
#[export_name = "_Z10clisp_initv"]
pub unsafe extern "C" fn clisp_init() {
    l_easy = make_find_symbol(b"easy\0".as_ptr());
    l_medium = make_find_symbol(b"medium\0".as_ptr());
    l_hard = make_find_symbol(b"hard\0".as_ptr());
    l_extreme = make_find_symbol(b"extreme\0".as_ptr());

    l_logo = make_find_symbol(b"logo\0".as_ptr());
    l_morph = make_find_symbol(b"morph\0".as_ptr());

    l_pushx = make_find_symbol(b"pushx\0".as_ptr());
    l_pushy = make_find_symbol(b"pushy\0".as_ptr());

    l_dist = make_find_symbol(b"dist\0".as_ptr());
    l_state_art = make_find_symbol(b"state_art\0".as_ptr());
    l_abilities = make_find_symbol(b"abilities\0".as_ptr());
    l_default_abilities = make_find_symbol(b"default_abilities\0".as_ptr());
    l_state_sfx = make_find_symbol(b"state_sfx\0".as_ptr());
    l_filename = make_find_symbol(b"filename\0".as_ptr());
    l_sfx_directory = make_find_symbol(b"sfx_directory\0".as_ptr());
    l_default_font = make_find_symbol(b"default_font\0".as_ptr());
    l_console_font = make_find_symbol(b"console_font\0".as_ptr());
    l_default_ai_function = make_find_symbol(b"default_ai\0".as_ptr());
    l_tile_files = make_find_symbol(b"tile_files\0".as_ptr());
    l_empty_cache = make_find_symbol(b"empty_cache\0".as_ptr());
    l_range = make_find_symbol(b"range\0".as_ptr());
    l_difficulty = make_find_symbol(b"difficulty\0".as_ptr());
    l_death_handler = make_find_symbol(b"death_handler\0".as_ptr());
    l_title_screen = make_find_symbol(b"title_screen\0".as_ptr());
    l_fields = make_find_symbol(b"fields\0".as_ptr());
    l_FIRE = make_find_symbol(b"FIRE\0".as_ptr());
    l_fire_object = make_find_symbol(b"fire_object\0".as_ptr());
    l_fire_object = make_find_symbol(b"fire_object\0".as_ptr());
    l_cop_dead_parts = make_find_symbol(b"cop_dead_parts\0".as_ptr());
    set_symbol_value(l_difficulty, l_hard);
    l_restart_player = make_find_symbol(b"restart_player\0".as_ptr());
    l_help_screens = make_find_symbol(b"help_screens\0".as_ptr());
    l_save_order = make_find_symbol(b"save_order\0".as_ptr());
    l_next_song = make_find_symbol(b"next_song\0".as_ptr());
    l_player_draw = make_find_symbol(b"player_draw\0".as_ptr());
    l_sneaky_draw = make_find_symbol(b"sneaky_draw\0".as_ptr());
    l_keep_backup = make_find_symbol(b"keep_backup\0".as_ptr());
    l_level_loaded = make_find_symbol(b"level_loaded\0".as_ptr());

    l_draw_fast = make_find_symbol(b"draw_fast\0".as_ptr());
    l_player_tints = make_find_symbol(b"player_tints\0".as_ptr());

    l_max_hp = make_find_symbol(b"max_hp\0".as_ptr());
    set_symbol_number(l_max_hp, 200);
    l_max_power = make_find_symbol(b"max_power\0".as_ptr());
    l_main_menu = make_find_symbol(b"main_menu\0".as_ptr());
    set_symbol_number(l_max_power, 999);

    set_symbol_number(make_find_symbol(b"run_state\0".as_ptr()), RUN_STATE);
    set_symbol_number(make_find_symbol(b"pause_state\0".as_ptr()), PAUSE_STATE);
    set_symbol_number(make_find_symbol(b"menu_state\0".as_ptr()), MENU_STATE);
    set_symbol_number(make_find_symbol(b"scene_state\0".as_ptr()), SCENE_STATE);

    l_statbar_ammo_x = make_find_symbol(b"statbar_ammo_x\0".as_ptr());
    l_statbar_ammo_y = make_find_symbol(b"statbar_ammo_y\0".as_ptr());
    l_statbar_ammo_w = make_find_symbol(b"statbar_ammo_w\0".as_ptr());
    l_statbar_ammo_h = make_find_symbol(b"statbar_ammo_h\0".as_ptr());
    l_statbar_ammo_bg_color = make_find_symbol(b"statbar_ammo_bg_color\0".as_ptr());

    l_statbar_health_x = make_find_symbol(b"statbar_health_x\0".as_ptr());
    l_statbar_health_y = make_find_symbol(b"statbar_health_y\0".as_ptr());
    l_statbar_health_w = make_find_symbol(b"statbar_health_w\0".as_ptr());
    l_statbar_health_h = make_find_symbol(b"statbar_health_h\0".as_ptr());
    l_statbar_health_bg_color = make_find_symbol(b"statbar_health_bg_color\0".as_ptr());

    l_statbar_logo_x = make_find_symbol(b"statbar_logo_x\0".as_ptr());
    l_statbar_logo_y = make_find_symbol(b"statbar_logo_y\0".as_ptr());
    l_object = make_find_symbol(b"object\0".as_ptr());
    l_tile = make_find_symbol(b"tile\0".as_ptr());
    l_cdc_logo = make_find_symbol(b"logo\0".as_ptr());

    l_switch_to_powerful = make_find_symbol(b"switch_to_powerful\0".as_ptr());
    l_mouse_can_switch = make_find_symbol(b"mouse_can_switch\0".as_ptr());
    l_ask_save_slot = make_find_symbol(b"ask_save_slot\0".as_ptr());

    l_level_load_start = make_find_symbol(b"level_load_start\0".as_ptr());
    l_level_load_end = make_find_symbol(b"level_load_end\0".as_ptr());
    l_get_local_input = make_find_symbol(b"get_local_input\0".as_ptr());
    l_chat_input = make_find_symbol(b"chat_input\0".as_ptr());
    l_player_text_color = make_find_symbol(b"player_text_color\0".as_ptr());

    // clisp.c:176-182: the three name tables (state_names/ability_names/cflag_names)
    let mut i: i32 = 0;
    while i < MAX_STATE {
        set_symbol_number(make_find_symbol(state_names[i as usize]), i);
        i += 1;
    }
    i = 0;
    while i < TOTAL_ABILITIES {
        set_symbol_number(make_find_symbol(ability_names[i as usize]), i);
        i += 1;
    }
    i = 0;
    while i < TOTAL_CFLAGS {
        set_symbol_number(make_find_symbol(cflag_names[i as usize]), i);
        i += 1;
    }

    l_song_list = make_find_symbol(b"song_list\0".as_ptr());
    l_post_render = make_find_symbol(b"post_render\0".as_ptr());

    // clisp.c:187-296 -- add_c_function / add_c_bool_fun, (name, min, max, number)
    reg_c(b"distx\0", 0, 0, 1, false);
    reg_c(b"disty\0", 0, 0, 2, false);
    reg_c(b"key_pressed\0", 1, 1, 3, true);
    reg_c(b"local_key_pressed\0", 1, 1, 4, true);

    reg_c(b"bg_state\0", 0, 0, 5, false);
    reg_c(b"aitype\0", 0, 0, 6, false);
    reg_c(b"aistate\0", 0, 0, 7, false);
    reg_c(b"set_aistate\0", 1, 1, 8, false);
    reg_c(b"random\0", 1, 1, 9, false);
    reg_c(b"state_time\0", 0, 0, 10, false);
    reg_c(b"state\0", 0, 0, 11, false);
    reg_c(b"toward\0", 0, 0, 12, false);
    reg_c(b"move\0", 3, 3, 13, false);
    reg_c(b"facing\0", 0, 0, 14, false);
    reg_c(b"otype\0", 0, 0, 15, false);
    reg_c(b"next_picture\0", 0, 0, 16, true);
    reg_c(b"set_fade_dir\0", 1, 1, 17, true);
    reg_c(b"mover\0", 3, 3, 18, false);
    reg_c(b"set_fade_count\0", 1, 1, 19, true);
    reg_c(b"fade_count\0", 0, 0, 20, false);
    reg_c(b"fade_dir\0", 0, 0, 21, false);
    reg_c(b"touching_bg\0", 0, 0, 22, true);
    reg_c(b"add_power\0", 1, 1, 23, false);
    reg_c(b"add_hp\0", 1, 1, 24, false);

    reg_c(b"draw\0", 0, 0, 27, true);
    reg_c(b"edit_mode\0", 0, 0, 28, true);
    reg_c(b"draw_above\0", 0, 0, 29, true);
    reg_c(b"x\0", 0, 0, 30, false);
    reg_c(b"y\0", 0, 0, 31, false);
    reg_c(b"set_x\0", 1, 1, 32, true);
    reg_c(b"set_y\0", 1, 1, 33, true);
    reg_c(b"push_characters\0", 2, 2, 34, true);

    reg_c(b"set_state\0", 1, 1, 37, true);
    reg_c(b"bg_x\0", 0, 0, 38, false);
    reg_c(b"bg_y\0", 0, 0, 39, false);
    reg_c(b"set_aitype\0", 1, 1, 40, true);

    reg_c(b"xvel\0", 0, 0, 42, false);
    reg_c(b"yvel\0", 0, 0, 43, false);
    reg_c(b"set_xvel\0", 1, 1, 44, true);
    reg_c(b"set_yvel\0", 1, 1, 45, true);
    reg_c(b"away\0", 0, 0, 46, false);
    reg_c(b"blocked_left\0", 1, 1, 47, true);
    reg_c(b"blocked_right\0", 1, 1, 48, true);

    reg_c(b"add_palette\0", 1, -1, 50, false);
    reg_c(b"screen_shot\0", 1, 1, 51, true);

    reg_c(b"set_zoom\0", 1, 1, 52, true);
    reg_c(b"show_help\0", 1, 1, 55, false);
    reg_c(b"direction\0", 0, 0, 56, false);
    reg_c(b"set_direction\0", 1, 1, 57, false);

    reg_c(b"freeze_player\0", 1, 1, 58, true);

    reg_c(b"menu\0", 1, -1, 59, false);
    reg_c(b"do_command\0", 1, 1, 60, true);
    reg_c(b"set_game_state\0", 1, 1, 61, true);

    // scene control functions, game must first be set to scene mode.
    reg_c(b"scene:set_text_region\0", 4, 4, 62, true);
    reg_c(b"scene:set_frame_speed\0", 1, 1, 63, true);
    reg_c(b"scene:set_scroll_speed\0", 1, 1, 64, true);
    reg_c(b"scene:set_pan_speed\0", 1, 1, 65, true);
    reg_c(b"scene:scroll_text\0", 1, 1, 66, true);
    reg_c(b"scene:pan\0", 3, 3, 67, true);
    reg_c(b"scene:wait\0", 1, 1, 68, true);

    reg_c(b"level:new\0", 3, 3, 74, true);

    reg_c(b"do_damage\0", 2, 4, 75, true);
    reg_c(b"hp\0", 0, 0, 76, false);
    reg_c(b"set_shift_down\0", 2, 2, 77, true);
    reg_c(b"set_shift_right\0", 2, 2, 78, true);
    reg_c(b"set_gravity\0", 1, 1, 79, true);
    reg_c(b"tick\0", 0, 0, 80, false);

    reg_c(b"set_xacel\0", 1, 1, 81, true);
    reg_c(b"set_yacel\0", 1, 1, 82, true);
    reg_c(b"set_local_players\0", 1, 1, 84, true);
    reg_c(b"local_players\0", 0, 0, 85, false);

    reg_c(b"set_light_detail\0", 1, 1, 86, true);
    reg_c(b"light_detail\0", 0, 0, 87, false);
    reg_c(b"set_morph_detail\0", 1, 1, 88, true);
    reg_c(b"morph_detail\0", 0, 0, 89, false);
    reg_c(b"morph_into\0", 3, 3, 90, true);
    reg_c(b"link_object\0", 1, 1, 91, true);

    reg_c(b"draw_line\0", 5, 5, 92, true);
    reg_c(b"dark_color\0", 0, 0, 93, false);
    reg_c(b"medium_color\0", 0, 0, 94, false);
    reg_c(b"bright_color\0", 0, 0, 95, false);

    reg_c(b"remove_object\0", 1, 1, 99, true);
    reg_c(b"link_light\0", 1, 1, 100, true);
    reg_c(b"remove_light\0", 1, 1, 101, true);
    reg_c(b"total_objects\0", 0, 0, 102, false);
    reg_c(b"total_lights\0", 0, 0, 103, false);

    reg_c(b"set_light_r1\0", 2, 2, 104, true);
    reg_c(b"set_light_r2\0", 2, 2, 105, true);
    reg_c(b"set_light_x\0", 2, 2, 106, true);
    reg_c(b"set_light_y\0", 2, 2, 107, true);
    reg_c(b"set_light_xshift\0", 2, 2, 108, true);
    reg_c(b"set_light_yshift\0", 2, 2, 109, true);

    reg_c(b"light_r1\0", 1, 1, 110, false);
    reg_c(b"light_r2\0", 1, 1, 111, false);
    reg_c(b"light_x\0", 1, 1, 112, false);
    reg_c(b"light_y\0", 1, 1, 113, false);
    reg_c(b"light_xshift\0", 1, 1, 114, false);
    reg_c(b"light_yshift\0", 1, 1, 115, false);

    reg_c(b"xacel\0", 0, 0, 116, false);
    reg_c(b"yacel\0", 0, 0, 117, false);
    reg_c(b"delete_light\0", 1, 1, 118, true);

    reg_c(b"set_fx\0", 1, 1, 119, true);
    reg_c(b"set_fy\0", 1, 1, 120, true);
    reg_c(b"set_fxvel\0", 1, 1, 121, true);
    reg_c(b"set_fyvel\0", 1, 1, 122, true);
    reg_c(b"set_fxacel\0", 1, 1, 123, true);
    reg_c(b"set_fyacel\0", 1, 1, 124, true);
    reg_c(b"picture_width\0", 0, 0, 125, false);
    reg_c(b"picture_height\0", 0, 0, 126, false);
    reg_c(b"trap\0", 0, 0, 127, true);
    reg_c(b"platform_push\0", 2, 2, 128, true);

    reg_c(b"def_sound\0", 1, 2, 133, false);
    reg_c(b"play_sound\0", 1, 4, 134, true);

    reg_c(b"def_particle\0", 2, 2, 137, false);
    reg_c(b"add_panim\0", 4, 4, 138, false);

    reg_c(b"weapon_to_type\0", 1, 1, 142, false);
    reg_c(b"hurt_radius\0", 6, 6, 143, true);

    reg_c(b"add_ammo\0", 2, 2, 144, true);
    reg_c(b"ammo_total\0", 1, 1, 145, false);
    reg_c(b"current_weapon\0", 0, 0, 146, false);
    reg_c(b"current_weapon_type\0", 0, 0, 147, false);

    reg_c(b"blocked_up\0", 1, 1, 148, true);
    reg_c(b"blocked_down\0", 1, 1, 149, true);
    reg_c(b"give_weapon\0", 1, 1, 150, true);
    reg_c(b"get_ability\0", 1, 1, 151, false);
    reg_c(b"reset_player\0", 0, 0, 152, true);
    reg_c(b"site_angle\0", 1, 1, 153, false);
    reg_c(b"set_course\0", 2, 2, 154, true);
    reg_c(b"set_frame_angle\0", 3, 3, 155, true);
    reg_c(b"jump_state\0", 1, 1, 156, true);

    reg_c(b"morphing\0", 0, 0, 168, true);
    reg_c(b"damage_fun\0", 6, 6, 169, true);
    reg_c(b"gravity\0", 0, 0, 170, true);
    reg_c(b"make_view_solid\0", 1, 1, 171, true);
    reg_c(b"find_rgb\0", 3, 3, 172, false);

    reg_c(b"player_x_suggest\0", 0, 0, 173, false);
    reg_c(b"player_y_suggest\0", 0, 0, 174, false);
    reg_c(b"player_b1_suggest\0", 0, 0, 175, false);
    reg_c(b"player_b2_suggest\0", 0, 0, 176, false);
    reg_c(b"player_b3_suggest\0", 0, 0, 177, false);

    reg_c(b"set_bg_scroll\0", 4, 4, 178, true);
    reg_c(b"set_ambient_light\0", 2, 2, 179, true);
    reg_c(b"ambient_light\0", 1, 1, 180, false);
    reg_c(b"has_object\0", 1, 1, 181, true);
    reg_c(b"set_otype\0", 1, 1, 182, true);

    reg_c(b"current_frame\0", 0, 0, 184, false);
    reg_c(b"fx\0", 0, 0, 185, false);
    reg_c(b"fy\0", 0, 0, 186, false);
    reg_c(b"fxvel\0", 0, 0, 187, false);
    reg_c(b"fyvel\0", 0, 0, 188, false);
    reg_c(b"fxacel\0", 0, 0, 189, false);
    reg_c(b"fyacel\0", 0, 0, 190, false);
    reg_c(b"set_stat_bar\0", 2, 2, 191, true);
    reg_c(b"set_fg_tile\0", 3, 3, 192, true);
    reg_c(b"fg_tile\0", 2, 2, 193, false);
    reg_c(b"set_bg_tile\0", 3, 3, 194, true);
    reg_c(b"bg_tile\0", 2, 2, 195, false);
    reg_c(b"load_tiles\0", 1, -1, 196, true);
    reg_c(b"load_palette\0", 1, 1, 197, true);
    reg_c(b"load_color_filter\0", 1, 1, 198, true);
    reg_c(b"create_players\0", 1, 1, 199, true);
    reg_c(b"try_move\0", 2, 3, 200, true);
    reg_c(b"sequence_length\0", 1, 1, 201, false);
    reg_c(b"can_see\0", 5, 5, 202, true);
    reg_c(b"load_big_font\0", 2, 2, 203, false);
    reg_c(b"load_small_font\0", 2, 2, 204, false);
    reg_c(b"load_console_font\0", 2, 2, 205, false);
    reg_c(b"set_current_frame\0", 1, 1, 206, false);

    reg_c(b"draw_transparent\0", 2, 2, 208, true);
    reg_c(b"draw_tint\0", 1, 1, 209, true);
    reg_c(b"draw_predator\0", 0, 0, 210, true);

    reg_c(b"shift_down\0", 1, 1, 211, false);
    reg_c(b"shift_right\0", 1, 1, 212, false);
    reg_c(b"set_no_scroll_range\0", 5, 5, 213, true);

    reg_c(b"def_image\0", 2, 2, 215, false);
    reg_c(b"put_image\0", 3, 3, 216, true);
    reg_c(b"view_x1\0", 0, 0, 217, false);
    reg_c(b"view_y1\0", 0, 0, 218, false);
    reg_c(b"view_x2\0", 0, 0, 219, false);
    reg_c(b"view_y2\0", 0, 0, 220, false);
    reg_c(b"view_push_down\0", 1, 1, 221, false);
    reg_c(b"local_player\0", 0, 0, 222, true);
    reg_c(b"save_game\0", 1, 1, 223, true);
    reg_c(b"set_hp\0", 1, 1, 224, true);
    reg_c(b"request_level_load\0", 1, 1, 225, true);
    reg_c(b"set_first_level\0", 1, 1, 226, true);
    reg_c(b"def_tint\0", 1, 1, 227, false);
    reg_c(b"tint_palette\0", 3, 3, 228, false);
    reg_c(b"player_number\0", 0, 0, 229, false);
    reg_c(b"set_current_weapon\0", 1, 1, 230, true);
    reg_c(b"has_weapon\0", 1, 1, 231, true);
    reg_c(b"ambient_ramp\0", 1, 1, 232, true);
    reg_c(b"total_players\0", 0, 0, 233, false);
    reg_c(b"scatter_line\0", 6, 6, 234, true);
    reg_c(b"game_tick\0", 0, 0, 235, false);
    reg_c(b"isa_player\0", 0, 0, 236, true);
    reg_c(b"shift_rand_table\0", 1, 1, 237, true);
    reg_c(b"total_frames\0", 0, 0, 238, false);
    reg_c(b"raise\0", 0, 0, 239, false);
    reg_c(b"lower\0", 0, 0, 240, false);

    reg_c(b"player_pointer_x\0", 0, 0, 241, false);
    reg_c(b"player_pointer_y\0", 0, 0, 242, false);
    reg_c(b"frame_panic\0", 0, 0, 243, true);
    reg_c(b"ascatter_line\0", 7, 7, 244, true);
    reg_c(b"rand_on\0", 0, 0, 245, false);
    reg_c(b"set_rand_on\0", 1, 1, 246, false);
    reg_c(b"bar\0", 5, 5, 247, false);
    reg_c(b"argc\0", 0, 0, 248, false);
    reg_c(b"play_song\0", 1, 1, 249, true);
    reg_c(b"stop_song\0", 0, 0, 250, true);
    reg_c(b"targetable\0", 0, 0, 251, true);
    reg_c(b"set_targetable\0", 1, 1, 252, true);
    reg_c(b"show_stats\0", 0, 0, 253, true);

    reg_c(b"kills\0", 0, 0, 254, false);
    reg_c(b"tkills\0", 0, 0, 255, false);
    reg_c(b"secrets\0", 0, 0, 256, false);
    reg_c(b"tsecrets\0", 0, 0, 257, false);

    reg_c(b"set_kills\0", 1, 1, 258, true);
    reg_c(b"set_tkills\0", 1, 1, 259, true);
    reg_c(b"set_secrets\0", 1, 1, 260, true);
    reg_c(b"set_tsecrets\0", 1, 1, 261, true);
    reg_c(b"request_end_game\0", 0, 0, 262, true);
    reg_c(b"get_save_slot\0", 0, 0, 263, false);
    reg_c(b"mem_report\0", 0, 0, 264, true);
    reg_c(b"major_version\0", 0, 0, 265, false);
    reg_c(b"minor_version\0", 0, 0, 266, false);
    reg_c(b"draw_double_tint\0", 2, 2, 267, true);
    reg_c(b"image_width\0", 1, 1, 268, false);
    reg_c(b"image_height\0", 1, 1, 269, false);
    reg_c(b"foreground_width\0", 0, 0, 270, false);
    reg_c(b"foreground_height\0", 0, 0, 271, false);
    reg_c(b"background_width\0", 0, 0, 272, false);
    reg_c(b"background_height\0", 0, 0, 273, false);
    reg_c(b"get_key_code\0", 1, 1, 274, false);
    reg_c(b"set_cursor_shape\0", 3, 3, 275, true);
    reg_c(b"start_server\0", 0, 0, 276, true);
    reg_c(b"put_string\0", 4, 5, 277, true);
    reg_c(b"font_width\0", 1, 1, 278, false);
    reg_c(b"font_height\0", 1, 1, 279, false);
    reg_c(b"chat_print\0", 1, 1, 280, true);
    reg_c(b"set_player_name\0", 1, 1, 281, true);
    reg_c(b"draw_bar\0", 5, 5, 282, true);
    reg_c(b"draw_rect\0", 5, 5, 283, true);
    reg_c(b"get_option\0", 1, 1, 284, true);
    reg_c(b"dir_exsist\0", 1, 1, 285, true);
    reg_c(b"chdir\0", 1, 1, 286, true);
    reg_c(b"nice_copy\0", 3, 3, 287, true);
    reg_c(b"set_delay_on\0", 1, 1, 288, true);
    reg_c(b"set_login\0", 1, 1, 289, true);
    reg_c(b"enable_chatting\0", 0, 0, 290, true);
    reg_c(b"demo_break_enable\0", 0, 0, 291, true);
    reg_c(b"am_a_client\0", 0, 0, 292, true);
    reg_c(b"time_for_next_level\0", 0, 0, 293, true);
    reg_c(b"reset_kills\0", 0, 0, 294, true);
    reg_c(b"set_game_name\0", 1, 1, 295, true);
    reg_c(b"set_net_min_players\0", 1, 1, 296, true);

    // clisp.c:483-554 -- add_lisp_function (name, min, max, number); the registered-only pair
    // at 33/35 follows `registered` (clisp.c:519)
    add_lisp_function(b"go_state\0".as_ptr(), 1, 1, 0);
    add_lisp_function(b"with_object\0".as_ptr(), 2, -1, 1);
    add_lisp_function(b"bmove\0".as_ptr(), 0, 1, 2);
    add_lisp_function(b"me\0".as_ptr(), 0, 0, 3);
    add_lisp_function(b"bg\0".as_ptr(), 0, 0, 4);
    add_lisp_function(b"find_closest\0".as_ptr(), 1, 1, 5);
    add_lisp_function(b"find_xclosest\0".as_ptr(), 1, 1, 6);
    add_lisp_function(b"find_xrange\0".as_ptr(), 2, 2, 7);
    add_lisp_function(b"add_object\0".as_ptr(), 3, 4, 8);
    add_lisp_function(b"first_focus\0".as_ptr(), 0, 0, 9);
    add_lisp_function(b"next_focus\0".as_ptr(), 1, 1, 10);
    add_lisp_function(b"get_object\0".as_ptr(), 1, 1, 11);
    add_lisp_function(b"get_light\0".as_ptr(), 1, 1, 12);
    add_lisp_function(b"with_objects\0".as_ptr(), 1, 1, 13);
    add_lisp_function(b"add_light\0".as_ptr(), 7, 7, 14);
    add_lisp_function(b"find_enemy\0".as_ptr(), 1, 1, 15);
    add_lisp_function(b"user_fun\0".as_ptr(), 0, -1, 16);
    add_lisp_function(b"time\0".as_ptr(), 2, 2, 17);
    add_lisp_function(b"name\0".as_ptr(), 0, 0, 18);
    add_lisp_function(b"float_tick\0".as_ptr(), 0, 0, 19);
    add_lisp_function(b"find_object_in_area\0".as_ptr(), 5, 5, 20);
    add_lisp_function(b"find_object_in_angle\0".as_ptr(), 3, 3, 21);
    add_lisp_function(b"add_object_after\0".as_ptr(), 3, 4, 22);
    add_lisp_function(b"def_char\0".as_ptr(), 2, -1, 23);
    add_lisp_function(b"see_dist\0".as_ptr(), 4, 4, 24);
    add_lisp_function(b"platform\0".as_ptr(), 0, 0, 25);
    add_lisp_function(b"level_name\0".as_ptr(), 0, 0, 26);
    add_lisp_function(b"ant_ai\0".as_ptr(), 0, 0, 27);
    add_lisp_function(b"sensor_ai\0".as_ptr(), 0, 0, 28);
    add_lisp_function(b"dev_draw\0".as_ptr(), 0, 0, 29);
    add_lisp_function(b"top_ai\0".as_ptr(), 0, 0, 30);
    add_lisp_function(b"laser_ufun\0".as_ptr(), 2, 2, 31);
    add_lisp_function(b"top_ufun\0".as_ptr(), 2, 2, 32);

    add_lisp_function(b"player_rocket_ufun\0".as_ptr(), 2, 2, 34);

    if registered != 0 {
        add_lisp_function(b"plaser_ufun\0".as_ptr(), 2, 2, 33);
        add_lisp_function(b"lsaber_ufun\0".as_ptr(), 2, 2, 35);
    }

    add_lisp_function(b"cop_mover\0".as_ptr(), 3, 3, 36);
    add_lisp_function(b"latter_ai\0".as_ptr(), 0, 0, 37);
    add_lisp_function(b"with_obj0\0".as_ptr(), -1, -1, 38);
    add_lisp_function(b"activated\0".as_ptr(), 0, 0, 39);
    add_lisp_function(b"top_draw\0".as_ptr(), 0, 0, 40);
    add_lisp_function(b"bottom_draw\0".as_ptr(), 0, 0, 41);
    add_lisp_function(b"mover_ai\0".as_ptr(), 0, 0, 42);
    add_lisp_function(b"sgun_ai\0".as_ptr(), 0, 0, 43);
    add_lisp_function(b"last_savegame_name\0".as_ptr(), 0, 0, 44);
    add_lisp_function(b"next_savegame_name\0".as_ptr(), 0, 0, 45);
    add_lisp_function(b"argv\0".as_ptr(), 1, 1, 46);
    add_lisp_function(b"joy_stat\0".as_ptr(), 0, 0, 47);
    add_lisp_function(b"mouse_stat\0".as_ptr(), 0, 0, 48);
    add_lisp_function(b"mouse_to_game\0".as_ptr(), 2, 2, 49);
    add_lisp_function(b"game_to_mouse\0".as_ptr(), 2, 2, 50);
    add_lisp_function(b"get_main_font\0".as_ptr(), 0, 0, 51);
    add_lisp_function(b"player_name\0".as_ptr(), 0, 0, 52);
    add_lisp_function(b"nice_input\0".as_ptr(), 3, 3, 53);
    add_lisp_function(b"get_cwd\0".as_ptr(), 0, 0, 54);
    add_lisp_function(b"system\0".as_ptr(), 1, 1, 55);
    add_lisp_function(b"convert_slashes\0".as_ptr(), 2, 2, 56);
    add_lisp_function(b"show_yes_no\0".as_ptr(), 4, 4, 57);
    add_lisp_function(b"get_directory\0".as_ptr(), 1, 1, 58);
    add_lisp_function(b"nice_menu\0".as_ptr(), 3, 3, 59);
    add_lisp_function(b"respawn_ai\0".as_ptr(), 0, 0, 60);

    add_lisp_function(b"score_draw\0".as_ptr(), 0, 0, 61);
    add_lisp_function(b"show_kills\0".as_ptr(), 0, 0, 62);
    add_lisp_function(b"mkptr\0".as_ptr(), 1, 1, 63);
    add_lisp_function(b"seq\0".as_ptr(), 3, 3, 64);
}

// clisp.c:560 -- args for l_caller have not been evaluated yet!
#[export_name = "_Z8l_callerlPv"]
pub unsafe extern "C" fn l_caller(number: i32, mut args: Ptr) -> Ptr {
    let _r1 = PRef::new(&raw mut args);
    match number {
        0 => {
            // clisp.c:566-577: current_object->set_aistate(lnumber_value(eval(CAR(args))))
            let v = lnumber_value(eval(CAR(args)));
            abuse_clisp_o_set_aistate(cur(), v);
            abuse_clisp_o_aistate_time_set(cur(), 0);
            let ct = *figures.offset((*so(cur())).otype as isize);
            let ai = abuse_clisp_o_get_fun(ct, OFUN_AI);
            if ai.is_null() {
                lbreak(b"hrump... call to go_state, and no ai function defined?\nAre you calling from move function (not mover)?\n\0".as_ptr());
                exit(0);
            }
            eval_function(ai, null_mut())
        }
        1 => {
            // clisp.c:578-585
            let old_cur = cur();
            current_object = lpointer_value(eval(CAR(args)));
            let ret = eval_block(CDR(args));
            current_object = old_cur;
            ret
        }
        2 => {
            // clisp.c:588-600
            let mut whit: i32 = 0;
            let o: Ptr;
            if !args.is_null() {
                o = lpointer_value(eval(CAR(args)));
            } else {
                o = cur();
            }
            let hit = o_bmove(cur(), &raw mut whit, o);
            if !hit.is_null() {
                new_lisp_pointer(hit)
            } else if whit != 0 {
                null_mut()
            } else {
                true_symbol
            }
        }
        3 => new_lisp_pointer(cur()),
        4 => {
            // clisp.c:604-606
            // clisp.c:604-606: if (player_list->next) ... else ... player_list->focus
            if !(*abuse_clisp_v_next(player_list)).is_null() {
                new_lisp_pointer(lv_attacker(current_level, cur()))
            } else {
                new_lisp_pointer(*abuse_clisp_v_focus(player_list))
            }
        }
        5 => {
            // clisp.c:607 -- g++ -m32 evaluates the call arguments right to left: eval(CAR(args)) runs
            // before current_object->x/y are read (review/clisp, hl_selftest_review_clisp.c)
            let n = lnumber_value(eval(CAR(args)));
            let x = (*so(cur())).x;
            let y = (*so(cur())).y;
            new_lisp_pointer(lv_find_closest(current_level, x, y, n, cur()))
        }
        6 => {
            // clisp.c:611 -- same right-to-left argument order as case 5
            let n = lnumber_value(eval(CAR(args)));
            let x = (*so(cur())).x;
            let y = (*so(cur())).y;
            new_lisp_pointer(lv_find_xclosest(current_level, x, y, n, cur()))
        }
        7 => {
            // clisp.c:616-625
            let n1 = lnumber_value(eval(CAR(args)));
            let n2 = lnumber_value(eval(CAR(CDR(args))));
            let x = (*so(cur())).x;
            let y = (*so(cur())).y;
            new_lisp_pointer(lv_find_xrange(current_level, x, y, n1, n2))
        }
        8 => {
            // clisp.c:626-639
            let typ = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let x = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let o: Ptr;
            if !args.is_null() {
                let a = lnumber_value(eval(CAR(args)));
                o = create(typ, x, y, 0, a);
            } else {
                o = create(typ, x, y, 0, 0);
            }
            if !current_level.is_null() {
                lv_add_object(current_level, o);
            }
            new_lisp_pointer(o)
        }
        22 => {
            // clisp.c:640-653
            let typ = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let x = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let o: Ptr;
            if !args.is_null() {
                let a = lnumber_value(eval(CAR(args)));
                o = create(typ, x, y, 0, a);
            } else {
                o = create(typ, x, y, 0, 0);
            }
            if !current_level.is_null() {
                lv_add_object_after(current_level, o, cur());
            }
            new_lisp_pointer(o)
        }
        9 => new_lisp_pointer(*abuse_clisp_v_focus(abuse_clisp_g_first_view(the_game))), // clisp.c:655
        10 => {
            // clisp.c:656-662
            let v = *abuse_clisp_v_next(abuse_clisp_o_controller(lpointer_value(eval(CAR(args)))));
            if !v.is_null() {
                new_lisp_pointer(*abuse_clisp_v_focus(v))
            } else {
                null_mut()
            }
        }
        11 => {
            let o = cur(); // clisp.o reads current_object before calling eval
            let n = lnumber_value(eval(CAR(args)));
            new_lisp_pointer(abuse_clisp_o_get_object(o, n))
        }
        12 => {
            let o = cur(); // clisp.o reads current_object before calling eval
            let n = lnumber_value(eval(CAR(args)));
            new_lisp_pointer(abuse_clisp_o_get_light(o, n))
        }
        13 => {
            // clisp.c:673-684
            let old_cur = cur();
            let mut ret: Ptr = null_mut();
            let mut i: i32 = 0;
            while i < abuse_clisp_o_total_objects(old_cur) {
                current_object = abuse_clisp_o_get_object(old_cur, i);
                ret = eval(CAR(args));
                i += 1;
            }
            current_object = old_cur;
            ret
        }
        14 => {
            // clisp.c:685-695
            let t = lnumber_value(eval(CAR(args)));
            args = lcdr(args);
            let x = lnumber_value(eval(CAR(args)));
            args = lcdr(args);
            let y = lnumber_value(eval(CAR(args)));
            args = lcdr(args);
            let r1 = lnumber_value(eval(CAR(args)));
            args = lcdr(args);
            let r2 = lnumber_value(eval(CAR(args)));
            args = lcdr(args);
            let xs = lnumber_value(eval(CAR(args)));
            args = lcdr(args);
            let ys = lnumber_value(eval(CAR(args)));
            new_lisp_pointer(add_light_source(t as i8, x, y, r1, r2, xs, ys))
        }
        15 => null_mut(), // clisp.c:696-699: empty body
        16 => {
            // clisp.c:700-705
            let f = *figures.offset((*so(cur())).otype as isize);
            let f = abuse_clisp_o_get_fun(f, OFUN_USER_FUN);
            if f.is_null() {
                return null_mut();
            }
            eval_function(f, args)
        }
        17 => {
            // clisp.c:706-718
            let trials = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let start = abuse_clisp_new_time_marker();
            let mut x: i32 = 0;
            while x < trials {
                clear_tmp();
                eval(CAR(args));
                x += 1;
            }
            let end = abuse_clisp_new_time_marker();
            let d = tm_diff_time(end, start);
            // QUIRK-free: (long)(diff*(1<<16)) computed in double, truncated to long (C: double->long)
            let fixed = (d * (1u32 << 16) as f64) as i32;
            abuse_clisp_delete_time_marker(end);
            abuse_clisp_delete_time_marker(start);
            new_lisp_fixed_point(fixed)
        }
        18 => new_lisp_string(*object_names.offset((*so(cur())).otype as isize)),
        19 => o_float_tick(cur()),
        20 => {
            // clisp.c:723-736
            let x1 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y1 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let x2 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y2 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let list = eval(CAR(args));
            let find = lv_find_object_in_area(current_level, (*so(cur())).x, (*so(cur())).y, x1, y1, x2, y2, list, cur());
            if !find.is_null() {
                new_lisp_pointer(find)
            } else {
                null_mut()
            }
        }
        21 => {
            // clisp.c:738-750
            let a1 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let a2 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let mut list = eval(CAR(args));
            let _r1b = PRef::new(&raw mut list); // p_ref r1(list)
            let find = lv_find_object_in_angle(current_level, (*so(cur())).x, (*so(cur())).y, a1, a2, list, cur());
            if !find.is_null() {
                new_lisp_pointer(find)
            } else {
                null_mut()
            }
        }
        23 => {
            // def_character, clisp.c:751-782
            let sym = lcar(args);
            if item_type(sym) != L_SYMBOL {
                lbreak(b"expecting first arg to def-character to be a symbol!\n\0".as_ptr());
                exit(0);
            }
            let sp = current_space;
            current_space = PERM_SPACE;
            set_symbol_number(sym, total_objects); // set the symbol value to the object number
            current_space = sp;
            if total_objects == 0 {
                object_names = jmalloc(4 * (total_objects + 1), b"object name list\0".as_ptr()) as *mut *mut u8;
                figures = jmalloc(4 * (total_objects + 1), b"character types\0".as_ptr()) as *mut Ptr;
            } else {
                object_names = jrealloc(object_names as Ptr, 4 * (total_objects + 1), b"object name list\0".as_ptr()) as *mut *mut u8;
                figures = jrealloc(figures as Ptr, 4 * (total_objects + 1), b"character types\0".as_ptr()) as *mut Ptr;
            }
            let nm = lstring_value(symbol_name(sym));
            let dst = jmalloc(strlen(nm) as i32 + 1, b"object name\0".as_ptr()) as *mut u8;
            *object_names.offset(total_objects as isize) = strcpy(dst, lstring_value(symbol_name(sym)));
            *figures.offset(total_objects as isize) = abuse_clisp_new_character_type(CDR(args), sym);
            total_objects += 1;
            new_lisp_number(total_objects - 1)
        }
        24 => {
            // clisp.c:783-794
            let x1 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y1 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let x2 = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let mut y2 = lnumber_value(eval(CAR(args)));
            let mut x2m = x2;
            lv_foreground_intersect(current_level, x1, y1, &raw mut x2m, &raw mut y2);
            // clisp.c:790 -- no p_ref guard for ret in this case
            let mut ret: Ptr = null_mut();
            push_onto_list(new_lisp_number(y2), &raw mut ret);
            push_onto_list(new_lisp_number(x2m), &raw mut ret);
            ret
        }
        25 => {
            // clisp.c:795-808 (__linux__ branch only)
            make_find_symbol(b"LINUX\0".as_ptr())
        }
        26 => new_lisp_string(abuse_clisp_lv_name(current_level)),
        27 => ant_ai(),
        28 => sensor_ai(),
        29 => {
            if dev & EDIT_MODE != 0 {
                o_drawer(cur());
            }
            null_mut()
        }
        30 => top_ai(),
        31 => laser_ufun(args),
        32 => top_ufun(args),
        33 => plaser_ufun(args),
        34 => player_rocket_ufun(args),
        35 => lsaber_ufun(args),
        36 => {
            // clisp.c:822-830
            let xm = lnumber_value(CAR(args));
            args = CDR(args);
            let ym = lnumber_value(CAR(args));
            args = CDR(args);
            let but = lnumber_value(CAR(args));
            cop_mover(xm, ym, but)
        }
        37 => ladder_ai(),
        38 => {
            // clisp.c:832-839
            let old_cur = cur();
            current_object = abuse_clisp_o_get_object(old_cur, 0);
            let ret = eval_block(args);
            current_object = old_cur;
            ret
        }
        39 => {
            // clisp.c:840-847
            if abuse_clisp_o_total_objects(cur()) == 0 {
                true_symbol
            } else if abuse_clisp_o_aistate(abuse_clisp_o_get_object(cur(), 0)) != 0 {
                true_symbol
            } else {
                null_mut()
            }
        }
        40 => {
            top_draw();
            null_mut()
        }
        41 => {
            bottom_draw();
            null_mut()
        }
        42 => mover_ai(),
        43 => sgun_ai(),
        44 => {
            // clisp.c:852-857
            let mut nm = [0u8; 50];
            last_savegame_name(nm.as_mut_ptr());
            new_lisp_string(nm.as_ptr())
        }
        45 => {
            // clisp.c:858-865
            let mut nm = [0u8; 50];
            sprintf(nm.as_mut_ptr(), b"save%04d.pcx\0".as_ptr(), load_game(1, symbol_str(b"LOAD\0".as_ptr())));
            abuse_clisp_g_reset_keymap(the_game);
            new_lisp_string(nm.as_ptr())
        }
        46 => new_lisp_string(*start_argv.offset(lnumber_value(eval(CAR(args))) as isize)),
        47 => {
            // clisp.c:870-885
            let (mut xv, mut yv, mut b1, mut b2, mut b3) = (0i32, 0i32, 0i32, 0i32, 0i32);
            if has_joystick != 0 {
                joy_status(&raw mut b1, &raw mut b2, &raw mut b3, &raw mut xv, &raw mut yv);
            } else {
                b1 = 0;
                b2 = 0;
                b3 = 0;
                xv = 0;
                yv = 0;
            }
            let mut ret: Ptr = null_mut();
            let _r1b = PRef::new(&raw mut ret);
            push_onto_list(new_lisp_number(b3), &raw mut ret);
            push_onto_list(new_lisp_number(b2), &raw mut ret);
            push_onto_list(new_lisp_number(b1), &raw mut ret);
            push_onto_list(new_lisp_number(yv), &raw mut ret);
            push_onto_list(new_lisp_number(xv), &raw mut ret);
            ret
        }
        48 => {
            // clisp.c:886-898
            let mut ret: Ptr = null_mut();
            {
                let _r1b = PRef::new(&raw mut ret);
                push_onto_list(new_lisp_number(((last_demo_mbut & 4) == 4) as i32), &raw mut ret);
                push_onto_list(new_lisp_number(((last_demo_mbut & 2) == 2) as i32), &raw mut ret);
                push_onto_list(new_lisp_number(((last_demo_mbut & 1) == 1) as i32), &raw mut ret);
                push_onto_list(new_lisp_number(last_demo_my), &raw mut ret);
                push_onto_list(new_lisp_number(last_demo_mx), &raw mut ret);
            }
            ret
        }
        49 => {
            // clisp.c:899-913
            let x = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let mut rx: i32 = 0;
            let mut ry: i32 = 0;
            g_mouse_to_game(the_game, x, y, &raw mut rx, &raw mut ry, null_mut());
            let mut ret: Ptr = null_mut();
            {
                let _r1b = PRef::new(&raw mut ret);
                push_onto_list(new_lisp_number(ry), &raw mut ret);
                push_onto_list(new_lisp_number(rx), &raw mut ret);
            }
            ret
        }
        50 => {
            // clisp.c:914-928
            let x = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let y = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let mut rx: i32 = 0;
            let mut ry: i32 = 0;
            g_game_to_mouse(the_game, x, y, current_view, &raw mut rx, &raw mut ry);
            let mut ret: Ptr = null_mut();
            {
                let _r1b = PRef::new(&raw mut ret);
                push_onto_list(new_lisp_number(ry), &raw mut ret);
                push_onto_list(new_lisp_number(rx), &raw mut ret);
            }
            ret
        }
        51 => new_lisp_pointer(abuse_clisp_eh_font(eh)),
        52 => {
            // clisp.c:930-937
            let c = abuse_clisp_o_controller(cur());
            if c.is_null() {
                lbreak(b"object is not a player, cannot return name\0".as_ptr());
                null_mut()
            } else {
                new_lisp_string(abuse_clisp_v_name(c))
            }
        }
        53 => {
            // clisp.c:938-945
            let mut tit = [0u8; 100];
            let mut prompt = [0u8; 100];
            let mut def = [0u8; 100];
            strcpy(tit.as_mut_ptr(), lstring_value(eval(CAR(args))));
            args = CDR(args);
            strcpy(prompt.as_mut_ptr(), lstring_value(eval(CAR(args))));
            args = CDR(args);
            strcpy(def.as_mut_ptr(), lstring_value(eval(CAR(args))));
            args = CDR(args);
            nice_input(tit.as_mut_ptr(), prompt.as_mut_ptr(), def.as_mut_ptr())
        }
        54 => {
            // clisp.c:946-951
            let mut cd = [0u8; 150];
            getcwd(cd.as_mut_ptr(), 100);
            new_lisp_string(cd.as_ptr())
        }
        55 => {
            system(lstring_value(eval(CAR(args))));
            null_mut()
        }
        56 => {
            // clisp.c:954-974
            let fnp = eval(CAR(args));
            args = CDR(args);
            let mut tmp = [0u8; 200];
            {
                let mut fnp_v = fnp;
                let _r1b = PRef::new(&raw mut fnp_v);
                let slash = lstring_value(eval(CAR(args)));
                let filename = lstring_value(fnp_v);
                let mut s = filename as *const u8;
                let mut tp = tmp.as_mut_ptr();
                while *s != 0 {
                    if *s == b'/' || *s == b'\\' {
                        *tp = *slash;
                    } else {
                        *tp = *s;
                    }
                    s = s.add(1);
                    tp = tp.add(1);
                }
                *tp = 0;
            }
            new_lisp_string(tmp.as_ptr())
        }
        57 => show_yes_no(CAR(args), CAR(CDR(args)), CAR(CDR(CDR(args))), CAR(CDR(CDR(CDR(args))))),
        58 => {
            // clisp.c:979-1000
            let mut files: *mut *mut u8 = null_mut();
            let mut dirs: *mut *mut u8 = null_mut();
            let mut tfiles: i32 = 0;
            let mut tdirs: i32 = 0;
            get_directory(lstring_value(eval(CAR(args))), &raw mut files, &raw mut tfiles, &raw mut dirs, &raw mut tdirs);
            let mut fl: Ptr = null_mut();
            let mut dl: Ptr = null_mut();
            let mut rl: Ptr = null_mut();
            {
                let _r1b = PRef::new(&raw mut fl);
                let _r2b = PRef::new(&raw mut dl);
                let mut i = tfiles - 1;
                while i >= 0 {
                    push_onto_list(new_lisp_string(*files.offset(i as isize)), &raw mut fl);
                    jfree(*files.offset(i as isize) as Ptr);
                    i -= 1;
                }
                jfree(files as Ptr);
                i = tdirs - 1;
                while i >= 0 {
                    push_onto_list(new_lisp_string(*dirs.offset(i as isize)), &raw mut dl);
                    jfree(*dirs.offset(i as isize) as Ptr);
                    i -= 1;
                }
                jfree(dirs as Ptr);
                push_onto_list(dl, &raw mut rl);
                push_onto_list(fl, &raw mut rl);
            }
            rl
        }
        59 => nice_menu(CAR(args), CAR(CDR(args)), CAR(CDR(CDR(args)))),
        60 => respawn_ai(),
        61 => score_draw(),
        62 => show_kills(),
        63 => {
            // clisp.c:1008-1013
            let mut x: i32 = 0;
            sscanf(lstring_value(eval(CAR(args))), b"%x\0".as_ptr(), &raw mut x);
            new_lisp_pointer(x as usize as Ptr)
        }
        64 => {
            // clisp.c:1014-1040
            let mut name = [0u8; 256];
            let mut name2 = [0u8; 256];
            strcpy(name.as_mut_ptr(), lstring_value(eval(CAR(args))));
            args = CDR(args);
            let first = lnumber_value(eval(CAR(args)));
            args = CDR(args);
            let last = lnumber_value(eval(CAR(args)));
            let mut ret: Ptr = null_mut();
            let _r1b = PRef::new(&raw mut ret);
            let mut i: i32;
            if last >= first {
                i = last;
                while i >= first {
                    sprintf(name2.as_mut_ptr(), b"%s%04d.pcx\0".as_ptr(), name.as_ptr(), i);
                    push_onto_list(new_lisp_string(name2.as_ptr()), &raw mut ret);
                    i -= 1;
                }
            } else {
                i = last;
                while i <= first {
                    sprintf(name2.as_mut_ptr(), b"%s%04d.pcx\0".as_ptr(), name.as_ptr(), i);
                    push_onto_list(new_lisp_string(name2.as_ptr()), &raw mut ret);
                    i += 1;
                }
            }
            ret
        }
        _ => null_mut(),
    }
}

// clisp.c:1048 -- arguments have already been evaluated..
#[export_name = "_Z8c_callerlPv"]
pub unsafe extern "C" fn c_caller(number: i32, mut args: Ptr) -> i32 {
    let _r1 = PRef::new(&raw mut args);
    match number {
        1 => {
            // clisp.c:1055
            let a = lv_attacker(current_level, cur());
            ((*so(cur())).x.wrapping_sub((*so(a)).x)).wrapping_abs()
        }
        2 => {
            let a = lv_attacker(current_level, cur());
            ((*so(cur())).y.wrapping_sub((*so(a)).y)).wrapping_abs()
        }
        3 => {
            // clisp.c:1057-1063
            if abuse_clisp_o_controller(cur()).is_null() {
                lbreak(b"object is not a player, cannot determine keypresses\0".as_ptr());
                0
            } else {
                abuse_clisp_v_key_down(abuse_clisp_o_controller(cur()), lnumber_value(CAR(args)))
            }
        }
        4 => abuse_clisp_g_key_down(the_game, lnumber_value(CAR(args))),
        5 => (*so(lv_attacker(current_level, cur()))).state,
        6 => abuse_clisp_o_aitype(cur()),
        7 => {
            // clisp.c:1068-1073
            if abuse_clisp_o_keep_ai_info(cur()) == 0 {
                abuse_clisp_o_set_aistate(cur(), 0);
            }
            abuse_clisp_o_aistate(cur())
        }
        8 => {
            // clisp.c:1074-1079
            let ns = lnumber_value(CAR(args));
            abuse_clisp_o_aistate_time_set(cur(), 0);
            abuse_clisp_o_set_aistate(cur(), ns);
            1
        }
        9 => {
            // clisp.c:1080-1093 (the rcheck trace block is commented out in the C++)
            abuse_clisp_jrandom(lnumber_value(CAR(args)))
        }
        10 => abuse_clisp_o_aistate_time_get(cur()),
        11 => (*so(cur())).state,
        12 => {
            if (*so(lv_attacker(current_level, cur()))).x > (*so(cur())).x {
                1
            } else {
                -1
            }
        }
        13 => {
            let a = lnumber_value(CAR(args));
            let b = lnumber_value(CAR(CDR(args)));
            let c = lnumber_value(CAR(CDR(CDR(args))));
            o_move(cur(), a, b, c)
        }
        14 => {
            if (*so(cur())).direction > 0 {
                1
            } else {
                -1
            }
        }
        15 => (*so(cur())).otype as i32,
        16 => o_next_picture(cur()),
        17 => {
            abuse_clisp_o_set_fade_dir(cur(), lnumber_value(CAR(args)));
            1
        }
        18 => {
            // clisp.c:1104-1112
            let cx = lnumber_value(CAR(args));
            args = CDR(args);
            let cy = lnumber_value(CAR(args));
            args = CDR(args);
            let but = lnumber_value(CAR(args));
            o_mover(cur(), cx, cy, but)
        }
        19 => {
            abuse_clisp_o_set_fade_count(cur(), lnumber_value(CAR(args)));
            1
        }
        20 => abuse_clisp_o_fade_count(cur()),
        21 => abuse_clisp_o_fade_dir(cur()),
        22 => {
            // clisp.c:1117-1123
            let (mut x1, mut y1, mut x2, mut y2) = (0i32, 0i32, 0i32, 0i32);
            let (mut xp1, mut yp1, mut xp2, mut yp2) = (0i32, 0i32, 0i32, 0i32);
            let a = lv_attacker(current_level, cur());
            o_picture_space(a, &raw mut x1, &raw mut y1, &raw mut x2, &raw mut y2);
            o_picture_space(cur(), &raw mut xp1, &raw mut yp1, &raw mut xp2, &raw mut yp2);
            if xp1 > x2 || xp2 < x1 || yp1 > y2 || yp2 < y1 {
                0
            } else {
                1
            }
        }
        23 => {
            o_add_power(cur(), lnumber_value(CAR(args)));
            0
        }
        24 => {
            o_add_hp(cur(), lnumber_value(CAR(args)));
            0
        }
        27 => {
            o_drawer(cur());
            1
        }
        28 => dev & EDIT_MODE,
        29 => {
            o_draw_above(cur(), current_view);
            1
        }
        30 => (*so(cur())).x,
        31 => (*so(cur())).y,
        32 => {
            let v = lnumber_value(CAR(args));
            (*so(cur())).x = v;
            1
        }
        33 => {
            let v = lnumber_value(CAR(args));
            (*so(cur())).y = v;
            1
        }
        34 => lv_push_characters(current_level, cur(), lnumber_value(CAR(args)), lnumber_value(CAR(CDR(args)))),
        37 => {
            // clisp.c:1152-1157
            let s = lnumber_value(CAR(args));
            o_set_state(cur(), s, 1);
            (s == (*so(cur())).state) as i32
        }
        38 => (*so(lv_attacker(current_level, cur()))).x,
        39 => (*so(lv_attacker(current_level, cur()))).y,
        40 => {
            o_change_aitype(cur(), lnumber_value(CAR(args)));
            1
        }
        42 => abuse_clisp_o_xvel(cur()),
        43 => abuse_clisp_o_yvel(cur()),
        44 => {
            abuse_clisp_o_set_xvel(cur(), lnumber_value(CAR(args)));
            1
        }
        45 => {
            abuse_clisp_o_set_yvel(cur(), lnumber_value(CAR(args)));
            1
        }
        46 => {
            if (*so(lv_attacker(current_level, cur()))).x > (*so(cur())).x {
                -1
            } else {
                1
            }
        }
        47 => lnumber_value(CAR(args)) & BLOCKED_LEFT,
        48 => lnumber_value(CAR(args)) & BLOCKED_RIGHT,
        50 => {
            dev_add_palette(dev_cont, args);
            0
        }
        51 => {
            write_PCX(screen, pal, lstring_value(CAR(args)));
            0
        }
        52 => {
            *abuse_clisp_g_zoom(the_game) = lnumber_value(CAR(args));
            g_draw(the_game, 0);
            0
        }
        55 => {
            g_show_help(the_game, lstring_value(CAR(args)));
            0
        }
        56 => (*so(cur())).direction as i32,
        57 => {
            (*so(cur())).direction = lnumber_value(CAR(args)) as i8;
            0
        }
        58 => {
            // clisp.c:1181-1186
            let x1 = lnumber_value(CAR(args));
            if abuse_clisp_o_controller(cur()).is_null() {
                lbreak(b"set_freeze_time : object is not a focus\n\0".as_ptr());
            } else {
                *abuse_clisp_v_freeze_time(abuse_clisp_o_controller(cur())) = x1;
            }
            1 // clisp.c:1185 `return 1` is outside the if/else
        }
        59 => menu(args, big_font),
        60 => {
            // clisp.c:1189 -- event ev; dev_cont->do_command(...,ev)
            let ev = abuse_clisp_new_event();
            dev_do_command(dev_cont, lstring_value(CAR(args)), ev);
            abuse_clisp_delete_event(ev);
            1
        }
        61 => {
            g_set_state(the_game, lnumber_value(CAR(args)));
            0
        }
        62 => {
            // clisp.c:1192-1199
            let x1 = lnumber_value(CAR(args));
            args = CDR(args);
            let y1 = lnumber_value(CAR(args));
            args = CDR(args);
            let x2 = lnumber_value(CAR(args));
            args = CDR(args);
            let y2 = lnumber_value(CAR(args));
            abuse_clisp_dir_set_text_region(scene_director_ptr(), x1, y1, x2, y2);
            0
        }
        63 => {
            abuse_clisp_dir_set_frame_speed(scene_director_ptr(), lnumber_value(CAR(args)));
            0
        }
        64 => {
            abuse_clisp_dir_set_scroll_speed(scene_director_ptr(), lnumber_value(CAR(args)));
            0
        }
        65 => {
            abuse_clisp_dir_set_pan_speed(scene_director_ptr(), lnumber_value(CAR(args)));
            0
        }
        66 => {
            d_scroll_text(scene_director_ptr(), lstring_value(CAR(args)));
            0
        }
        67 => {
            abuse_clisp_dir_set_pan(
                scene_director_ptr(),
                lnumber_value(CAR(args)),
                lnumber_value(CAR(CDR(args))),
                lnumber_value(CAR(CDR(CDR(args)))),
            );
            0
        }
        68 => {
            d_wait(scene_director_ptr(), CAR(args));
            0
        }
        73 => {
            // clisp.c:1210-1212: the_game->set_level(new level(w, h, name))
            let w = lnumber_value(CAR(args));
            let h = lnumber_value(CAR(CDR(args)));
            let name = lstring_value(CAR(CDR(CDR(args))));
            let l = abuse_clisp_new_level(w, h, name);
            g_set_level(the_game, l);
            0
        }
        74 => {
            // clisp.c:1213-1216
            if !current_level.is_null() {
                abuse_clisp_delete_level(current_level);
            }
            current_level = abuse_clisp_new_level(100, 100, b"new_level\0".as_ptr());
            0
        }
        75 => {
            // clisp.c:1217-1228
            let amount = lnumber_value(CAR(args));
            args = CDR(args);
            let o = lpointer_value(CAR(args));
            args = CDR(args);
            let mut xv: i32 = 0;
            let mut yv: i32 = 0;
            if !args.is_null() {
                xv = lnumber_value(CAR(args));
                args = CDR(args);
                yv = lnumber_value(CAR(args));
            }
            o_do_damage(o, amount, cur(), (*so(cur())).x, (*so(cur())).y, xv, yv);
            0
        }
        76 => abuse_clisp_o_hp(cur()),
        77 => {
            // clisp.c:1230-1236
            let o = lpointer_value(CAR(args));
            if abuse_clisp_o_controller(o).is_null() {
                printf(b"set shift : object is not a focus\n\0".as_ptr());
            } else {
                *abuse_clisp_v_shift_down(abuse_clisp_o_controller(o)) = lnumber_value(CAR(CDR(args)));
            }
            1
        }
        78 => {
            // clisp.c:1237-1243
            let o = lpointer_value(CAR(args));
            if abuse_clisp_o_controller(o).is_null() {
                printf(b"set shift : object is not a focus\n\0".as_ptr());
            } else {
                *abuse_clisp_v_shift_right(abuse_clisp_o_controller(o)) = lnumber_value(CAR(CDR(args)));
            }
            1
        }
        79 => {
            abuse_clisp_o_set_gravity(cur(), lnumber_value(CAR(args)));
            1
        }
        80 => o_tick(cur()),
        81 => {
            abuse_clisp_o_set_xacel(cur(), lnumber_value(CAR(args)));
            1
        }
        82 => {
            abuse_clisp_o_set_yacel(cur(), lnumber_value(CAR(args)));
            1
        }
        84 => {
            set_local_players(lnumber_value(CAR(args)));
            1
        }
        85 => total_local_players(),
        86 => {
            light_detail = lnumber_value(CAR(args));
            1
        }
        87 => light_detail,
        88 => {
            morph_detail = lnumber_value(CAR(args));
            1
        }
        89 => morph_detail,
        90 => {
            // clisp.c:1254-1256
            let t = lnumber_value(CAR(args));
            let a = lnumber_value(CAR(CDR(args)));
            let f = lnumber_value(CAR(CDR(CDR(args))));
            o_morph_into(cur(), t, null_mut(), a, f);
            1
        }
        91 => {
            o_add_object(cur(), lpointer_value(CAR(args)));
            1
        }
        92 => {
            // clisp.c:1259-1269
            let x1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let x2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let c = lnumber_value(CAR(args));
            let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i32, 0i32, 0i32, 0i32);
            g_game_to_mouse(the_game, x1, y1, current_view, &raw mut cx1, &raw mut cy1);
            g_game_to_mouse(the_game, x2, y2, current_view, &raw mut cx2, &raw mut cy2);
            im_line(screen, cx1 as i16, cy1 as i16, cx2 as i16, cy2 as i16, c as u8);
            1
        }
        93 => abuse_clisp_eh_dark_color(eh),
        94 => abuse_clisp_eh_medium_color(eh),
        95 => abuse_clisp_eh_bright_color(eh),
        99 => {
            o_remove_object(cur(), lpointer_value(CAR(args)));
            1
        }
        100 => {
            o_add_light(cur(), lpointer_value(CAR(args)));
            1
        }
        101 => {
            o_remove_light(cur(), lpointer_value(CAR(args)));
            1
        }
        102 => abuse_clisp_o_total_objects(cur()),
        103 => abuse_clisp_o_total_lights(cur()),
        104 => {
            // clisp.c:1280-1287
            let l = lpointer_value(CAR(args));
            let x = lnumber_value(CAR(CDR(args)));
            if x >= 1 {
                *abuse_clisp_l_inner_radius(l) = x;
            }
            l_calc_range(l);
            1
        }
        105 => {
            let l = lpointer_value(CAR(args));
            let x = lnumber_value(CAR(CDR(args)));
            if x > *abuse_clisp_l_inner_radius(l) {
                *abuse_clisp_l_outer_radius(l) = x;
            }
            l_calc_range(l);
            1
        }
        106 => {
            let l = lpointer_value(CAR(args));
            *abuse_clisp_l_x(l) = lnumber_value(CAR(CDR(args)));
            l_calc_range(l);
            1
        }
        107 => {
            let l = lpointer_value(CAR(args));
            *abuse_clisp_l_y(l) = lnumber_value(CAR(CDR(args)));
            l_calc_range(l);
            1
        }
        108 => {
            let l = lpointer_value(CAR(args));
            *abuse_clisp_l_xshift(l) = lnumber_value(CAR(CDR(args)));
            l_calc_range(l);
            1
        }
        109 => {
            let l = lpointer_value(CAR(args));
            *abuse_clisp_l_yshift(l) = lnumber_value(CAR(CDR(args)));
            l_calc_range(l);
            1
        }
        110 => *abuse_clisp_l_inner_radius(lpointer_value(CAR(args))),
        111 => *abuse_clisp_l_outer_radius(lpointer_value(CAR(args))),
        112 => *abuse_clisp_l_x(lpointer_value(CAR(args))),
        113 => *abuse_clisp_l_y(lpointer_value(CAR(args))),
        114 => *abuse_clisp_l_xshift(lpointer_value(CAR(args))),
        115 => *abuse_clisp_l_yshift(lpointer_value(CAR(args))),
        116 => abuse_clisp_o_xacel(cur()),
        117 => abuse_clisp_o_yacel(cur()),
        118 => {
            lv_remove_light(current_level, lpointer_value(CAR(args)));
            0
        }
        119 => {
            abuse_clisp_o_set_fx(cur(), lnumber_value(CAR(args)));
            0
        }
        120 => {
            abuse_clisp_o_set_fy(cur(), lnumber_value(CAR(args)));
            0
        }
        121 => {
            abuse_clisp_o_set_fxvel(cur(), lnumber_value(CAR(args)));
            0
        }
        122 => {
            abuse_clisp_o_set_fyvel(cur(), lnumber_value(CAR(args)));
            0
        }
        123 => {
            abuse_clisp_o_set_fxacel(cur(), lnumber_value(CAR(args)));
            0
        }
        124 => {
            abuse_clisp_o_set_fyacel(cur(), lnumber_value(CAR(args)));
            0
        }
        125 => abuse_clisp_o_picture_width(cur()),
        126 => abuse_clisp_o_picture_height(cur()),
        127 => {
            dprintf(b"trap\n\0".as_ptr());
            0
        }
        128 => lv_platform_push(current_level, cur(), lnumber_value(CAR(args)), lnumber_value(CAR(CDR(args)))),
        133 => {
            // def_sound, clisp.c:1341-1362
            let mut sym: Ptr = null_mut();
            if !CDR(args).is_null() {
                sym = lcar(args);
                if item_type(sym) != L_SYMBOL {
                    lbreak(b"expecting first arg to def-character to be a symbol!\n\0".as_ptr());
                    exit(0);
                }
                args = CDR(args);
            }
            let sp = current_space;
            current_space = PERM_SPACE;
            let id = cash_reg(cash_ptr(), lstring_value(lcar(args)), null_mut(), SPEC_EXTERN_SFX, 1);
            if !sym.is_null() {
                set_symbol_number(sym, id);
            }
            current_space = sp;
            id
        }
        134 => {
            // play_sound, clisp.c:1364-1389
            let mut a = args;
            let _r1b = PRef::new(&raw mut a);
            let id = lnumber_value(lcar(a));
            if id < 0 {
                return 0;
            }
            a = CDR(a);
            if a.is_null() {
                sfx_play(cash_sfx(cash_ptr(), id), 127, 128, 128);
            } else {
                let vol = lnumber_value(lcar(a));
                a = CDR(a);
                if !a.is_null() {
                    let x = lnumber_value(lcar(a));
                    a = CDR(a);
                    if a.is_null() {
                        lprint(args);
                        lbreak(b"expecting y after x in play_sound\n\0".as_ptr());
                        exit(1);
                    }
                    let y = lnumber_value(lcar(a));
                    g_play_sound(the_game, id, vol, x, y);
                } else {
                    sfx_play(cash_sfx(cash_ptr(), id), vol, 128, 128);
                }
            }
            0
        }
        137 => defun_pseq(args),
        138 => {
            // clisp.c:1393-1398
            let id = lnumber_value(CAR(args));
            args = CDR(args);
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            args = CDR(args);
            let dir = lnumber_value(CAR(args));
            add_panim(id, x, y, dir);
            0
        }
        142 => {
            // clisp.c:1400-1408 -- weapon_types is an int table (weapon_types[x])
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            if x < 0 || x >= total_weapons {
                lbreak(b"weapon out of range (%d)\n\0".as_ptr(), x);
                exit(0);
            }
            *weapon_types.offset(x as isize)
        }
        143 => {
            // clisp.c:1410-1418
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            args = CDR(args);
            let r = lnumber_value(CAR(args));
            args = CDR(args);
            let m = lnumber_value(CAR(args));
            args = CDR(args);
            let o = lpointer_value(CAR(args));
            args = CDR(args);
            let mp = lnumber_value(CAR(args));
            lv_hurt_radius(current_level, x, y, r, m, cur(), o, mp);
            0
        }
        144 => {
            // clisp.c:1420-1432
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                dprintf(b"Can't add weapons for non-players\n\0".as_ptr());
            } else {
                let x = lnumber_value(CAR(args));
                args = CDR(args);
                let y = lnumber_value(CAR(args));
                args = CDR(args);
                if x < 0 || x >= total_weapons {
                    lbreak(b"weapon out of range (%d)\n\0".as_ptr(), x);
                    exit(0);
                }
                v_add_ammo(v, x, y);
            }
            0
        }
        145 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                0
            } else {
                v_weapon_total(v, lnumber_value(CAR(args)))
            }
        }
        146 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                0
            } else {
                *abuse_clisp_v_current_weapon(v) as i32
            }
        }
        147 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"current_weapon_type : object cannot hold weapons\n\0".as_ptr());
                0
            } else {
                *abuse_clisp_v_current_weapon(v) as i32
            }
        }
        148 => lnumber_value(CAR(args)) & BLOCKED_UP,
        149 => lnumber_value(CAR(args)) & BLOCKED_DOWN,
        150 => {
            // clisp.c:1453-1460
            let v = abuse_clisp_o_controller(cur());
            let x = lnumber_value(CAR(args));
            if x < 0 || x >= total_weapons {
                lbreak(b"weapon out of range (%d)\n\0".as_ptr(), x);
                exit(0);
            }
            if !v.is_null() {
                v_give_weapon(v, x);
            }
            0
        }
        151 => {
            // clisp.c:1461-1472
            let a = lnumber_value(CAR(args));
            if a < 0 || a >= TOTAL_ABILITIES {
                lprint(args);
                lbreak(b"bad ability number for get_ability, should be 0..%d, not %d\n\0".as_ptr(), TOTAL_ABILITIES, a);
                exit(0);
            }
            get_ability((*so(cur())).otype as i32, a)
        }
        152 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                dprintf(b"Can't use reset_player on non-players\n\0".as_ptr());
            } else {
                v_reset_player(v);
            }
            0
        }
        153 => {
            // clisp.c:1482-1486 -- y = -(o->y - o->h/2 - (cur->y - cur->h/2))
            let o = lpointer_value(CAR(args));
            let x = (*so(o)).x.wrapping_sub((*so(cur())).x);
            let oh = abuse_clisp_o_picture_height(o);
            let ch = abuse_clisp_o_picture_height(cur());
            let y = (*so(o)).y.wrapping_sub(oh / 2).wrapping_sub((*so(cur())).y.wrapping_sub(ch / 2)).wrapping_neg();
            lisp_atan2(y, x)
        }
        154 => {
            // clisp.c:1487-1497 (long products wrap, see -fwrapv)
            let ang = lnumber_value(CAR(args));
            args = CDR(args);
            let mag = lfixed_point_value(CAR(args));
            let xvel = (lisp_cos(ang) >> 8).wrapping_mul(mag >> 8);
            abuse_clisp_o_set_xvel(cur(), xvel >> 16);
            abuse_clisp_o_set_fxvel(cur(), (xvel & 0xffff) >> 8);
            let yvel = (-(lisp_sin(ang) >> 8)).wrapping_mul(mag >> 8);
            abuse_clisp_o_set_yvel(cur(), yvel >> 16);
            abuse_clisp_o_set_fyvel(cur(), (yvel & 0xffff) >> 8);
            0
        }
        155 => {
            // clisp.c:1498-1526
            let tframes = abuse_clisp_o_total_frames(cur());
            let f: i32;
            let mut ang1 = lnumber_value(CAR(args));
            args = CDR(args);
            if ang1 < 0 {
                ang1 = (ang1 % 360) + 360;
            } else if ang1 >= 360 {
                ang1 %= 360;
            }
            let mut ang2 = lnumber_value(CAR(args));
            args = CDR(args);
            if ang2 < 0 {
                ang2 = (ang2 % 360) + 360;
            } else if ang2 >= 360 {
                ang2 %= 360;
            }
            let ang = (lnumber_value(CAR(args)).wrapping_add(90 / tframes)) % 360;
            if ang1 > ang2 {
                if ang < ang1 && ang > ang2 {
                    return 0;
                } else if ang >= ang1 {
                    f = (ang - ang1).wrapping_mul(tframes) / (359 - ang1 + ang2 + 1);
                } else {
                    f = (359 - ang1 + ang).wrapping_mul(tframes) / (359 - ang1 + ang2 + 1);
                }
            } else if ang < ang1 || ang > ang2 {
                return 0;
            } else {
                f = (ang - ang1).wrapping_mul(tframes) / (ang2 - ang1 + 1);
            }
            if (*so(cur())).direction > 0 {
                (*so(cur())).current_frame = f as i16;
            } else {
                (*so(cur())).current_frame = (tframes.wrapping_sub(f).wrapping_sub(1)) as i16;
            }
            1
        }
        156 => {
            // clisp.c:1527-1532
            let x = (*so(cur())).current_frame as i32;
            o_set_state(cur(), lnumber_value(CAR(args)), 1);
            (*so(cur())).current_frame = x as i16;
            0
        }
        168 => {
            if abuse_clisp_o_morph_status(cur()) != 0 {
                1
            } else {
                0
            }
        }
        169 => {
            // clisp.c:1536-1544
            let am = lnumber_value(CAR(args));
            args = CDR(args);
            let from = lpointer_value(CAR(args));
            args = CDR(args);
            let hitx = lnumber_value(CAR(args));
            args = CDR(args);
            let hity = lnumber_value(CAR(args));
            args = CDR(args);
            let px = lnumber_value(CAR(args));
            args = CDR(args);
            let py = lnumber_value(CAR(args));
            o_damage_fun(cur(), am, from, hitx, hity, px, py);
            0
        }
        170 => abuse_clisp_o_gravity(cur()),
        171 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                dprintf(b"make_view_solid : object has no view\n\0".as_ptr());
            } else {
                *abuse_clisp_v_draw_solid(v) = lnumber_value(CAR(args));
            }
            0
        }
        172 => {
            // clisp.c:1554-1566
            let mut a = args;
            let r = lnumber_value(CAR(a));
            a = CDR(a);
            let g = lnumber_value(CAR(a));
            a = CDR(a);
            let b = lnumber_value(CAR(a));
            if r < 0 || b < 0 || g < 0 || r > 255 || g > 255 || b > 255 {
                lprint(args);
                lbreak(b"color out of range (0..255) in color lookup\n\0".as_ptr());
                exit(0);
            }
            abuse_clisp_cf_lookup(color_table, r >> 3, g >> 3, b >> 3)
        }
        173 | 174 | 175 | 176 | 177 | 241 | 242 | 254 | 255 | 256 | 257 => {
            // view reads (clisp.c:1567-1597, 1959-1970, 2046-2063): on a missing view, lprint + printf, returns 0
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lprint(args);
                printf(b"get_player_inputs : object has no view!\n\0".as_ptr());
                0
            } else {
                match number {
                    173 => *abuse_clisp_v_x_suggestion(v),
                    174 => *abuse_clisp_v_y_suggestion(v),
                    175 => *abuse_clisp_v_b1_suggestion(v),
                    176 => *abuse_clisp_v_b2_suggestion(v),
                    177 => *abuse_clisp_v_b3_suggestion(v),
                    241 => *abuse_clisp_v_pointer_x(v),
                    242 => *abuse_clisp_v_pointer_y(v),
                    254 => *abuse_clisp_v_kills(v),
                    255 => *abuse_clisp_v_tkills(v),
                    256 => *abuse_clisp_v_secrets(v),
                    _ => *abuse_clisp_v_tsecrets(v),
                }
            }
        }
        258 | 259 | 260 | 261 => {
            // clisp.c:2064-2087: setters with the same missing-view message
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lprint(args);
                printf(b"get_player_inputs : object has no view!\n\0".as_ptr());
            } else {
                let x = lnumber_value(CAR(args));
                match number {
                    258 => *abuse_clisp_v_kills(v) = x,
                    259 => *abuse_clisp_v_tkills(v) = x,
                    260 => *abuse_clisp_v_secrets(v) = x,
                    _ => *abuse_clisp_v_tsecrets(v) = x,
                }
            }
            0
        }
        178 => {
            // clisp.c:1597-1605
            bg_xmul = lnumber_value(CAR(args));
            args = CDR(args);
            bg_xdiv = lnumber_value(CAR(args));
            args = CDR(args);
            bg_ymul = lnumber_value(CAR(args));
            args = CDR(args);
            bg_ydiv = lnumber_value(CAR(args));
            if bg_xdiv == 0 {
                bg_xdiv = 1;
                lprint(args);
                dprintf(b"bg_set_scroll : cannot set xdiv to 0\n\0".as_ptr());
            }
            if bg_ydiv == 0 {
                bg_ydiv = 1;
                lprint(args);
                dprintf(b"bg_set_scroll : cannot set ydiv to 0\n\0".as_ptr());
            }
            0
        }
        179 => {
            // clisp.c:1606-1611
            let v = lget_view(CAR(args), b"set_ambient_light\0".as_ptr());
            args = CDR(args);
            let x = lnumber_value(CAR(args));
            if x >= 0 && x < 64 {
                *abuse_clisp_v_ambient(v) = x as i16;
            }
            0
        }
        180 => *abuse_clisp_v_ambient(lget_view(CAR(args), b"ambient_light\0".as_ptr())) as i32,
        181 => {
            // clisp.c:1613-1620
            let x = abuse_clisp_o_total_objects(cur());
            let who = lpointer_value(CAR(args));
            let mut i: i32 = 0;
            while i < x {
                if abuse_clisp_o_get_object(cur(), i) == who {
                    return 1;
                }
                i += 1;
            }
            0
        }
        182 => {
            o_change_type(cur(), lnumber_value(CAR(args)));
            0
        }
        184 => (*so(cur())).current_frame as i32,
        185 => abuse_clisp_o_fx(cur()),
        186 => abuse_clisp_o_fy(cur()),
        187 => abuse_clisp_o_fxvel(cur()),
        188 => abuse_clisp_o_fyvel(cur()),
        189 => abuse_clisp_o_fxacel(cur()),
        190 => abuse_clisp_o_fyacel(cur()),
        191 => {
            // clisp.c:1630-1634: the stat_bar assignment is commented out; the string is read and dropped
            let _fn = lstring_value(CAR(args));
            0
        }
        192 => {
            // clisp.c:1635-1644 -- QUIRK: the y bound is checked against foreground_width (C++ bug kept)
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            args = CDR(args);
            let typ = lnumber_value(CAR(args));
            if x < 0 || y < 0 || x >= abuse_clisp_lv_foreground_width(current_level) || y >= abuse_clisp_lv_foreground_width(current_level) {
                lbreak(b"%d %d is out of range of fg map\0".as_ptr(), x, y);
            } else {
                abuse_clisp_lv_put_fg(current_level, x, y, typ);
            }
            0
        }
        193 => {
            // clisp.c:1645-1652 -- same foreground_width QUIRK for y
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            if x < 0 || y < 0 || x >= abuse_clisp_lv_foreground_width(current_level) || y >= abuse_clisp_lv_foreground_width(current_level) {
                lbreak(b"%d %d is out of range of fg map\0".as_ptr(), x, y);
                0
            } else {
                abuse_clisp_lv_get_fg(current_level, x, y)
            }
        }
        194 => {
            // clisp.c:1653-1662
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            args = CDR(args);
            let typ = lnumber_value(CAR(args));
            if x < 0 || y < 0 || x >= abuse_clisp_lv_background_width(current_level) || y >= abuse_clisp_lv_background_width(current_level) {
                lbreak(b"%d %d is out of range of fg map\0".as_ptr(), x, y);
            } else {
                abuse_clisp_lv_put_bg(current_level, x, y, typ);
            }
            0
        }
        195 => {
            // clisp.c:1663-1670
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            if x < 0 || y < 0 || x >= abuse_clisp_lv_background_width(current_level) || y >= abuse_clisp_lv_background_width(current_level) {
                lbreak(b"%d %d is out of range of fg map\0".as_ptr(), x, y);
                0
            } else {
                abuse_clisp_lv_get_bg(current_level, x, y)
            }
        }
        196 => {
            load_tiles(args);
            0
        }
        197 => {
            // clisp.c:1672-1692
            let fp = open_file(lstring_value(CAR(args)), b"rb\0".as_ptr() as *mut u8);
            if abuse_clisp_bfile_open_failure(fp) != 0 {
                abuse_clisp_bfile_delete(fp);
                lbreak(b"load_palette : could not open file %s for reading\0".as_ptr(), lstring_value(CAR(args)));
                exit(1);
            } else {
                let sd = abuse_clisp_new_spec_directory(fp);
                let se = sd_find(sd, SPEC_PALETTE);
                if se.is_null() {
                    lbreak(b"File %s has no palette!\n\0".as_ptr(), lstring_value(CAR(args)));
                } else {
                    if !pal.is_null() {
                        abuse_clisp_pal_delete(pal);
                    }
                    pal = abuse_clisp_new_palette(se, fp);
                }
                abuse_clisp_bfile_delete(fp);
                abuse_clisp_delete_spec_directory(sd);
            }
            0
        }
        198 => {
            // clisp.c:1693-1713
            let fp = open_file(lstring_value(CAR(args)), b"rb\0".as_ptr() as *mut u8);
            if abuse_clisp_bfile_open_failure(fp) != 0 {
                abuse_clisp_bfile_delete(fp);
                lbreak(b"load_color_filter : could not open file %s for reading\0".as_ptr(), lstring_value(CAR(args)));
                exit(1);
            } else {
                let sd = abuse_clisp_new_spec_directory(fp);
                let se = sd_find(sd, SPEC_COLOR_TABLE);
                if se.is_null() {
                    lbreak(b"File %s has no color filter!\0".as_ptr(), lstring_value(CAR(args)));
                } else {
                    if !color_table.is_null() {
                        abuse_clisp_cf_delete(color_table);
                    }
                    color_table = abuse_clisp_new_color_filter(se, fp);
                }
                abuse_clisp_bfile_delete(fp);
                abuse_clisp_delete_spec_directory(sd);
            }
            0
        }
        199 => {
            current_start_type = lnumber_value(CAR(args)) as u16;
            set_local_players(1);
            0
        }
        200 => {
            // clisp.c:1721-1732
            let mut xv = lnumber_value(CAR(args));
            args = CDR(args);
            let mut yv = lnumber_value(CAR(args));
            args = CDR(args);
            let mut top = 2;
            if !args.is_null() && CAR(args).is_null() {
                top = 0;
            }
            let oxv = xv;
            let oyv = yv;
            o_try_move(cur(), (*so(cur())).x, (*so(cur())).y, &raw mut xv, &raw mut yv, 1 | top);
            (*so(cur())).x = (*so(cur())).x.wrapping_add(xv);
            (*so(cur())).y = (*so(cur())).y.wrapping_add(yv);
            (oxv == xv && oyv == yv) as i32
        }
        201 => {
            let x = lnumber_value(CAR(args));
            let ct = *figures.offset((*so(cur())).otype as isize);
            abuse_clisp_seq_length(ct_get_sequence(ct, x))
        }
        202 => {
            // clisp.c:1738-1755
            let x1 = lnumber_value(CAR(args));
            args = CDR(args);
            let y1 = lnumber_value(CAR(args));
            args = CDR(args);
            let mut x2 = lnumber_value(CAR(args));
            args = CDR(args);
            let mut y2 = lnumber_value(CAR(args));
            args = CDR(args);
            let block_all = CAR(args);
            let nx2 = x2;
            let ny2 = y2;
            lv_foreground_intersect(current_level, x1, y1, &raw mut x2, &raw mut y2);
            if x2 != nx2 || y2 != ny2 {
                return 0;
            }
            if !block_all.is_null() {
                lv_all_boundary_setback(current_level, cur(), x1, y1, &raw mut x2, &raw mut y2);
            } else {
                lv_boundary_setback(current_level, cur(), x1, y1, &raw mut x2, &raw mut y2);
            }
            (x2 == nx2 && y2 == ny2) as i32
        }
        203 | 204 | 205 => {
            // clisp.c:1756-1773 -- big/small/console font pictures
            let fnp = lstring_value(CAR(args));
            args = CDR(args);
            let name = lstring_value(CAR(args));
            let id = cash_reg(cash_ptr(), fnp, name, SPEC_IMAGE, 1);
            match number {
                203 => big_font_pict = id,
                204 => small_font_pict = id,
                _ => console_font_pict = id,
            }
            0
        }
        206 => {
            // clisp.c:1774-1781
            let x = lnumber_value(CAR(args));
            if x < abuse_clisp_o_total_frames(cur()) {
                (*so(cur())).current_frame = x as i16;
            } else {
                lbreak(b"%d out of range for set_current_frame\0".as_ptr(), x);
            }
            0
        }
        208 => {
            o_draw_trans(cur(), lnumber_value(CAR(args)), lnumber_value(CAR(CDR(args))));
            0
        }
        209 => {
            o_draw_tint(cur(), lnumber_value(CAR(args)));
            0
        }
        210 => {
            o_draw_predator(cur());
            0
        }
        211 => {
            // QUIRK: shift_down returns the view's shift_right field (clisp.c:1796)
            *abuse_clisp_v_shift_right(lget_view(CAR(args), b"shift_down\0".as_ptr()))
        }
        212 => {
            // QUIRK: shift_right returns the view's shift_down field (clisp.c:1798)
            *abuse_clisp_v_shift_down(lget_view(CAR(args), b"shift_right\0".as_ptr()))
        }
        213 => {
            // clisp.c:1800-1805 (view_x1 etc. keep their names)
            let v = lget_view(CAR(args), b"set_no_scroll_range\0".as_ptr());
            args = CDR(args);
            *abuse_clisp_v_no_xleft(v) = lnumber_value(CAR(args));
            args = CDR(args);
            *abuse_clisp_v_no_ytop(v) = lnumber_value(CAR(args));
            args = CDR(args);
            *abuse_clisp_v_no_xright(v) = lnumber_value(CAR(args));
            args = CDR(args);
            *abuse_clisp_v_no_ybottom(v) = lnumber_value(CAR(args));
            0
        }
        215 => {
            // clisp.c:1807-1811
            let fnp = lstring_value(CAR(args));
            args = CDR(args);
            let name = lstring_value(CAR(args));
            args = CDR(args);
            cash_reg(cash_ptr(), fnp, name, SPEC_IMAGE, 1)
        }
        216 => {
            // clisp.c:1813-1818
            let x1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let id = lnumber_value(CAR(args));
            im_put_image(cash_img(cash_ptr(), id), screen, x1 as i16, y1 as i16, 1);
            0
        }
        217 | 218 | 219 | 220 => {
            // clisp.c:1819-1842
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"object has no view : view_x1\0".as_ptr());
                0
            } else {
                match number {
                    217 => *abuse_clisp_v_cx1(v),
                    218 => *abuse_clisp_v_cy1(v),
                    219 => *abuse_clisp_v_cx2(v),
                    _ => *abuse_clisp_v_cy2(v),
                }
            }
        }
        221 => {
            // clisp.c:1843-1848
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"object has no view : view_push_down\0".as_ptr());
            } else {
                let d = lnumber_value(CAR(args));
                let p = abuse_clisp_v_last_y(v);
                *p = (*p).wrapping_sub(d);
            }
            0
        }
        222 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"object has no view : local_player\0".as_ptr());
                0
            } else {
                v_local_player(v)
            }
        }
        223 => {
            // clisp.c:1855-1859
            let fnp = lstring_value(CAR(args));
            lv_save(current_level, fnp, 1);
            0
        }
        224 => {
            abuse_clisp_o_set_hp(cur(), lnumber_value(CAR(args)));
            0
        }
        225 => {
            let fnp = lstring_value(CAR(args));
            g_request_level_load(the_game, fnp);
            0
        }
        226 => {
            strcpy(addr_of_mut!(level_file) as *mut u8, lstring_value(CAR(args)));
            0
        }
        227 => cash_reg(cash_ptr(), lstring_value(CAR(args)), b"palette\0".as_ptr() as *mut u8, SPEC_PALETTE, 1),
        228 => {
            // clisp.c:1877-1893
            let p = pal_copy(pal);
            let addr = abuse_clisp_pal_addr(p);
            let ra = lnumber_value(CAR(args));
            args = CDR(args);
            let ga = lnumber_value(CAR(args));
            args = CDR(args);
            let ba = lnumber_value(CAR(args));
            let mut addr = addr;
            for _ in 0..256 {
                let mut r = *addr as i32 + ra;
                if r > 255 {
                    r = 255;
                } else if r < 0 {
                    r = 0;
                }
                *addr = r as u8;
                addr = addr.add(1);
                let mut g = *addr as i32 + ga;
                if g > 255 {
                    g = 255;
                } else if g < 0 {
                    g = 0;
                }
                *addr = g as u8;
                addr = addr.add(1);
                let mut b = *addr as i32 + ba;
                if b > 255 {
                    b = 255;
                } else if b < 0 {
                    b = 0;
                }
                *addr = b as u8;
                addr = addr.add(1);
            }
            pal_load(p);
            abuse_clisp_pal_delete(p);
            0
        }
        229 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"object has no view : local_player\0".as_ptr());
                0
            } else {
                *abuse_clisp_v_player_number(v)
            }
        }
        230 => {
            // clisp.c:1900-1911
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"object has no view : local_player\0".as_ptr());
            } else {
                let x = lnumber_value(CAR(args));
                if x < 0 || x >= total_weapons {
                    lbreak(b"weapon out of range (%d)\n\0".as_ptr(), x);
                    exit(0);
                }
                *abuse_clisp_v_current_weapon(v) = x;
            }
            0
        }
        231 => {
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"object has no view : local_player\0".as_ptr());
                0
            } else {
                abuse_clisp_v_has_weapon(v, lnumber_value(CAR(args)))
            }
        }
        232 => {
            ambient_ramp = ambient_ramp.wrapping_add(lnumber_value(CAR(args)) as i16);
            0
        }
        233 => {
            // clisp.c:1923-1924
            let mut x = 0;
            let mut v = player_list;
            while !v.is_null() {
                v = *abuse_clisp_v_next(v);
                x += 1;
            }
            x
        }
        234 => {
            // clisp.c:1926-1939
            let x1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let x2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let c = lnumber_value(CAR(args));
            args = lcdr(args);
            let s = lnumber_value(CAR(args));
            let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i32, 0i32, 0i32, 0i32);
            g_game_to_mouse(the_game, x1, y1, current_view, &raw mut cx1, &raw mut cy1);
            g_game_to_mouse(the_game, x2, y2, current_view, &raw mut cx2, &raw mut cy2);
            scatter_line(cx1, cy1, cx2, cy2, c, s);
            1
        }
        235 => {
            if !current_level.is_null() {
                abuse_clisp_lv_tick_counter(current_level)
            } else {
                0
            }
        }
        236 => (!abuse_clisp_o_controller(cur()).is_null()) as i32,
        237 => {
            rand_on = rand_on.wrapping_add(lnumber_value(CAR(args)) as u16);
            1
        }
        238 => abuse_clisp_o_total_frames(cur()),
        239 => {
            lv_to_front(current_level, cur());
            0
        }
        240 => {
            lv_to_back(current_level, cur());
            0
        }
        243 => {
            // clisp.c:1972-1976
            if !(*abuse_clisp_v_next(player_list)).is_null() || abuse_clisp_demo_state(demo_man_ptr()) != abuse_clisp_demo_normal() {
                0
            } else {
                (frame_panic > 10) as i32
            }
        }
        244 => {
            // clisp.c:1979-1992
            let x1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let x2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let y2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let c1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let c2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let s = lnumber_value(CAR(args));
            let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i32, 0i32, 0i32, 0i32);
            g_game_to_mouse(the_game, x1, y1, current_view, &raw mut cx1, &raw mut cy1);
            g_game_to_mouse(the_game, x2, y2, current_view, &raw mut cx2, &raw mut cy2);
            ascatter_line(cx1, cy1, cx2, cy2, c1, c2, s);
            1
        }
        245 => rand_on as i32,
        246 => {
            rand_on = lnumber_value(CAR(args)) as u16;
            0
        }
        247 => {
            // clisp.c:2001-2009
            let cx1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let cy1 = lnumber_value(CAR(args));
            args = lcdr(args);
            let cx2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let cy2 = lnumber_value(CAR(args));
            args = lcdr(args);
            let c1 = lnumber_value(CAR(args));
            im_bar(screen, cx1 as i16, cy1 as i16, cx2 as i16, cy2 as i16, c1 as u8);
            0
        }
        248 => start_argc,
        249 => {
            // clisp.c:2014-2029
            if (sound_avail & MUSIC_INITIALIZED) != 0 {
                let fnp = lstring_value(CAR(args));
                if !current_song.is_null() {
                    if song_playing(current_song) != 0 {
                        song_stop(current_song, 0);
                    }
                    abuse_clisp_delete_song(current_song);
                }
                current_song = abuse_clisp_new_song(fnp);
                song_play(current_song, music_volume as u8); // int -> unsigned char (clisp.c:2026)
                dprintf(b"Playing %s at volume %d\n\0".as_ptr(), fnp, music_volume);
            }
            0
        }
        250 => {
            // clisp.c:2030-2036
            if !current_song.is_null() && song_playing(current_song) != 0 {
                song_stop(current_song, 0);
            }
            if !current_song.is_null() {
                abuse_clisp_delete_song(current_song);
            }
            current_song = null_mut();
            0
        }
        251 => abuse_clisp_o_targetable(cur()),
        252 => {
            abuse_clisp_o_set_targetable(cur(), if CAR(args).is_null() { 0 } else { 1 });
            0
        }
        253 => {
            show_stats();
            0
        }
        262 => {
            g_request_end(the_game);
            0
        }
        263 => {
            abuse_clisp_g_reset_keymap(the_game);
            load_game(1, symbol_str(b"SAVE\0".as_ptr())) // clisp.c:2095 ("shit" comment kept)
        }
        264 => {
            mem_report(b"mem.rep\0".as_ptr() as *mut u8);
            0
        }
        265 => major_version as i32,
        266 => minor_version as i32,
        267 => {
            o_draw_double_tint(cur(), lnumber_value(CAR(args)), lnumber_value(CAR(CDR(args))));
            0
        }
        268 => abuse_clisp_img_width(cash_img(cash_ptr(), lnumber_value(CAR(args)))),
        269 => abuse_clisp_img_height(cash_img(cash_ptr(), lnumber_value(CAR(args)))),
        270 => abuse_clisp_lv_foreground_width(current_level),
        271 => abuse_clisp_lv_foreground_height(current_level),
        272 => abuse_clisp_lv_background_width(current_level),
        273 => abuse_clisp_lv_background_height(current_level),
        274 => get_keycode(lstring_value(CAR(args))),
        275 => {
            // clisp.c:2141-2149
            let id = lnumber_value(CAR(args));
            args = CDR(args);
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            c_target = id;
            if !screen.is_null() {
                abuse_clisp_eh_set_mouse_shape(eh, im_copy(cash_img(cash_ptr(), c_target)), x, y);
            }
            0
        }
        276 => {
            // clisp.c:2150-2154
            if main_net_cfg.is_null() {
                return 0;
            }
            become_server(addr_of_mut!(game_name) as *mut u8)
        }
        277 => {
            // clisp.c:2155-2165
            let fnt = lpointer_value(CAR(args));
            args = CDR(args);
            let x = lnumber_value(CAR(args));
            args = CDR(args);
            let y = lnumber_value(CAR(args));
            args = CDR(args);
            let st = lstring_value(CAR(args));
            args = CDR(args);
            let mut color: i32 = -1;
            if !args.is_null() {
                color = lnumber_value(CAR(args));
            }
            font_put_string(fnt, screen, x, y, st, color);
            0
        }
        278 => abuse_clisp_font_width(lpointer_value(CAR(args))),
        279 => abuse_clisp_font_height(lpointer_value(CAR(args))),
        280 => {
            if !chat.is_null() {
                chat_put_all(chat, lstring_value(CAR(args)));
            }
            0
        }
        281 => {
            // clisp.c:2169-2174
            let v = abuse_clisp_o_controller(cur());
            if v.is_null() {
                lbreak(b"get_player_name : object has no view!\n\0".as_ptr());
            } else {
                strcpy(abuse_clisp_v_name(v), lstring_value(CAR(args)));
            }
            0
        }
        282 => {
            // clisp.c:2175-2183
            let x1 = lnumber_value(CAR(args));
            args = CDR(args);
            let y1 = lnumber_value(CAR(args));
            args = CDR(args);
            let x2 = lnumber_value(CAR(args));
            args = CDR(args);
            let y2 = lnumber_value(CAR(args));
            args = CDR(args);
            let c = lnumber_value(CAR(args));
            im_bar(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16, c as u8);
            0
        }
        283 => {
            // clisp.c:2184-2192
            let x1 = lnumber_value(CAR(args));
            args = CDR(args);
            let y1 = lnumber_value(CAR(args));
            args = CDR(args);
            let x2 = lnumber_value(CAR(args));
            args = CDR(args);
            let y2 = lnumber_value(CAR(args));
            args = CDR(args);
            let c = lnumber_value(CAR(args));
            im_rectangle(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16, c as u8);
            0
        }
        284 => {
            if get_option(lstring_value(CAR(args))) != 0 {
                1
            } else {
                0
            }
        }
        285 => {
            // clisp.c:2199-2206
            let mut cd = [0u8; 100];
            getcwd(cd.as_mut_ptr(), 100);
            let t = change_dir(lstring_value(CAR(args)));
            change_dir(cd.as_mut_ptr());
            t
        }
        286 => {
            if change_dir(lstring_value(CAR(args))) != 0 {
                1
            } else {
                0
            }
        }
        287 => {
            // clisp.c:2213-2220
            let title = CAR(args);
            args = CDR(args);
            let source = CAR(args);
            args = CDR(args);
            let dest = CAR(args);
            args = CDR(args);
            nice_copy(lstring_value(title), lstring_value(source), lstring_value(dest))
        }
        288 => {
            abuse_clisp_g_set_delay(the_game, if !CAR(args).is_null() { 1 } else { 0 });
            0
        }
        289 => {
            set_login(lstring_value(CAR(args)));
            0
        }
        290 => {
            chatting_enabled = 1;
            0
        }
        291 => {
            demo_start = 1;
            0
        }
        292 => {
            if !main_net_cfg.is_null() && abuse_clisp_net_state(main_net_cfg) == abuse_clisp_net_client() {
                1
            } else {
                0
            }
        }
        293 => {
            // clisp.c:2242-2253
            let st = if main_net_cfg.is_null() { -1 } else { abuse_clisp_net_state(main_net_cfg) };
            if !main_net_cfg.is_null() && (st == abuse_clisp_net_client() || st == abuse_clisp_net_server()) {
                let mut v = player_list;
                while !v.is_null() {
                    if *abuse_clisp_v_kills(v) >= abuse_clisp_net_kills(main_net_cfg) {
                        return 1;
                    }
                    v = *abuse_clisp_v_next(v);
                }
                0
            } else {
                0
            }
        }
        294 => {
            // clisp.c:2254-2271
            let mut v = player_list;
            while !v.is_null() {
                let kills = *abuse_clisp_v_kills(v);
                *abuse_clisp_v_tkills(v) = (*abuse_clisp_v_tkills(v)).wrapping_add(kills);
                *abuse_clisp_v_kills(v) = 0;
                let o = cur();
                current_object = *abuse_clisp_v_focus(v);
                eval_function(l_restart_player, null_mut());
                v_reset_player(v);
                abuse_clisp_o_set_aistate(*abuse_clisp_v_focus(v), 0);
                current_object = o;
                v = *abuse_clisp_v_next(v);
            }
            0
        }
        295 => {
            // clisp.c:2272-2277
            strncpy(addr_of_mut!(game_name) as *mut u8, lstring_value(CAR(args)), 50);
            game_name[49] = 0;
            0
        }
        296 => {
            if !main_net_cfg.is_null() {
                abuse_clisp_net_set_min_players(main_net_cfg, lnumber_value(CAR(args)));
            }
            0
        }
        _ => {
            printf(b"Undefined c function %d\n\0".as_ptr(), number);
            0
        }
    }
}

// ---- accessors (were shim/common/tramp_clisp.cc, PLAN 4.5; the rest stays C++ until the new/delete and method phases) ----

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_eh_bright_color(e: *mut c_void) -> i32 { (*(e as *mut crate::types::window_manager::window_manager)).hi }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_eh_dark_color(e: *mut c_void) -> i32 { (*(e as *mut crate::types::window_manager::window_manager)).low }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_eh_font(e: *mut c_void) -> *mut c_void { (*(e as *mut crate::types::window_manager::window_manager)).fnt as *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_eh_medium_color(e: *mut c_void) -> i32 { (*(e as *mut crate::types::window_manager::window_manager)).med }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_eh_set_mouse_shape(e: *mut c_void, im: *mut c_void, x: i32, y: i32) { let ev = (*(e as *mut crate::types::window_manager::window_manager)).eh as *mut crate::types::event_handler::event_handler; crate::ports::mouse::jcmouse_set_shape((*ev).mouse, im as *mut crate::types::image::image, -x, -y); }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_font_height(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).th }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_font_width(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).tl }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_g_first_view(g: *mut c_void) -> *mut c_void { (*(g as *mut crate::types::game::game)).first_view as *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_g_key_down(g: *mut c_void, k: i32) -> i32 { ((*(g as *mut crate::types::game::game)).keymap[(k / 8) as usize] as i32) & (1 << (k % 8)) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_g_zoom(g: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(g as *mut crate::types::game::game)).zoom) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_img_height(im: *mut c_void) -> i32 { (*(im as *mut crate::types::image::image)).h as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_img_width(im: *mut c_void) -> i32 { (*(im as *mut crate::types::image::image)).w as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_l_inner_radius(l: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(l as *mut crate::types::light_source::light_source)).inner_radius) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_l_outer_radius(l: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(l as *mut crate::types::light_source::light_source)).outer_radius) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_l_x(l: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(l as *mut crate::types::light_source::light_source)).x) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_l_xshift(l: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(l as *mut crate::types::light_source::light_source)).xshift) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_l_y(l: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(l as *mut crate::types::light_source::light_source)).y) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_l_yshift(l: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(l as *mut crate::types::light_source::light_source)).yshift) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_net_client() -> i32 { 2 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_net_kills(n: *mut c_void) -> i32 { (*(n as *mut crate::types::net_configuration::net_configuration)).kills as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_net_server() -> i32 { 1 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_net_set_min_players(n: *mut c_void, v: i32) { (*(n as *mut crate::types::net_configuration::net_configuration)).min_players = v as i8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_net_state(n: *mut c_void) -> i32 { (*(n as *mut crate::types::net_configuration::net_configuration)).state }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_aistate(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Aistate as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_aistate_time_get(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Aistate_time as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_aistate_time_set(o: *mut c_void, t: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Aistate_time = t as u16; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_aitype(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Aitype as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_controller(o: *mut c_void) -> *mut c_void { (*(o as *mut crate::types::simple_object::game_object)).base.Controller as *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fade_count(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fade_count as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fade_dir(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fade_dir as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fx(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fx as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fxacel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fxacel as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fxvel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fxvel as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fy(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fy as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fyacel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fyacel as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_fyvel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Fyvel as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_get_fun(ct: *mut c_void, which: i32) -> *mut c_void { crate::ports::objects::get_fun(ct as *mut crate::types::character_type::character_type, which as usize) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_get_object(o: *mut c_void, i: i32) -> *mut c_void { crate::ports::ant::abuse_ant_get_object(o, i) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_gravity(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.grav_on as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_hp(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Hp as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_keep_ai_info(o: *mut c_void) -> i32 { 1 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_morph_status(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.mc as usize as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_picture_width(o: *mut c_void) -> i32 { (*crate::ports::objects::go_picture(o as *mut crate::types::simple_object::game_object)).w as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_aistate(o: *mut c_void, s: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Aistate = s as u16; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fade_count(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fade_count = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fade_dir(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fade_dir = v as i8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fx(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fx = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fxacel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fxacel = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fxvel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fxvel = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fy(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fy = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fyacel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fyacel = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_fyvel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Fyvel = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_gravity(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.grav_on = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_hp(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Hp = v as u16; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_targetable(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.targetable_on = v as u8; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_xacel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Xacel = v; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_xvel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Xvel = v; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_yacel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Yacel = v; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_set_yvel(o: *mut c_void, v: i32) { (*(o as *mut crate::types::simple_object::game_object)).base.Yvel = v; }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_targetable(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.targetable_on as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_total_frames(o: *mut c_void) -> i32 { (*crate::ports::objects::go_current_sequence(o as *mut crate::types::simple_object::game_object)).total }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_total_lights(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.tlights as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_total_objects(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.tobjs as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_xacel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Xacel }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_xvel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Xvel }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_yacel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Yacel }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_yvel(o: *mut c_void) -> i32 { (*(o as *mut crate::types::simple_object::game_object)).base.Yvel }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_pal_addr(p: *mut c_void) -> *mut u8 { (*(p as *mut crate::types::image::palette)).pal as *mut u8 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_seq_length(seq: *mut c_void) -> i32 { (*(seq as *mut crate::types::sequence::sequence)).total }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_ambient(v: *mut c_void) -> *mut i16 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).ambient) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_b1_suggestion(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).b1_suggestion) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_b2_suggestion(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).b2_suggestion) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_b3_suggestion(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).b3_suggestion) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_current_weapon(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).current_weapon) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_cx1(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).cx1) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_cx2(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).cx2) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_cy1(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).cy1) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_cy2(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).cy2) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_draw_solid(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).draw_solid) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_focus(v: *mut c_void) -> *mut *mut c_void { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).focus) as *mut *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_freeze_time(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).freeze_time) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_has_weapon(v: *mut c_void, w: i32) -> i32 { ((*(v as *mut crate::types::view::view)).god != 0 || *(*(v as *mut crate::types::view::view)).weapons.add(w as usize) != -1) as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_key_down(v: *mut c_void, k: i32) -> i32 { ((*(v as *mut crate::types::view::view)).keymap[(k / 8) as usize] as i32) & (1 << (k % 8)) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_kills(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).kills) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_last_y(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).last_y) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_name(v: *mut c_void) -> *mut u8 { (*(v as *mut crate::types::view::view)).name.as_mut_ptr() as *mut u8 }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_next(v: *mut c_void) -> *mut *mut c_void { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).next) as *mut *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_no_xleft(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).no_xleft) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_no_xright(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).no_xright) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_no_ybottom(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).no_ybottom) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_no_ytop(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).no_ytop) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_player_number(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).player_number) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_pointer_x(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).pointer_x) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_pointer_y(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).pointer_y) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_secrets(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).secrets) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_shift_down(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).shift_down) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_shift_right(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).shift_right) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_tkills(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).tkills) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_tsecrets(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).tsecrets) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_x_suggestion(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).x_suggestion) }

#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_v_y_suggestion(v: *mut c_void) -> *mut i32 { core::ptr::addr_of_mut!((*(v as *mut crate::types::view::view)).y_suggestion) }

// ---- the forwards of tramp_clisp.cc, now in Rust. `new X(args)` is operator new plus the exported constructor;
// `new event()` value-initialises, so the block is zeroed; inline accessors read the fields directly.
extern "C" {
    #[link_name = "_ZN14character_typeC1EPvS0_"] fn clisp_ct_ctor(this: *mut c_void, args: *mut c_void, sym: *mut c_void);
    #[link_name = "_ZN5levelC1EiiPc"] fn clisp_level_ctor(this: *mut c_void, w: i32, h: i32, name: *const u8);
    #[link_name = "_ZN5levelD1Ev"] fn clisp_level_dtor(this: *mut c_void);
    #[link_name = "_ZN4songC1EPc"] fn clisp_song_ctor(this: *mut c_void, fn_: *mut u8);
    #[link_name = "_ZN4songD1Ev"] fn clisp_song_dtor(this: *mut c_void);
    #[link_name = "_ZN14spec_directoryC1EP5bFILE"] fn clisp_sd_ctor(this: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN14spec_directoryD1Ev"] fn clisp_sd_dtor(this: *mut c_void);
    #[link_name = "_ZN7paletteC1EP10spec_entryP5bFILE"] fn clisp_palette_ctor(this: *mut c_void, se: *mut c_void, fp: *mut c_void);
    #[link_name = "_ZN12color_filterC1EP10spec_entryP5bFILE"] fn clisp_cf_ctor(this: *mut c_void, se: *mut c_void, fp: *mut c_void);
}

unsafe fn abuse_clisp_o_get_light(o: Ptr, i: i32) -> Ptr {
    let so = o as *mut crate::types::simple_object::simple_object;
    if i >= (*so).tlights as i32 {
        lbreak(b"bad x for light\n\0".as_ptr());
        exit(0);
    }
    *(*so).lights.add(i as usize) as Ptr
}
/// jrandom(x) is jrand() % x; jrand() is rtable[rand_on++ & 1023] (jrand.hpp).
unsafe fn abuse_clisp_jrandom(x: i32) -> i32 {
    let idx = (rand_on & 1023) as usize;
    rand_on = rand_on.wrapping_add(1);
    (rtable[idx] as i32) % x
}
unsafe fn abuse_clisp_new_character_type(args: Ptr, sym: Ptr) -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::character_type::character_type>() as u32);
    clisp_ct_ctor(p, args, sym);
    p
}
unsafe fn abuse_clisp_lv_name(l: Ptr) -> *mut u8 { (*(l as *mut crate::types::level::level)).Name as *mut u8 }
unsafe fn abuse_clisp_lv_foreground_width(l: Ptr) -> i32 { (*(l as *mut crate::types::level::level)).fg_width as i32 }
unsafe fn abuse_clisp_lv_foreground_height(l: Ptr) -> i32 { (*(l as *mut crate::types::level::level)).fg_height as i32 }
unsafe fn abuse_clisp_lv_background_width(l: Ptr) -> i32 { (*(l as *mut crate::types::level::level)).bg_width as i32 }
unsafe fn abuse_clisp_lv_background_height(l: Ptr) -> i32 { (*(l as *mut crate::types::level::level)).bg_height as i32 }
/// level::put_fg / put_bg: *(map + x + y*width) = tile (no bounds check in C++)
unsafe fn abuse_clisp_lv_put_fg(l: Ptr, x: i32, y: i32, t: i32) {
    let lv = l as *mut crate::types::level::level;
    *(*lv).map_fg.offset((x + y * (*lv).fg_width as i32) as isize) = t as u16;
}
unsafe fn abuse_clisp_lv_put_bg(l: Ptr, x: i32, y: i32, t: i32) {
    let lv = l as *mut crate::types::level::level;
    *(*lv).map_bg.offset((x + y * (*lv).bg_width as i32) as isize) = t as u16;
}
/// level::get_fg: fgvalue(tile) = tile & 0x3fff inside the map, 0 outside
unsafe fn abuse_clisp_lv_get_fg(l: Ptr, x: i32, y: i32) -> i32 {
    let lv = l as *mut crate::types::level::level;
    if x >= 0 && y >= 0 && x < (*lv).fg_width as i32 && y < (*lv).fg_height as i32 {
        (*(*lv).map_fg.offset((x + y * (*lv).fg_width as i32) as isize) & 0x3fff) as i32
    } else {
        0
    }
}
/// level::get_bg: the tile inside the map, 0 outside
unsafe fn abuse_clisp_lv_get_bg(l: Ptr, x: i32, y: i32) -> i32 {
    let lv = l as *mut crate::types::level::level;
    if x >= 0 && y >= 0 && x < (*lv).bg_width as i32 && y < (*lv).bg_height as i32 {
        *(*lv).map_bg.offset((x + y * (*lv).bg_width as i32) as isize) as i32
    } else {
        0
    }
}
unsafe fn abuse_clisp_lv_tick_counter(l: Ptr) -> i32 { (*(l as *mut crate::types::level::level)).ctick as i32 }
unsafe fn abuse_clisp_new_level(w: i32, h: i32, name: *const u8) -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::level::level>() as u32);
    clisp_level_ctor(p, w, h, name);
    p
}
unsafe fn abuse_clisp_delete_level(l: Ptr) {
    if !l.is_null() { clisp_level_dtor(l); crate::ports::jmalloc::operator_delete(l) }
}
unsafe fn abuse_clisp_g_reset_keymap(g: Ptr) { (*(g as *mut crate::types::game::game)).keymap = [0; 64] }
unsafe fn abuse_clisp_g_set_delay(g: Ptr, on: i32) { (*(g as *mut crate::types::game::game)).no_delay = (on == 0) as i32 }
unsafe fn abuse_clisp_dir_set_text_region(d: Ptr, x1: i32, y1: i32, x2: i32, y2: i32) {
    let dr = d as *mut crate::types::director::director;
    (*dr).tleft = x1; (*dr).ttop = y1; (*dr).tright = x2; (*dr).tbottom = y2;
}
unsafe fn abuse_clisp_dir_set_frame_speed(d: Ptr, v: i32) { (*(d as *mut crate::types::director::director)).frame_speed = v }
unsafe fn abuse_clisp_dir_set_scroll_speed(d: Ptr, v: i32) { (*(d as *mut crate::types::director::director)).scroll_speed = v }
unsafe fn abuse_clisp_dir_set_pan_speed(d: Ptr, v: i32) { (*(d as *mut crate::types::director::director)).pan_speed = v }
unsafe fn abuse_clisp_dir_set_pan(d: Ptr, x: i32, y: i32, z: i32) {
    let dr = d as *mut crate::types::director::director;
    (*dr).pan_xv = x; (*dr).pan_yv = y; (*dr).pan_steps = z;
}
unsafe fn abuse_clisp_demo_state(d: Ptr) -> i32 { (*(d as *mut crate::types::demo_manager::demo_manager)).state }
/// demo_manager::NORMAL is the first enumerator
unsafe fn abuse_clisp_demo_normal() -> i32 { 0 }
unsafe fn abuse_clisp_pal_delete(p: Ptr) { crate::ports::palette::palette_d0(p) }
unsafe fn abuse_clisp_new_palette(se: Ptr, fp: Ptr) -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::image::palette>() as u32);
    clisp_palette_ctor(p, se, fp);
    p
}
/// color_table[r*32*32 + g*32 + b]; color_table is the first member
unsafe fn abuse_clisp_cf_lookup(cf: Ptr, r: i32, g: i32, b: i32) -> i32 {
    let table = *(cf as *mut *mut u8);
    *table.offset((r * 32 * 32 + g * 32 + b) as isize) as i32
}
/// ~color_filter() { jfree(color_table); }, then operator delete
unsafe fn abuse_clisp_cf_delete(cf: Ptr) {
    if cf.is_null() { return }
    crate::ports::jmalloc::jfree(*(cf as *mut *mut u8) as Ptr);
    crate::ports::jmalloc::operator_delete(cf)
}
unsafe fn abuse_clisp_new_color_filter(se: Ptr, fp: Ptr) -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::filter::color_filter>() as u32);
    clisp_cf_ctor(p, se, fp);
    p
}
unsafe fn abuse_clisp_new_song(fn_: *mut u8) -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::sound::song>() as u32);
    clisp_song_ctor(p, fn_);
    p
}
unsafe fn abuse_clisp_delete_song(s: Ptr) {
    if !s.is_null() { clisp_song_dtor(s); crate::ports::jmalloc::operator_delete(s) }
}
unsafe fn abuse_clisp_new_spec_directory(fp: Ptr) -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::specs::spec_directory>() as u32);
    clisp_sd_ctor(p, fp);
    p
}
unsafe fn abuse_clisp_delete_spec_directory(sd: Ptr) {
    if !sd.is_null() { clisp_sd_dtor(sd); crate::ports::jmalloc::operator_delete(sd) }
}
/// bFILE::open_failure (slot 6) and the virtual deleting destructor (slot 9)
unsafe fn abuse_clisp_bfile_open_failure(fp: Ptr) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> i32>(fp, 6)(fp)
}
unsafe fn abuse_clisp_bfile_delete(fp: Ptr) {
    if !fp.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(fp, 9)(fp) }
}
unsafe fn abuse_clisp_new_time_marker() -> Ptr {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::time_marker::time_marker>() as u32);
    crate::ports::timing::time_marker_ctor_c1(p as *mut crate::types::time_marker::time_marker);
    p
}
unsafe fn abuse_clisp_delete_time_marker(t: Ptr) { if !t.is_null() { crate::ports::jmalloc::operator_delete(t) } }
/// `new event()` value-initialises: zero the block
unsafe fn abuse_clisp_new_event() -> Ptr {
    let n = size_of::<crate::types::event::event>();
    let p = crate::ports::jmalloc::operator_new(n as u32);
    core::ptr::write_bytes(p as *mut u8, 0, n);
    p
}
unsafe fn abuse_clisp_delete_event(e: Ptr) { if !e.is_null() { crate::ports::jmalloc::operator_delete(e) } }
