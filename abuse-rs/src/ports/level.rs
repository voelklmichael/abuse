//! abuse/src/level.c -- literal port of class level (map, object list, save/load, collision helpers),
//! area_controller's constructor and the free functions calc_bgsize / locate_var / get_prof_assoc_filename.
//!
//! The constructors and destructor of `level` and the constructor of `area_controller` are C++
//! forwarders in shim/level.cc (they call abuse_level_ctor_file / _ctor_size / _dtor / _area_ctor).
//! Members of classes that stay in C++ (game_object inline methods, image, fonts, game, song, view's
//! new/delete, spec_entry...) are read through shim/common/tramp_level.cc or called by their mangled
//! names (nm of the baseline level.o). `level_go` (types/level.rs) is the minimal file-local layout of
//! game_object (simple_object + next/next_active/lvars).
//!
//! Notes that matter for bit-exactness (checked against the disassembly of the real level.o):
//! - no floating point anywhere in level.c;
//! - get_object/get_light keep the C++ inline's `lbreak("bad x for ..."); exit(0)` bounds check;
//! - preserved C++ bugs: see the comments tagged "C++ BUG".
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_assignments, unused_variables, unused_mut, clashing_extern_declarations)]
use crate::types::bfile::bFILE;
use crate::types::boundary::boundary;
use crate::types::character_type::character_type;
use crate::types::cons_cell::cons_cell;
use crate::types::figure::figure;
use crate::types::foretile::foretile;
use crate::types::level::{area_controller, level, level_go as go};
use crate::types::sequence::sequence;
use crate::types::spec_entry::spec_entry;
use crate::types::specs::spec_directory;
use crate::types::view::view;
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{addr_of, addr_of_mut, null_mut};

type P = *mut c_void;
type CS = *mut i8;

macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *mut i8
    };
}

// level.hpp / objects.hpp / extend.hpp / chars.hpp constants
const SPEC_IMAGE: u8 = 4;
const SPEC_GRUE_FGMAP: u8 = 18;
const SPEC_GRUE_BGMAP: u8 = 19;
const SPEC_DATA_ARRAY: u8 = 20;
const RC_C: i32 = 0;
const RC_S: i32 = 1;
const RC_L: i32 = 2;
const FLAG_JUST_HIT: i32 = 1;
const FLAG_JUST_BLOCKED: i32 = 2;
const KNOWN_FLAG: u8 = 8;
const CFLAG_HURTABLE: i32 = 4;
const CFLAG_PUSHABLE: i32 = 5;
const CFLAG_CAN_BLOCK: i32 = 3;
const CFLAG_ADD_FRONT: i32 = 7;
const dead: i32 = 0;
const dieing: i32 = 1;
const stopped: i32 = 2;
const MAX_STATE: i32 = 11;
const TOTAL_OBJECT_VARS: i32 = 28;
const start_hp: i32 = 0;
const SUSPEND_MODE: i32 = 256;
const MAP_MODE: i32 = 512;
const TMP_SPACE: i32 = 1;
const BLACK: i32 = 0;
const ASPECT: i32 = 4;

#[repr(C)]
pub struct object_node {
    pub me: *mut go,
    pub next: *mut object_node,
}

#[repr(C)]
pub struct obj_desc {
    pub name: CS,
    pub type_: i32,
}

#[no_mangle]
pub static mut current_level: *mut level = null_mut(); // level.c:28
#[no_mangle]
pub static mut last_tile_hit_x: i32 = 0; // level.c:2586
#[no_mangle]
pub static mut last_tile_hit_y: i32 = 0;
#[no_mangle]
pub static mut rcheck: *mut bFILE = null_mut(); // level.c:592
#[no_mangle]
pub static mut rcheck_lp: *mut bFILE = null_mut();

extern "C" {
    // libc
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn strcpy(d: *mut i8, s: *const i8) -> *mut i8;
    fn strlen(s: *const i8) -> usize;
    fn strstr(a: *const i8, b: *const i8) -> *mut i8;
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;
    fn chmod(path: *const i8, mode: u32) -> i32;
    fn unlink(path: *const i8) -> i32;
    fn fclose(fp: *mut c_void) -> i32;
    fn exit(code: i32) -> !;
    fn __sprintf_chk(s: *mut i8, flag: i32, slen: usize, fmt: *const i8, ...) -> i32;
    fn __fprintf_chk(fp: *mut c_void, flag: i32, fmt: *const i8, ...) -> i32;
    fn lbreak(fmt: *const i8, ...);
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const i8, ...);

    // globals
    static mut the_game: P;
    static mut eh: P;
    static mut screen: P;
    static mut pal: P;
    static mut dev: i32;
    static mut dev_cont: P;
    static mut cash: u8;
    static mut default_simple: u8;
    static mut current_object: *mut go;
    static mut current_view: *mut view;
    static mut player_list: *mut view;
    static mut figures: *mut *mut character_type;
    static mut object_names: *mut *mut i8;
    static mut total_objects: i32;
    static mut state_names: [*mut i8; 11];
    static mut object_descriptions: [obj_desc; 28];
    static mut current_start_type: u16;
    static mut start_position_type: u16;
    static mut backtiles: *mut i32;
    static mut foretiles: *mut i32;
    static mut nbacktiles: i32;
    static mut nforetiles: i32;
    static mut f_wid: i32;
    static mut f_hi: i32;
    static mut stat_man: *mut c_void; // status.hpp
    static mut bg_xmul: i32;
    static mut bg_xdiv: i32;
    static mut bg_ymul: i32;
    static mut bg_ydiv: i32;
    static mut shutdown_lighting: i16;
    static mut shutdown_lighting_value: i16;
    static mut massive_frame_panic: i32;
    static mut morph_sel_frame_color: i32;
    static mut music_volume: i32;
    static mut current_song: P;
    static mut total_weapons: i32;
    static mut rand_on: u16;
    static mut rtable: [u16; 1024];
    static mut sshot_fcount: i32;
    static mut screen_shot_on: i32;
    static mut l_undefined: P;
    static mut l_empty_cache: P;
    static mut l_keep_backup: P;

    // lisp
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(p: P) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(p: P) -> CS;
    #[link_name = "_Z11symbol_namePv"]
    fn symbol_name(p: P) -> P;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(p: P) -> P;
    #[link_name = "_Z15symbol_functionPv"]
    fn symbol_function(p: P) -> P;
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(s: CS) -> CS;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(s: CS) -> P;
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function(sym: P, args: P) -> P;
    #[link_name = "_Z9mark_heapi"]
    fn mark_heap(heap: i32) -> P;
    #[link_name = "_Z12restore_heapPvi"]
    fn restore_heap(val: P, heap: i32);
    #[link_name = "_Z10lisp_atan2ll"]
    fn lisp_atan2(dy: i32, dx: i32) -> i32;

    // memory / files
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what: CS) -> P;
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: P, size: i32, what: CS) -> P;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: P);
    #[link_name = "_Znwj"]
    fn operator_new(n: u32) -> P;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: CS, mode: CS) -> *mut bFILE;
    #[link_name = "_Z9open_FILEPcS_"]
    fn open_FILE(name: CS, mode: CS) -> *mut c_void;
    fn abuse_bfile_open_failure(f: *mut bFILE) -> i32;
    fn abuse_bfile_delete(f: *mut bFILE);
    fn abuse_bfile_file_size(f: *mut bFILE) -> i32;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bf_read_short(f: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_longEv"]
    fn bf_read_long(f: *mut bFILE) -> u32;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bf_read_byte(f: *mut bFILE) -> u8;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bf_read(f: *mut bFILE, buf: P, n: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bf_write(f: *mut bFILE, buf: P, n: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bf_seek(f: *mut bFILE, off: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE10write_byteEh"]
    fn bf_write_byte(f: *mut bFILE, x: u8);
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bf_write_short(f: *mut bFILE, x: u16);
    #[link_name = "_ZN5bFILE10write_longEm"]
    fn bf_write_long(f: *mut bFILE, x: u32);
    #[link_name = "_ZN14spec_directoryC1Ev"]
    fn sd_ctor(this: *mut spec_directory);
    #[link_name = "_ZN14spec_directoryD1Ev"]
    fn sd_dtor(this: *mut spec_directory);
    #[link_name = "_ZN14spec_directory4findEPc"]
    fn sd_find(this: *mut spec_directory, name: CS) -> *mut spec_entry;
    #[link_name = "_ZN14spec_directory11add_by_handEP10spec_entry"]
    fn sd_add_by_hand(this: *mut spec_directory, e: *mut spec_entry);
    #[link_name = "_ZN14spec_directory12calc_offsetsEv"]
    fn sd_calc_offsets(this: *mut spec_directory);
    #[link_name = "_ZN14spec_directory5writeEPc"]
    fn sd_write(this: *mut spec_directory, name: CS) -> *mut bFILE;
    #[link_name = "_ZN14spec_directory14delete_entriesEv"]
    fn sd_delete_entries(this: *mut spec_directory);

    // game_object (objects.c) and simple_object (extend.c)
    #[link_name = "_Z6createillii"]
    fn create(ty: i32, x: i32, y: i32, skip_constructor: i32, aitype: i32) -> *mut go;
    #[link_name = "_Z9clear_tmpv"]
    fn clear_tmp();
    #[link_name = "_Z18delete_object_listP11object_node"]
    fn delete_object_list(l: *mut object_node);
    #[link_name = "_Z24object_to_number_in_listP11game_objectP11object_node"]
    fn object_to_number_in_list(o: *mut go, l: *mut object_node) -> i32;
    #[link_name = "_Z24number_to_object_in_listlP11object_node"]
    fn number_to_object_in_list(x: i32, l: *mut object_node) -> *mut go;
    #[link_name = "_Z12RC_type_sizei"]
    fn RC_type_size(t: i32) -> i32;
    #[link_name = "_ZN11game_object10morph_intoEiPFviEii"]
    fn go_morph_into(o: *mut go, ty: i32, f: P, anneal: i32, frames: i32);
    #[link_name = "_ZN11game_object10push_rangeEv"]
    fn go_push_range(o: *mut go) -> i32;
    #[link_name = "_ZN11game_object13picture_spaceERlS0_S0_S0_"]
    fn go_picture_space(o: *mut go, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32);
    #[link_name = "_ZN11game_object13reduced_stateEv"]
    fn go_reduced_state(o: *mut go) -> i32;
    #[link_name = "_ZN11game_object13reload_notifyEv"]
    fn go_reload_notify(o: *mut go);
    #[link_name = "_ZN11game_object4drawEv"]
    fn go_draw(o: *mut go);
    #[link_name = "_ZN11game_object4moveEiii"]
    fn go_move(o: *mut go, cx: i32, cy: i32, button: i32) -> i32;
    #[link_name = "_ZN11game_object6decideEv"]
    fn go_decide(o: *mut go) -> i32;
    #[link_name = "_ZN11game_object8map_drawEv"]
    fn go_map_draw(o: *mut go);
    #[link_name = "_ZN11game_object8try_moveEllRlS0_i"]
    fn go_try_move(o: *mut go, x: i32, y: i32, xv: *mut i32, yv: *mut i32, checks: i32) -> *mut go;
    #[link_name = "_ZN11game_object8x_centerEv"]
    fn go_x_center(o: *mut go) -> i32;
    #[link_name = "_ZN11game_object9add_powerEi"]
    fn go_add_power(o: *mut go, amount: i32);
    #[link_name = "_ZN11game_object9do_damageEiPS_llll"]
    fn go_do_damage(o: *mut go, amount: i32, from: *mut go, hitx: i32, hity: i32, pxv: i32, pyv: i32);
    #[link_name = "_ZN11game_object9set_stateE15character_statei"]
    fn go_set_state(o: *mut go, s: i32, frame_direction: i32);
    #[link_name = "_ZN13simple_object10add_objectEP11game_object"]
    fn so_add_object(o: *mut go, other: *mut go);
    #[link_name = "_ZN13simple_object13remove_objectEP11game_object"]
    fn so_remove_object(o: *mut go, other: *mut go);
    #[link_name = "_ZN13simple_object9add_lightEP12light_source"]
    fn so_add_light(o: *mut go, l: P);
    #[link_name = "_ZN13simple_object12remove_lightEP12light_source"]
    fn so_remove_light(o: *mut go, l: P);
    #[link_name = "_ZN13simple_object10total_varsEv"]
    fn so_total_vars(o: *mut c_void) -> i32;
    #[link_name = "_ZN13simple_object8var_nameEi"]
    fn so_var_name(o: *mut c_void, x: i32) -> CS;
    #[link_name = "_ZN13simple_object7set_varEim"]
    fn so_set_var(o: *mut go, x: i32, v: u32);
    #[link_name = "_ZN13simple_object7get_varEi"]
    fn so_get_var(o: *mut go, x: i32) -> i32;
    #[link_name = "_ZN14character_type12get_sequenceE15character_state"]
    fn ct_get_sequence(t: *mut character_type, s: i32) -> *mut sequence;
    #[link_name = "_ZN14character_type8cache_inEv"]
    fn ct_cache_in(t: *mut character_type) -> i32;
    #[link_name = "_Z11get_abilityi7ability"]
    fn get_ability(who: i32, a: i32) -> i32;

    // view / game / lights / misc
    #[link_name = "_ZN4view12local_playerEv"]
    fn view_local_player(v: *mut view) -> i32;
    #[link_name = "_ZN4view18configure_for_areaEP15area_controller"]
    fn view_configure_for_area(v: *mut view, a: *mut area_controller);
    #[link_name = "_ZN4view18get_view_var_valueEi"]
    fn view_get_view_var_value(v: *mut view, n: i32) -> i32;
    #[link_name = "_ZN4view18set_view_var_valueEil"]
    fn view_set_view_var_value(v: *mut view, n: i32, x: i32) -> i32;
    #[link_name = "_ZN4viewC1EP11game_objectPS_i"]
    fn view_ctor(v: *mut view, focus: *mut go, next: *mut view, number: i32);
    #[link_name = "_ZN4view8x_centerEv"]
    fn view_x_center(v: *mut view) -> i32;
    #[link_name = "_ZN4view8y_centerEv"]
    fn view_y_center(v: *mut view) -> i32;
    #[link_name = "_Z18make_player_onodesi"]
    fn make_player_onodes(player_num: i32) -> *mut object_node;
    #[link_name = "_Z15total_view_varsv"]
    fn total_view_vars() -> i32;
    #[link_name = "_Z17get_view_var_namei"]
    fn get_view_var_name(n: i32) -> CS;
    #[link_name = "_Z23recalc_local_view_spacev"]
    fn recalc_local_view_space();
    #[link_name = "_ZN4game9show_helpEPc"]
    fn game_show_help(g: P, st: CS);
    #[link_name = "_ZN4game13game_to_mouseEllP4viewRlS2_"]
    fn game_game_to_mouse(g: P, x: i32, y: i32, v: *mut view, mx: *mut i32, my: *mut i32);
    #[link_name = "_ZN12dev_controll21notify_deleted_objectEP11game_object"]
    fn dev_notify_deleted_object(d: P, o: *mut go);
    #[link_name = "_Z11read_lightsP14spec_directoryP5bFILEPc"]
    fn read_lights(sd: *mut spec_directory, fp: *mut bFILE, name: CS);
    #[link_name = "_Z12write_lightsP5bFILE"]
    fn write_lights(fp: *mut bFILE);
    #[link_name = "_Z14add_light_specP14spec_directoryPc"]
    fn add_light_spec(sd: *mut spec_directory, name: CS);
    #[link_name = "_Z15light_to_numberP12light_source"]
    fn light_to_number(l: P) -> i32;
    #[link_name = "_Z15number_to_lightl"]
    fn number_to_light(x: i32) -> P;
    #[link_name = "_Z12delete_lightP12light_source"]
    fn delete_light(l: P);
    #[link_name = "_Z17delete_all_lightsv"]
    fn delete_all_lights();
    #[link_name = "_Z13delete_panimsv"]
    fn delete_panims();
    #[link_name = "_Z11tick_panimsv"]
    fn tick_panims();
    #[link_name = "_Z9profilingv"]
    fn profiling() -> i32;
    #[link_name = "_Z13profile_resetv"]
    fn profile_reset();
    #[link_name = "_ZN5level16check_collisionsEv"]
    fn level_check_collisions(l: *mut level);
    #[link_name = "_Z17setback_intersectllRlS_lllll"]
    fn setback_intersect(x1: i32, y1: i32, x2: *mut i32, y2: *mut i32, xp1: i32, yp1: i32, xp2: i32, yp2: i32, inside: i32) -> i32;
    #[link_name = "_Z9write_PCXP5imageP7palettePc"]
    fn write_PCX(im: P, pal: P, name: CS) -> i32;
    #[link_name = "_Z9scale_putP5imageS0_iiss"]
    fn scale_put(im: P, dst: P, x: i32, y: i32, w: i16, h: i16);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(im: P, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image9rectangleEssssh"]
    fn image_rectangle(im: P, x1: i16, y1: i16, x2: i16, y2: i16, c: u8);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(im: P, color: i16);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(f: P, im: P, x: i32, y: i32, st: CS, color: i32);
    #[link_name = "_ZN4song4playEh"]
    fn song_play(s: P, volume: u8);
    #[link_name = "_ZN4song4stopEl"]
    fn song_stop(s: P, fadeout: i32);
    #[link_name = "_ZN10cache_list9prof_sizeEv"]
    fn cache_prof_size(c: P) -> i32;
    #[link_name = "_ZN10cache_list10prof_writeEP5bFILE"]
    fn cache_prof_write(c: P, fp: *mut bFILE);
    #[link_name = "_ZN10cache_list20load_cache_prof_infoEPcP5level"]
    fn cache_load_cache_prof_info(c: P, name: CS, l: *mut level);

    // shim/common/tramp_level.cc
    fn abuse_level_go_picture_height(o: *mut go) -> i32;
}

// ---------------------------------------------------------------------------------------------
// inline C++ helpers (extend.hpp / objects.hpp / level.hpp / view.hpp)

#[inline(always)]
unsafe fn abs(x: i32) -> i32 {
    x.wrapping_abs()
}
#[inline(always)]
unsafe fn jrand() -> u16 {
    // jrand.hpp: rtable[(rand_on++)&(RAND_TABLE_SIZE-1)]
    let r = rand_on;
    rand_on = r.wrapping_add(1);
    (*addr_of!(rtable))[(r & 1023) as usize]
}
#[inline(always)]
unsafe fn cflag(otype: u16, f: i32) -> i32 {
    // chars.hpp get_cflag: cflags&(1<<name)
    ((**figures.add(otype as usize)).cflags as i32) & (1 << f)
}
#[inline(always)]
unsafe fn can_block(o: *mut go) -> i32 {
    cflag((*o).base.otype, CFLAG_CAN_BLOCK)
}
#[inline(always)]
unsafe fn hurtable(o: *mut go) -> i32 {
    cflag((*o).base.otype, CFLAG_HURTABLE)
}
#[inline(always)]
unsafe fn pushable(o: *mut go) -> i32 {
    cflag((*o).base.otype, CFLAG_PUSHABLE)
}
#[inline(always)]
unsafe fn total_objects_of(o: *mut go) -> i32 {
    (*o).base.tobjs as i32
}
#[inline(always)]
unsafe fn total_lights_of(o: *mut go) -> i32 {
    (*o).base.tlights as i32
}
/// extend.hpp get_object (inline, with its bounds check)
unsafe fn get_object(o: *mut go, x: i32) -> *mut go {
    if x >= (*o).base.tobjs as i32 {
        lbreak(cs!("bad x for object\n"));
        exit(0);
    }
    *((*o).base.objs as *mut *mut go).add(x as usize)
}
/// extend.hpp get_light (inline, with its bounds check)
unsafe fn get_light(o: *mut go, x: i32) -> P {
    if x >= (*o).base.tlights as i32 {
        lbreak(cs!("bad x for light\n"));
        exit(0);
    }
    *((*o).base.lights as *mut P).add(x as usize)
}
#[inline(always)]
unsafe fn is_playable(o: *mut go) -> i32 {
    hurtable(o)
}
#[inline(always)]
unsafe fn vfocus(v: *mut view) -> *mut go {
    (*v).focus as *mut go
}
/// view.hpp has_weapon: god || (weapons[weapon_type]!=-1)
#[inline(always)]
unsafe fn has_weapon(v: *mut view, weapon_type: i32) -> i32 {
    ((*v).god != 0 || *(*v).weapons.add(weapon_type as usize) != -1) as i32
}
/// the_game->first_view
#[inline(always)]
unsafe fn first_view() -> *mut view {
    abuse_level_game_first_view()
}
/// the_game->show_help
#[inline(always)]
unsafe fn show_help(msg: CS) {
    game_show_help(the_game, msg)
}
#[inline(always)]
unsafe fn state_of(o: *mut go) -> i32 {
    (*o).base.state
}
/// jmalloc(count*size) where the C++ passes an `int` product
#[inline(always)]
unsafe fn zalloc_name(n: i32, what: CS) -> P {
    jmalloc(n, what)
}
/// the inline `new spec_entry(type, name, NULL, size, 0)` of specs.hpp (operator new, then the ctor body)
unsafe fn new_spec_entry(ty: u8, name: CS, size: u32) -> *mut spec_entry {
    let e = operator_new(core::mem::size_of::<spec_entry>() as u32) as *mut spec_entry;
    (*e).type_ = ty;
    (*e).name = strcpy(jmalloc(strlen(name) as i32 + 1, cs!("spec_entry::name")) as CS, name);
    (*e).size = size;
    (*e).offset = 0;
    e
}
/// `new object_node(me, next)`
unsafe fn new_object_node(me: *mut go, next: *mut object_node) -> *mut object_node {
    let q = operator_new(core::mem::size_of::<object_node>() as u32) as *mut object_node;
    (*q).me = me;
    (*q).next = next;
    q
}
// level.hpp inline accessors
#[inline(always)]
unsafe fn lv_get_fg(this: *mut level, x: i32, y: i32) -> u16 {
    if x >= 0 && y >= 0 && x < (*this).fg_width as i32 && y < (*this).fg_height as i32 {
        (*(*this).map_fg.offset(x.wrapping_add(y.wrapping_mul((*this).fg_width as i32)) as isize) & 0x3fff) as u16
    } else {
        0
    }
}
#[inline(always)]
unsafe fn lv_get_bg(this: *mut level, x: i32, y: i32) -> u16 {
    if x >= 0 && y >= 0 && x < (*this).bg_width as i32 && y < (*this).bg_height as i32 {
        *(*this).map_bg.offset(x.wrapping_add(y.wrapping_mul((*this).bg_width as i32)) as isize)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------------------------
// level.c

// level.c:30
#[export_name = "_ZN5level8attackerEP11game_object"]
pub unsafe extern "C" fn level_attacker(this: *mut level, who: *mut go) -> *mut go {
    let mut d: i32 = 0x7fffffff;
    let mut c: *mut go = null_mut();
    let mut f = first_view();
    while !f.is_null() {
        if !(*f).focus.is_null() {
            let tmp_d = abs((*vfocus(f)).base.x.wrapping_sub((*who).base.x)).wrapping_add(abs((*vfocus(f)).base.y.wrapping_sub((*who).base.y)));
            if tmp_d < d {
                d = tmp_d;
                c = vfocus(f);
            }
        }
        f = (*f).next;
    }
    c
}
// level.c:53
#[export_name = "_ZN5level11is_attackerEP11game_object"]
pub unsafe extern "C" fn level_is_attacker(this: *mut level, who: *mut go) -> i32 {
    (!(*who).base.Controller.is_null()) as i32
}

// level.c:59
#[export_name = "_ZN5level14main_characterEv"]
pub unsafe extern "C" fn level_main_character(this: *mut level) -> *mut go {
    vfocus(first_view())
}

// level.c:64
#[export_name = "_ZN5level9load_failEv"]
pub unsafe extern "C" fn level_load_fail(this: *mut level) {
    if !(*this).map_fg.is_null() {
        jfree((*this).map_fg as P);
    }
    (*this).map_fg = null_mut();
    if !(*this).map_bg.is_null() {
        jfree((*this).map_bg as P);
    }
    (*this).map_bg = null_mut();
    if !(*this).Name.is_null() {
        jfree((*this).Name as P);
    }
    (*this).Name = null_mut();

    (*this).first_active = null_mut();
    let mut f = player_list;
    while !f.is_null() {
        if !(*f).focus.is_null() {
            level_remove_object(current_level, vfocus(f));
        }
        f = (*f).next;
    }

    while !(*this).first.is_null() {
        (*this).first_active = (*this).first;
        (*this).first = (*(*this).first).next;
        if !dev_cont.is_null() {
            dev_notify_deleted_object(dev_cont, (*this).first_active);
        }
        abuse_level_go_delete((*this).first_active);
    }

    while !(*this).area_list.is_null() {
        let l = (*this).area_list;
        (*this).area_list = (*l).next;
        abuse_level_area_delete(l);
    }

    (*this).last = null_mut();
    delete_panims();
    delete_all_lights();
}

// level.c:98 (~level, called from the shim)
#[no_mangle]
pub unsafe extern "C" fn abuse_level_dtor(this: *mut level) {
    level_load_fail(this);
    if !(*this).attack_list.is_null() {
        jfree((*this).attack_list as P);
    }
    if !(*this).target_list.is_null() {
        jfree((*this).target_list as P);
    }
    if !(*this).block_list.is_null() {
        jfree((*this).block_list as P);
    }
    if !(*this).all_block_list.is_null() {
        jfree((*this).all_block_list as P);
    }
    if !(*this).first_name.is_null() {
        jfree((*this).first_name as P);
    }
}

// level.c:108
#[export_name = "_ZN5level7restartEv"]
pub unsafe extern "C" fn level_restart(this: *mut level) {
    let mut found: *mut go = null_mut();
    let mut f = first_view();
    let mut o = (*this).first;
    while !f.is_null() && !o.is_null() {
        while !f.is_null() && (*f).focus.is_null() {
            f = (*f).next;
        }
        if !f.is_null() {
            if strcmp(*object_names.add((*o).base.otype as usize), cs!("START")) == 0 {
                if found.is_null() {
                    found = o;
                }
                (*vfocus(f)).base.x = (*o).base.x;
                (*vfocus(f)).base.y = (*o).base.y;
                (*vfocus(f)).base.Hp = get_ability((*vfocus(f)).base.otype as i32, start_hp) as u16;
                go_set_state(vfocus(f), stopped, 1);
                f = (*f).next;
            }
        }
        o = (*o).next;
    }
    while !f.is_null() {
        if !(*f).focus.is_null() {
            (*vfocus(f)).base.x = (*found).base.x;
            (*vfocus(f)).base.y = (*found).base.y;
            (*vfocus(f)).base.Hp = get_ability((*vfocus(f)).base.otype as i32, start_hp) as u16;
            go_set_state(vfocus(f), stopped, 1);
        }
        f = (*f).next;
    }
}

// level.c:143 (body is commented out in the C++)
#[export_name = "_ZN5level10next_focusEv"]
pub unsafe extern "C" fn level_next_focus(this: *mut level) {}

// level.c:162
#[export_name = "_ZN5level14unactivate_allEv"]
pub unsafe extern "C" fn level_unactivate_all(this: *mut level) {
    (*this).first_active = null_mut();
    let mut o = (*this).first;
    (*this).attack_total = 0;
    (*this).target_total = 0;
    (*this).block_total = 0;
    (*this).all_block_total = 0;
    while !o.is_null() {
        (*o).base.active = 0;
        o = (*o).next;
    }
}

// level.c:176
#[export_name = "_ZN5level12pull_activesEP11game_objectRS1_Ri"]
pub unsafe extern "C" fn level_pull_actives(this: *mut level, o: *mut go, last_active: *mut *mut go, t: *mut i32) {
    let mut i = total_objects_of(o);
    while i != 0 {
        let other = get_object(o, i - 1);
        if (*other).base.active == 0 {
            (*other).base.active = 1;
            if can_block(other) != 0 {
                level_add_block(this, other);
                level_add_all_block(this, other);
            } else if hurtable(other) != 0 {
                level_add_all_block(this, other);
            }
            *t = (*t).wrapping_add(1);
            (**last_active).next_active = other;
            *last_active = other;
            level_pull_actives(this, o, last_active, t);
        }
        i -= 1;
    }
}

// level.c:200
#[export_name = "_ZN5level11add_activesEllll"]
pub unsafe extern "C" fn level_add_actives(this: *mut level, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    let mut t: i32 = 0;
    let mut last_active: *mut go = null_mut();
    if !(*this).first_active.is_null() {
        last_active = (*this).first_active;
        while !(*last_active).next_active.is_null() {
            last_active = (*last_active).next_active;
        }
    }
    let mut o = (*this).first;
    while !o.is_null() {
        if (*o).base.active == 0 {
            let xr = (**figures.add((*o).base.otype as usize)).rangex;
            let yr = (**figures.add((*o).base.otype as usize)).rangey;
            if (*o).base.x.wrapping_add(xr) >= x1
                && (*o).base.x.wrapping_sub(xr) <= x2
                && (*o).base.y.wrapping_add(yr) >= y1
                && (*o).base.y.wrapping_sub(yr) <= y2
            {
                if can_block(o) != 0 {
                    level_add_block(this, o);
                    level_add_all_block(this, o);
                } else if hurtable(o) != 0 {
                    level_add_all_block(this, o);
                }
                (*o).base.active = 1;
                t = t.wrapping_add(1);
                if (*this).first_active.is_null() {
                    (*this).first_active = o;
                } else {
                    (*last_active).next_active = o;
                }
                last_active = o;
                level_pull_actives(this, o, addr_of_mut!(last_active), addr_of_mut!(t));
            }
        }
        o = (*o).next;
    }
    if !last_active.is_null() {
        (*last_active).next_active = null_mut();
    }
    t
}

// level.c:244
#[export_name = "_ZN5level13add_drawablesEllll"]
pub unsafe extern "C" fn level_add_drawables(this: *mut level, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    let mut t: i32 = 0;
    let mut ft: i32 = 0;
    let mut last_active: *mut go = null_mut();
    if !(*this).first_active.is_null() {
        last_active = (*this).first_active;
        while !(*last_active).next_active.is_null() {
            last_active = (*last_active).next_active;
        }
    } else {
        ft = 1;
    }
    let mut o = (*this).first;
    while !o.is_null() {
        if ft != 0 || (*o).base.active == 0 {
            let xr = (**figures.add((*o).base.otype as usize)).draw_rangex;
            let yr = (**figures.add((*o).base.otype as usize)).draw_rangey;
            if (*o).base.x.wrapping_add(xr) >= x1
                && (*o).base.x.wrapping_sub(xr) <= x2
                && (*o).base.y.wrapping_add(yr) >= y1
                && (*o).base.y.wrapping_sub(yr) <= y2
            {
                t = t.wrapping_add(1);
                if (*this).first_active.is_null() {
                    (*this).first_active = o;
                } else {
                    (*last_active).next_active = o;
                }
                last_active = o;
                (*o).base.active = 1;
            } else if ft != 0 {
                (*o).base.active = 0; // first pass: objects out of range are not active
            }
        }
        o = (*o).next;
    }
    if !last_active.is_null() {
        (*last_active).next_active = null_mut();
    }
    t
}

// level.c:279
#[export_name = "_ZN5level14make_view_listEi"]
pub unsafe extern "C" fn level_make_view_list(this: *mut level, nplayers: i32) -> *mut view {
    let startable: i32;
    let mut f: *mut view = null_mut();
    let mut j: i32;
    let use_type: i32 = current_start_type as i32;
    ct_cache_in(*figures.add(use_type as usize));
    let mut o: *mut go;
    let mut last_start: *mut go = null_mut();
    let mut num: i32 = 0;

    j = 0;
    o = (*this).first;
    while !o.is_null() && j < nplayers {
        if strcmp(*object_names.add((*o).base.otype as usize), cs!("START")) == 0 {
            // `new view(create(use_type,o->x,o->y),f,num)`: g++ -m32 calls operator new(sizeof(view))
            // first, then create() (argument), then the constructor (checked in the disassembly)
            let vm = operator_new(core::mem::size_of::<view>() as u32) as *mut view;
            let fo = create(use_type, (*o).base.x, (*o).base.y, 0, 0);
            view_ctor(vm, fo, f, num);
            f = vm;
            num += 1;
            (*vfocus(f)).base.Controller = f as *mut _;
            level_add_object_after(this, vfocus(f), o);
            j += 1;
            last_start = o;
        }
        o = (*o).next;
    }

    // if we couldn't find enough starts then create the rest of the players at the original start
    startable = j;
    while j < nplayers {
        if startable != 0 {
            let o2 = create(use_type, (*vfocus(f)).base.x, (*vfocus(f)).base.y, 0, 0);
            f = abuse_level_view_new(o2, f, num);
            num += 1;
            (*vfocus(f)).base.Controller = f as *mut _;
            level_add_object_after(this, o2, last_start);
        } else {
            f = abuse_level_view_new(null_mut(), f, num);
            num += 1;
        }
        j += 1;
    }
    f
}

// level.c:322
#[export_name = "_ZN5level9wall_pushEv"]
pub unsafe extern "C" fn level_wall_push(this: *mut level) {
    let mut sx1: i32 = 0;
    let mut sy1: i32 = 0;
    let mut sx2: i32 = 0;
    let mut sy2: i32 = 0;
    let mut xv: i32;
    let mut yv: i32;
    let mut o = (*this).first_active;
    while !o.is_null() {
        if pushable(o) != 0 {
            go_picture_space(o, &mut sx1, &mut sy1, &mut sx2, &mut sy2);
            xv = sx1.wrapping_sub((*o).base.x);
            yv = 0;
            go_try_move(o, (*o).base.x, (*o).base.y.wrapping_sub(1), &mut xv, &mut yv, 1); // wall pushes on the left using feet
            if xv != sx1.wrapping_sub((*o).base.x) {
                xv = xv.wrapping_neg();
                go_try_move(o, (*o).base.x, (*o).base.y.wrapping_sub(1), &mut xv, &mut yv, 1);
                (*o).base.x = (*o).base.x.wrapping_add(xv);
            } else {
                xv = sx2.wrapping_sub((*o).base.x);
                go_try_move(o, (*o).base.x, (*o).base.y.wrapping_sub(1), &mut xv, &mut yv, 1);
                if xv != sx2.wrapping_sub((*o).base.x) {
                    xv = xv.wrapping_neg();
                    go_try_move(o, (*o).base.x, (*o).base.y.wrapping_sub(1), &mut xv, &mut yv, 1);
                    (*o).base.x = (*o).base.x.wrapping_add(xv);
                }
            }
        }
        o = (*o).next_active;
    }
}

// level.c:355
#[export_name = "_ZN5level12try_pushbackEP11game_objectS1_"]
pub unsafe extern "C" fn level_try_pushback(this: *mut level, subject: *mut go, target: *mut go) {
    if pushable(subject) != 0
        && pushable(target) != 0
        && state_of(subject) != dead
        && state_of(target) != dead
        && state_of(subject) != dieing
        && state_of(target) != dieing
    {
        let b1 = go_push_range(subject);
        let b2 = go_push_range(target);
        if abs((*subject).base.x.wrapping_sub((*target).base.x)) < b1.wrapping_add(b2) {
            let tmove: i32 = b1.wrapping_add(b2).wrapping_sub(abs((*subject).base.x.wrapping_sub((*target).base.x)));
            let mut xv: i32;
            let mut yv: i32 = 0;
            let mut xv2: i32;
            if (*subject).base.x > (*target).base.x {
                xv = tmove / 2;
            } else {
                xv = (tmove.wrapping_neg()) / 2;
            }
            xv2 = xv.wrapping_neg();

            go_try_move(subject, (*subject).base.x, (*subject).base.y, &mut xv, &mut yv, 3);
            (*subject).base.x = (*subject).base.x.wrapping_add(xv);

            yv = 0;
            go_try_move(target, (*target).base.x, (*target).base.y, &mut xv2, &mut yv, 3);
            (*target).base.x = (*target).base.x.wrapping_add(xv2);
        }
    }
}

/// boundary_setback / all_boundary_setback share the body (level.c:461 / 513), only the list differs
unsafe fn setback_over(subject: *mut go, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32, mut blist: *mut *mut go, mut t: i32) -> *mut go {
    let mut l: *mut go = null_mut();
    let mut tx1: i32 = 0;
    let mut ty1: i32 = 0;
    let mut tx2: i32 = 0;
    let mut ty2: i32 = 0;
    let mut target: *mut go;
    while t != 0 {
        target = *blist;
        if target != subject && (total_objects_of(target) == 0 || get_object(target, 0) != subject) {
            go_picture_space(target, &mut tx1, &mut ty1, &mut tx2, &mut ty2);
            if !((*x2 < tx1 && x1 < tx1) || (x1 > tx2 && *x2 > tx2) || (y1 > ty2 && *y2 > ty2) || (y1 < ty1 && *y2 < ty1)) {
                let _t_centerx = go_x_center(target); // (unused in C++, but the out-of-line call is emitted)
                let t_damage: *mut boundary;
                if (*target).base.direction > 0 {
                    t_damage = (*abuse_level_go_current_figure(target)).f_damage as *mut boundary;
                } else {
                    t_damage = (*abuse_level_go_current_figure(target)).b_damage as *mut boundary;
                }
                let mut t_dat: *mut u8 = (*t_damage).base.data;
                let mut ins: *mut u8 = (*t_damage).inside;
                let mut iter: i32 = (*t_damage).base.tot as i32 - 1;
                loop {
                    let go_on = iter > 0;
                    iter = iter.wrapping_sub(1);
                    if !go_on {
                        break;
                    }
                    let xp1 = (*target).base.x.wrapping_add(abuse_level_go_tx(target, *t_dat as i32));
                    t_dat = t_dat.add(1);
                    let yp1 = (*target).base.y.wrapping_add(abuse_level_go_ty(target, *t_dat as i32));
                    t_dat = t_dat.add(1);
                    let xp2 = (*target).base.x.wrapping_add(abuse_level_go_tx(target, *t_dat as i32));
                    let yp2 = (*target).base.y.wrapping_add(abuse_level_go_ty(target, *t_dat.add(1) as i32));

                    // now check to see if (x1,y1-x2,y2) intersect with (xp1,yp1-xp2,yp2)
                    if *ins != 0 {
                        if setback_intersect(x1, y1, x2, y2, xp1, yp1, xp2, yp2, 1) != 0 {
                            l = target;
                        }
                    } else if setback_intersect(x1, y1, x2, y2, xp1, yp1, xp2, yp2, -1) != 0 {
                        l = target;
                    }
                    ins = ins.add(1);
                }
            }
        }
        t -= 1;
        blist = blist.add(1);
    }
    l // return the last person we intersected
}

// level.c:461
#[export_name = "_ZN5level16boundary_setbackEP11game_objectllRlS2_"]
pub unsafe extern "C" fn level_boundary_setback(this: *mut level, subject: *mut go, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32) -> *mut go {
    setback_over(subject, x1, y1, x2, y2, (*this).block_list, (*this).block_total)
}

// level.c:513
#[export_name = "_ZN5level20all_boundary_setbackEP11game_objectllRlS2_"]
pub unsafe extern "C" fn level_all_boundary_setback(this: *mut level, subject: *mut go, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32) -> *mut go {
    setback_over(subject, x1, y1, x2, y2, (*this).all_block_list, (*this).all_block_total)
}

// level.c:566
#[export_name = "_ZN5level24interpolate_draw_objectsEP4view"]
pub unsafe extern "C" fn level_interpolate_draw_objects(this: *mut level, v: *mut view) {
    current_view = v;
    let mut o = (*this).first_active;
    while !o.is_null() {
        let old_x = (*o).base.x;
        let old_y = (*o).base.y;
        (*o).base.x = (*o).base.last_x.wrapping_add((*o).base.x) / 2;
        (*o).base.y = (*o).base.last_y.wrapping_add((*o).base.y) / 2;
        (*o).base.last_x = old_x;
        (*o).base.last_y = old_y;
        o = (*o).next_active;
    }
    o = (*this).first_active;
    while !o.is_null() {
        go_draw(o);
        o = (*o).next_active;
    }
    o = (*this).first_active;
    while !o.is_null() {
        (*o).base.x = (*o).base.last_x;
        (*o).base.y = (*o).base.last_y;
        o = (*o).next_active;
    }
}

// level.c:596
#[export_name = "_ZN5level4tickEv"]
pub unsafe extern "C" fn level_tick(this: *mut level) -> i32 {
    let mut o: *mut go;
    let mut l: *mut go = null_mut(); // last, used for delete
    let mut cur: *mut go; // current object, NULL if object deletes itself
    let ret: i32 = 1;

    if profiling() != 0 {
        profile_reset();
    }

    o = (*this).first_active;
    while !o.is_null() {
        (*o).base.last_x = (*o).base.x;
        (*o).base.last_y = (*o).base.y;
        cur = o;
        let c: *mut view = (*o).base.Controller as *mut view;
        if (dev & SUSPEND_MODE) == 0 || !c.is_null() {
            (*o).base.Flags = ((*o).base.Flags as i32 & (0xff - FLAG_JUST_HIT - FLAG_JUST_BLOCKED)) as u8;

            if !c.is_null() {
                let mut smallest: *mut area_controller = null_mut();
                let mut smallest_size: i32 = 0xfffffff;
                let mut a = (*this).area_list;
                while !a.is_null() {
                    if (*o).base.x >= (*a).x
                        && (*o).base.y >= (*a).y
                        && (*o).base.x <= (*a).x.wrapping_add((*a).w)
                        && (*o).base.y <= (*a).y.wrapping_add((*a).h)
                    {
                        let size: i32 = (*a).w.wrapping_mul((*a).h);
                        if size < smallest_size {
                            smallest = a;
                            smallest_size = size;
                        }
                    }
                    a = (*a).next;
                }

                if view_local_player(c) != 0 {
                    if shutdown_lighting == 0 {
                        // should we initiate a lighting shutdown?
                        if massive_frame_panic > 30 {
                            shutdown_lighting = 100;
                            shutdown_lighting_value = (*c).ambient;
                        }
                    } else if massive_frame_panic != 0 {
                        // do we need brighten towards 63?
                        if shutdown_lighting_value < 63 {
                            shutdown_lighting_value = (shutdown_lighting_value as i32 + 1) as i16;
                        }
                    } else if shutdown_lighting as i32 > 1 {
                        // delay for some time before turning back on
                        shutdown_lighting = (shutdown_lighting as i32 - 1) as i16;
                    } else if shutdown_lighting_value != (*c).ambient {
                        // do we need to lower light toward real ambient?
                        if abs(shutdown_lighting_value as i32 - (*c).ambient as i32) < 4 {
                            shutdown_lighting_value = (*c).ambient;
                        } else if shutdown_lighting_value < (*c).ambient {
                            shutdown_lighting_value = (shutdown_lighting_value as i32 + 4) as i16;
                        } else if shutdown_lighting_value > (*c).ambient {
                            shutdown_lighting_value = (shutdown_lighting_value as i32 - 4) as i16;
                        }
                    } else {
                        shutdown_lighting = 0; // back to normal
                    }
                }

                if !smallest.is_null() {
                    view_configure_for_area(c, smallest);
                }

                go_move(o, (*c).x_suggestion, (*c).y_suggestion, (*c).b1_suggestion | ((*c).b2_suggestion << 1) | ((*c).b3_suggestion << 2));

                if (*o).base.otype != current_start_type {
                    let mut fmp: i32 = (*o).base.Fmp as i32;
                    let reduce: i32 = (**figures.add((*o).base.otype as usize)).morph_power;
                    if reduce != 0 {
                        fmp = fmp.wrapping_sub(reduce);
                        go_add_power(o, fmp >> 16);
                        (*o).base.Fmp = (fmp & 0xffff) as u16;
                        if (*o).base.Mp == 0 {
                            go_morph_into(o, current_start_type as i32, null_mut(), -1, 9);
                        }
                    }
                }

                l = o;
                o = (*o).next_active;
            } else if go_decide(o) == 0 {
                // if object returns 0, delete it
                let p = o;
                o = (*o).next_active;
                level_delete_object(this, p);
                cur = null_mut();
            } else {
                o = (*o).next_active;
                l = o;
            }
        } else {
            o = (*o).next_active;
            l = o;
        }

        clear_tmp();

        if !cur.is_null() {
            let p = (*abuse_level_go_current_figure(cur)).hit as *mut crate::types::points::point_list; // on an attack frame?
            if !p.is_null() && (*p).tot != 0 {
                level_add_attacker(this, cur); // add to attack list for later collision detect
            }
            if hurtable(cur) != 0 {
                // add to target list if hurtable
                level_add_target(this, cur);
            }
        }
    }
    tick_panims();

    level_check_collisions(this);
    //  wall_push();

    level_set_tick_counter(this, (*this).ctick.wrapping_add(1));

    if sshot_fcount != -1 {
        sshot_fcount += 1;
        if sshot_fcount % 70 == 0 {
            let mut name = [0i8; 100];
            let n = screen_shot_on;
            screen_shot_on = n + 1;
            __sprintf_chk(name.as_mut_ptr(), 2, 100, cs!("shot%04d.pcx"), n);
            write_PCX(screen, pal, name.as_mut_ptr());
        }
    }

    ret
}

// level.c:762
#[export_name = "_ZN5level16set_tick_counterEm"]
pub unsafe extern "C" fn level_set_tick_counter(this: *mut level, x: u32) {
    (*this).ctick = x;
}

// level.c:767
#[export_name = "_ZN5level10draw_areasEP4view"]
pub unsafe extern "C" fn level_draw_areas(this: *mut level, v: *mut view) {
    let mut sx1: i32 = 0;
    let mut sy1: i32 = 0;
    let mut sx2: i32 = 0;
    let mut sy2: i32 = 0;
    let mut a = (*this).area_list;
    while !a.is_null() {
        let c1: i32;
        let c2: i32;
        if (*a).active != 0 {
            c1 = morph_sel_frame_color;
            c2 = abuse_level_eh_bright_color();
        } else {
            c2 = morph_sel_frame_color;
            c1 = abuse_level_eh_bright_color();
        }

        game_game_to_mouse(the_game, (*a).x, (*a).y, v, &mut sx1, &mut sy1);
        game_game_to_mouse(the_game, (*a).x.wrapping_add((*a).w), (*a).y.wrapping_add((*a).h), v, &mut sx2, &mut sy2);
        image_rectangle(screen, sx1 as i16, sy1 as i16, sx2 as i16, sy2 as i16, c1 as u8);
        image_bar(screen, sx1.wrapping_sub(1) as i16, sy1.wrapping_sub(1) as i16, sx1.wrapping_add(1) as i16, sy1.wrapping_add(1) as i16, c2 as u8);
        image_bar(screen, sx2.wrapping_sub(1) as i16, sy2.wrapping_sub(1) as i16, sx2.wrapping_add(1) as i16, sy2.wrapping_add(1) as i16, c2 as u8);
        a = (*a).next;
    }
}

// level.c:792
#[export_name = "_ZN5level12draw_objectsEP4view"]
pub unsafe extern "C" fn level_draw_objects(this: *mut level, v: *mut view) {
    current_view = v;
    let mut o = (*this).first_active;
    if (dev & MAP_MODE) != 0 {
        while !o.is_null() {
            go_map_draw(o);
            o = (*o).next_active;
        }
    } else {
        while !o.is_null() {
            go_draw(o);
            o = (*o).next_active;
        }
    }
    clear_tmp();
}

// level.c:809
#[export_name = "_Z11calc_bgsizettRtS_"]
pub unsafe extern "C" fn calc_bgsize(fgw: u16, fgh: u16, bgw: *mut u16, bgh: *mut u16) {
    *bgw = (fgw as i32 / ASPECT + 8) as u16;
    *bgh = (fgh as i32 / ASPECT + 8) as u16;
}

// level.c:816
#[export_name = "_ZN5level8set_sizeEii"]
pub unsafe extern "C" fn level_set_size(this: *mut level, w: i32, h: i32) {
    if w.wrapping_mul(h) > 200000 {
        show_help(symbol_str(cs!("too_big")));
        return;
    }

    let new_fg: *mut u16 = jmalloc(w.wrapping_mul(h).wrapping_mul(2), cs!("Map fg : resized")) as *mut u16;
    memset(new_fg as P, 0, w.wrapping_mul(h).wrapping_mul(2) as usize);

    let mut miny: i32 = if h < (*this).fg_height as i32 { h } else { (*this).fg_height as i32 };
    let mut minx: i32 = if w < (*this).fg_width as i32 { w } else { (*this).fg_width as i32 };

    let mut nbw: u16 = 0;
    let mut nbh: u16 = 0;
    calc_bgsize(w as u16, h as u16, &mut nbw, &mut nbh);

    let new_bg: *mut u16 = jmalloc((nbw as i32).wrapping_mul(nbh as i32).wrapping_mul(2), cs!("map bg : resized")) as *mut u16;
    memset(new_bg as P, 0, (nbw as i32).wrapping_mul(nbh as i32).wrapping_mul(2) as usize);

    let mut y = 0;
    while y < miny {
        let mut x = 0;
        while x < minx {
            *new_fg.offset(x.wrapping_add(y.wrapping_mul(w)) as isize) = lv_get_fg(this, x, y);
            x += 1;
        }
        y += 1;
    }

    miny = if (nbh as i32) < (*this).bg_height as i32 { nbh as i32 } else { (*this).bg_height as i32 };
    minx = if (nbw as i32) < (*this).bg_width as i32 { nbw as i32 } else { (*this).bg_width as i32 };

    y = 0;
    while y < miny {
        let mut x = 0;
        while x < minx {
            *new_bg.offset(x.wrapping_add(y.wrapping_mul(nbw as i32)) as isize) = lv_get_bg(this, x, y);
            x += 1;
        }
        y += 1;
    }

    jfree((*this).map_fg as P);
    jfree((*this).map_bg as P);
    (*this).map_fg = new_fg;
    (*this).map_bg = new_bg;
    (*this).fg_width = w as u16;
    (*this).fg_height = h as u16;
    (*this).bg_height = nbh;
    (*this).bg_width = nbw;

    let mut msg = [0i8; 80];
    __sprintf_chk(
        msg.as_mut_ptr(),
        2,
        80,
        cs!("Level %s size now %d %d\n"),
        (*this).Name,
        (*this).fg_width as i32,
        (*this).fg_height as i32,
    );
    show_help(msg.as_mut_ptr());
}

// level.c:862
#[export_name = "_Z10locate_varP5bFILEP14spec_directoryPci"]
pub unsafe extern "C" fn locate_var(fp: *mut bFILE, sd: *mut spec_directory, str_: CS, size: i32) -> i32 {
    let se = sd_find(sd, str_);
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        if RC_type_size(bf_read_byte(fp) as i32) != size {
            return 0;
        } else {
            return 1;
        }
    }
    0
}

#[inline(always)]
unsafe fn seq_length(s: *mut sequence) -> i32 {
    (*s).total
}

/// the frame-bounds fixup + default_simple variable loop shared by old_load_objects (level.c:952-991)
/// and load_objects (level.c:1195-1237)
unsafe fn load_default_vars(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE) {
    let mut frame_var: i32 = 0;
    let mut i = 0;
    while i < TOTAL_OBJECT_VARS {
        if strcmp((*addr_of!(object_descriptions))[i as usize].name, cs!("cur_frame")) == 0 {
            frame_var = i;
        }
        i += 1;
    }

    let mut j: i32 = 0;
    while j < so_total_vars(addr_of_mut!(default_simple) as P) {
        let se = sd_find(sd, (*addr_of!(object_descriptions))[j as usize].name);
        if !se.is_null() {
            bf_seek(fp, (*se).offset as i32, 0);
            let t = (*addr_of!(object_descriptions))[j as usize].type_;
            if bf_read_byte(fp) as i32 != t {
                dprintf(cs!("Warning : load level -> var '%s' size changed\n"));
            } else {
                let mut f = (*this).first;
                while !f.is_null() {
                    match t {
                        RC_C => so_set_var(f, j, bf_read_byte(fp) as u32),
                        RC_S => so_set_var(f, j, bf_read_short(fp) as u32),
                        RC_L => so_set_var(f, j, bf_read_long(fp)),
                        _ => {}
                    }

                    // check to make sure the frame number is not out of bounds from the time
                    // it was last saved
                    if j == frame_var {
                        if (*f).base.otype != 0xffff
                            && (*f).base.current_frame as i32
                                >= seq_length(ct_get_sequence(*figures.add((*f).base.otype as usize), (*f).base.state))
                        {
                            (*f).base.current_frame = 0;
                        }
                    }
                    f = (*f).next;
                }
            }
        } else {
            dprintf(cs!("Warning : load level -> no previous var %s\n"), so_var_name(addr_of_mut!(default_simple) as P, j));
        }
        j += 1;
    }
}

// level.c:877: load objects assumes current objects have already been disposed of
#[export_name = "_ZN5level16old_load_objectsEP14spec_directoryP5bFILE"]
pub unsafe extern "C" fn level_old_load_objects(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE) {
    let mut se = sd_find(sd, cs!("objects"));
    (*this).total_objs = 0;
    (*this).first = null_mut();
    (*this).last = null_mut();
    (*this).first_active = null_mut();
    let mut i: i32;
    let mut j: i32;
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        /******************************* Read debug info ******************************/
        let old_tot: i16 = bf_read_short(fp) as i16;
        let o_remap = jmalloc((old_tot as i32).wrapping_mul(2), cs!("obj remap array")) as *mut u16;
        let mut old_name = [0i8; 150];
        i = 0;
        while i < old_tot as i32 {
            bf_read(fp, old_name.as_mut_ptr() as P, bf_read_byte(fp) as u32); // read the name
            *o_remap.add(i as usize) = 0xffff;
            j = 0;
            while j < total_objects {
                if strcmp(old_name.as_ptr(), *object_names.add(j as usize)) == 0 {
                    *o_remap.add(i as usize) = j as u16;
                }
                j += 1;
            }
            i += 1;
        }

        /***************************** Read state names *********************************/
        let old_stot: i32 = bf_read_short(fp) as i32;
        let s_remap = jmalloc(old_stot, cs!("state remap array")) as *mut u8;
        i = 0;
        while i < old_stot {
            bf_read(fp, old_name.as_mut_ptr() as P, bf_read_byte(fp) as u32);
            *s_remap.add(i as usize) = stopped as u8; // non existent states get mapped into stopped state
            j = 0;
            while j < MAX_STATE {
                if strcmp((*addr_of!(state_names))[j as usize], old_name.as_ptr()) == 0 {
                    *s_remap.add(i as usize) = j as u8;
                }
                j += 1;
            }
            i += 1;
        }
        (*this).total_objs = bf_read_long(fp) as i32;

        se = sd_find(sd, cs!("type"));
        if !se.is_null() {
            bf_seek(fp, (*se).offset as i32, 0);
            (*this).last = null_mut();
            if bf_read_byte(fp) as i32 == RC_S {
                // read type array, this should be type RC_S
                i = 0;
                while i < (*this).total_objs {
                    let t: u16 = bf_read_short(fp);
                    let p = abuse_level_go_new(*o_remap.add(t as usize) as i32, 1);
                    clear_tmp();
                    if (*this).first.is_null() {
                        (*this).first = p;
                    } else {
                        (*(*this).last).next = p;
                    }
                    (*this).last = p;
                    (*p).next = null_mut();
                    i += 1;
                }

                se = sd_find(sd, cs!("state"));
                if !se.is_null() {
                    bf_seek(fp, (*se).offset as i32, 0);
                    if bf_read_byte(fp) as i32 == RC_S {
                        // read state array, this should be type RC_S
                        let mut l = (*this).first;
                        i = 0;
                        while i < (*this).total_objs {
                            let s: i32 = *s_remap.add(bf_read_short(fp) as usize) as i32;
                            if (*l).base.otype != 0xffff {
                                if abuse_level_go_has_sequence(l, s) != 0 {
                                    (*l).base.state = s;
                                } else {
                                    (*l).base.state = stopped;
                                }
                                (*l).base.current_frame = 0;
                            }
                            i += 1;
                            l = (*l).next;
                        }
                    }
                }

                load_default_vars(this, sd, fp);
            }
        }

        jfree(o_remap as P);
        jfree(s_remap as P);
    }
}

// level.c:1005: load objects assumes current objects have already been disposed of
#[export_name = "_ZN5level12load_objectsEP14spec_directoryP5bFILE"]
pub unsafe extern "C" fn level_load_objects(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE) {
    let mut se = sd_find(sd, cs!("object_descripitions")); // (sic)
    (*this).total_objs = 0;
    (*this).first = null_mut();
    (*this).last = null_mut();
    (*this).first_active = null_mut();
    let mut i: i32;
    let mut j: i32;
    if se.is_null() {
        level_old_load_objects(this, sd, fp);
        return;
    } else {
        bf_seek(fp, (*se).offset as i32, 0);
        let old_tot: i16 = bf_read_short(fp) as i16;
        se = sd_find(sd, cs!("describe_names"));
        if se.is_null() || old_tot == 0 {
            return;
        }

        let o_remap = jmalloc((old_tot as i32).wrapping_mul(2), cs!("obj remap array")) as *mut u16;
        let o_backmap = jmalloc(total_objects.wrapping_mul(2), cs!("obj remap array")) as *mut u16;
        memset(o_backmap as P, 0xff, total_objects.wrapping_mul(2) as usize);
        let mut old_name = [0i8; 150];
        i = 0;
        while i < old_tot as i32 {
            bf_read(fp, old_name.as_mut_ptr() as P, bf_read_byte(fp) as u32); // read the name
            *o_remap.add(i as usize) = 0xffff;
            j = 0;
            while j < total_objects {
                if strcmp(old_name.as_ptr(), *object_names.add(j as usize)) == 0 {
                    *o_remap.add(i as usize) = j as u16;
                    *o_backmap.add(j as usize) = i as u16;
                }
                j += 1;
            }
            i += 1;
        }

        se = sd_find(sd, cs!("describe_states"));
        if se.is_null() {
            jfree(o_remap as P);
            jfree(o_backmap as P);
            return;
        }
        let s_remap = jmalloc((old_tot as i32).wrapping_mul(4), cs!("big state remap array")) as *mut *mut i16;
        let s_remap_totals = jmalloc((old_tot as i32).wrapping_mul(2), cs!("big state rmp totals")) as *mut i16;
        bf_seek(fp, (*se).offset as i32, 0);
        i = 0;
        while i < old_tot as i32 {
            let t: i16 = bf_read_short(fp) as i16;
            *s_remap_totals.add(i as usize) = t;
            if t != 0 {
                *s_remap.add(i as usize) = jmalloc((t as i32).wrapping_mul(2), cs!("state remap")) as *mut i16;
                let mut j2 = 0;
                while j2 < t as i32 {
                    *(*s_remap.add(i as usize)).add(j2 as usize) = stopped as i16; // if no remap found, then go to stopped state
                    j2 += 1;
                }
            } else {
                *s_remap.add(i as usize) = null_mut();
            }

            let mut j2 = 0;
            while j2 < t as i32 {
                bf_read(fp, old_name.as_mut_ptr() as P, bf_read_byte(fp) as u32);
                let new_type: i32 = *o_remap.add(i as usize) as i32;
                if new_type < total_objects {
                    // make sure old object still exists
                    let ft = *figures.add(new_type as usize);
                    let mut k = 0;
                    while k < (*ft).ts as i32 {
                        if !(*(*ft).seq.add(k as usize)).is_null()
                            && strcmp(lstring_value(symbol_name(*(*ft).seq_syms.add(k as usize))), old_name.as_ptr()) == 0
                        {
                            *(*s_remap.add(i as usize)).add(j2 as usize) = k as i16;
                        }
                        k += 1;
                    }
                }
                j2 += 1;
            }
            i += 1;
        }

        let mut v_remap: *mut *mut i16 = null_mut();
        let mut v_remap_totals: *mut i16 = null_mut();
        let load_vars: i32;
        se = sd_find(sd, cs!("describe_lvars"));
        if !se.is_null() {
            v_remap = jmalloc((old_tot as i32).wrapping_mul(4), cs!("big var remap array")) as *mut *mut i16;
            v_remap_totals = jmalloc((old_tot as i32).wrapping_mul(2), cs!("big var rmp totals")) as *mut i16;

            bf_seek(fp, (*se).offset as i32, 0);
            i = 0;
            while i < old_tot as i32 {
                let t: i16 = bf_read_short(fp) as i16;
                *v_remap_totals.add(i as usize) = t;
                if t != 0 {
                    *v_remap.add(i as usize) = jmalloc((t as i32).wrapping_mul(2), cs!("var remap")) as *mut i16;
                    memset(*v_remap.add(i as usize) as P, 0xff, (t as i32).wrapping_mul(2) as usize);
                } else {
                    *v_remap.add(i as usize) = null_mut();
                }
                let mut j2 = 0;
                while j2 < t as i32 {
                    bf_read(fp, old_name.as_mut_ptr() as P, bf_read_byte(fp) as u32);
                    let new_type: i32 = *o_remap.add(i as usize) as i32;
                    if new_type != 0xffff {
                        // make sure old object still exists
                        let ft = *figures.add(new_type as usize);
                        let mut k = 0;
                        while k < (*ft).tiv as i32 {
                            if !(*(*ft).vars.add(k as usize)).is_null() {
                                if strcmp(lstring_value(symbol_name(*(*ft).vars.add(k as usize))), old_name.as_ptr()) == 0 {
                                    *(*v_remap.add(i as usize)).add(j2 as usize) = *(*ft).var_index.add(k as usize);
                                }
                            }
                            k += 1;
                        }
                    }
                    j2 += 1;
                }
                i += 1;
            }
            load_vars = 1;
        } else {
            load_vars = 1;
        }

        se = sd_find(sd, cs!("object_list"));
        if !se.is_null() {
            (*this).total_objs = bf_read_long(fp) as i32;

            se = sd_find(sd, cs!("type"));
            if !se.is_null() {
                bf_seek(fp, (*se).offset as i32, 0);
                (*this).last = null_mut();
                if bf_read_byte(fp) as i32 == RC_S {
                    // read type array, this should be type RC_S
                    i = 0;
                    while i < (*this).total_objs {
                        let t: u16 = bf_read_short(fp);
                        let p = abuse_level_go_new(*o_remap.add(t as usize) as i32, 1);
                        clear_tmp();
                        if (*this).first.is_null() {
                            (*this).first = p;
                        } else {
                            (*(*this).last).next = p;
                        }
                        (*this).last = p;
                        (*p).next = null_mut();
                        i += 1;
                    }

                    se = sd_find(sd, cs!("state"));
                    if !se.is_null() {
                        bf_seek(fp, (*se).offset as i32, 0);
                        if bf_read_byte(fp) as i32 == RC_S {
                            // read state array, this should be type RC_S
                            let mut l = (*this).first;
                            i = 0;
                            while i < (*this).total_objs {
                                let st: i32 = bf_read_short(fp) as i32;
                                if (*l).base.otype == 0xffff {
                                    (*l).base.state = stopped;
                                } else {
                                    let s: i32 = *(*s_remap.add(*o_backmap.add((*l).base.otype as usize) as usize)).add(st as usize) as i32;
                                    if abuse_level_go_has_sequence(l, s) != 0 {
                                        (*l).base.state = s;
                                    } else {
                                        (*l).base.state = stopped;
                                    }
                                    (*l).base.current_frame = 0;
                                }
                                i += 1;
                                l = (*l).next;
                            }
                        }
                    }

                    se = sd_find(sd, cs!("lvars"));
                    if !se.is_null() && load_vars != 0 {
                        bf_seek(fp, (*se).offset as i32, 0);
                        let mut abort: i32 = 0;
                        let mut o = (*this).first;
                        while !o.is_null() && abort == 0 {
                            let ot: i16 = bf_read_short(fp) as i16;
                            let mut k: i32 = 0;
                            while k < ot as i32 {
                                if bf_read_byte(fp) as i32 != RC_L {
                                    abort = 1;
                                } else {
                                    let v: i32 = bf_read_long(fp) as i32;
                                    if (*o).base.otype != 0xffff {
                                        // non-existent object
                                        let remap: i32 = *(*v_remap.add(*o_backmap.add((*o).base.otype as usize) as usize)).add(k as usize) as i32;
                                        if remap != -1 && (**figures.add((*o).base.otype as usize)).tiv as i32 >= k {
                                            *(*o).lvars.offset(remap as isize) = v;
                                        }
                                    }
                                }
                                k += 1;
                            }
                            o = (*o).next;
                        }
                    }

                    load_default_vars(this, sd, fp);
                }
            }
        }

        let mut k: i32 = 0;
        while k < old_tot as i32 {
            if *s_remap_totals.add(k as usize) != 0 {
                jfree(*s_remap.add(k as usize) as P);
            }
            k += 1;
        }

        let mut l2: i32 = 0;
        while l2 < old_tot as i32 {
            // C++ BUG: v_remap_totals is NULL when the level has no "describe_lvars" entry (crashes there too)
            if *v_remap_totals.add(l2 as usize) != 0 {
                jfree(*v_remap.add(l2 as usize) as P);
            }
            l2 += 1;
        }
        jfree(v_remap_totals as P);
        jfree(s_remap_totals as P);
        jfree(o_remap as P);
        jfree(o_backmap as P);
        jfree(s_remap as P);
        jfree(v_remap as P);
    }
}

// level.c:1265 (called from the C++ constructor shim)
#[no_mangle]
pub unsafe extern "C" fn abuse_level_ctor_file(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE, lev_name: CS) {
    let mut e: *mut spec_entry;
    (*this).area_list = null_mut();

    (*this).attack_list = null_mut();
    (*this).attack_list_size = 0;
    (*this).attack_total = 0;

    (*this).target_list = null_mut();
    (*this).target_list_size = 0;
    (*this).target_total = 0;

    (*this).block_list = null_mut();
    (*this).block_list_size = 0;
    (*this).block_total = 0;

    (*this).all_block_list = null_mut();
    (*this).all_block_list_size = 0;
    (*this).all_block_total = 0;
    (*this).first_name = null_mut();

    abuse_level_game_need_refresh();

    let mut cmd = [0i8; 100];
    __sprintf_chk(cmd.as_mut_ptr(), 2, 100, symbol_str(cs!("loading")), lev_name);
    abuse_level_stat_push(cmd.as_mut_ptr()); // stack_stat stat(cmd)
    (*this).Name = strcpy(jmalloc(strlen(lev_name) as i32 + 1, cs!("lev name")) as CS, lev_name);

    e = sd_find(sd, cs!("first name"));
    if !e.is_null() {
        bf_seek(fp, (*e).offset as i32, 0);
        let len: i32 = bf_read_byte(fp) as i32; // read the length of the string
        (*this).first_name = jmalloc(len, cs!("level first name")) as CS;
        bf_read(fp, (*this).first_name as P, len as u32); // read the string
    } else {
        (*this).first_name = jmalloc(strlen((*this).Name) as i32 + 1, cs!("level first name")) as CS;
        strcpy((*this).first_name, (*this).Name);
    }

    e = sd_find(sd, cs!("fgmap"));
    let mut no_fg: i32 = 0;
    let mut no_bg: i32 = 0;

    if !e.is_null() {
        bf_seek(fp, (*e).offset as i32, 0);
        (*this).fg_width = bf_read_long(fp) as u16;
        (*this).fg_height = bf_read_long(fp) as u16;
        (*this).map_fg = jmalloc(2i32.wrapping_mul((*this).fg_width as i32).wrapping_mul((*this).fg_height as i32), cs!("Map fg : loaded")) as *mut u16;
        bf_read(fp, (*this).map_fg as P, 2u32.wrapping_mul((*this).fg_width as u32).wrapping_mul((*this).fg_height as u32));
        let mut t: i32 = ((*this).fg_width as i32).wrapping_mul((*this).fg_height as i32);
        let mut map = (*this).map_fg;
        while t != 0 {
            // *map=lstl(*map): identity on a little-endian host
            map = map.add(1);
            t -= 1;
        }
    } else {
        show_help(cs!("Warning foreground map missing"));
        no_fg = 1;
    }
    abuse_level_stat_update(5);

    e = sd_find(sd, cs!("bgmap"));
    if !e.is_null() {
        bf_seek(fp, (*e).offset as i32, 0);
        (*this).bg_width = bf_read_long(fp) as u16;
        (*this).bg_height = bf_read_long(fp) as u16;
        (*this).map_bg = jmalloc(2i32.wrapping_mul((*this).bg_width as i32).wrapping_mul((*this).bg_height as i32), cs!("Map bg : loaded")) as *mut u16;
        bf_read(fp, (*this).map_bg as P, 2u32.wrapping_mul((*this).bg_width as u32).wrapping_mul((*this).bg_height as u32));
        let mut t: i32 = ((*this).bg_width as i32).wrapping_mul((*this).bg_height as i32);
        let mut map = (*this).map_bg;
        while t != 0 {
            map = map.add(1);
            t -= 1;
        }
    } else {
        show_help(cs!("Warning background map missing"));
        no_bg = 1;
    }

    if no_fg != 0 && no_bg == 0 {
        (*this).fg_width = (*this).bg_width;
        (*this).fg_height = (*this).bg_height;
        (*this).map_fg = jmalloc(2i32.wrapping_mul((*this).fg_width as i32).wrapping_mul((*this).fg_height as i32), cs!("Map fg : loaded")) as *mut u16;
        memset((*this).map_fg as P, 0, 2usize.wrapping_mul((*this).fg_width as usize).wrapping_mul((*this).fg_height as usize));
    }

    if no_bg != 0 {
        (*this).bg_width = ((*this).fg_width as i32 / 8 + 8) as u16;
        (*this).bg_height = ((*this).fg_height as i32 / 8 + 8) as u16;
        (*this).map_bg = jmalloc(2i32.wrapping_mul((*this).bg_width as i32).wrapping_mul((*this).bg_height as i32), cs!("Map bg : loaded")) as *mut u16;
        memset((*this).map_bg as P, 0, 2usize.wrapping_mul((*this).bg_width as usize).wrapping_mul((*this).bg_height as usize));
    }
    abuse_level_stat_update(10);

    /***************** Check map for non existent tiles **************************/
    let mut i: i32;
    let mut w: i32;
    let mut m: *mut u16;
    let load_all = sd_find(sd, cs!("player_info"));
    i = 0;
    w = ((*this).fg_width as i32).wrapping_mul((*this).fg_height as i32);
    m = (*this).map_fg;
    while i < w {
        if load_all.is_null() {
            *m = (*m as i32 & !0x8000) as u16; // clear the has-seen bit on the tile
        }

        if (*m as i32 & 0x3fff) >= nforetiles || *foretiles.add((*m as i32 & 0x3fff) as usize) < 0 {
            *m = 0;
        }
        i += 1;
        m = m.add(1);
    }

    i = 0;
    w = ((*this).bg_width as i32).wrapping_mul((*this).bg_height as i32);
    m = (*this).map_bg;
    while i < w {
        if (*m as i32) >= nbacktiles || *backtiles.add(*m as usize) < 0 {
            *m = 0;
        }
        i += 1;
        m = m.add(1);
    }

    level_load_options(this, sd, fp);
    abuse_level_stat_update(15);

    level_load_objects(this, sd, fp);
    abuse_level_stat_update(25);

    let players: *mut object_node = make_player_onodes(-1);
    let objs: *mut object_node = level_make_not_list(this, players);

    read_lights(sd, fp, lev_name);
    level_load_links(this, fp, sd, objs, players);
    let players_got_loaded: i32 = level_load_player_info(this, fp, sd, objs);

    let mut l = (*this).first;
    while !l.is_null() {
        let p = l;
        l = (*l).next;
        if (*p).base.otype == 0xffff || (*p).base.x < 0 || (*p).base.y < 0 {
            level_delete_object(this, p);
        }
    }

    level_load_cache_info(this, sd, fp);

    if players_got_loaded == 0 {
        let old = current_level;
        current_level = this;

        let mut list: *mut object_node = null_mut();
        list = level_make_not_list(this, list); // a list of the object list in case objects change positions

        let mut ln = list;
        while !ln.is_null() {
            go_reload_notify((*ln).me);
            ln = (*ln).next;
        }
        delete_object_list(list);

        current_level = old;

        level_insert_players(this);
    }

    delete_object_list(players);
    delete_object_list(objs);

    abuse_level_stat_pop(); // ~stack_stat
}

// level.c:1453
#[export_name = "_Z23get_prof_assoc_filenamePcS_"]
pub unsafe extern "C" fn get_prof_assoc_filename(filename: CS, prof_filename: CS) {
    let mut s1: CS = filename;
    let mut s2: CS = prof_filename;
    let mut dot: CS = null_mut();
    while *s1 != 0 {
        *s2 = *s1;
        if *s1 == b'.' as i8 {
            dot = s2;
        }
        s1 = s1.add(1);
        s2 = s2.add(1);
    }
    if !dot.is_null() {
        s2 = dot.add(1);
    }

    *s2 = b'c' as i8;
    s2 = s2.add(1);
    *s2 = b'p' as i8;
    s2 = s2.add(1);
    *s2 = b'f' as i8;
    s2 = s2.add(1);
    *s2 = 0;
}

// level.c:1469
#[export_name = "_ZN5level19level_loaded_notifyEv"]
pub unsafe extern "C" fn level_level_loaded_notify(this: *mut level) {
    let n: CS;
    if !(*this).first_name.is_null() {
        n = (*this).first_name;
    } else {
        n = (*this).Name;
    }
    if !strstr(n, cs!("levels/level")).is_null() {
        let mut nm = [0i8; 100];
        __sprintf_chk(nm.as_mut_ptr(), 2, 100, cs!("music/abuse%c%c.hmi"), *n.add(12) as i32, *n.add(13) as i32);
        let fp = open_file(nm.as_mut_ptr(), cs!("rb"));
        if abuse_bfile_open_failure(fp) != 0 {
            abuse_bfile_delete(fp);
        } else {
            if !current_song.is_null() {
                song_stop(current_song, 0);
                abuse_level_song_delete(current_song);
            }

            abuse_bfile_delete(fp);
            current_song = abuse_level_song_new(nm.as_mut_ptr());
            song_play(current_song, music_volume as u8);
        }
    }
}

// level.c:1510
#[export_name = "_ZN5level10create_dirEPciP11object_nodeS2_"]
pub unsafe extern "C" fn level_create_dir(this: *mut level, filename: CS, save_all: i32, save_list: *mut object_node, exclude_list: *mut object_node) -> *mut bFILE {
    let mut sdm = MaybeUninit::<spec_directory>::uninit();
    let sd = sdm.as_mut_ptr();
    sd_ctor(sd);
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("Copyright 1995 Crack dot Com, All Rights reserved"), 0));
    if !(*this).first_name.is_null() {
        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("first name"), (strlen((*this).first_name) as u32).wrapping_add(2)));
    }

    sd_add_by_hand(sd, new_spec_entry(SPEC_GRUE_FGMAP, cs!("fgmap"), 4 + 4 + ((*this).fg_width as u32).wrapping_mul((*this).fg_height as u32).wrapping_mul(2)));
    sd_add_by_hand(sd, new_spec_entry(SPEC_GRUE_BGMAP, cs!("bgmap"), 4 + 4 + ((*this).bg_width as u32).wrapping_mul((*this).bg_height as u32).wrapping_mul(2)));
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("bg_scroll_rate"), 1 + 4 * 4));

    let mut ta: i32 = 0;
    let mut a = (*this).area_list;
    while !a.is_null() {
        ta += 1;
        a = (*a).next;
    }

    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("area_list.v1"), (1 + ta * (4 * 11) + 4) as u32));

    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("tick_counter"), 1 + 4));

    // how many object types are we going to save, use a short to specify how many
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("object_descripitions"), 2));

    let mut size: i32 = 0;
    let mut i: i32 = 0;
    while i < total_objects {
        // now save the names of the objects so if ordering changes in future versions we can adjust in load
        size = size.wrapping_add(1 + strlen(*object_names.add(i as usize)) as i32 + 1);
        i += 1;
    }
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("describe_names"), size as u32));

    size = 0;
    i = 0;
    while i < total_objects {
        size = size.wrapping_add(2); // total number of states
        let ft = *figures.add(i as usize);
        let mut j = 0;
        while j < (*ft).ts as i32 {
            if !(*(*ft).seq.add(j as usize)).is_null() {
                size = size.wrapping_add(1 + strlen(lstring_value(symbol_name(*(*ft).seq_syms.add(j as usize)))) as i32 + 1);
            }
            j += 1;
        }
        i += 1;
    }
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("describe_states"), size as u32));

    size = 0;
    i = 0;
    while i < total_objects {
        size = size.wrapping_add(2); // total number of variables
        let ft = *figures.add(i as usize);
        let mut j = 0;
        while j < (*ft).tiv as i32 {
            if !(*(*ft).vars.add(j as usize)).is_null() {
                size = size.wrapping_add(1 + strlen(lstring_value(symbol_name(*(*ft).vars.add(j as usize)))) as i32 + 1);
            }
            j += 1;
        }
        i += 1;
    }
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("describe_lvars"), size as u32));

    // how many objects are we going to save, use a long to specify how many
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("object_list"), 4));

    let mut t: i32 = 0;
    let mut o = save_list;
    while !o.is_null() {
        t += 1;
        o = (*o).next;
    }

    // type and state aren't normal records because they will be remapped on loading
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("type"), (1 + 2 * t) as u32));
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("state"), (1 + 2 * t) as u32));

    // now save all the lvars for each object
    size = 0;
    o = save_list;
    while !o.is_null() {
        size = size.wrapping_add((**figures.add((*(*o).me).base.otype as usize)).tv as i32 * 5 + 2);
        o = (*o).next;
    }
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("lvars"), size as u32));

    i = 0;
    while i < TOTAL_OBJECT_VARS {
        let d = &(*addr_of!(object_descriptions))[i as usize];
        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, d.name, (1 + RC_type_size(d.type_).wrapping_mul(t)) as u32));
        i += 1;
    }

    add_light_spec(sd, (*this).Name);

    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("object_links"), (1 + 4 + level_total_object_links(this, save_list).wrapping_mul(8)) as u32));
    sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("light_links"), (1 + 4 + level_total_light_links(this, save_list).wrapping_mul(8)) as u32));

    if save_all != 0 {
        t = 0;
        let mut v = player_list;
        while !v.is_null() {
            t += 1;
            v = (*v).next;
        }
        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("player_info"), (t * 4 + 4) as u32));

        let tv = total_view_vars();
        let mut i2 = 0;
        while i2 < tv {
            sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, get_view_var_name(i2), (1 + 4 * t) as u32));
            i2 += 1;
        }
        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("random_start"), 5));

        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("weapon_array"), (1 + 4 + total_weapons.wrapping_mul(4).wrapping_mul(t)) as u32));

        let mut name_len: i32 = 0;
        v = player_list;
        while !v.is_null() {
            name_len = name_len.wrapping_add(strlen((*v).name.as_ptr()) as i32 + 2);
            v = (*v).next;
        }
        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("player_names"), name_len as u32));

        let fh = abuse_level_font_height(abuse_level_eh_font());
        sd_add_by_hand(sd, new_spec_entry(SPEC_IMAGE, cs!("thumb nail"), (4 + 160 * (100 + fh * 2)) as u32));
    }

    sd_calc_offsets(sd);

    let ret = sd_write(sd, filename);
    sd_dtor(sd);
    ret
}

// level.c:1630
#[export_name = "_ZN5level16write_thumb_nailEP5bFILEP5image"]
pub unsafe extern "C" fn level_write_thumb_nail(this: *mut level, fp: *mut bFILE, im: P) {
    let i = abuse_level_image_new(160, (100 + abuse_level_font_height(abuse_level_eh_font()) * 2) as i16);
    image_clear(i, -1);
    scale_put(im, i, 0, 0, 160, 100);
    if !(*this).first_name.is_null() {
        // 80-strlen(first_name)*eh->font()->width()/2 is size_t (unsigned) arithmetic
        let x: u32 = 80u32.wrapping_sub((strlen((*this).first_name) as u32).wrapping_mul(abuse_level_font_width(abuse_level_eh_font()) as u32) / 2);
        jcfont_put_string(abuse_level_eh_font(), i, x as i32, 100, (*this).first_name, -1);
    }

    let mut buf = [0i8; 80];
    // HEADLESS: deterministic, no wall clock
    strcpy(buf.as_mut_ptr(), cs!("00:00:00 Monday January 01"));
    let x: u32 = 80u32.wrapping_sub((strlen(buf.as_ptr()) as u32).wrapping_mul(abuse_level_font_width(abuse_level_eh_font()) as u32) / 2);
    jcfont_put_string(abuse_level_eh_font(), i, x as i32, 100 + abuse_level_font_height(abuse_level_eh_font()), buf.as_mut_ptr(), -1);

    bf_write_short(fp, abuse_level_image_width(i) as u16);
    bf_write_short(fp, abuse_level_image_height(i) as u16);
    let mut y: i32 = 0;
    while y < abuse_level_image_height(i) {
        bf_write(fp, abuse_level_image_scan_line(i, y as i16) as P, abuse_level_image_width(i) as u32);
        y += 1;
    }

    abuse_level_image_delete(i);
}

// level.c:1658
#[export_name = "_ZN5level17write_player_infoEP5bFILEP11object_node"]
pub unsafe extern "C" fn level_write_player_info(this: *mut level, fp: *mut bFILE, save_list: *mut object_node) {
    let mut t: i32 = 0;
    let mut v = player_list;
    while !v.is_null() {
        t += 1;
        v = (*v).next;
    }
    bf_write_long(fp, t as u32);

    v = player_list;
    while !v.is_null() {
        bf_write_long(fp, object_to_number_in_list(vfocus(v), save_list) as u32);
        v = (*v).next;
    }

    let tv = total_view_vars();
    let mut i: i32 = 0;
    while i < tv {
        bf_write_byte(fp, RC_L as u8);
        v = player_list;
        while !v.is_null() {
            bf_write_long(fp, view_get_view_var_value(v, i) as u32);
            v = (*v).next;
        }
        i += 1;
    }

    bf_write_byte(fp, RC_L as u8);
    bf_write_long(fp, rand_on as u32);

    bf_write_byte(fp, RC_L as u8);
    bf_write_long(fp, total_weapons as u32);
    v = player_list;
    while !v.is_null() {
        i = 0;
        while i < total_weapons {
            bf_write_long(fp, *(*v).weapons.add(i as usize) as u32);
            i += 1;
        }
        v = (*v).next;
    }

    v = player_list;
    while !v.is_null() {
        let len: i32 = strlen((*v).name.as_ptr()) as i32 + 1;
        bf_write_byte(fp, len as u8);
        bf_write(fp, (*v).name.as_mut_ptr() as P, len as u32);
        v = (*v).next;
    }
}

// level.c:1695
#[export_name = "_ZN5level16load_player_infoEP5bFILEP14spec_directoryP11object_node"]
pub unsafe extern "C" fn level_load_player_info(this: *mut level, fp: *mut bFILE, sd: *mut spec_directory, save_list: *mut object_node) -> i32 {
    let ret: i32;
    let mut se = sd_find(sd, cs!("player_info"));
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);

        let mut set_first_view: i32 = 0;
        if first_view() == player_list {
            set_first_view = 1;
        }
        let mut my_player_number: i32 = -1;

        let mut v = player_list;
        while !v.is_null() {
            (*v).suggest.send_view = 0;
            (*v).suggest.send_weapon_change = 0;
            v = (*v).next;
        }

        v = player_list;
        while !v.is_null() {
            if view_local_player(v) != 0 {
                my_player_number = (*v).player_number;
            }
            v = (*v).next;
        }

        while !player_list.is_null() {
            // delete all of the views (they will get recreated)
            v = player_list;
            if !(*v).focus.is_null() {
                if !(*vfocus(v)).base.Controller.is_null() {
                    (*vfocus(v)).base.Controller = null_mut();
                }
                abuse_level_go_delete(vfocus(v));
            }

            player_list = (*player_list).next;
            abuse_level_view_delete(v);
        }

        let total_players: i32 = bf_read_long(fp) as i32;
        let mut last: *mut view = null_mut();
        let mut i: i32 = 0;
        while i < total_players {
            let o = number_to_object_in_list(bf_read_long(fp) as i32, save_list);
            v = abuse_level_view_new(o, null_mut(), 0);
            if !o.is_null() {
                (*o).base.Controller = v as *mut _;
            }
            if !player_list.is_null() {
                (*last).next = v;
            } else {
                player_list = v;
            }
            last = v;
            i += 1;
        }
        if set_first_view != 0 {
            abuse_level_game_set_first_view(player_list);
        }

        i = 0;
        while i < total_view_vars() {
            let find_name = get_view_var_name(i);
            se = sd_find(sd, find_name);

            if !se.is_null() {
                bf_seek(fp, (*se).offset as i32, 0);
                if bf_read_byte(fp) as i32 == RC_L {
                    v = player_list;
                    while !v.is_null() {
                        view_set_view_var_value(v, i, bf_read_long(fp) as i32);
                        v = (*v).next;
                    }
                }
            } else {
                v = player_list;
                while !v.is_null() {
                    view_set_view_var_value(v, i, 0);
                    v = (*v).next;
                }
            }
            i += 1;
        }

        se = sd_find(sd, cs!("random_start")); // start of index into random table
        if !se.is_null() {
            bf_seek(fp, (*se).offset as i32, 0);
            if bf_read_byte(fp) as i32 == RC_L {
                rand_on = bf_read_long(fp) as u16;
            }
        } else {
            rand_on = 0;
        }

        se = sd_find(sd, cs!("weapon_array"));
        if !se.is_null() {
            bf_seek(fp, (*se).offset as i32, 0);
            if bf_read_byte(fp) as i32 == RC_L {
                let m: i32 = bf_read_long(fp) as i32; // how many weapons existed when last saved
                v = player_list;
                while !v.is_null() {
                    i = 0;
                    while i < m {
                        let x: i32 = bf_read_long(fp) as i32;
                        if i < total_weapons {
                            *(*v).weapons.add(i as usize) = x;
                            *(*v).last_weapons.add(i as usize) = x;
                        }
                        i += 1;
                    }
                    v = (*v).next;
                }
            }
        } else {
            v = player_list;
            while !v.is_null() {
                memset((*v).last_weapons as P, 0xff, (total_weapons as usize).wrapping_mul(4));
                memset((*v).weapons as P, 0xff, (total_weapons as usize).wrapping_mul(4));
                v = (*v).next;
            }
        }

        se = sd_find(sd, cs!("player_names"));
        if !se.is_null() {
            bf_seek(fp, (*se).offset as i32, 0);
            v = player_list;
            while !v.is_null() {
                let len: u8 = bf_read_byte(fp);
                bf_read(fp, (*v).name.as_mut_ptr() as P, len as u32);
                v = (*v).next;
            }
        }

        ret = 1;
        recalc_local_view_space();
    } else {
        let fun = make_find_symbol(cs!("set_player_defaults"));
        if symbol_function(fun) != l_undefined {
            let mut f = player_list;
            let o = current_object;
            while !f.is_null() {
                if !(*f).focus.is_null() {
                    current_object = vfocus(f);
                    let m = mark_heap(TMP_SPACE);
                    eval_function(fun, null_mut());
                    restore_heap(m, TMP_SPACE);
                }
                f = (*f).next;
            }
            current_object = o;
        }
        ret = 0;
    }

    let mut vw = player_list;
    while !vw.is_null() {
        if total_weapons != 0 && has_weapon(vw, (*vw).current_weapon) == 0 {
            (*vw).suggest.send_weapon_change = 1;
            (*vw).suggest.new_weapon = 0;
        }
        vw = (*vw).next;
    }

    ret
}

// level.c:1855
#[export_name = "_ZN5level13write_objectsEP5bFILEP11object_node"]
pub unsafe extern "C" fn level_write_objects(this: *mut level, fp: *mut bFILE, save_list: *mut object_node) {
    // record information in the file about what the data structures look like right now
    bf_write_short(fp, total_objects as u16); // mark how many objects we know about right now

    let mut i: i32 = 0;
    while i < total_objects {
        // loop through all the object types we know of
        bf_write_byte(fp, (strlen(*object_names.add(i as usize)) as u32 + 1) as u8); // sizeof name
        bf_write(fp, *object_names.add(i as usize) as P, strlen(*object_names.add(i as usize)) as u32 + 1); // write object name
        i += 1;
    }

    // write state numbers and names for each object
    i = 0;
    while i < total_objects {
        let mut total: i32 = 0;
        let ft = *figures.add(i as usize);
        let mut j: i32 = 0;
        while j < (*ft).ts as i32 {
            if !(*(*ft).seq.add(j as usize)).is_null() {
                total += 1;
            }
            j += 1;
        }
        bf_write_short(fp, total as u16);

        j = 0;
        while j < (*ft).ts as i32 {
            if !(*(*ft).seq.add(j as usize)).is_null() {
                let state_name = lstring_value(symbol_name(*(*ft).seq_syms.add(j as usize)));
                bf_write_byte(fp, (strlen(state_name) as u32 + 1) as u8);
                bf_write(fp, state_name as P, strlen(state_name) as u32 + 1);
            }
            j += 1;
        }
        i += 1;
    }

    // write object lvar names
    i = 0;
    while i < total_objects {
        let ft = *figures.add(i as usize);
        bf_write_short(fp, (*ft).tv);
        let mut x: i32 = 0;
        while x < (*ft).tv as i32 {
            let mut j: i32 = 0;
            while j < (*ft).tiv as i32 {
                if !(*(*ft).vars.add(j as usize)).is_null() && *(*ft).var_index.add(j as usize) as i32 == x {
                    let var_name = lstring_value(symbol_name(*(*ft).vars.add(j as usize)));
                    bf_write_byte(fp, (strlen(var_name) as u32 + 1) as u8);
                    bf_write(fp, var_name as P, strlen(var_name) as u32 + 1);
                }
                j += 1;
            }
            x += 1;
        }
        i += 1;
    }

    let mut t: i32 = 0;
    let mut o = save_list;
    while !o.is_null() {
        t += 1;
        o = (*o).next;
    }
    bf_write_long(fp, t as u32);

    bf_write_byte(fp, RC_S as u8); // save type info for each record
    o = save_list;
    while !o.is_null() {
        bf_write_short(fp, (*(*o).me).base.otype);
        o = (*o).next;
    }

    bf_write_byte(fp, RC_S as u8); // save state info for each record
    o = save_list;
    while !o.is_null() {
        bf_write_short(fp, go_reduced_state((*o).me) as u16);
        o = (*o).next;
    }

    o = save_list; // save lvars
    while !o.is_null() {
        let ft = *figures.add((*(*o).me).base.otype as usize);
        bf_write_short(fp, (*ft).tv);
        i = 0;
        while i < (*ft).tv as i32 {
            bf_write_byte(fp, RC_L as u8); // for now the only type allowed is long
            bf_write_long(fp, *(*(*o).me).lvars.add(i as usize) as u32);
            i += 1;
        }
        o = (*o).next;
    }

    i = 0;
    while i < so_total_vars(addr_of_mut!(default_simple) as P) {
        let t2: i32 = (*addr_of!(object_descriptions))[i as usize].type_;
        bf_write_byte(fp, t2 as u8);
        o = save_list;
        while !o.is_null() {
            match t2 {
                RC_C => bf_write_byte(fp, so_get_var((*o).me, i) as u8),
                RC_S => bf_write_short(fp, so_get_var((*o).me, i) as u16),
                RC_L => bf_write_long(fp, so_get_var((*o).me, i) as u32),
                _ => {}
            }
            o = (*o).next;
        }
        i += 1;
    }
}

// level.c:1950
#[export_name = "_ZN5level18total_object_linksEP11object_node"]
pub unsafe extern "C" fn level_total_object_links(this: *mut level, list: *mut object_node) -> i32 {
    let mut tl: i32 = 0;
    let mut o = list;
    while !o.is_null() {
        tl = tl.wrapping_add(total_objects_of((*o).me));
        o = (*o).next;
    }
    tl
}

// level.c:1958
#[export_name = "_ZN5level17total_light_linksEP11object_node"]
pub unsafe extern "C" fn level_total_light_links(this: *mut level, list: *mut object_node) -> i32 {
    let mut tl: i32 = 0;
    let mut o = list;
    while !o.is_null() {
        tl = tl.wrapping_add(total_lights_of((*o).me));
        o = (*o).next;
    }
    tl
}

// level.c:1966
#[export_name = "_ZN5level11write_linksEP5bFILEP11object_nodeS3_"]
pub unsafe extern "C" fn level_write_links(this: *mut level, fp: *mut bFILE, save_list: *mut object_node, exclude_list: *mut object_node) {
    bf_write_byte(fp, RC_L as u8);
    bf_write_long(fp, level_total_object_links(this, save_list) as u32);

    let mut x: i32 = 1;
    let mut o = save_list;

    while !o.is_null() {
        let mut i: i32 = 0;
        while i < total_objects_of((*o).me) {
            bf_write_long(fp, x as u32);
            let x2: i32 = object_to_number_in_list(get_object((*o).me, i), save_list);
            if x2 != 0 {
                bf_write_long(fp, x2 as u32);
            } else {
                // save links to excluded items as negative
                bf_write_long(fp, (object_to_number_in_list((*o).me, exclude_list)).wrapping_neg() as u32);
            }
            i += 1;
        }
        o = (*o).next;
        x += 1;
    }

    bf_write_byte(fp, RC_L as u8);
    bf_write_long(fp, level_total_light_links(this, save_list) as u32);

    x = 1;
    o = save_list;
    while !o.is_null() {
        let mut i: i32 = 0;
        while i < total_lights_of((*o).me) {
            bf_write_long(fp, x as u32);
            bf_write_long(fp, light_to_number(get_light((*o).me, i)) as u32);
            i += 1;
        }
        o = (*o).next;
        x += 1;
    }
}

// level.c:2005
#[export_name = "_ZN5level10load_linksEP5bFILEP14spec_directoryP11object_nodeS5_"]
pub unsafe extern "C" fn level_load_links(this: *mut level, fp: *mut bFILE, sd: *mut spec_directory, save_list: *mut object_node, exclude_list: *mut object_node) {
    let mut se = sd_find(sd, cs!("object_links"));
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        if bf_read_byte(fp) as i32 == RC_L {
            let mut t: i32 = bf_read_long(fp) as i32;
            while t != 0 {
                let x1: i32 = bf_read_long(fp) as i32;
                // CONDITION(x1>=0, ...) is compiled out (NO_CHECK)
                let x2: i32 = bf_read_long(fp) as i32;
                let p: *mut go;
                let q = number_to_object_in_list(x1, save_list);
                if x2 > 0 {
                    p = number_to_object_in_list(x2, save_list);
                } else {
                    p = number_to_object_in_list(x2.wrapping_neg(), exclude_list);
                }
                if !q.is_null() {
                    so_add_object(q, p);
                } else {
                    dprintf(cs!("bad object link\n"));
                }

                t = t.wrapping_sub(1);
            }
        }
    }

    se = sd_find(sd, cs!("light_links"));
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        if bf_read_byte(fp) as i32 == RC_L {
            let mut t: i32 = bf_read_long(fp) as i32;
            while t != 0 {
                let x1: i32 = bf_read_long(fp) as i32;
                let x2: i32 = bf_read_long(fp) as i32;
                let p = number_to_object_in_list(x1, save_list);
                if !p.is_null() {
                    so_add_light(p, number_to_light(x2));
                } else {
                    dprintf(cs!("bad object/light link\n"));
                }
                t = t.wrapping_sub(1);
            }
        }
    }
}

// level.c:2056
#[export_name = "_ZN5level13write_optionsEP5bFILE"]
pub unsafe extern "C" fn level_write_options(this: *mut level, fp: *mut bFILE) {
    // save background scroll rate
    bf_write_byte(fp, RC_L as u8);
    bf_write_long(fp, bg_xmul as u32);
    bf_write_long(fp, bg_xdiv as u32);
    bf_write_long(fp, bg_ymul as u32);
    bf_write_long(fp, bg_ydiv as u32);

    bf_write_byte(fp, RC_L as u8);
    let mut ta: i32 = 0;
    let mut a = (*this).area_list;
    while !a.is_null() {
        ta += 1;
        a = (*a).next;
    }
    bf_write_long(fp, ta as u32);
    a = (*this).area_list;
    while !a.is_null() {
        bf_write_long(fp, (*a).x as u32);
        bf_write_long(fp, (*a).y as u32);
        bf_write_long(fp, (*a).w as u32);
        bf_write_long(fp, (*a).h as u32);
        bf_write_long(fp, (*a).active as u32);

        bf_write_long(fp, (*a).ambient as u32);
        bf_write_long(fp, (*a).view_xoff as u32);
        bf_write_long(fp, (*a).view_yoff as u32);
        bf_write_long(fp, (*a).ambient_speed as u32);
        bf_write_long(fp, (*a).view_xoff_speed as u32);
        bf_write_long(fp, (*a).view_yoff_speed as u32);
        a = (*a).next;
    }
    bf_write_byte(fp, RC_L as u8);
    bf_write_long(fp, (*this).ctick);
}

// level.c:2089
#[export_name = "_ZN5level12load_optionsEP14spec_directoryP5bFILE"]
pub unsafe extern "C" fn level_load_options(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE) {
    let mut se = sd_find(sd, cs!("bg_scroll_rate"));
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        if bf_read_byte(fp) as i32 != RC_L {
            bg_xmul = 1;
            bg_ymul = 1;
            bg_xdiv = 8;
            bg_ydiv = 8;
        } else {
            bg_xmul = bf_read_long(fp) as i32;
            bg_xdiv = bf_read_long(fp) as i32;
            bg_ymul = bf_read_long(fp) as i32;
            bg_ydiv = bf_read_long(fp) as i32;
        }
    } else {
        bg_xmul = 1;
        bg_ymul = 1;
        bg_xdiv = 8;
        bg_ydiv = 8;
    }

    se = sd_find(sd, cs!("area_list.v1"));
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        if bf_read_byte(fp) as i32 == RC_L {
            let mut l: *mut area_controller = null_mut();
            let mut p: *mut area_controller;
            let ta: i32 = bf_read_long(fp) as i32;
            let mut i: i32 = 0;
            while i < ta {
                let x: i32 = bf_read_long(fp) as i32;
                let y: i32 = bf_read_long(fp) as i32;
                let w: i32 = bf_read_long(fp) as i32;
                let h: i32 = bf_read_long(fp) as i32;
                p = abuse_level_area_new(x, y, w, h, null_mut());
                if !l.is_null() {
                    (*l).next = p;
                } else {
                    (*this).area_list = p;
                }
                l = p;
                (*p).active = bf_read_long(fp) as i32;
                (*p).ambient = bf_read_long(fp) as i32;
                (*p).view_xoff = bf_read_long(fp) as i32;
                (*p).view_yoff = bf_read_long(fp) as i32;
                (*p).ambient_speed = bf_read_long(fp) as i32;
                (*p).view_xoff_speed = bf_read_long(fp) as i32;
                (*p).view_yoff_speed = bf_read_long(fp) as i32;
                i += 1;
            }
        }
    }

    se = sd_find(sd, cs!("tick_counter"));
    if !se.is_null() {
        bf_seek(fp, (*se).offset as i32, 0);
        if bf_read_byte(fp) as i32 == RC_L {
            level_set_tick_counter(this, bf_read_long(fp));
        } else {
            level_set_tick_counter(this, 0);
        }
    } else {
        level_set_tick_counter(this, 0);
    }
}

// level.c:2148
#[export_name = "_ZN5level21write_cache_prof_infoEv"]
pub unsafe extern "C" fn level_write_cache_prof_info(this: *mut level) {
    if abuse_level_cash_prof_is_on() != 0 {
        let mut pf_name = [0i8; 100];
        if !(*this).first_name.is_null() {
            get_prof_assoc_filename((*this).first_name, pf_name.as_mut_ptr());
        } else {
            get_prof_assoc_filename((*this).Name, pf_name.as_mut_ptr());
        }

        let mut sdm = MaybeUninit::<spec_directory>::uninit();
        let sd = sdm.as_mut_ptr();
        sd_ctor(sd);
        sd_add_by_hand(sd, new_spec_entry(SPEC_DATA_ARRAY, cs!("cache profile info"), cache_prof_size(addr_of_mut!(cash) as P) as u32));
        sd_calc_offsets(sd);
        let fp2 = sd_write(sd, pf_name.as_mut_ptr());
        if fp2.is_null() {
            show_help(cs!("Unable to open cache profile output file"));
        } else {
            cache_prof_write(addr_of_mut!(cash) as P, fp2);
            abuse_bfile_delete(fp2);
        }
        sd_delete_entries(sd);
        sd_dtor(sd);
    }
}

// level.c:2175
#[export_name = "_ZN5level15load_cache_infoEP14spec_directoryP5bFILE"]
pub unsafe extern "C" fn level_load_cache_info(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE) {
    if symbol_value(l_empty_cache) == l_undefined || symbol_value(l_empty_cache).is_null() {
        let mut pf_name = [0i8; 100];
        if !(*this).first_name.is_null() {
            get_prof_assoc_filename((*this).first_name, pf_name.as_mut_ptr()); // cache info from original filename if this is a savegame
        } else {
            get_prof_assoc_filename((*this).Name, pf_name.as_mut_ptr());
        }

        cache_load_cache_prof_info(addr_of_mut!(cash) as P, pf_name.as_mut_ptr(), this);
    }
}

// level.c:2191
#[export_name = "_ZN5level4saveEPci"]
pub unsafe extern "C" fn level_save(this: *mut level, filename: CS, save_all: i32) -> i32 {
    if save_all == 0 && symbol_value(l_keep_backup) != l_undefined && !symbol_value(l_keep_backup).is_null() {
        // make a backup
        let fp = open_file(filename, cs!("rb")); // does the file already exist?
        if abuse_bfile_open_failure(fp) == 0 {
            unlink(cs!("levsave.bak"));
            let bk = open_file(cs!("levsave.bak"), cs!("wb"));
            if abuse_bfile_open_failure(bk) != 0 {
                dprintf(cs!("unable to open backup file levsave.bak"));
            } else {
                let mut size: i32 = abuse_bfile_file_size(fp);
                let buf = jmalloc(0x1000, cs!("copy buf")) as *mut u8;
                let tr_outer: i32 = 1;
                // C++ BUG: the inner `int tr` shadows the loop variable, so the loop only ends when
                // size reaches 0 (it never ends when a read returns 0 bytes)
                while size != 0 && tr_outer != 0 {
                    let mut tr: i32 = bf_read(fp, buf as P, 0x1000);
                    if tr != 0 {
                        tr = bf_write(bk, buf as P, tr as u32);
                    }
                    size = size.wrapping_sub(tr);
                }
                jfree(buf as P);
            }
            abuse_bfile_delete(bk);
            chmod(cs!("levsave.bak"), 0o777);
        }
        abuse_bfile_delete(fp);
    }

    // if we are not doing a savegame then change the first_name to this name
    if save_all == 0 {
        if !(*this).first_name.is_null() {
            jfree((*this).first_name as P);
        }
        (*this).first_name = jmalloc(strlen(filename) as i32 + 1, cs!("level first name")) as CS;
        strcpy((*this).first_name, filename);
    }

    let players: *mut object_node;
    let objs: *mut object_node;
    if save_all != 0 {
        players = null_mut();
    } else {
        players = make_player_onodes(-1);
    }

    objs = level_make_not_list(this, players); // negate the above list

    let fp = level_create_dir(this, filename, save_all, objs, players);
    if abuse_bfile_open_failure(fp) == 0 {
        if !(*this).first_name.is_null() {
            bf_write_byte(fp, (strlen((*this).first_name) as u32 + 1) as u8);
            bf_write(fp, (*this).first_name as P, strlen((*this).first_name) as u32 + 1);
        } else {
            bf_write_byte(fp, 1);
            bf_write_byte(fp, 0);
        }

        bf_write_long(fp, (*this).fg_width as u32);
        bf_write_long(fp, (*this).fg_height as u32);

        // the lstl() byte-order passes of the C++ are identities on a little-endian host
        bf_write(fp, (*this).map_fg as P, 2u32.wrapping_mul((*this).fg_width as u32).wrapping_mul((*this).fg_height as u32));

        bf_write_long(fp, (*this).bg_width as u32);
        bf_write_long(fp, (*this).bg_height as u32);

        bf_write(fp, (*this).map_bg as P, 2u32.wrapping_mul((*this).bg_width as u32).wrapping_mul((*this).bg_height as u32));

        level_write_options(this, fp);

        level_write_objects(this, fp, objs);
        write_lights(fp);
        level_write_links(this, fp, objs, players);
        if save_all != 0 {
            level_write_player_info(this, fp, objs);
            level_write_thumb_nail(this, fp, screen);
        }

        abuse_bfile_delete(fp);
        chmod(filename, 0o777);
        level_write_cache_prof_info(this);
    } else {
        show_help(cs!("Unable to open file for saving\n"));
        abuse_bfile_delete(fp);
        return 0;
    }

    delete_object_list(players);
    delete_object_list(objs);

    1
}

// level.c:2336 (called from the C++ constructor shim)
#[no_mangle]
pub unsafe extern "C" fn abuse_level_ctor_size(this: *mut level, width: i32, height: i32, name: CS) {
    abuse_level_game_need_refresh();
    (*this).area_list = null_mut();
    level_set_tick_counter(this, 0);

    (*this).attack_list = null_mut();
    (*this).attack_list_size = 0;
    (*this).attack_total = 0;

    (*this).target_list = null_mut();
    (*this).target_list_size = 0;
    (*this).target_total = 0;

    (*this).block_list = null_mut();
    (*this).block_list_size = 0;
    (*this).block_total = 0;

    (*this).all_block_list = null_mut();
    (*this).all_block_list_size = 0;
    (*this).all_block_total = 0;

    (*this).Name = null_mut();
    (*this).first_name = null_mut();

    // set_name(name): Name=strcpy(jrealloc(Name,strlen(name)+1,"map name"),name)
    (*this).Name = strcpy(jrealloc((*this).Name as P, strlen(name) as i32 + 1, cs!("map name")) as CS, name);
    (*this).first = null_mut();
    (*this).first_active = null_mut();

    (*this).fg_width = width as u16;
    (*this).fg_height = height as u16;
    let fgw = (*this).fg_width;
    let fgh = (*this).fg_height;
    calc_bgsize(fgw, fgh, addr_of_mut!((*this).bg_width), addr_of_mut!((*this).bg_height));

    (*this).map_bg = jmalloc(2i32.wrapping_mul((*this).bg_width as i32).wrapping_mul((*this).bg_height as i32), cs!("map bg")) as *mut u16;
    (*this).map_fg = jmalloc(2i32.wrapping_mul((*this).fg_width as i32).wrapping_mul((*this).fg_height as i32), cs!("map fg")) as *mut u16;

    memset((*this).map_bg as P, 0, 2usize.wrapping_mul((*this).bg_width as usize).wrapping_mul((*this).bg_height as usize));
    memset((*this).map_fg as P, 0, 2usize.wrapping_mul((*this).fg_width as usize).wrapping_mul((*this).fg_height as usize));

    let mut i: i32 = 0;
    while i < (*this).fg_width as i32 {
        *(*this).map_fg.offset(i as isize) = 1;
        *(*this).map_fg.offset(((*this).fg_width as i32).wrapping_mul((*this).fg_height as i32 - 1).wrapping_add(i) as isize) = 1;
        i += 1;
    }
    i = 0;
    while i < (*this).fg_height as i32 {
        *(*this).map_fg.offset(((*this).fg_width as i32).wrapping_mul(i) as isize) = 1;
        *(*this).map_fg.offset(((*this).fg_width as i32).wrapping_mul(i).wrapping_add((*this).fg_width as i32 - 1) as isize) = 1;
        i += 1;
    }

    (*this).total_objs = 0;
    level_insert_players(this);
}

// level.c:2389
#[export_name = "_ZN5level10add_objectEP11game_object"]
pub unsafe extern "C" fn level_add_object(this: *mut level, new_guy: *mut go) {
    (*this).total_objs = (*this).total_objs.wrapping_add(1);
    (*new_guy).next = null_mut();
    if cflag((*new_guy).base.otype, CFLAG_ADD_FRONT) != 0 {
        if (*this).first.is_null() {
            (*this).first = new_guy;
        } else {
            (*(*this).last).next = new_guy;
        }
        (*this).last = new_guy;
    } else if (*this).first.is_null() {
        (*this).first = new_guy;
        (*this).last = new_guy;
    } else {
        (*new_guy).next = (*this).first;
        (*this).first = new_guy;
    }
}

// level.c:2412
#[export_name = "_ZN5level16add_object_afterEP11game_objectS1_"]
pub unsafe extern "C" fn level_add_object_after(this: *mut level, new_guy: *mut go, who: *mut go) {
    if who.is_null() {
        level_add_object(this, new_guy);
    } else {
        (*this).total_objs = (*this).total_objs.wrapping_add(1);
        if who == (*this).last {
            (*this).last = new_guy;
        }
        (*new_guy).next = (*who).next;
        (*who).next = new_guy;
    }
}

// level.c:2424
#[export_name = "_ZN5level13delete_objectEP11game_object"]
pub unsafe extern "C" fn level_delete_object(this: *mut level, who: *mut go) {
    level_remove_object(this, who);
    abuse_level_go_delete(who);
}

// level.c:2430
#[export_name = "_ZN5level12remove_blockEP11game_object"]
pub unsafe extern "C" fn level_remove_block(this: *mut level, who: *mut go) {
    let mut i: i32 = 0;
    let mut o = (*this).block_list;
    while i < (*this).block_total {
        if *o == who {
            // is this object in the block list?
            (*this).block_total -= 1; // squish the block list in
            o = o.add(1);
            let mut j = i;
            while j < (*this).block_total {
                *(*this).block_list.offset(j as isize) = *(*this).block_list.offset(j as isize + 1);
                j += 1;
            }
        } else {
            o = o.add(1);
        }
        i += 1;
    }
}

// level.c:2448: searches through the all_block list for who and if it finds it deletes it
#[export_name = "_ZN5level16remove_all_blockEP11game_object"]
pub unsafe extern "C" fn level_remove_all_block(this: *mut level, who: *mut go) {
    let mut i: i32 = 0;
    let mut o = (*this).all_block_list;
    while i < (*this).all_block_total {
        if *o == who {
            (*this).all_block_total -= 1;
            o = o.add(1);
            let mut j = i;
            while j < (*this).all_block_total {
                *(*this).all_block_list.offset(j as isize) = *(*this).all_block_list.offset(j as isize + 1);
                j += 1;
            }
        } else {
            o = o.add(1);
        }
        i += 1;
    }
}

// level.c:2464
#[export_name = "_ZN5level13remove_objectEP11game_object"]
pub unsafe extern "C" fn level_remove_object(this: *mut level, who: *mut go) {
    if !dev_cont.is_null() {
        dev_notify_deleted_object(dev_cont, who);
    }

    if who == (*this).first {
        if who == (*this).last {
            (*this).last = null_mut();
        }
        (*this).first = (*(*this).first).next;
    } else {
        let mut o = (*this).first;
        while !o.is_null() && (*o).next != who {
            o = (*o).next;
        }
        if !o.is_null() {
            (*o).next = (*who).next;
            if (*o).next.is_null() {
                (*this).last = o;
            }
        } else {
            return; // if object is not in level, don't try to do anything else
        }
    }
    (*this).total_objs = (*this).total_objs.wrapping_sub(1);

    if (*this).first_active == who {
        (*this).first_active = (*who).next_active;
    } else {
        let mut o = (*this).first_active;
        while !o.is_null() && (*o).next_active != who {
            o = (*o).next_active;
        }
        if !o.is_null() {
            (*o).next_active = (*who).next_active;
        }
    }

    if ((*who).base.Flags & KNOWN_FLAG) != 0 {
        let mut o = (*this).first;
        while !o.is_null() {
            let mut t = total_objects_of(o);
            let mut i: i32 = 0;
            while i < t {
                if get_object(o, i) == who {
                    so_remove_object(o, who);
                    t = total_objects_of(o);
                }
                i += 1;
            }
            o = (*o).next;
        }
    }

    if (*who).base.otype < 0xffff {
        if can_block(who) != 0 {
            // remove object from block list and all_block if necessary
            level_remove_block(this, who);
            level_remove_all_block(this, who);
        } else if hurtable(who) != 0 {
            level_remove_all_block(this, who);
        }
    }

    let mut t = total_objects_of(who);
    while t != 0 {
        so_remove_object(who, get_object(who, 0));
        t -= 1;
    }

    t = total_lights_of(who);
    while t != 0 {
        so_remove_light(who, get_light(who, 0));
        t -= 1;
    }
}

// level.c:2532: move to end of list, so we are drawn last, therefore top
#[export_name = "_ZN5level8to_frontEP11game_object"]
pub unsafe extern "C" fn level_to_front(this: *mut level, o: *mut go) {
    if o == (*this).last {
        return;
    }
    (*this).first_active = null_mut(); // make sure nothing goes screwy with the active list

    if o == (*this).first {
        (*this).first = (*(*this).first).next;
    } else {
        let mut w = (*this).first;
        while !w.is_null() && (*w).next != o {
            w = (*w).next;
        }
        if w.is_null() {
            return;
        }
        (*w).next = (*o).next;
    }

    (*(*this).last).next = o;
    (*o).next = null_mut();
    (*this).last = o;
}

// level.c:2552: to make the character drawn in back, put at front of list
#[export_name = "_ZN5level7to_backEP11game_object"]
pub unsafe extern "C" fn level_to_back(this: *mut level, o: *mut go) {
    if o == (*this).first {
        return;
    }
    (*this).first_active = null_mut(); // make sure nothing goes screwy with the active list

    let mut w = (*this).first;
    while !w.is_null() && (*w).next != o {
        w = (*w).next;
    }
    if w.is_null() {
        return;
    }
    if (*this).last == o {
        (*this).last = w;
    }
    (*w).next = (*o).next;
    (*o).next = (*this).first;
    (*this).first = o;
}

// level.c:2568
#[export_name = "_ZN5level9find_selfEP11game_object"]
pub unsafe extern "C" fn level_find_self(this: *mut level, me: *mut go) -> *mut go {
    me
}

// level.c:2573
#[export_name = "_ZN5level11find_objectEll"]
pub unsafe extern "C" fn level_find_object(this: *mut level, x: i32, y: i32) -> *mut go {
    let mut x1: i32 = 0;
    let mut y1: i32 = 0;
    let mut x2: i32 = 0;
    let mut y2: i32 = 0;
    let mut o = (*this).first;
    while !o.is_null() {
        go_picture_space(o, &mut x1, &mut y1, &mut x2, &mut y2);
        if x < x2 && x >= x1 && y < y2 && y >= y1 {
            return o;
        }
        o = (*o).next;
    }
    null_mut()
}

// level.c:2588
#[inline(always)]
fn remap(x: i32, tl: i32) -> i32 {
    if x == 0 {
        -1
    } else if x == tl.wrapping_sub(1) {
        tl.wrapping_add(1)
    } else {
        x
    }
}

// level.c:2591
#[export_name = "_ZN5level20foreground_intersectEllRlS0_"]
pub unsafe extern "C" fn level_foreground_intersect(this: *mut level, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32) {
    let tl: i32 = abuse_level_game_ftile_width();
    let th: i32 = abuse_level_game_ftile_height();
    let mut j: i32;
    let mut xp1: i32;
    let mut yp1: i32;
    let mut xp2: i32;
    let mut yp2: i32;
    let swap: i32;
    let mut blockx1: i32;
    let mut blocky1: i32;
    let mut blockx2: i32;
    let mut blocky2: i32;
    let mut block: i32;
    let mut bx: i32;
    let mut by: i32;
    let mut bdat: *mut u8;

    blockx1 = x1;
    blocky1 = y1;
    blockx2 = *x2;
    blocky2 = *y2;
    if blockx1 > blockx2 {
        let s = blockx1;
        blockx1 = blockx2;
        blockx2 = s;
    }
    if blocky1 > blocky2 {
        let s = blocky1;
        blocky1 = blocky2;
        blocky2 = s;
    }
    blockx1 = (blockx1.wrapping_sub(2)) / tl - 1;
    blockx2 = (blockx2.wrapping_add(tl).wrapping_add(2)) / tl + 1;
    blocky1 = (blocky1.wrapping_sub(2)) / th - 1;
    blocky2 = (blocky2.wrapping_add(th).wrapping_add(2)) / th + 1;

    if blockx2 >= (*this).fg_width as i32 {
        *x2 = tl.wrapping_mul((*this).fg_width as i32).wrapping_sub(1);
    }
    if blocky2 >= (*this).fg_height as i32 {
        *y2 = th.wrapping_mul((*this).fg_height as i32).wrapping_sub(1);
    }
    blockx1 = if blockx1 > 0 { blockx1 } else { 0 };
    blocky1 = if blocky1 > 0 { blocky1 } else { 0 };

    if blockx1 > blockx2 || blocky1 > blocky2 {
        return;
    }

    // now check all the map positions this line could intersect
    bx = blockx1;
    while bx <= blockx2 {
        by = blocky1;
        while by <= blocky2 {
            // the_game->get_map_fg(bx,by) reads current_level, not this
            block = lv_get_fg(current_level, bx, by) as i32;
            if block > BLACK {
                // don't check BLACK, should be no points in it
                // now check all the line segments in the block
                let f: *mut foretile = abuse_level_game_get_fg(block);
                let block_list: *mut boundary = (*f).points;
                let total: u8 = (*block_list).base.tot;
                bdat = (*block_list).base.data;
                let mut ins: *mut u8 = (*(*f).points).inside;
                let xo: i32 = bx.wrapping_mul(tl);
                let yo: i32 = by.wrapping_mul(th);
                j = 0;
                while j < total as i32 - 1 {
                    // find the starting and ending points for this segment
                    xp1 = xo.wrapping_add(remap(*bdat as i32, tl));
                    bdat = bdat.add(1);

                    yp1 = yo.wrapping_add(remap_y(*bdat as i32, th));
                    bdat = bdat.add(1);

                    xp2 = xo.wrapping_add(remap(*bdat as i32, tl));
                    yp2 = yo.wrapping_add(remap_y(*bdat.add(1) as i32, th));

                    let ox2 = *x2;
                    let oy2 = *y2;
                    if *ins != 0 {
                        setback_intersect(x1, y1, x2, y2, xp1, yp1, xp2, yp2, 1);
                    } else {
                        setback_intersect(x1, y1, x2, y2, xp1, yp1, xp2, yp2, -1);
                    }
                    if ox2 != *x2 || oy2 != *y2 {
                        last_tile_hit_x = bx;
                        last_tile_hit_y = by;
                    }
                    j += 1;
                    ins = ins.add(1);
                }
            }
            by += 1;
        }
        bx += 1;
    }
}
#[inline(always)]
fn remap_y(y: i32, th: i32) -> i32 {
    remap(y, th)
}

// level.c:2671
#[export_name = "_ZN5level21vforeground_intersectEllRl"]
pub unsafe extern "C" fn level_vforeground_intersect(this: *mut level, x1: i32, mut y1: i32, y2: *mut i32) {
    let tl: i32 = f_wid;
    let th: i32 = f_hi;
    let mut j: i32;
    let mut xp1: i32;
    let mut yp1: i32;
    let mut xp2: i32;
    let mut yp2: i32;
    let blocky1: i32;
    let blocky2: i32;
    let block: i32;
    let bx: i32;
    let mut by: i32;
    let mut checkx: i32;
    let mut bdat: *mut u8;

    let mut y_addback: i32;
    if y1 > *y2 {
        blocky1 = *y2 / th;
        blocky2 = y1 / th;
        y_addback = blocky2.wrapping_mul(f_hi);
    } else {
        blocky1 = y1 / th;
        blocky2 = *y2 / th;
        y_addback = blocky1.wrapping_mul(f_hi);
    }

    y1 = y1.wrapping_sub(y_addback);
    *y2 = (*y2).wrapping_sub(y_addback);

    bx = x1 / f_wid;
    checkx = x1.wrapping_sub(bx.wrapping_mul(f_wid));

    // now check all the map positions this line could intersect
    by = blocky1;
    while by <= blocky2 {
        let block = lv_get_fg(current_level, bx, by) as i32; // the_game->get_map_fg(bx,by)

        // now check all the line segments in the block
        let f: *mut foretile = abuse_level_game_get_fg(block);
        let block_list: *mut boundary = (*f).points;

        let total: u8 = (*block_list).base.tot;
        bdat = (*block_list).base.data;
        let mut ins: *mut u8 = (*(*f).points).inside;

        j = 0;
        while j < total as i32 - 1 {
            // find the starting and ending points for this segment
            xp1 = remap(*bdat as i32, tl);
            bdat = bdat.add(1);

            yp1 = remap(*bdat as i32, th);
            bdat = bdat.add(1);

            xp2 = remap(*bdat as i32, tl);
            yp2 = remap(*bdat.add(1) as i32, th);

            let oy2 = *y2;
            // the by-value x1 is read before the call; the x2 reference is checkx itself
            if *ins != 0 {
                let cx1 = checkx;
                setback_intersect(cx1, y1, addr_of_mut!(checkx), y2, xp1, yp1, xp2, yp2, 1);
            } else {
                let cx1 = checkx;
                setback_intersect(cx1, y1, addr_of_mut!(checkx), y2, xp1, yp1, xp2, yp2, -1);
            }
            if oy2 != *y2 {
                last_tile_hit_x = bx;
                last_tile_hit_y = by;
            }
            j += 1;
            ins = ins.add(1);
        }
        by += 1;
        y1 = y1.wrapping_sub(f_hi);
        *y2 = (*y2).wrapping_sub(f_hi);
        y_addback = y_addback.wrapping_add(f_hi);
    }
    *y2 = (*y2).wrapping_add(y_addback);
}

// level.c:2746
#[export_name = "_ZN5level11send_signalEl"]
pub unsafe extern "C" fn level_send_signal(this: *mut level, signal: i32) {
    if signal != 0 {
        // signal 0 is never sent!
        let mut o = (*this).first_active;
        while !o.is_null() {
            // o->recieve_signal(signal) is an empty inline in the C++
            o = (*o).next_active;
        }
    }
}

// level.c:2757
#[export_name = "_ZN5level5crushEP11game_objectii"]
pub unsafe extern "C" fn level_crush(this: *mut level, by_who: *mut go, xamount: i32, yamount: i32) -> i32 {
    let mut xv: i32;
    let mut yv: i32;
    let mut crushed: i32 = 0;
    let mut o = (*this).first_active;
    while !o.is_null() {
        if hurtable(o) != 0 && o != by_who {
            xv = xamount.wrapping_neg();
            yv = yamount.wrapping_neg();
            if go_try_move(o, (*o).base.x, (*o).base.y, &mut xv, &mut yv, 3) == by_who {
                xv = xamount;
                yv = yamount;
                go_try_move(o, (*o).base.x, (*o).base.y, &mut xv, &mut yv, 3);
                if xv == 0 && yv == 0 {
                    if state_of(o) != dead && state_of(o) != dieing {
                        go_do_damage(
                            o,
                            (*abuse_level_go_current_figure(by_who)).hit_damage as i32,
                            by_who,
                            (*o).base.x,
                            (*o).base.y,
                            0,
                            0,
                        );
                    }
                    crushed = 1;
                }
            }
        }
        o = (*o).next_active;
    }
    crushed
}

// level.c:2793
#[export_name = "_ZN5level13platform_pushEP11game_objectii"]
pub unsafe extern "C" fn level_platform_push(this: *mut level, by_who: *mut go, xamount: i32, yamount: i32) -> i32 {
    let mut failed: i32 = 0;
    let mut xv: i32;
    let mut yv: i32;
    let mut o = (*this).first_active;
    while !o.is_null() {
        if is_playable(o) != 0 && state_of(o) != dieing && state_of(o) != dead {
            // check to see if the platform is going up and will run into us.
            let mut tvx: i32;
            let mut tvy: i32;
            if yamount < 0 {
                tvx = xamount.wrapping_neg();
                tvy = yamount.wrapping_neg();
                if go_try_move(o, (*o).base.x, (*o).base.y, &mut tvx, &mut tvy, 1) == by_who {
                    (*o).base.x = (*o).base.x.wrapping_add(tvx);
                    (*o).base.y = (*o).base.y.wrapping_add(tvy);
                }
            }

            xv = 0;
            yv = 2;
            if go_try_move(o, (*o).base.x, (*o).base.y, &mut xv, &mut yv, 1) == by_who {
                // are we standing on the platform?
                (*by_who).base.x = (*by_who).base.x.wrapping_neg();
                xv = xamount;
                yv = yamount;
                go_try_move(o, (*o).base.x, (*o).base.y, &mut xv, &mut yv, 3);
                if xv != xamount || yv != yamount {
                    failed = 1;
                }
                (*o).base.x = (*o).base.x.wrapping_add(xv);
                (*o).base.y = (*o).base.y.wrapping_add(yv);
                (*by_who).base.x = (*by_who).base.x.wrapping_neg();
            }
        }
        o = (*o).next_active;
    }
    (failed == 0) as i32
}

// level.c:2844
#[export_name = "_ZN5level15push_charactersEP11game_objectii"]
pub unsafe extern "C" fn level_push_characters(this: *mut level, by_who: *mut go, xamount: i32, yamount: i32) -> i32 {
    let mut xv: i32;
    let mut yv: i32;
    let mut failed: i32 = 0;
    // C++: `long tvx,tvy;` live in one stack slot each for the whole call (checked in the disassembly of
    // level.o), so tvy keeps its value from the previous iteration; at entry it is uninitialised stack
    // garbage, which the Rust cannot reproduce (0 here). It is never assigned when yamount>0 (see below).
    let mut tvy: i32 = TVY_UNINIT;
    let mut o = (*this).first_active;
    while !o.is_null() {
        if (is_playable(o) != 0 || pushable(o) != 0) && state_of(o) != dieing && state_of(o) != dead {
            xv = xamount.wrapping_neg();
            yv = yamount.wrapping_neg();
            let mut tvx: i32;
            if xv > 0 {
                tvx = xv.wrapping_add(1);
            } else if xv < 0 {
                tvx = xv.wrapping_sub(1);
            } else {
                tvx = 0;
            }
            // C++ BUG: the yv<0 branch assigns tvx, not tvy, so tvy stays uninitialised there
            if yv > 0 {
                tvy = yv.wrapping_add(1);
            } else if yv < 0 {
                tvx = yv.wrapping_sub(1);
            } else {
                tvy = 0;
            }
            if go_try_move(o, (*o).base.x.wrapping_add(xamount), (*o).base.y.wrapping_add(yamount), &mut tvx, &mut tvy, 3) == by_who {
                xv = xamount.wrapping_sub(tvx);
                yv = yamount.wrapping_sub(tvy);
                go_try_move(o, (*o).base.x, (*o).base.y, &mut xv, &mut yv, 3);
                (*o).base.x = (*o).base.x.wrapping_add(xv);
                (*o).base.y = (*o).base.y.wrapping_add(yv);
                if xv != xamount.wrapping_sub(tvx) || yv != yamount.wrapping_sub(tvy) {
                    failed = 1;
                }
            }
        }
        o = (*o).next_active;
    }
    (failed == 0) as i32
}
const TVY_UNINIT: i32 = 0;

// level.c:2873
#[export_name = "_ZN5level11find_xrangeEiiii"]
pub unsafe extern "C" fn level_find_xrange(this: *mut level, x: i32, y: i32, ty: i32, xd: i32) -> *mut go {
    let mut find_ydist: i32 = 100000;
    let mut find: *mut go = null_mut();
    let mut o = (*this).first_active;
    while !o.is_null() {
        if (*o).base.otype as i32 == ty {
            let x_dist: i32 = abs(x.wrapping_sub((*o).base.x));
            let y_dist: i32 = abs(y.wrapping_sub((*o).base.y));

            if x_dist < xd && y_dist < find_ydist {
                find_ydist = y_dist;
                find = o;
            }
        }
        o = (*o).next_active;
    }
    find
}

// level.c:2896
#[export_name = "_ZN5level13find_xclosestEiiiP11game_object"]
pub unsafe extern "C" fn level_find_xclosest(this: *mut level, x: i32, y: i32, ty: i32, who: *mut go) -> *mut go {
    let mut find_ydist: i32 = 100000;
    let mut find_xdist: i32 = 0xffffff;
    let mut find: *mut go = null_mut();
    let mut o = (*this).first_active;
    while !o.is_null() {
        if (*o).base.otype as i32 == ty && o != who {
            let x_dist: i32 = abs(x.wrapping_sub((*o).base.x));
            if x_dist < find_xdist {
                find_xdist = x_dist;
                find_ydist = abs(y.wrapping_sub((*o).base.y));
                find = o;
            } else if x_dist == find_xdist {
                let y_dist: i32 = abs(y.wrapping_sub((*o).base.y));
                if y_dist < find_ydist {
                    find_ydist = y_dist;
                    find = o;
                }
            }
        }
        o = (*o).next_active;
    }
    find
}

// level.c:2926
#[export_name = "_ZN5level12find_closestEiiiP11game_object"]
pub unsafe extern "C" fn level_find_closest(this: *mut level, x: i32, y: i32, ty: i32, who: *mut go) -> *mut go {
    let mut find_dist: i32 = 100000;
    let mut find: *mut go = null_mut();
    let mut o = (*this).first_active;
    while !o.is_null() {
        if (*o).base.otype as i32 == ty && o != who {
            let d: i32 = x
                .wrapping_sub((*o).base.x)
                .wrapping_mul(x.wrapping_sub((*o).base.x))
                .wrapping_add(y.wrapping_sub((*o).base.y).wrapping_mul(y.wrapping_sub((*o).base.y)));
            if d < find_dist {
                find = o;
                find_dist = d;
            }
        }
        o = (*o).next_active;
    }
    find
}

// level.c:2948
#[export_name = "_ZN5level12remove_lightEP12light_source"]
pub unsafe extern "C" fn level_remove_light(this: *mut level, which: P) {
    if abuse_level_light_known(which) != 0 {
        let mut o = (*this).first;
        while !o.is_null() {
            let t = total_lights_of(o);
            let mut i: i32 = 0;
            while i < t {
                if get_light(o, i) == which {
                    so_remove_light(o, get_light(o, i));
                }
                i += 1;
            }
            o = (*o).next;
        }
    }
    delete_light(which);
}

// level.c:2966
#[export_name = "_ZN5level9find_typeEii"]
pub unsafe extern "C" fn level_find_type(this: *mut level, ty: i32, mut skip: i32) -> *mut go {
    let mut l: *mut go = null_mut();
    let mut o = (*this).first;
    while !o.is_null() {
        if (*o).base.otype as i32 == ty {
            if skip == 0 {
                return o;
            }
            skip -= 1;
            l = o;
        }
        o = (*o).next;
    }
    l
}

// level.c:2983
#[export_name = "_ZN5level11hurt_radiusEllllP11game_objectS1_i"]
pub unsafe extern "C" fn level_hurt_radius(this: *mut level, x: i32, y: i32, r: i32, m: i32, from: *mut go, exclude: *mut go, max_push: i32) {
    if r < 1 {
        return; // avoid div by zero
    }
    let mut o = (*this).first_active;
    while !o.is_null() {
        if o != exclude && hurtable(o) != 0 {
            let y1: i32 = (*o).base.y;
            let y2: i32 = (*o).base.y.wrapping_sub(abuse_level_go_picture_height(o));
            let cx: i32 = abs((*o).base.x.wrapping_sub(x));
            let cy1: i32 = abs(y1.wrapping_sub(y));
            let mut d1: i32;
            let d2: i32;
            let cy2: i32 = abs(y2.wrapping_sub(y));
            if cx < cy1 {
                d1 = cx.wrapping_add(cy1).wrapping_sub(cx >> 1);
            } else {
                d1 = cx.wrapping_add(cy1).wrapping_sub(cy1 >> 1);
            }

            if cx < cy2 {
                d2 = cx.wrapping_add(cy2).wrapping_sub(cx >> 1);
            } else {
                d2 = cx.wrapping_add(cy2).wrapping_sub(cy2 >> 1);
            }
            if d2 < d1 {
                d1 = d2;
            }

            if d1 < r {
                let mut px: i32 = r.wrapping_sub(cx).wrapping_mul(max_push) / r;
                let mut py: i32 = r.wrapping_sub(cy1).wrapping_mul(max_push) / r;
                if (*o).base.x < x {
                    px = px.wrapping_neg();
                }
                if (*o).base.y < y {
                    py = py.wrapping_neg();
                }
                go_do_damage(o, r.wrapping_sub(d1).wrapping_mul(m) / r, from, x, y1, px, py);
            }
        }
        o = (*o).next_active;
    }
}

// level.c:3025
#[export_name = "_ZN5level16get_random_startEiP4view"]
pub unsafe extern "C" fn level_get_random_start(this: *mut level, min_player_dist: i32, exclude: *mut view) -> *mut go {
    let mut t: i32 = 0;
    let mut o = (*this).first;
    while !o.is_null() {
        if (*o).base.otype == start_position_type {
            t += 1; // count how many starts there are in the level
        }
        o = (*o).next;
    }

    if t == 0 {
        return null_mut(); // there aren't any starts in level!
    }

    let mut retries: i32 = t;
    loop {
        let mut ctry: i32 = (jrand() as i32) % t + 1;
        let mut n = (*this).first;
        n = (*this).first;
        while ctry != 0 && !n.is_null() {
            if (*n).base.otype == start_position_type {
                o = n;
                ctry -= 1;
            }
            n = (*n).next;
        }

        let mut too_close: i32 = 0;
        let mut v = player_list;
        while !v.is_null() {
            if v != exclude {
                let cx: i32 = abs(view_x_center(v).wrapping_sub((*o).base.x));
                let cy: i32 = abs(view_y_center(v).wrapping_sub((*o).base.y));
                let d: i32;
                if cx < cy {
                    d = cx.wrapping_add(cy).wrapping_sub(cx >> 1);
                } else {
                    d = cx.wrapping_add(cy).wrapping_sub(cy >> 1);
                }
                if d < min_player_dist {
                    too_close = 1;
                }
            }
            v = (*v).next;
        }
        if too_close != 0 {
            retries -= 1;
        } else {
            retries = 0;
        }
        if retries == 0 {
            break;
        }
    }

    o
}

// level.c:3072
#[export_name = "_ZN5level14insert_playersEv"]
pub unsafe extern "C" fn level_insert_players(this: *mut level) {
    let mut start: i32 = 0;
    let mut i: i32 = 0;
    while i < total_objects {
        if strcmp(*object_names.add(i as usize), cs!("START")) == 0 {
            start = i;
        }
        i += 1;
    }

    let mut f = player_list;
    while !f.is_null() {
        let st = level_find_type(this, start, (*f).player_number);
        if !st.is_null() {
            (*vfocus(f)).base.x = (*st).base.x;
            (*vfocus(f)).base.y = (*st).base.y;
        }
        level_add_object_after(this, vfocus(f), st);
        f = (*f).next;
    }
}

// level.c:3097
#[export_name = "_ZN5level12add_attackerEP11game_object"]
pub unsafe extern "C" fn level_add_attacker(this: *mut level, who: *mut go) {
    if (*this).attack_total >= (*this).attack_list_size {
        // see if we need to grow the list size..
        (*this).attack_list_size += 1;
        (*this).attack_list = jrealloc((*this).attack_list as P, 4i32.wrapping_mul((*this).attack_list_size), cs!("attack_list")) as *mut *mut go;
    }
    *(*this).attack_list.offset((*this).attack_total as isize) = who;
    (*this).attack_total += 1;
}

// level.c:3111
#[export_name = "_ZN5level10add_targetEP11game_object"]
pub unsafe extern "C" fn level_add_target(this: *mut level, who: *mut go) {
    if (*this).target_total >= (*this).target_list_size {
        (*this).target_list_size += 1;
        (*this).target_list = jrealloc((*this).target_list as P, 4i32.wrapping_mul((*this).target_list_size), cs!("target_list")) as *mut *mut go;
    }
    *(*this).target_list.offset((*this).target_total as isize) = who;
    (*this).target_total += 1;
}

// level.c:3125
#[export_name = "_ZN5level9add_blockEP11game_object"]
pub unsafe extern "C" fn level_add_block(this: *mut level, who: *mut go) {
    if (*this).block_total >= (*this).block_list_size {
        (*this).block_list_size += 1;
        (*this).block_list = jrealloc((*this).block_list as P, 4i32.wrapping_mul((*this).block_list_size), cs!("block_list")) as *mut *mut go;
    }
    *(*this).block_list.offset((*this).block_total as isize) = who;
    (*this).block_total += 1;
}

// level.c:3138
#[export_name = "_ZN5level13add_all_blockEP11game_object"]
pub unsafe extern "C" fn level_add_all_block(this: *mut level, who: *mut go) {
    if (*this).all_block_total >= (*this).all_block_list_size {
        (*this).all_block_list_size += 1;
        (*this).all_block_list = jrealloc((*this).all_block_list as P, 4i32.wrapping_mul((*this).all_block_list_size), cs!("all_block_list")) as *mut *mut go;
    }
    *(*this).all_block_list.offset((*this).all_block_total as isize) = who;
    (*this).all_block_total += 1;
}

/// the type-list scan shared by find_object_in_area / find_object_in_angle:
/// `for (;!NILP(v) && lnumber_value(CAR(v))!=o->otype;v=CDR(v));`
unsafe fn list_has_type(list: P, otype: u16) -> bool {
    let mut v = list as *mut cons_cell;
    while !v.is_null() && lnumber_value((*v).car) != otype as i32 {
        v = (*v).cdr as *mut cons_cell;
    }
    !v.is_null()
}

// level.c:3151
#[export_name = "_ZN5level19find_object_in_areaEllllllPvP11game_object"]
pub unsafe extern "C" fn level_find_object_in_area(this: *mut level, x: i32, y: i32, x1: i32, y1: i32, x2: i32, y2: i32, list: P, exclude: *mut go) -> *mut go {
    let mut closest: *mut go = null_mut();
    let mut closest_distance: i32 = 0xfffffff;
    let mut o = (*this).first_active;
    while !o.is_null() {
        let mut xp1: i32 = 0;
        let mut yp1: i32 = 0;
        let mut xp2: i32 = 0;
        let mut yp2: i32 = 0;
        go_picture_space(o, &mut xp1, &mut yp1, &mut xp2, &mut yp2);

        if !(xp1 > x2 || xp2 < x1 || yp1 > y2 || yp2 < y1) && o != exclude {
            // check to see if the type is in the list
            if list_has_type(list, (*o).base.otype) {
                let xo: i32 = abs((*o).base.x.wrapping_sub(x));
                let yo: i32 = abs((*o).base.y.wrapping_sub(y));
                let distance: i32 = xo.wrapping_mul(xo).wrapping_add(yo.wrapping_mul(yo));
                if distance < closest_distance {
                    closest_distance = distance;
                    closest = o;
                }
            }
        }
        o = (*o).next_active;
    }
    closest
}

// level.c:3187
#[export_name = "_ZN5level20find_object_in_angleEllllPvP11game_object"]
pub unsafe extern "C" fn level_find_object_in_angle(this: *mut level, x: i32, y: i32, start_angle: i32, end_angle: i32, list: P, exclude: *mut go) -> *mut go {
    let mut closest: *mut go = null_mut();
    let mut closest_distance: i32 = 0xfffffff;
    let mut o = (*this).first_active;
    while !o.is_null() {
        let angle: i32 = lisp_atan2((*o).base.y.wrapping_sub(y), (*o).base.x.wrapping_sub(x));
        if ((start_angle <= end_angle && (angle >= start_angle && angle <= end_angle))
            || (start_angle > end_angle && (angle >= start_angle || angle <= end_angle)))
            && o != exclude
        {
            // check to see if the type is in the list
            if list_has_type(list, (*o).base.otype) {
                let xo: i32 = abs((*o).base.x.wrapping_sub(x));
                let yo: i32 = abs((*o).base.y.wrapping_sub(y));
                let distance: i32 = xo.wrapping_mul(xo).wrapping_add(yo.wrapping_mul(yo));
                if distance < closest_distance {
                    closest_distance = distance;
                    closest = o;
                }
            }
        }
        o = (*o).next_active;
    }
    closest
}

// level.c:3220
#[export_name = "_ZN5level13make_not_listEP11object_node"]
pub unsafe extern "C" fn level_make_not_list(this: *mut level, list: *mut object_node) -> *mut object_node {
    let mut f: *mut object_node = null_mut();
    let mut l: *mut object_node = null_mut();
    let mut o = (*this).first;
    while !o.is_null() {
        if object_to_number_in_list(o, list) == 0 {
            let q = new_object_node(o, null_mut());
            if !f.is_null() {
                (*l).next = q;
            } else {
                f = q;
            }
            l = q;
        }
        o = (*o).next;
    }
    f
}

// level.c:3240
#[export_name = "_ZN5level17write_object_infoEPc"]
pub unsafe extern "C" fn level_write_object_info(this: *mut level, filename: CS) {
    let fp = open_FILE(filename, cs!("wb"));
    if !fp.is_null() {
        let mut i: i32 = 0;
        let mut o = (*this).first;
        while !o.is_null() {
            let n = i;
            i += 1;
            __fprintf_chk(
                fp,
                2,
                cs!("%3d %s %4d %4d %4d %4d %04d\n"),
                n,
                *object_names.add((*o).base.otype as usize),
                (*o).base.x,
                (*o).base.y,
                (*o).base.Xvel,
                (*o).base.Yvel,
                (*o).base.current_frame as i32,
            );
            o = (*o).next;
        }
        fclose(fp);
    }
}

// level.c:3257 (called from the C++ constructor shim)
#[no_mangle]
pub unsafe extern "C" fn abuse_level_area_ctor(this: *mut area_controller, x: i32, y: i32, w: i32, h: i32, next: *mut area_controller) {
    (*this).x = x;
    (*this).y = y;
    (*this).w = w;
    (*this).h = h;
    (*this).next = next;
    (*this).active = 0;

    (*this).ambient = -1;
    (*this).view_xoff = -1;
    (*this).view_yoff = -1;
    (*this).ambient_speed = 2;
    (*this).view_xoff_speed = 4;
    (*this).view_yoff_speed = 4;
}

// ---- accessors (were shim/common/tramp_level.cc, PLAN 4.5; allocation and stat/tile helpers stay C++ for now) ----
use crate::ports::objects::{go_current_figure, go_tx, go_ty, type_has_sequence};
use crate::types::fonts::JCFont;
use crate::types::image::image as image_t;
use crate::types::light_source::light_source;
use crate::types::simple_object::game_object;

#[no_mangle]
pub unsafe extern "C" fn abuse_level_go_current_figure(o: *mut go) -> *mut crate::types::figure::figure { go_current_figure(o as *mut game_object) }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_go_tx(o: *mut go, x: i32) -> i32 { go_tx(o as *mut game_object, x) }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_go_ty(o: *mut go, y: i32) -> i32 { go_ty(o as *mut game_object, y) }
/// simple_object::has_sequence(s) via figures[otype]->has_sequence(s)
#[no_mangle]
pub unsafe extern "C" fn abuse_level_go_has_sequence(o: *mut go, s: i32) -> i32 {
    let so = &(*(o as *mut game_object)).base;
    type_has_sequence(*crate::ports::chars::figures.offset(so.otype as isize), s) as i32
}
#[no_mangle]
pub unsafe extern "C" fn abuse_level_light_known(l: *mut c_void) -> i32 { (*(l as *mut light_source)).known as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_game_first_view() -> *mut crate::types::view::view { (*crate::ports::game::the_game).first_view }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_game_set_first_view(v: *mut crate::types::view::view) {
    (*crate::ports::game::the_game).first_view = v;
}
#[no_mangle]
pub unsafe extern "C" fn abuse_level_game_need_refresh() { (*crate::ports::game::the_game).refresh = 1; }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_eh_bright_color() -> i32 { crate::ports::ant::abuse_ant_eh_bright_color() }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_eh_font() -> *mut c_void { crate::ports::ant::abuse_ant_eh_font() }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_font_height(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).th }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_font_width(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).tl }
/// image::scan_line(y) = data + y*w (imlib/include/image.hpp:104)
#[no_mangle]
pub unsafe extern "C" fn abuse_level_image_scan_line(im: *mut c_void, y: i16) -> *mut u8 {
    let im = im as *mut image_t;
    (*im).data.offset(y as isize * (*im).w as isize)
}
#[no_mangle]
pub unsafe extern "C" fn abuse_level_image_width(im: *mut c_void) -> i32 { (*(im as *mut image_t)).w as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_image_height(im: *mut c_void) -> i32 { (*(im as *mut image_t)).h as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_cash_prof_is_on() -> i32 {
    let c = &raw mut cash as *mut crate::types::cache::cache_list;
    ((*c).prof_data != core::ptr::null_mut()) as i32
}

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN5levelC2EP14spec_directoryP5bFILEPc"]
pub unsafe extern "C" fn level_ctor_file_c2(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE, lev_name: *mut i8) {
    abuse_level_ctor_file(this, sd, fp, lev_name)
}
#[export_name = "_ZN5levelC1EP14spec_directoryP5bFILEPc"]
pub unsafe extern "C" fn level_ctor_file_c1(this: *mut level, sd: *mut spec_directory, fp: *mut bFILE, lev_name: *mut i8) {
    abuse_level_ctor_file(this, sd, fp, lev_name)
}
#[export_name = "_ZN5levelC2EiiPc"]
pub unsafe extern "C" fn level_ctor_size_c2(this: *mut level, width: i32, height: i32, name: *mut i8) {
    abuse_level_ctor_size(this, width, height, name)
}
#[export_name = "_ZN5levelC1EiiPc"]
pub unsafe extern "C" fn level_ctor_size_c1(this: *mut level, width: i32, height: i32, name: *mut i8) {
    abuse_level_ctor_size(this, width, height, name)
}
#[export_name = "_ZN5levelD2Ev"]
pub unsafe extern "C" fn level_dtor_d2(this: *mut level) {
    abuse_level_dtor(this)
}
#[export_name = "_ZN5levelD1Ev"]
pub unsafe extern "C" fn level_dtor_d1(this: *mut level) {
    abuse_level_dtor(this)
}
#[export_name = "_ZN15area_controllerC2EllllPS_"]
pub unsafe extern "C" fn area_controller_ctor_c2(this: *mut area_controller, x: i32, y: i32, w: i32, h: i32, next: *mut area_controller) {
    abuse_level_area_ctor(this, x, y, w, h, next)
}
#[export_name = "_ZN15area_controllerC1EllllPS_"]
pub unsafe extern "C" fn area_controller_ctor_c1(this: *mut area_controller, x: i32, y: i32, w: i32, h: i32, next: *mut area_controller) {
    abuse_level_area_ctor(this, x, y, w, h, next)
}

// ---- the forwards of tramp_level.cc, now in Rust. `new X(args)` is operator new plus the exported constructor;
// `new image(w, h)` is the C++ default-argument call image(w, h, NULL, 0). The game_object destructor is D1, the
// area_controller destructor is trivial, and image is deleted through its vtable (slot 2, the deleting destructor).
extern "C" {
    #[link_name = "_ZN11game_objectC1Eii"] fn lvl_go_ctor(this: *mut c_void, ty: i32, load: i32);
    #[link_name = "_ZN11game_objectD1Ev"] fn lvl_go_dtor(this: *mut c_void);
    #[link_name = "_ZN15area_controllerC1EllllPS_"] fn lvl_area_ctor(this: *mut c_void, x: i32, y: i32, w: i32, h: i32, next: *mut area_controller);
    #[link_name = "_ZN5imageC1EssPhs"] fn lvl_image_ctor(this: *mut c_void, w: i16, h: i16, buf: *mut u8, create: i16);
    #[link_name = "_ZN4songC1EPc"] fn lvl_song_ctor(this: *mut c_void, name: CS);
    #[link_name = "_ZN4songD1Ev"] fn lvl_song_dtor(this: *mut c_void);
}
unsafe fn abuse_level_go_new(ty: i32, load: i32) -> *mut go {
    let p = crate::ports::jmalloc::operator_new(size_of::<go>() as u32);
    lvl_go_ctor(p, ty, load);
    p as *mut go
}
unsafe fn abuse_level_go_delete(o: *mut go) {
    if !o.is_null() { lvl_go_dtor(o as *mut c_void); crate::ports::jmalloc::operator_delete(o as *mut c_void) }
}
unsafe fn abuse_level_view_new(focus: *mut go, next: *mut view, number: i32) -> *mut view {
    crate::ports::view::abuse_view_new(focus as P, next, number)
}
unsafe fn abuse_level_view_delete(v: *mut view) { crate::ports::view::abuse_view_delete(v) }
unsafe fn abuse_level_area_new(x: i32, y: i32, w: i32, h: i32, next: *mut area_controller) -> *mut area_controller {
    let p = crate::ports::jmalloc::operator_new(size_of::<area_controller>() as u32);
    lvl_area_ctor(p, x, y, w, h, next);
    p as *mut area_controller
}
unsafe fn abuse_level_area_delete(a: *mut area_controller) {
    if !a.is_null() { crate::ports::jmalloc::operator_delete(a as *mut c_void) }
}
/// the_game->ftile_width() and ftile_height() return the f_wid and f_hi globals
unsafe fn abuse_level_game_ftile_width() -> i32 { f_wid }
unsafe fn abuse_level_game_ftile_height() -> i32 { f_hi }
/// the_game->get_fg(x): the foreground tile for x (game.rs get_fg_)
unsafe fn abuse_level_game_get_fg(x: i32) -> *mut foretile {
    crate::ports::game::get_fg_(the_game as *mut crate::types::game::game, x)
}
unsafe fn abuse_level_image_new(w: i16, h: i16) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<image_t>() as u32);
    lvl_image_ctor(p, w, h, null_mut(), 0);
    p
}
/// image is virtual (LinkedVt); its deleting destructor is slot 2
unsafe fn abuse_level_image_delete(im: P) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(P)>(im, 2)(im) }
}
/// status_manager calls: push and pop are skipped when there is no status manager, update is not
unsafe fn abuse_level_stat_push(st: CS) {
    if !stat_man.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(P, CS, P)>(stat_man, 0)(stat_man, st, null_mut()) }
}
unsafe fn abuse_level_stat_pop() {
    if !stat_man.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(P)>(stat_man, 2)(stat_man) }
}
unsafe fn abuse_level_stat_update(x: i32) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(P, i32)>(stat_man, 1)(stat_man, x)
}
unsafe fn abuse_level_song_new(name: CS) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::sound::song>() as u32);
    lvl_song_ctor(p, name);
    p
}
unsafe fn abuse_level_song_delete(s: P) {
    if !s.is_null() { lvl_song_dtor(s); crate::ports::jmalloc::operator_delete(s) }
}
