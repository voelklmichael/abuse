//! objects.c -- literal port of game_object (and simple_object's var table accessors).
//! game_object::game_object / ~game_object stay in C++ (shim/objects.cc forwards to abuse_game_object_ctor/dtor).
//! Inline members of simple_object / game_object / sequence / character_type are expanded by hand with the
//! same integer widths (uchar/ushort/schar fields, `sfxvel()` returns uchar, ...).
//!
//! Evaluation order (g++ -m32 -O2 evaluates call arguments right to left; checked in the disassembly of objects.o):
//!  * draw_tint / draw_double_tint: `cash.ctint(..)` is called BEFORE `x_center()` (rightmost argument first); in
//!    draw_double_tint's non-fade branch `ctint(tint2)` runs before `ctint(tint_id)`.
//!  * `((cons_cell *)am)->car = new_lisp_number(..)`: g++ loads `am` BEFORE the call (the result is stored through
//!    the pre-call value), so the load is written before the call here; the cdr links reload from the stack slots.
//!  * profile_add_time(otype, now.diff_time(prof1)) is a double -> float x87 conversion: done by
//!    shim/common/tramp_objects.cc (literal C++); the profiling branches are only reachable with the profile window.
//! Bugs kept: change_type frees lvars and returns without clearing it when otype>=0xffff; the game_object ctor
//! leaves `next` / `next_active` uninitialised; sfxvel()/sfyvel()/sfxacel()/sfyacel() return the uchar truncation of
//! -Fxvel for negative velocities (a value 0..255, not a negative number); RC_type_size(0) is 1 and CHECK is empty.
use crate::types::cache::cache_list;
use crate::types::char_tint::char_tint;
use crate::types::character_type::character_type;
use crate::types::cons_cell::cons_cell;
use crate::types::figure::figure;
use crate::types::filter::color_filter;
use crate::types::image::{image, palette};
use crate::types::morph_char::morph_char;
use crate::types::sequence::sequence;
use crate::types::simple_object::{game_object, object_node, simple_object};
use crate::types::timage::trans_image;
use crate::types::time_marker::time_marker;
use crate::types::view::view;
use core::ffi::c_void;
use core::ptr::{null_mut, read_volatile};

type P = *mut c_void;
type GO = *mut game_object;

// ---- constants -------------------------------------------------------------------------------------------------

const TOTAL_OBJECT_VARS: usize = 28; // objects.hpp
const TMP_SPACE: i32 = 1; // lisp.hpp enum { PERM_SPACE, TMP_SPACE }
const L_NUMBER: i32 = 2; // lisp.hpp
// enum character_state (chars.hpp)
const DEAD: i32 = 0;
const DIEING: i32 = 1;
const STOPPED: i32 = 2;
const START_RUN_JUMP: i32 = 3;
const RUN_JUMP: i32 = 4;
const RUN_JUMP_FALL: i32 = 5;
const END_RUN_JUMP: i32 = 6;
const FLINCH_UP: i32 = 7;
const FLINCH_DOWN: i32 = 8;
const RUNNING: i32 = 10;
// OFUN_* (chars.hpp)
const OFUN_AI: usize = 0;
const OFUN_MOVER: usize = 1;
const OFUN_DRAW: usize = 2;
const OFUN_MAP_DRAW: usize = 3;
const OFUN_DAMAGE: usize = 4;
const OFUN_NEXT_STATE: usize = 5;
const OFUN_CONSTRUCTOR: usize = 7;
const OFUN_RELOAD: usize = 8;
const OFUN_CHANGE_TYPE: usize = 10;
// CFLAG_* (chars.hpp)
const CFLAG_HURT_ALL: u16 = 0;
const CFLAG_STOPPABLE: u16 = 2;
const CFLAG_HURTABLE: u16 = 4;
// enum ability (ability.hpp)
const START_HP: i32 = 0;
const START_ACCEL: i32 = 1;
const STOP_ACCEL: i32 = 2;
const JUMP_XVEL: i32 = 3;
const JUMP_YVEL: i32 = 4;
const RUN_TOP_SPEED: i32 = 5;
const JUMP_TOP_SPEED: i32 = 6;
const PUSH_XRANGE: i32 = 8;
const WALK_TOP_SPEED: i32 = 9;
// extend.hpp / objects.hpp
const FLAG_JUST_HIT: i32 = 1;
const FLAG_JUST_BLOCKED: i32 = 2;
const FLOATING_FLAG: i32 = 4;
const BLOCKED_LEFT: i32 = 1;
const BLOCKED_RIGHT: i32 = 2;
const BLOCKED_UP: i32 = 4;
const BLOCKED_DOWN: i32 = 8;
// objects.hpp RC_*
const RC_C: i32 = 0;
const RC_S: i32 = 1;
const RC_L: i32 = 2;

// ---- externs ---------------------------------------------------------------------------------------------------

extern "C" {
    static mut cash: u8; // cache_list; only its address is used as `this`
    static mut color_table: *mut color_filter;
    static mut current_level: P;
    static mut current_vxadd: i32;
    static mut current_vyadd: i32;
    static mut default_simple: simple_object;
    static mut figures: *mut *mut character_type;
    static mut last_tile_hit_x: i32;
    static mut last_tile_hit_y: i32;
    static mut l_max_hp: P;
    static mut l_max_power: P;
    static mut l_object: P;
    static mut l_tile: P;
    static mut pal: *mut palette;
    static mut screen: *mut image;
    static mut the_game: P;
    static mut true_symbol: P;
    static mut rand_on: u16; // jrand.hpp
    static rtable: [u16; 1024];

    fn lbreak(fmt: *const i8, ...);
    fn exit(code: i32) -> !;
    fn memcpy(d: P, s: *const c_void, n: usize) -> P;
    fn memset(p: P, c: i32, n: usize) -> P;
    fn strcmp(a: *const i8, b: *const i8) -> i32;

    #[link_name = "_Z11get_abilityi7ability"]
    fn get_ability(who: i32, a: i32) -> i32;
    #[link_name = "_Z11symbol_namePv"]
    fn symbol_name(s: P) -> P;
    #[link_name = "_Z12flinch_state15character_state"]
    fn flinch_state(state: i32) -> i32;
    #[link_name = "_Z12restore_heapPvi"]
    fn restore_heap(m: P, heap: i32);
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(s: P) -> P;
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function(sym: P, args: P) -> P;
    #[link_name = "_Z13eval_user_funP11lisp_symbolPv"]
    fn eval_user_fun(sym: P, args: P) -> P;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(x: P) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(x: P) -> *mut i8;
    #[link_name = "_Z13new_cons_cellv"]
    fn new_cons_cell() -> P;
    #[link_name = "_Z14push_onto_listPvRS_"]
    fn push_onto_list(obj: P, list: *mut P);
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(x: i32) -> P;
    #[link_name = "_Z16new_lisp_pointerPv"]
    fn new_lisp_pointer(x: P) -> P;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: P);
    #[link_name = "_Z6lprintPv"]
    fn lprint(x: P);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const i8) -> P;
    #[link_name = "_Z9mark_heapi"]
    fn mark_heap(heap: i32) -> P;
    #[link_name = "_Z9profilingv"]
    fn profiling() -> i32;
    #[link_name = "_Znwj"]
    fn op_new(size: u32) -> P;
    #[link_name = "_ZdlPv"]
    fn op_delete(p: P);
    #[link_name = "_ZN10cache_list3figEi"]
    fn cache_fig(this: P, id: i32) -> *mut figure;
    #[link_name = "_ZN10cache_list5ctintEi"]
    fn cache_ctint(this: P, id: i32) -> *mut char_tint;
    #[link_name = "_ZN10morph_char4drawEP11game_objectP4view"]
    fn morph_char_draw(this: *mut morph_char, who: GO, v: *mut view);
    #[link_name = "_ZN10morph_charC1EP11game_objectiPFviEii"]
    fn morph_char_ctor(this: *mut morph_char, who: GO, to_type: i32, stat_fun: Option<unsafe extern "C" fn(i32)>,
                       anneal: i32, frames: i32);
    #[link_name = "_ZN11trans_image11put_remapedEP5imageiiPh"]
    fn ti_put_remaped(this: *mut trans_image, dst: *mut image, x: i32, y: i32, remap: *mut u8);
    #[link_name = "_ZN11trans_image12put_predatorEP5imageii"]
    fn ti_put_predator(this: *mut trans_image, dst: *mut image, x: i32, y: i32);
    #[link_name = "_ZN11trans_image13put_fade_tintEP5imageiiiiPhP12color_filterP7palette"]
    fn ti_put_fade_tint(this: *mut trans_image, dst: *mut image, x: i32, y: i32, fade: i32, max: i32, tint: *mut u8,
                        cf: *mut color_filter, pal: *mut palette);
    #[link_name = "_ZN11trans_image13put_scan_lineEP5imageiii"]
    fn ti_put_scan_line(this: *mut trans_image, dst: *mut image, x: i32, y: i32, line: i32);
    #[link_name = "_ZN11trans_image18put_double_remapedEP5imageiiPhS2_"]
    fn ti_put_double_remaped(this: *mut trans_image, dst: *mut image, x: i32, y: i32, r1: *mut u8, r2: *mut u8);
    #[link_name = "_ZN11trans_image8put_fadeEP5imageiiiiP12color_filterP7palette"]
    fn ti_put_fade(this: *mut trans_image, dst: *mut image, x: i32, y: i32, fade: i32, max: i32,
                   cf: *mut color_filter, pal: *mut palette);
    #[link_name = "_ZN11trans_image9put_imageEP5imageii"]
    fn ti_put_image(this: *mut trans_image, dst: *mut image, x: i32, y: i32);
    #[link_name = "_ZN13simple_object10add_objectEP11game_object"]
    fn so_add_object(this: *mut simple_object, o: GO);
    #[link_name = "_ZN13simple_object16set_morph_statusEP10morph_char"]
    fn so_set_morph_status(this: *mut simple_object, mc: *mut morph_char);
    #[link_name = "_ZN13simple_object8clean_upEv"]
    fn so_clean_up(this: *mut simple_object);
    #[link_name = "_ZN13simple_object9add_lightEP12light_source"]
    fn so_add_light(this: *mut simple_object, ls: P);
    #[link_name = "_ZN14character_type12get_sequenceE15character_state"]
    fn ct_get_sequence(this: *mut character_type, s: i32) -> *mut sequence;
    #[link_name = "_ZN4game13game_to_mouseEllP4viewRlS2_"]
    fn game_to_mouse(this: P, gamex: i32, gamey: i32, which: *mut view, x: *mut i32, y: *mut i32);
    #[link_name = "_ZN5level11is_attackerEP11game_object"]
    fn level_is_attacker(this: P, who: GO) -> i32;
    #[link_name = "_ZN5level16boundary_setbackEP11game_objectllRlS2_"]
    fn level_boundary_setback(this: P, subject: GO, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32) -> GO;
    #[link_name = "_ZN5level20all_boundary_setbackEP11game_objectllRlS2_"]
    fn level_all_boundary_setback(this: P, subject: GO, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32) -> GO;
    #[link_name = "_ZN5level20foreground_intersectEllRlS0_"]
    fn level_foreground_intersect(this: P, x1: i32, y1: i32, x2: *mut i32, y2: *mut i32);

    // shim/common/tramp_objects.cc
}

// objects.c:19-22
#[no_mangle]
pub static mut object_names: *mut *mut i8 = null_mut();
#[no_mangle]
pub static mut total_objects: i32 = 0;
#[no_mangle]
pub static mut current_object: GO = null_mut();
#[no_mangle]
pub static mut current_view: *mut view = null_mut();

#[repr(C)]
pub struct obj_desc {
    pub name: *mut i8,
    pub ty: i32,
}

macro_rules! od {
    ($n:expr, $t:expr) => {
        obj_desc { name: concat!($n, "\0").as_ptr() as *mut i8, ty: $t }
    };
}

/// objects.c:39  obj_desc object_descriptions[TOTAL_OBJECT_VARS]
#[no_mangle]
pub static mut object_descriptions: [obj_desc; TOTAL_OBJECT_VARS] = [
    od!("fade_dir", RC_C),
    od!("frame_dir", RC_C),
    od!("direction", RC_C),
    od!("gravity_on", RC_C),
    od!("fade_count", RC_C),
    od!("fade_max", RC_C),
    od!("active", RC_C),
    od!("flags", RC_C),
    od!("aitype", RC_C),
    od!("xvel", RC_L),
    od!("fxvel", RC_C),
    od!("yvel", RC_L),
    od!("fyvel", RC_C),
    od!("xacel", RC_L),
    od!("fxacel", RC_C),
    od!("yacel", RC_L),
    od!("fyacel", RC_C),
    od!("x", RC_L),
    od!("fx", RC_C),
    od!("y", RC_L),
    od!("fy", RC_C),
    od!("hp", RC_S),
    od!("mp", RC_S),
    od!("fmp", RC_S),
    od!("cur_frame", RC_S),
    od!("aistate", RC_S),
    od!("aistate_time", RC_S),
    od!("targetable", RC_C),
];

// ---- inline helpers (extend.hpp / chars.hpp / seq.hpp / jrand.hpp) ----------------------------------------------

#[inline(always)]
unsafe fn cashp() -> P {
    &raw mut cash as P
}

#[inline(always)]
unsafe fn fig_of(o: GO) -> *mut character_type {
    *figures.offset((*(o as *mut simple_object)).otype as isize)
}

/// character_type::get_fun(name)
#[inline(always)]
pub(crate) unsafe fn get_fun(t: *mut character_type, name: usize) -> P {
    (*t).fun_table[name]
}

/// character_type::get_cflag(name)
#[inline(always)]
pub(crate) unsafe fn get_cflag(t: *mut character_type, name: u16) -> i32 {
    ((*t).cflags & (1u16 << name)) as i32
}

/// character_type::has_sequence(s): `s<ts && seq[s]!=NULL` (s is an unsigned enum)
#[inline(always)]
pub(crate) unsafe fn type_has_sequence(t: *mut character_type, s: i32) -> bool {
    (s as u32) < ((*t).ts as u32) && !(*(*t).seq.offset(s as isize)).is_null()
}

/// game_object::has_sequence(s)
#[inline(always)]
unsafe fn has_sequence(o: GO, s: i32) -> bool {
    type_has_sequence(fig_of(o), s)
}

/// game_object::current_sequence()  (out-of-line character_type::get_sequence)
#[inline(always)]
unsafe fn current_sequence(o: GO) -> *mut sequence {
    ct_get_sequence(fig_of(o), (*(o as *mut simple_object)).state)
}

/// sequence::get_frame(current, direction): `if (direction>0) forward else backward` (cash.fig(seq[current]))
#[inline(always)]
unsafe fn seq_get_frame(s: *mut sequence, current: i16, direction: i32) -> *mut trans_image {
    let id = *(*s).seq.offset(current as isize);
    let f = cache_fig(cashp(), id);
    if direction > 0 {
        (*f).forward
    } else {
        (*f).backward
    }
}

/// game_object::picture()
#[inline(always)]
unsafe fn picture(o: GO) -> *mut trans_image {
    let s = o as *mut simple_object;
    let seq = current_sequence(o);
    seq_get_frame(seq, (*s).current_frame, (*s).direction as i32)
}

/// jrand() (jrand.hpp): rtable[(rand_on++)&1023]
#[inline(always)]
unsafe fn jrand() -> i32 {
    let idx = (rand_on & 1023) as usize;
    rand_on = rand_on.wrapping_add(1);
    rtable[idx] as i32
}

// simple_object accessors with the C++ widths
#[inline(always)]
unsafe fn sfxvel(s: *mut simple_object) -> u8 {
    if (*s).Xvel >= 0 { (*s).Fxvel } else { 0u8.wrapping_sub((*s).Fxvel) }
}
#[inline(always)]
unsafe fn sfyvel(s: *mut simple_object) -> u8 {
    if (*s).Yvel >= 0 { (*s).Fyvel } else { 0u8.wrapping_sub((*s).Fyvel) }
}
#[inline(always)]
unsafe fn sfxacel(s: *mut simple_object) -> u8 {
    if (*s).Xacel >= 0 { (*s).Fxacel } else { 0u8.wrapping_sub((*s).Fxacel) }
}
#[inline(always)]
unsafe fn sfyacel(s: *mut simple_object) -> u8 {
    if (*s).Yacel >= 0 { (*s).Fyacel } else { 0u8.wrapping_sub((*s).Fyacel) }
}
// set_fxvel(uchar xv) { Fxvel=abs(xv); }: the parameter is a uchar, abs of its promoted value is itself
#[inline(always)]
unsafe fn set_fxvel(s: *mut simple_object, v: i32) {
    (*s).Fxvel = (v as u8) as i32 as u8;
}
#[inline(always)]
unsafe fn set_fyvel(s: *mut simple_object, v: i32) {
    (*s).Fyvel = v as u8;
}
#[inline(always)]
unsafe fn set_fxacel(s: *mut simple_object, v: i32) {
    (*s).Fxacel = v as u8;
}
#[inline(always)]
unsafe fn set_fyacel(s: *mut simple_object, v: i32) {
    (*s).Fyacel = v as u8;
}
#[inline(always)]
unsafe fn set_flags(s: *mut simple_object, v: i32) {
    (*s).Flags = v as u8;
}
#[inline(always)]
unsafe fn floating(s: *mut simple_object) -> i32 {
    (*s).Flags as i32 & FLOATING_FLAG
}
#[inline(always)]
unsafe fn set_gravity(s: *mut simple_object, v: i32) {
    (*s).grav_on = v as u8;
}
#[inline(always)]
unsafe fn gravity(s: *mut simple_object) -> i32 {
    (*s).grav_on as i32
}
#[inline(always)]
unsafe fn set_xvel(s: *mut simple_object, v: i32) {
    (*s).Xvel = v;
}
#[inline(always)]
unsafe fn set_yvel(s: *mut simple_object, v: i32) {
    (*s).Yvel = v;
}
#[inline(always)]
unsafe fn set_xacel(s: *mut simple_object, v: i32) {
    (*s).Xacel = v;
}
#[inline(always)]
unsafe fn set_yacel(s: *mut simple_object, v: i32) {
    (*s).Yacel = v;
}
/// ushort hp()
#[inline(always)]
unsafe fn hp(s: *mut simple_object) -> i32 {
    (*s).Hp as i32
}
/// simple_object::get_object(x)
#[inline(always)]
unsafe fn get_object(s: *mut simple_object, x: i32) -> GO {
    if x >= (*s).tobjs as i32 {
        lbreak(b"bad x for object\n\0".as_ptr() as *const i8);
        exit(0);
    }
    *(*s).objs.offset(x as isize)
}
/// simple_object::get_light(x)
#[inline(always)]
unsafe fn get_light(s: *mut simple_object, x: i32) -> P {
    if x >= (*s).tlights as i32 {
        lbreak(b"bad x for light\n\0".as_ptr() as *const i8);
        exit(0);
    }
    *(*s).lights.offset(x as isize) as P
}

/// game_object::alive()
#[inline(always)]
unsafe fn alive(s: *mut simple_object) -> bool {
    !((*s).state == DEAD || hp(s) <= 0)
}
/// game_object::hurtable() / stoppable() / hurt_all()
#[inline(always)]
pub unsafe fn hurtable(o: GO) -> i32 {
    get_cflag(fig_of(o), CFLAG_HURTABLE)
}
#[inline(always)]
unsafe fn stoppable(o: GO) -> i32 {
    get_cflag(fig_of(o), CFLAG_STOPPABLE)
}
#[inline(always)]
unsafe fn hurt_all(o: GO) -> i32 {
    get_cflag(fig_of(o), CFLAG_HURT_ALL)
}

// profiling bookkeeping around lisp calls (see the header comment)
#[inline(always)]
unsafe fn prof_begin() -> *mut time_marker {
    if profiling() != 0 {
        abuse_objects_prof_begin()
    } else {
        null_mut() // C++ leaves prof1 uninitialised here and never reads it
    }
}
#[inline(always)]
unsafe fn prof_end_obj(o: GO, prof1: *mut time_marker) {
    if profiling() != 0 {
        abuse_objects_prof_end_obj(o, prof1);
    }
}

// ---- simple_object var table -------------------------------------------------------------------------------------

/// `int simple_object::total_vars()`  // objects.c:35
#[export_name = "_ZN13simple_object10total_varsEv"]
pub unsafe extern "C" fn simple_object_total_vars(_this: *mut simple_object) -> i32 {
    TOTAL_OBJECT_VARS as i32
}

/// `char *simple_object::var_name(int x)`  // objects.c:135
#[export_name = "_ZN13simple_object8var_nameEi"]
pub unsafe extern "C" fn simple_object_var_name(_this: *mut simple_object, x: i32) -> *mut i8 {
    object_descriptions[x as usize].name
}

/// `int simple_object::var_type(int x)`  // objects.c:140
#[export_name = "_ZN13simple_object8var_typeEi"]
pub unsafe extern "C" fn simple_object_var_type(_this: *mut simple_object, x: i32) -> i32 {
    object_descriptions[x as usize].ty
}

/// `void simple_object::set_var(int xx, ulong v)`  // objects.c:146
#[export_name = "_ZN13simple_object7set_varEim"]
pub unsafe extern "C" fn simple_object_set_var(this: *mut simple_object, xx: i32, v: u32) {
    let s = this;
    match xx {
        0 => (*s).Fade_dir = v as i8,
        1 => (*s).Frame_dir = v as i8,
        2 => (*s).direction = v as i8,
        3 => set_gravity(s, v as i32),
        4 => (*s).Fade_count = v as u8,
        5 => (*s).Fade_max = v as u8,
        6 => (*s).active = v as i8,
        7 => set_flags(s, v as i32),
        8 => (*s).Aitype = v as u8,
        9 => set_xvel(s, v as i32),
        10 => set_fxvel(s, v as i32),
        11 => set_yvel(s, v as i32),
        12 => set_fyvel(s, v as i32),
        13 => set_xacel(s, v as i32),
        14 => set_fxacel(s, v as i32),
        15 => set_yacel(s, v as i32),
        16 => set_fyacel(s, v as i32),
        17 => (*s).x = v as i32,
        18 => (*s).Fx = v as u8,
        19 => (*s).y = v as i32,
        20 => (*s).Fy = v as u8,
        21 => (*s).Hp = v as u16,
        22 => (*s).Mp = v as u16,
        23 => (*s).Fmp = v as u16,
        24 => (*s).current_frame = v as i16,
        25 => (*s).Aistate = v as u16,
        26 => (*s).Aistate_time = v as u16,
        27 => (*s).targetable_on = v as u8,
        _ => {}
    }
}

/// `long simple_object::get_var(int xx)`  // objects.c:186
#[export_name = "_ZN13simple_object7get_varEi"]
pub unsafe extern "C" fn simple_object_get_var(this: *mut simple_object, xx: i32) -> i32 {
    let s = this;
    match xx {
        0 => (*s).Fade_dir as i32,
        1 => (*s).Frame_dir as i32,
        2 => (*s).direction as i32,
        3 => gravity(s),
        4 => (*s).Fade_count as i32,
        5 => (*s).Fade_max as i32,
        6 => (*s).active as i32,
        7 => (*s).Flags as i32,
        8 => (*s).Aitype as i32,
        9 => (*s).Xvel,
        10 => (*s).Fxvel as i32,
        11 => (*s).Yvel,
        12 => (*s).Fyvel as i32,
        13 => (*s).Xacel,
        14 => (*s).Fxacel as i32,
        15 => (*s).Yacel,
        16 => (*s).Fyacel as i32,
        17 => (*s).x,
        18 => (*s).Fx as i32,
        19 => (*s).y,
        20 => (*s).Fy as i32,
        21 => (*s).Hp as i32,
        22 => (*s).Mp as i32,
        23 => (*s).Fmp as i32,
        24 => (*s).current_frame as i32,
        25 => (*s).Aistate as i32,
        26 => (*s).Aistate_time as i32,
        27 => (*s).targetable_on as i32,
        _ => 0,
    }
}

/// `int RC_type_size(int type)`  // objects.c:232 (CHECK is compiled out: NO_CHECK)
#[export_name = "_Z12RC_type_sizei"]
pub unsafe extern "C" fn RC_type_size(ty: i32) -> i32 {
    match ty {
        RC_C => 1,
        RC_S => 2,
        RC_L => 4,
        _ => 1,
    }
}

// ---- game_object -------------------------------------------------------------------------------------------------

/// `game_object *game_object::copy()`  // objects.c:25
#[export_name = "_ZN11game_object4copyEv"]
pub unsafe extern "C" fn game_object_copy(this: GO) -> GO {
    let s = this as *mut simple_object;
    let o = create((*s).otype as i32, (*s).x, (*s).y, 0, 0);
    let os = o as *mut simple_object;
    (*os).state = (*s).state;
    let mut i = 0;
    while i < TOTAL_OBJECT_VARS as i32 {
        let v = simple_object_get_var(s, i);
        simple_object_set_var(os, i, v as u32);
        i += 1;
    }
    let tv = (*fig_of(this)).tv as i32;
    memcpy((*o).lvars as P, (*this).lvars as *const c_void, (4 * tv) as usize);
    i = 0;
    while i < (*s).tobjs as i32 {
        let g = get_object(s, i);
        so_add_object(os, g);
        i += 1;
    }
    i = 0;
    while i < (*s).tlights as i32 {
        let l = get_light(s, i);
        so_add_light(os, l);
        i += 1;
    }
    o
}

/// `long game_object::get_var_by_name(char *name, int &error)`  // objects.c:84
#[export_name = "_ZN11game_object15get_var_by_nameEPcRi"]
pub unsafe extern "C" fn game_object_get_var_by_name(this: GO, name: *mut i8, error: *mut i32) -> i32 {
    let s = this as *mut simple_object;
    *error = 0;
    let mut i = 0;
    while i < TOTAL_OBJECT_VARS {
        if strcmp(object_descriptions[i].name, name) == 0 {
            return simple_object_get_var(s, i as i32);
        }
        i += 1;
    }
    i = 0;
    while (i as i32) < (*fig_of(this)).tiv as i32 {
        let t = fig_of(this);
        if strcmp(lstring_value(symbol_name(*(*t).vars.add(i))), name) == 0 {
            let t = fig_of(this);
            return *(*this).lvars.offset(*(*t).var_index.add(i) as isize);
        }
        i += 1;
    }
    *error = 1;
    0
}

/// `int game_object::set_var_by_name(char *name, long value)`  // objects.c:114
#[export_name = "_ZN11game_object15set_var_by_nameEPcl"]
pub unsafe extern "C" fn game_object_set_var_by_name(this: GO, name: *mut i8, value: i32) -> i32 {
    let s = this as *mut simple_object;
    let mut i = 0;
    while i < TOTAL_OBJECT_VARS {
        if strcmp(object_descriptions[i].name, name) == 0 {
            simple_object_set_var(s, i as i32, value as u32);
            return 1;
        }
        i += 1;
    }
    i = 0;
    while (i as i32) < (*fig_of(this)).tiv as i32 {
        let t = fig_of(this);
        if strcmp(lstring_value(symbol_name(*(*t).vars.add(i))), name) == 0 {
            let t = fig_of(this);
            *(*this).lvars.offset(*(*t).var_index.add(i) as isize) = value;
            return 1;
        }
        i += 1;
    }
    0
}

/// `void game_object::reload_notify()`  // objects.c:247
#[export_name = "_ZN11game_object13reload_notifyEv"]
pub unsafe extern "C" fn game_object_reload_notify(this: GO) {
    let ns = get_fun(fig_of(this), OFUN_RELOAD);
    if !ns.is_null() {
        let o = current_object;
        current_object = this;

        let m = mark_heap(TMP_SPACE);
        eval_function(ns, null_mut());
        restore_heap(m, TMP_SPACE);

        current_object = o;
    }
}

/// `void game_object::next_sequence()`  // objects.c:263
#[export_name = "_ZN11game_object13next_sequenceEv"]
pub unsafe extern "C" fn game_object_next_sequence(this: GO) {
    let s = this as *mut simple_object;
    let ns = get_fun(fig_of(this), OFUN_NEXT_STATE);
    if !ns.is_null() {
        current_object = this;
        let m = mark_heap(TMP_SPACE);
        let _ret = eval_function(ns, null_mut());
        restore_heap(m, TMP_SPACE);
    } else {
        match (*s).state {
            DIEING => game_object_set_state(this, DEAD, 1),
            END_RUN_JUMP => game_object_set_state(this, RUNNING, 1),
            DEAD | RUN_JUMP | RUN_JUMP_FALL | RUNNING => game_object_set_state(this, (*s).state, 1),
            START_RUN_JUMP => {
                set_yvel(s, get_ability((*s).otype as i32, JUMP_YVEL));
                if (*s).Xvel > 0 {
                    set_xvel(s, get_ability((*s).otype as i32, JUMP_XVEL));
                } else if (*s).Xvel < 0 {
                    set_xvel(s, get_ability((*s).otype as i32, JUMP_XVEL).wrapping_neg());
                }
                set_xacel(s, 0);
                set_fxacel(s, 0);
                set_gravity(s, 1);
                game_object_set_state(this, RUN_JUMP, 1);
            }
            FLINCH_UP | FLINCH_DOWN => {
                if gravity(s) != 0 {
                    if has_sequence(this, END_RUN_JUMP) {
                        game_object_set_state(this, END_RUN_JUMP, 1);
                    } else {
                        game_object_set_state(this, STOPPED, 1);
                    }
                } else {
                    game_object_set_state(this, STOPPED, 1);
                }
            }
            _ => game_object_set_state(this, STOPPED, 1),
        }
    }
}

/// `game_object::~game_object()` body, called from shim/objects.cc  // objects.c:322
#[no_mangle]
pub unsafe extern "C" fn abuse_game_object_dtor(this: GO) {
    if !(*this).lvars.is_null() {
        jfree((*this).lvars as P);
    }
    so_clean_up(this as *mut simple_object);
}

/// `void game_object::add_power(int amount)`  // objects.c:328
#[export_name = "_ZN11game_object9add_powerEi"]
pub unsafe extern "C" fn game_object_add_power(this: GO, amount: i32) {
    let s = this as *mut simple_object;
    let max_power = lnumber_value(symbol_value(l_max_power));
    let mut n = (*s).Mp as i32 + amount;
    if n < 0 {
        n = 0;
    }
    if n > max_power {
        n = max_power;
    }
    (*s).Mp = n as u16;
}

/// `void game_object::add_hp(int amount)`  // objects.c:337
#[export_name = "_ZN11game_object6add_hpEi"]
pub unsafe extern "C" fn game_object_add_hp(this: GO, amount: i32) {
    let s = this as *mut simple_object;
    if !(*s).Controller.is_null() && (*((*s).Controller as *mut view)).god != 0 {
        return;
    }
    let max_hp = lnumber_value(symbol_value(l_max_hp));
    let mut n = hp(s).wrapping_add(amount);
    if n < 0 {
        n = 0;
    }
    if n > max_hp {
        n = max_hp;
    }
    (*s).Hp = n as u16;
}

/// `int game_object::can_morph_into(int type)`  // objects.c:348
#[export_name = "_ZN11game_object14can_morph_intoEi"]
pub unsafe extern "C" fn game_object_can_morph_into(this: GO, ty: i32) -> i32 {
    let s = this as *mut simple_object;
    if ty != (*s).otype as i32 && ((*s).Mp as i32) >= (**figures.offset(ty as isize)).morph_power {
        1
    } else {
        0
    }
}

/// `void game_object::morph_into(int type, void (*stat_fun)(int), int anneal, int frames)`  // objects.c:355
#[export_name = "_ZN11game_object10morph_intoEiPFviEii"]
pub unsafe extern "C" fn game_object_morph_into(this: GO, ty: i32, stat_fun: Option<unsafe extern "C" fn(i32)>,
                                                anneal: i32, frames: i32) {
    let s = this as *mut simple_object;
    // new morph_char(...): operator new, then the constructor
    let mc = op_new(core::mem::size_of::<morph_char>() as u32) as *mut morph_char;
    morph_char_ctor(mc, this, ty, stat_fun, anneal, frames);
    so_set_morph_status(s, mc);
    (*s).otype = ty as u16;
    game_object_set_state(this, STOPPED, 1);
}

/// `void game_object::draw_above(view *v)`  // objects.c:362
#[export_name = "_ZN11game_object10draw_aboveEP4view"]
pub unsafe extern "C" fn game_object_draw_above(this: GO, v: *mut view) {
    let s = this as *mut simple_object;
    let (mut x1, mut y1, mut x2, mut y2, mut sy1, mut sy2, mut sx, mut i) = (0i32, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32);
    game_object_picture_space(this, &mut x1, &mut y1, &mut x2, &mut y2);

    game_to_mouse(the_game, x1, y1, v, &mut sx, &mut sy2);
    if sy2 >= (*v).cy1 {
        let mut draw_to = y1.wrapping_sub(sy2.wrapping_sub((*v).cy1));
        let mut tmp = (*s).x;
        level_foreground_intersect(current_level, (*s).x, y1, &mut tmp, &mut draw_to);
        game_to_mouse(the_game, x1, draw_to, v, &mut i, &mut sy1);

        // max(v->cy1,sy1), min(v->cy2,sy2): macros `(x>y ? x:y)`, `(x<y ? x:y)`
        sy1 = if (*v).cy1 > sy1 { (*v).cy1 } else { sy1 };
        sy2 = if (*v).cy2 < sy2 { (*v).cy2 } else { sy2 };
        let p = picture(this);

        i = sy1;
        while i <= sy2 {
            ti_put_scan_line(p, screen, sx, i, 0);
            i += 1;
        }
    }
}

/// `int game_object::push_range()`  // objects.c:383
#[export_name = "_ZN11game_object10push_rangeEv"]
pub unsafe extern "C" fn game_object_push_range(this: GO) -> i32 {
    get_ability((*(this as *mut simple_object)).otype as i32, PUSH_XRANGE)
}

/// `int game_object::decide()`  // objects.c:388
#[export_name = "_ZN11game_object6decideEv"]
pub unsafe extern "C" fn game_object_decide(this: GO) -> i32 {
    let s = this as *mut simple_object;
    if !get_fun(fig_of(this), OFUN_AI).is_null() {
        let old_aistate = (*s).Aistate as i32;

        current_object = this;
        let m = mark_heap(TMP_SPACE);

        let prof1 = prof_begin();

        let ret = eval_function(get_fun(fig_of(this), OFUN_AI), null_mut());
        prof_end_obj(this, prof1);

        restore_heap(m, TMP_SPACE);

        // keep_ai_info() is always 1
        if (*s).Aistate as i32 != old_aistate {
            (*s).Aistate_time = 0;
        } else {
            (*s).Aistate_time = (*s).Aistate_time.wrapping_add(1);
        }
        if !ret.is_null() {
            return 1;
        } else {
            return 0;
        }
    } else {
        game_object_move(this, 0, 0, 0);
    }
    1
}

/// `int game_object::can_hurt(game_object *who)`  // objects.c:425
#[export_name = "_ZN11game_object8can_hurtEPS_"]
pub unsafe extern "C" fn game_object_can_hurt(this: GO, who: GO) -> i32 {
    let is_attacker = level_is_attacker(current_level, this);
    if hurtable(who) != 0
        && (is_attacker != 0 || level_is_attacker(current_level, who) != 0 || hurt_all(this) != 0)
    {
        1
    } else {
        0
    }
}

/// `void game_object::note_attack(game_object *whom)`  // objects.c:436
#[export_name = "_ZN11game_object11note_attackEPS_"]
pub unsafe extern "C" fn game_object_note_attack(_this: GO, _whom: GO) {}

/// `void game_object::do_flinch(game_object *from)`  // objects.c:441
#[export_name = "_ZN11game_object9do_flinchEPS_"]
pub unsafe extern "C" fn game_object_do_flinch(this: GO, _from: GO) {
    if jrand() % 2 != 0 && has_sequence(this, FLINCH_DOWN) {
        game_object_set_state(this, FLINCH_DOWN, 1);
    } else if has_sequence(this, FLINCH_UP) {
        game_object_set_state(this, FLINCH_UP, 1);
    }
}

/// `void game_object::do_damage(int amount, game_object *from, long hitx, long hity, long push_xvel, long push_yvel)`  // objects.c:450
#[export_name = "_ZN11game_object9do_damageEiPS_llll"]
pub unsafe extern "C" fn game_object_do_damage(this: GO, amount: i32, from: GO, hitx: i32, hity: i32, push_xvel: i32,
                                               push_yvel: i32) {
    let d = get_fun(fig_of(this), OFUN_DAMAGE);
    if !d.is_null() {
        let mut am: P = null_mut();
        let mut frm: P = null_mut();
        let mut hx: P = null_mut();
        let mut hy: P = null_mut();
        let mut px: P = null_mut();
        let mut py: P = null_mut();
        let o = current_object;
        current_object = this;

        let m = mark_heap(TMP_SPACE);

        // each `((cons_cell *)X)->car=new_lisp_number(..)`: g++ loads X before the call (see header comment)
        am = new_cons_cell();
        abuse_objects_ptr_push(&mut am);
        let a = read_volatile(&am);
        let n = new_lisp_number(amount);
        (*(a as *mut cons_cell)).car = n;

        frm = new_cons_cell();
        abuse_objects_ptr_push(&mut frm);
        let a = read_volatile(&frm);
        let n = new_lisp_pointer(from as P);
        (*(a as *mut cons_cell)).car = n;

        hx = new_cons_cell();
        abuse_objects_ptr_push(&mut hx);
        let a = read_volatile(&hx);
        let n = new_lisp_number(hitx);
        (*(a as *mut cons_cell)).car = n;

        hy = new_cons_cell();
        abuse_objects_ptr_push(&mut hy);
        let a = read_volatile(&hy);
        let n = new_lisp_number(hity);
        (*(a as *mut cons_cell)).car = n;

        px = new_cons_cell();
        abuse_objects_ptr_push(&mut px);
        let a = read_volatile(&px);
        let n = new_lisp_number(push_xvel);
        (*(a as *mut cons_cell)).car = n;

        py = new_cons_cell();
        abuse_objects_ptr_push(&mut py);
        let a = read_volatile(&py);
        let n = new_lisp_number(push_yvel);
        (*(a as *mut cons_cell)).car = n;

        (*(read_volatile(&am) as *mut cons_cell)).cdr = read_volatile(&frm);
        (*(read_volatile(&frm) as *mut cons_cell)).cdr = read_volatile(&hx);
        (*(read_volatile(&hx) as *mut cons_cell)).cdr = read_volatile(&hy);
        (*(read_volatile(&hy) as *mut cons_cell)).cdr = read_volatile(&px);
        (*(read_volatile(&px) as *mut cons_cell)).cdr = read_volatile(&py);

        let prof1 = prof_begin();

        eval_user_fun(d, read_volatile(&am));
        prof_end_obj(this, prof1);

        abuse_objects_ptr_pop(6);

        restore_heap(m, TMP_SPACE);

        current_object = o;
    } else {
        game_object_damage_fun(this, amount, from, hitx, hity, push_xvel, push_yvel);
    }
}

/// `void game_object::damage_fun(...)`  // objects.c:521
#[export_name = "_ZN11game_object10damage_funEiPS_llll"]
pub unsafe extern "C" fn game_object_damage_fun(this: GO, amount: i32, from: GO, _hitx: i32, _hity: i32,
                                                push_xvel: i32, push_yvel: i32) {
    let s = this as *mut simple_object;
    if hurtable(this) == 0 || !alive(s) {
        return;
    }

    game_object_add_hp(this, amount.wrapping_neg());
    set_flags(s, (*s).Flags as i32 | FLAG_JUST_HIT);
    game_object_do_flinch(this, from);

    set_xvel(s, (*s).Xvel.wrapping_add(push_xvel));
    if push_yvel < 0 && gravity(s) == 0 {
        set_gravity(s, 1);
    }
    set_yvel(s, (*s).Yvel.wrapping_add(push_yvel));

    let c = (*s).Controller as *mut view;
    if !c.is_null() && hp(s) <= 0 {
        let fs = from as *mut simple_object;
        let mut v = (*fs).Controller as *mut view;
        if !v.is_null() {
            (*v).kills = (*v).kills.wrapping_add(1); // attack from another player?
        } else if (*fs).tobjs as i32 > 0 {
            let w = get_object(fs, 0) as *mut simple_object;
            v = (*w).Controller as *mut view; // weapon from another player?
            if !v.is_null() && v != c {
                (*v).kills = (*v).kills.wrapping_add(1);
            } else {
                v = c; // sucide
                if !v.is_null() {
                    (*v).kills = (*v).kills.wrapping_sub(1);
                }
            }
        }
    }
}

/// `int game_object::facing_attacker(int attackerx)`  // objects.c:556
#[export_name = "_ZN11game_object15facing_attackerEi"]
pub unsafe extern "C" fn game_object_facing_attacker(this: GO, attackerx: i32) -> i32 {
    let s = this as *mut simple_object;
    ((attackerx < (*s).x && (*s).direction < 0) || (attackerx >= (*s).x && (*s).direction > 0)) as i32
}

/// `void game_object::picture_space(long &x1, long &y1, long &x2, long &y2)`  // objects.c:563
#[export_name = "_ZN11game_object13picture_spaceERlS0_S0_S0_"]
pub unsafe extern "C" fn game_object_picture_space(this: GO, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32) {
    let s = this as *mut simple_object;
    let xc = game_object_x_center(this);
    let w = (*picture(this)).w as i32;
    let h = (*picture(this)).h as i32;
    if (*s).direction > 0 {
        *x1 = (*s).x.wrapping_sub(xc);
    } else {
        *x1 = (*s).x.wrapping_sub(w.wrapping_sub(xc).wrapping_sub(1));
    }
    *x2 = (*x1).wrapping_add(w).wrapping_sub(1);
    *y1 = (*s).y.wrapping_sub(h).wrapping_add(1);
    *y2 = (*s).y;
}

/// `int game_object::next_picture()`  // objects.c:575
#[export_name = "_ZN11game_object12next_pictureEv"]
pub unsafe extern "C" fn game_object_next_picture(this: GO) -> i32 {
    let s = this as *mut simple_object;
    let mut ret = 1;
    if (*s).Frame_dir > 0 {
        // sequence::next_frame(short &current)
        let q = current_sequence(this);
        (*s).current_frame = (*s).current_frame.wrapping_add(1);
        let more = if (*s).current_frame as i32 >= (*q).total {
            (*s).current_frame = 0;
            0
        } else {
            1
        };
        if more == 0 {
            game_object_next_sequence(this);
            ret = 0;
        }
    } else {
        // sequence::last_frame(short &current)
        let q = current_sequence(this);
        (*s).current_frame = (*s).current_frame.wrapping_sub(1);
        let more = if ((*s).current_frame as i32) < 0 {
            (*s).current_frame = (*q).total.wrapping_sub(1) as i16;
            0
        } else {
            1
        };
        if more == 0 {
            game_object_next_sequence(this);
            ret = 0;
        }
    }
    game_object_frame_advance(this);
    ret
}

/// `long game_object::x_center()`  // objects.c:599
#[export_name = "_ZN11game_object8x_centerEv"]
pub unsafe extern "C" fn game_object_x_center(this: GO) -> i32 {
    let s = this as *mut simple_object;
    let q = current_sequence(this);
    // sequence::x_center(current): (short)(cash.fig(seq[current])->xcfg)
    let f = cache_fig(cashp(), *(*q).seq.offset((*s).current_frame as isize));
    (*f).xcfg as i16 as i32
}

/// `void game_object::draw()`  // objects.c:605
#[export_name = "_ZN11game_object4drawEv"]
pub unsafe extern "C" fn game_object_draw(this: GO) {
    if !get_fun(fig_of(this), OFUN_DRAW).is_null() {
        current_object = this;

        let m = mark_heap(TMP_SPACE);
        let prof1 = prof_begin();

        eval_function(get_fun(fig_of(this), OFUN_DRAW), null_mut());
        prof_end_obj(this, prof1);

        restore_heap(m, TMP_SPACE);
    } else {
        game_object_drawer(this);
    }
}

/// `void game_object::map_draw()`  // objects.c:632
#[export_name = "_ZN11game_object8map_drawEv"]
pub unsafe extern "C" fn game_object_map_draw(this: GO) {
    if !get_fun(fig_of(this), OFUN_MAP_DRAW).is_null() {
        current_object = this;

        let m = mark_heap(TMP_SPACE);
        let prof1 = prof_begin();

        eval_function(get_fun(fig_of(this), OFUN_MAP_DRAW), null_mut());
        prof_end_obj(this, prof1);

        restore_heap(m, TMP_SPACE);
    }
}

/// `(direction<0 ? x-(cpict->width()-x_center()-1) : x-x_center())-current_vxadd`
#[inline(always)]
unsafe fn draw_x(this: GO, cpict: *mut trans_image) -> i32 {
    let s = this as *mut simple_object;
    let x = (*s).x;
    let r = if (*s).direction < 0 {
        let xc = game_object_x_center(this);
        x.wrapping_sub(((*cpict).w as i32).wrapping_sub(xc).wrapping_sub(1))
    } else {
        x.wrapping_sub(game_object_x_center(this))
    };
    r.wrapping_sub(current_vxadd)
}

/// `y-cpict->height()+1-current_vyadd`
#[inline(always)]
unsafe fn draw_y(this: GO, cpict: *mut trans_image) -> i32 {
    let s = this as *mut simple_object;
    (*s).y.wrapping_sub((*cpict).h as i32).wrapping_add(1).wrapping_sub(current_vyadd)
}

/// `void game_object::draw_trans(int count, int max)`  // objects.c:656
#[export_name = "_ZN11game_object10draw_transEii"]
pub unsafe extern "C" fn game_object_draw_trans(this: GO, count: i32, max: i32) {
    let cpict = picture(this);
    // arguments run right to left: palette, color_table, y, then x (x_center)
    let y = draw_y(this, cpict);
    let x = draw_x(this, cpict);
    ti_put_fade(cpict, screen, x, y, count, max, color_table, pal);
}

/// `void game_object::draw_tint(int tint_id)`  // objects.c:667
#[export_name = "_ZN11game_object9draw_tintEi"]
pub unsafe extern "C" fn game_object_draw_tint(this: GO, tint_id: i32) {
    let s = this as *mut simple_object;
    let cpict = picture(this);
    if (*s).Fade_count != 0 {
        // right to left: ctint(), then y, then x_center()
        let tint = cache_ctint(cashp(), tint_id) as *mut u8;
        let y = draw_y(this, cpict);
        let x = draw_x(this, cpict);
        ti_put_fade_tint(cpict, screen, x, y, (*s).Fade_count as i32, (*s).Fade_max as i32, tint, color_table, pal);
    } else {
        let tint = cache_ctint(cashp(), tint_id) as *mut u8;
        let y = draw_y(this, cpict);
        let x = draw_x(this, cpict);
        ti_put_remaped(cpict, screen, x, y, tint);
    }
}

/// `void game_object::draw_double_tint(int tint_id, int tint2)`  // objects.c:687
#[export_name = "_ZN11game_object16draw_double_tintEii"]
pub unsafe extern "C" fn game_object_draw_double_tint(this: GO, tint_id: i32, tint2: i32) {
    let s = this as *mut simple_object;
    let cpict = picture(this);
    if (*s).Fade_count != 0 {
        let tint = cache_ctint(cashp(), tint_id) as *mut u8;
        let y = draw_y(this, cpict);
        let x = draw_x(this, cpict);
        ti_put_fade_tint(cpict, screen, x, y, (*s).Fade_count as i32, (*s).Fade_max as i32, tint, color_table, pal);
    } else {
        // right to left: ctint(tint2), ctint(tint_id), y, then x_center()
        let t2 = cache_ctint(cashp(), tint2) as *mut u8;
        let t1 = cache_ctint(cashp(), tint_id) as *mut u8;
        let y = draw_y(this, cpict);
        let x = draw_x(this, cpict);
        ti_put_double_remaped(cpict, screen, x, y, t1, t2);
    }
}

/// `void game_object::draw_predator()`  // objects.c:709
#[export_name = "_ZN11game_object13draw_predatorEv"]
pub unsafe extern "C" fn game_object_draw_predator(this: GO) {
    let cpict = picture(this);
    let y = draw_y(this, cpict);
    let x = draw_x(this, cpict);
    ti_put_predator(cpict, screen, x, y);
}

/// `void game_object::drawer()`  // objects.c:718
#[export_name = "_ZN11game_object6drawerEv"]
pub unsafe extern "C" fn game_object_drawer(this: GO) {
    let s = this as *mut simple_object;
    let mc = (*s).mc as *mut morph_char;
    if !mc.is_null() {
        morph_char_draw(mc, this, current_view);
        if (*mc).fleft < 1 {
            so_set_morph_status(s, null_mut());
        }
    } else {
        if (*s).Fade_count != 0 {
            game_object_draw_trans(this, (*s).Fade_count as i32, (*s).Fade_max as i32);
        } else {
            let cpict = picture(this);
            let y = draw_y(this, cpict);
            let x = draw_x(this, cpict);
            ti_put_image(cpict, screen, x, y);
        }
    }
}

/// `game_object *game_object::try_move(long x, long y, long &xv, long &yv, int checks)`  // objects.c:744
#[export_name = "_ZN11game_object8try_moveEllRlS0_i"]
pub unsafe extern "C" fn game_object_try_move(this: GO, x: i32, y: i32, xv: *mut i32, yv: *mut i32, checks: i32) -> GO {
    if *xv != 0 || *yv != 0 {
        let mut who1: GO = null_mut();
        let mut who2: GO = null_mut();
        let mut x2: i32;
        let mut y2: i32;

        if checks & 1 != 0 {
            x2 = x.wrapping_add(*xv);
            y2 = y.wrapping_add(*yv);
            level_foreground_intersect(current_level, x, y, &mut x2, &mut y2);
            if stoppable(this) == 0 {
                who1 = level_boundary_setback(current_level, this, x, y, &mut x2, &mut y2);
            } else {
                who1 = level_all_boundary_setback(current_level, this, x, y, &mut x2, &mut y2);
            }
            *xv = x2.wrapping_sub(x);
            *yv = y2.wrapping_sub(y);
        }

        if checks & 2 != 0 {
            let h = (*picture(this)).h as i32;
            x2 = x.wrapping_add(*xv);
            y2 = y.wrapping_sub(h).wrapping_add(1).wrapping_add(*yv);
            level_foreground_intersect(current_level, x, y.wrapping_sub(h).wrapping_add(1), &mut x2, &mut y2);
            if stoppable(this) == 0 {
                who2 = level_all_boundary_setback(current_level, this, x, y.wrapping_sub(h).wrapping_add(1), &mut x2, &mut y2);
            } else {
                who2 = level_boundary_setback(current_level, this, x, y.wrapping_sub(h).wrapping_add(1), &mut x2, &mut y2);
            }
            *xv = x2.wrapping_sub(x);
            *yv = y2.wrapping_sub(y).wrapping_add(h).wrapping_sub(1);
        }

        if !who2.is_null() {
            who2
        } else {
            who1
        }
    } else {
        null_mut()
    }
}

/// `void *game_object::float_tick()`  // objects.c:785
#[export_name = "_ZN11game_object10float_tickEv"]
pub unsafe extern "C" fn game_object_float_tick(this: GO) -> P {
    let s = this as *mut simple_object;
    let mut ret: i32 = 0;
    if hp(s) <= 0 {
        if (*s).state != DEAD {
            set_xacel(s, 0);
            set_fxacel(s, 0);

            if has_sequence(this, DIEING) {
                if (*s).state != DIEING {
                    game_object_set_state(this, DIEING, 1);
                    set_xvel(s, 0);
                }
            } else {
                set_xvel(s, 0);
                set_fxvel(s, 0);
                if has_sequence(this, DEAD) {
                    game_object_set_state(this, DEAD, 1);
                } else {
                    return null_mut();
                }
            }
        }
    }

    let fxv = (sfxvel(s) as i32).wrapping_add(sfxacel(s) as i32);
    let fyv = (sfyvel(s) as i32).wrapping_add(sfyacel(s) as i32);
    let xv = (*s).Xvel.wrapping_add((*s).Xacel).wrapping_add(fxv >> 8);
    let yv = (*s).Yvel.wrapping_add((*s).Yacel).wrapping_add(fyv >> 8);

    if xv != (*s).Xvel || yv != (*s).Yvel {
        // only store vel's if changed so we don't increase object size
        set_xvel(s, xv);
        set_yvel(s, yv);
    }

    if fxv != sfxvel(s) as i32 || fyv != sfyvel(s) as i32 {
        set_fxvel(s, fxv & 0xff);
        set_fyvel(s, fyv & 0xff);
    }

    if fxv != 0 || fyv != 0 || xv != 0 || yv != 0 {
        // don't even try if there is no velocity
        let ffx = ((*s).Fx as i32).wrapping_add(sfxvel(s) as i32);
        let ffy = ((*s).Fy as i32).wrapping_add(sfyvel(s) as i32);
        let mut nxv = (*s).Xvel.wrapping_add(ffx >> 8);
        let mut nyv = (*s).Yvel.wrapping_add(ffy >> 8);
        (*s).Fx = (ffx & 0xff) as u8;
        (*s).Fy = (ffy & 0xff) as u8;

        let old_nxv = nxv;
        let old_nyv = nyv;
        let hit_object = game_object_try_move(this, (*s).x, (*s).y, &mut nxv, &mut nyv, 3);

        (*s).x = (*s).x.wrapping_add(nxv);
        (*s).y = (*s).y.wrapping_add(nyv);
        if old_nxv != nxv || old_nyv != nyv {
            let lx = last_tile_hit_x;
            let ly = last_tile_hit_y;
            game_object_stop(s);
            if old_nxv == 0 {
                if old_nyv > 0 {
                    ret |= BLOCKED_DOWN;
                } else if old_nyv < 0 {
                    ret |= BLOCKED_UP;
                }
            } else if old_nyv == 0 {
                if old_nxv > 0 {
                    ret |= BLOCKED_RIGHT;
                } else if old_nxv < 0 {
                    ret |= BLOCKED_LEFT;
                }
            } else {
                let mut tx: i32 = if old_nxv > 0 { 1 } else { -1 };
                let mut ty: i32 = 0;
                game_object_try_move(this, (*s).x, (*s).y, &mut tx, &mut ty, 3);
                if tx == 0 {
                    ret |= if old_nxv > 0 { BLOCKED_RIGHT } else { BLOCKED_LEFT };
                } else {
                    tx = 0;
                }

                ty = if old_nyv > 0 { 1 } else { -1 };
                game_object_try_move(this, (*s).x, (*s).y, &mut tx, &mut ty, 3);
                if ty == 0 {
                    ret |= if old_nyv > 0 { BLOCKED_DOWN } else { BLOCKED_UP };
                }

                if ret == 0 {
                    ret |= (if old_nyv > 0 { BLOCKED_DOWN } else { BLOCKED_UP })
                        | (if old_nxv > 0 { BLOCKED_RIGHT } else { BLOCKED_LEFT });
                }
            }

            let mut rlist: P = null_mut(); // return list
            abuse_objects_ptr_push(&mut rlist); // p_ref r1(rlist)

            if !hit_object.is_null() {
                let n = new_lisp_pointer(hit_object as P);
                push_onto_list(n, &mut rlist);
                push_onto_list(l_object, &mut rlist);
            } else {
                let n = new_lisp_number(ly);
                push_onto_list(n, &mut rlist);
                let n = new_lisp_number(lx);
                push_onto_list(n, &mut rlist);
                push_onto_list(l_tile, &mut rlist);
            }
            let n = new_lisp_number(ret);
            push_onto_list(n, &mut rlist);

            let r = read_volatile(&rlist);
            abuse_objects_ptr_pop(1); // ~p_ref
            return r;
        } else {
            return true_symbol;
        }
    }
    true_symbol
}

/// game_object::stop()
#[inline(always)]
unsafe fn game_object_stop(s: *mut simple_object) {
    set_xvel(s, 0);
    set_yvel(s, 0);
    set_fxvel(s, 0);
    set_fyvel(s, 0);
    set_xacel(s, 0);
    set_yacel(s, 0);
    set_fxacel(s, 0);
    set_fyacel(s, 0);
}

/// game_object::stop_x()
#[inline(always)]
unsafe fn game_object_stop_x(s: *mut simple_object) {
    set_xvel(s, 0);
    set_fxvel(s, 0);
    set_xacel(s, 0);
    set_fxacel(s, 0);
}

/// `int game_object::tick()`  // objects.c:899
#[export_name = "_ZN11game_object4tickEv"]
pub unsafe extern "C" fn game_object_tick(this: GO) -> i32 {
    let s = this as *mut simple_object;
    let mut blocked: i32 = 0;

    let mut xt: i32 = 0;
    let mut yt: i32 = 2;
    game_object_try_move(this, (*s).x, (*s).y.wrapping_sub(2), &mut xt, &mut yt, 1); // make sure we are not falling through the floor
    (*s).y = (*s).y.wrapping_sub(2).wrapping_add(yt);

    if (*s).Flags as i32 & FLAG_JUST_BLOCKED != 0 {
        set_flags(s, ((*s).Flags as i32).wrapping_sub(FLAG_JUST_BLOCKED));
    }

    if gravity(s) != 0 && floating(s) == 0 {
        let fya: i32;
        if (*s).Yacel >= 0 {
            fya = (sfyacel(s) as i32).wrapping_add(200);
        } else {
            fya = (sfyacel(s) as i32).wrapping_sub(200);
        }

        set_yacel(s, (*s).Yacel.wrapping_add(fya >> 8));
        set_fyacel(s, fya & 255);
    }

    // first let's move the guy acording to his physics
    let xa = (*s).Xacel;
    let ya = (*s).Yacel;
    let fxa = sfxacel(s) as i32;
    let fya = sfyacel(s) as i32;
    if xa != 0 || ya != 0 || fxa != 0 || fya != 0 {
        let mut fxv = sfxvel(s) as i32;
        let mut fyv = sfyvel(s) as i32;
        fxv = fxv.wrapping_add(fxa);
        fyv = fyv.wrapping_add(fya);
        set_xvel(s, (*s).Xvel.wrapping_add(xa).wrapping_add(fxv >> 8));
        set_yvel(s, (*s).Yvel.wrapping_add(ya).wrapping_add(fyv >> 8));
        set_fxvel(s, fxv & 0xff);
        set_fyvel(s, fyv & 0xff);
    }

    // check to see if this advancement causes him to collide with objects
    let old_vy = (*s).Yvel;
    let old_vx = (*s).Xvel; // save the correct veloicties

    if old_vx != 0 || old_vy != 0 {
        let mut up = 0;
        if (*s).Yvel <= 0 {
            // if we are going up or a strait across check up and down
            up = 2;
        }
        let mut xv = (*s).Xvel;
        let mut yv = (*s).Yvel;
        let h = game_object_try_move(this, (*s).x, (*s).y, &mut xv, &mut yv, 1 | up); // now find out what velocity is safe to use
        set_xvel(s, xv);
        set_yvel(s, yv);
        (*s).x = (*s).x.wrapping_add(xv);
        (*s).y = (*s).y.wrapping_add(yv);

        if !h.is_null() && stoppable(this) != 0 {
            return BLOCKED_LEFT | BLOCKED_RIGHT;
        }

        if xv != old_vx || yv != old_vy {
            // he collided with something
            if gravity(s) != 0 {
                // was he going up or down?
                let mut fall_xv: i32 = 0;
                let old_fall_vy: i32;
                let mut fall_vy: i32;
                fall_vy = old_vy.wrapping_sub((*s).Yvel);
                old_fall_vy = fall_vy; // make sure he gets all of his yvel
                game_object_try_move(this, (*s).x, (*s).y, &mut fall_xv, &mut fall_vy, 1 | up);
                if old_vy > 0 && fall_vy < old_fall_vy {
                    // he was trying to fall, but he hit the ground
                    if old_vy > 0 {
                        blocked |= BLOCKED_DOWN;

                        if (*s).Xvel == 0 && has_sequence(this, END_RUN_JUMP) {
                            set_xvel(s, old_vx);
                            game_object_set_state(this, END_RUN_JUMP, 1);
                        } else {
                            game_object_set_state(this, STOPPED, 1);
                        }
                    } else {
                        blocked |= BLOCKED_UP;
                    }

                    if (*s).state == RUN_JUMP_FALL {
                        if has_sequence(this, RUNNING) {
                            game_object_set_state(this, RUNNING, 1);
                        } else {
                            game_object_stop_x(s);
                            game_object_set_state(this, STOPPED, 1);
                        }
                    } else {
                        set_yacel(s, 0);
                        set_fyacel(s, 0);
                        set_yvel(s, 0);
                        set_fyvel(s, 0);
                        set_gravity(s, 0);
                    }
                } else {
                    if old_vy != 0 {
                        let mut testx: i32 = if old_vx < 0 { -1 } else { 1 };
                        let mut testy: i32 = 0; // see if we were stopped left/right or just up down
                        game_object_try_move(this, (*s).x, (*s).y, &mut testx, &mut testy, 1 | up);
                        if testx == 0 {
                            // blocked left/right, set flag
                            if old_vx < 0 {
                                blocked |= BLOCKED_LEFT;
                            } else {
                                blocked |= BLOCKED_RIGHT;
                            }
                        } else if old_vy < 0 {
                            blocked |= BLOCKED_UP;
                        } else if old_vy > 0 {
                            blocked |= BLOCKED_DOWN;
                        }
                    } else if old_vx < 0 {
                        // we can skip left/right test because player wasn't moving up/down
                        blocked |= BLOCKED_LEFT;
                    } else {
                        blocked |= BLOCKED_RIGHT;
                    }

                    set_xvel(s, 0);
                    set_fxvel(s, 0);
                    if old_vy < 0 && fall_vy > 0 {
                        set_yvel(s, (*s).Yvel.wrapping_add(fall_vy));
                    } else {
                        set_yvel(s, (*s).Yvel.wrapping_add(fall_vy));
                    }
                }
                (*s).y = (*s).y.wrapping_add(fall_vy);
            } else {
                // see if we can make him 'climb' the hill
                let ox = (*s).x;
                let oy = (*s).y; // rember orginal position in case climb doesn't work

                let mut climb_xvel: i32 = 0;
                let mut climb_yvel: i32 = -5; // try to move up one pixel to step over the jutting polygon line
                game_object_try_move(this, (*s).x, (*s).y, &mut climb_xvel, &mut climb_yvel, 3);
                (*s).y = (*s).y.wrapping_add(climb_yvel);

                climb_xvel = old_vx.wrapping_sub((*s).Xvel);
                climb_yvel = climb_xvel.wrapping_abs().wrapping_neg(); // now try 45 degree slope
                game_object_try_move(this, (*s).x, (*s).y, &mut climb_xvel, &mut climb_yvel, 3);

                if climb_xvel.wrapping_abs() > 0 {
                    // see if he got further by climbing
                    blocked = blocked & !(BLOCKED_LEFT | BLOCKED_RIGHT);
                    (*s).x = (*s).x.wrapping_add(climb_xvel);
                    (*s).y = (*s).y.wrapping_add(climb_yvel);

                    set_xvel(s, (*s).Xvel.wrapping_add(climb_xvel));
                    set_yvel(s, 0);
                    set_fyvel(s, 0);

                    // now put him back on the ground
                    climb_yvel = climb_xvel.wrapping_abs().wrapping_add(5); // plus one to put him back on the ground
                    climb_xvel = 0;
                    game_object_try_move(this, (*s).x, (*s).y, &mut climb_xvel, &mut climb_yvel, 1);
                    if climb_yvel != 0 {
                        (*s).y = (*s).y.wrapping_add(climb_yvel);
                    }
                } else {
                    if old_vx < 0 {
                        blocked |= BLOCKED_LEFT;
                    } else {
                        blocked |= BLOCKED_RIGHT;
                    }
                    game_object_set_state(this, STOPPED, 1); // nope, musta hit a wall, stop the poor fella
                    (*s).x = ox;
                    (*s).y = oy;
                }
            }

            if (*s).Xvel != old_vx && (*s).state != RUN_JUMP_FALL && (*s).state != END_RUN_JUMP {
                set_xacel(s, 0);
                set_fxacel(s, 0);
            }
        }
    }

    if (*s).Yacel == 0 && gravity(s) == 0 {
        // he is not falling, make sure he can't
        let mut nvx: i32 = 0;
        let mut nvy: i32 = (*s).Yvel.wrapping_add(12); // check three pixels below for ground
        game_object_try_move(this, (*s).x, (*s).y, &mut nvx, &mut nvy, 1);
        if nvy > 11 {
            // if he falls more than 2 pixels, then he falls
            if (*s).state != RUN_JUMP_FALL {
                // make him fall
                if has_sequence(this, RUN_JUMP_FALL) {
                    game_object_set_state(this, RUN_JUMP_FALL, 1);
                }
                set_gravity(s, 1);
            }
        } else if nvy != 0 {
            // if he fells less than 3 pixels then let him descend 'hills'
            (*s).y = (*s).y.wrapping_add(nvy);
            blocked |= BLOCKED_DOWN;
        }
    }
    blocked
}

/// `void game_object::defaults()`  // objects.c:1098
#[export_name = "_ZN11game_object8defaultsEv"]
pub unsafe extern "C" fn game_object_defaults(this: GO) {
    let s = this as *mut simple_object;
    game_object_set_state(this, (*s).state, 1);
    if (*s).otype != 0xffff {
        let st = get_ability((*s).otype as i32, START_HP);
        if st != default_simple.Hp as i32 {
            (*s).Hp = st as u16;
        }
    }
}

/// `void game_object::frame_advance()`  // objects.c:1109
#[export_name = "_ZN11game_object13frame_advanceEv"]
pub unsafe extern "C" fn game_object_frame_advance(this: GO) {
    let s = this as *mut simple_object;
    // sequence::get_advance(current): cash.fig(seq[current])->advance
    let q = current_sequence(this);
    let f = cache_fig(cashp(), *(*q).seq.offset((*s).current_frame as isize));
    let ad = (*f).advance as i32;
    if ad != 0 && !current_level.is_null() {
        let mut xv: i32 = if (*s).direction > 0 { ad } else { ad.wrapping_neg() };
        let mut yv: i32 = 0;
        game_object_try_move(this, (*s).x, (*s).y, &mut xv, &mut yv, 3);
        (*s).x = (*s).x.wrapping_add(xv);
    }
}

/// `void game_object::set_state(character_state s, int frame_direction)`  // objects.c:1122
#[export_name = "_ZN11game_object9set_stateE15character_statei"]
pub unsafe extern "C" fn game_object_set_state(this: GO, st: i32, frame_direction: i32) {
    let s = this as *mut simple_object;
    if has_sequence(this, st) {
        (*s).state = st;
    } else {
        (*s).state = STOPPED;
    }

    (*s).current_frame = 0;
    if frame_direction != 1 {
        (*s).Frame_dir = frame_direction as i8;
    }

    game_object_frame_advance(this);
}

/// `game_object *create(int type, long x, long y, int skip_constructor, int aitype)`  // objects.c:1136
#[export_name = "_Z6createillii"]
pub unsafe extern "C" fn create(ty: i32, x: i32, y: i32, skip_constructor: i32, aitype: i32) -> GO {
    // new game_object(type,skip_constructor): operator new, then the C++ constructor (shim/objects.cc)
    let g = op_new(core::mem::size_of::<game_object>() as u32) as GO;
    game_object_ctor_ext(g, ty, skip_constructor);
    let gs = g as *mut simple_object;
    (*gs).x = x;
    (*gs).y = y;
    (*gs).last_x = x;
    (*gs).last_y = y;
    if aitype != 0 {
        (*gs).Aitype = aitype as u8;
    }
    if !get_fun(*figures.offset(ty as isize), OFUN_CONSTRUCTOR).is_null() && skip_constructor == 0 {
        let o = current_object;
        current_object = g;

        let m = mark_heap(TMP_SPACE);

        let prof1 = prof_begin();

        eval_function(get_fun(*figures.offset(ty as isize), OFUN_CONSTRUCTOR), null_mut());
        if profiling() != 0 {
            abuse_objects_prof_end_type(ty, prof1);
        }

        restore_heap(m, TMP_SPACE);

        current_object = o;
    }
    g
}

extern "C" {
    #[link_name = "_ZN11game_objectC1Eii"]
    fn game_object_ctor_ext(this: GO, ty: i32, load: i32);
}

/// `int base_size()`  // objects.c:1170
#[export_name = "_Z9base_sizev"]
pub unsafe extern "C" fn base_size() -> i32 {
    1 + 1 * 8 + 2 * 5 + 4 * 7
}

/// `int game_object::size()`  // objects.c:1178
#[export_name = "_ZN11game_object4sizeEv"]
pub unsafe extern "C" fn game_object_size(_this: GO) -> i32 {
    base_size()
}

/// `int game_object::move(int cx, int cy, int button)`  // objects.c:1185
#[export_name = "_ZN11game_object4moveEiii"]
pub unsafe extern "C" fn game_object_move(this: GO, cx: i32, cy: i32, button: i32) -> i32 {
    let s = this as *mut simple_object;
    let mut ret: i32 = 0;

    if !get_fun(fig_of(this), OFUN_MOVER).is_null() {
        // is a lisp move function defined?
        let mut lcx: P;
        let mut lcy: P;
        let mut lb: P;

        let o = current_object;
        current_object = this;

        // make a list of the parameters, and call the lisp function
        // (each car store goes through the pre-call value of the cell pointer, as g++ does)
        lcx = new_cons_cell();
        abuse_objects_ptr_push(&mut lcx);
        let a = read_volatile(&lcx);
        let n = new_lisp_number(cx);
        (*(a as *mut cons_cell)).car = n;

        lcy = new_cons_cell();
        abuse_objects_ptr_push(&mut lcy);
        let a = read_volatile(&lcy);
        let n = new_lisp_number(cy);
        (*(a as *mut cons_cell)).car = n;

        lb = new_cons_cell();
        abuse_objects_ptr_push(&mut lb);
        let a = read_volatile(&lb);
        let n = new_lisp_number(button);
        (*(a as *mut cons_cell)).car = n;

        (*(read_volatile(&lcx) as *mut cons_cell)).cdr = read_volatile(&lcy);
        (*(read_volatile(&lcy) as *mut cons_cell)).cdr = read_volatile(&lb);

        let m = mark_heap(TMP_SPACE);

        let prof1 = prof_begin();

        // args right to left: lcx (reloaded), then get_fun
        let la = read_volatile(&lcx);
        let r = eval_function(get_fun(fig_of(this), OFUN_MOVER), la);
        prof_end_obj(this, prof1);

        restore_heap(m, TMP_SPACE);

        abuse_objects_ptr_pop(3);
        // item_type(r): r ? *(ltype *)r : L_CONS_CELL
        let ity = if r.is_null() { 1 } else { *(r as *mut i32) };
        if ity != L_NUMBER {
            lprint(r);
            lbreak(
                b"Object %s did not return a number from it's mover function!\nIt should return a number to indicate it's blocked status to the\nai function.\0"
                    .as_ptr() as *const i8,
                *object_names.offset((*s).otype as isize),
            );
        }
        ret |= lnumber_value(r);
        current_object = o;
    } else {
        ret |= game_object_mover(this, cx, cy, button);
    }

    ret
}

/// `int game_object::mover(int cx, int cy, int button)`  // objects.c:1247
#[export_name = "_ZN11game_object5moverEiii"]
pub unsafe extern "C" fn game_object_mover(this: GO, mut cx: i32, mut cy: i32, mut button: i32) -> i32 {
    let s = this as *mut simple_object;
    let ot = (*s).otype as i32;
    if hp(s) <= 0 {
        return game_object_tick(this);
    }

    if flinch_state((*s).state) != 0 {
        // flinching? don't move
        // cx=cy=button=0
        button = 0;
        cy = 0;
        cx = 0;
    }

    if cx != 0 {
        // x movement suggested?
        if (*s).state == STOPPED {
            // see if started moving
            if has_sequence(this, RUNNING) {
                if cx > 0 {
                    (*s).direction = 1;
                    set_xvel(s, get_ability(ot, RUN_TOP_SPEED));
                } else {
                    (*s).direction = -1;
                    set_xacel(s, get_ability(ot, RUN_TOP_SPEED).wrapping_neg());
                }
                game_object_set_state(this, RUNNING, 1);
            }
        } else if (*s).state == RUN_JUMP || (*s).state == RUN_JUMP_FALL {
            if cx > 0 {
                (*s).direction = 1;
                set_xacel(s, get_ability(ot, START_ACCEL)); // set the appropriate accel
            } else {
                (*s).direction = -1;
                set_xacel(s, get_ability(ot, START_ACCEL).wrapping_neg()); // set the appropriate accel
            }
        } else {
            // turn him around if he pressed the other way, he is not walking so a fast turn
            // is needed, don't go through the turn sequence
            if (cx > 0 && (*s).direction < 0) || (cx < 0 && (*s).direction > 0) {
                (*s).direction = (*s).direction.wrapping_neg();
            }
        }
    } else if gravity(s) == 0 && (*s).state != START_RUN_JUMP {
        // not pressing left or right, so slow down or stop
        let stop_acel: i32;
        if (*s).Xvel < 0 {
            // he was going left
            stop_acel = get_ability(ot, STOP_ACCEL); // find out how fast he can slow down
            if (*s).Xvel.wrapping_add(stop_acel) >= 0 {
                // if this acceleration is enough to stop him
                game_object_stop_x(s);
                if gravity(s) == 0 {
                    game_object_set_state(this, STOPPED, 1);
                }
            } else {
                set_xacel(s, stop_acel);
            }
        } else if (*s).Xvel > 0 {
            stop_acel = get_ability(ot, STOP_ACCEL).wrapping_neg();
            if (*s).Xvel.wrapping_add(stop_acel) <= 0 {
                game_object_stop_x(s);
                if gravity(s) == 0 {
                    game_object_set_state(this, STOPPED, 1);
                }
            } else {
                set_xacel(s, stop_acel);
            }
        } else if gravity(s) == 0 {
            // don't stop in the air
            set_xacel(s, 0);
            set_fxacel(s, 0);
            // Check to see if we should go to stop state
            if (*s).state == RUNNING {
                game_object_set_state(this, STOPPED, 1);
            }
        }
    }

    // see if the user said to jump
    if cy < 0 && floating(s) == 0 && gravity(s) == 0 {
        set_gravity(s, 1);
        set_yvel(s, get_ability(ot, JUMP_YVEL));
        game_object_set_state(this, RUN_JUMP, 1);
        if (*s).Xvel != 0 {
            if (*s).direction > 0 {
                set_xvel(s, get_ability(ot, JUMP_TOP_SPEED));
            } else {
                set_xvel(s, get_ability(ot, JUMP_TOP_SPEED).wrapping_neg());
            }
        }
        set_xacel(s, 0);
    }

    if (*s).state == RUN_JUMP && (*s).Yvel > 0 {
        game_object_set_state(this, RUN_JUMP_FALL, 1);
    }

    {
        if cx > 0 {
            set_xacel(s, get_ability(ot, START_ACCEL));
        } else if cx < 0 {
            set_xacel(s, get_ability(ot, START_ACCEL).wrapping_neg());
        }
    }

    // make sure they are not going faster than their maximum speed
    let mut top_speed: i32;
    if (*s).state == STOPPED || (*s).state == END_RUN_JUMP {
        top_speed = get_ability(ot, WALK_TOP_SPEED);
    } else if (*s).state == RUNNING {
        top_speed = get_ability(ot, RUN_TOP_SPEED);
    } else if (*s).state == RUN_JUMP || (*s).state == RUN_JUMP_FALL || (*s).state == START_RUN_JUMP {
        top_speed = get_ability(ot, JUMP_TOP_SPEED);
        if cx == 0 {
            top_speed = 0;
        }
    } else {
        top_speed = 1000;
    }

    if (*s).Xvel.wrapping_add((*s).Xacel).wrapping_abs() > top_speed {
        if (*s).Xacel < 0 {
            set_xacel(s, top_speed.wrapping_neg().wrapping_sub((*s).Xvel));
        } else {
            set_xacel(s, top_speed.wrapping_sub((*s).Xvel));
        }
    }

    let old_state = (*s).state;
    let old_frame = (*s).current_frame as i32;
    let tick_stat = game_object_tick(this);

    // if he started to jump and slammed into a wall then make sure he stays in this state
    // so he can finish the jump
    if tick_stat == 0 && old_state == START_RUN_JUMP {
        game_object_set_state(this, old_state, 1);
        (*s).current_frame = old_frame as i16;
        game_object_next_picture(this);
    }

    tick_stat
}

/// `game_object *game_object::bmove(int &whit, game_object *exclude)`  // objects.c:1441
#[export_name = "_ZN11game_object5bmoveERiPS_"]
pub unsafe extern "C" fn game_object_bmove(this: GO, whit: *mut i32, exclude: GO) -> GO {
    let s = this as *mut simple_object;

    // first let's move the guy acording to his physics
    let xa = (*s).Xacel;
    let ya = (*s).Yacel;
    let fxa = sfxacel(s) as i32;
    let fya = sfyacel(s) as i32;
    if xa != 0 || ya != 0 || fxa != 0 || fya != 0 {
        let mut fxv = sfxvel(s) as i32;
        let mut fyv = sfyvel(s) as i32;
        fxv = fxv.wrapping_add(fxa);
        fyv = fyv.wrapping_add(fya);
        set_xvel(s, (*s).Xvel.wrapping_add(xa).wrapping_add(fxv >> 8));
        set_yvel(s, (*s).Yvel.wrapping_add(ya).wrapping_add(fyv >> 8));
        set_fxvel(s, fxv & 0xff);
        set_fyvel(s, fyv & 0xff);
    }

    let mut nx = (*s).x.wrapping_add((*s).Xvel);
    let nfx = ((*s).Fx as i32).wrapping_add((*s).Fxvel as i32);
    let mut ny = (*s).y.wrapping_add((*s).Yvel);
    let nfy = ((*s).Fy as i32).wrapping_add((*s).Fyvel as i32);
    nx = nx.wrapping_add(nfx >> 8);
    ny = ny.wrapping_add(nfy >> 8);

    // check to see if this advancement causes him to collide with objects
    let ox2 = nx;
    let oy2 = ny; // save the correct veloicties

    level_foreground_intersect(current_level, (*s).x, (*s).y, &mut nx, &mut ny); // first see how far we can travel
    let ret = level_all_boundary_setback(current_level, exclude, (*s).x, (*s).y, &mut nx, &mut ny);
    (*s).x = nx;
    (*s).y = ny;
    (*s).Fx = (nfx & 0xff) as u8;
    (*s).Fy = (nfy & 0xff) as u8;
    if !ret.is_null() {
        if hurtable(ret) == 0 {
            // object is not hurtable, return as if hit wall.
            *whit = 1;
            return null_mut();
        } else {
            return ret;
        }
    } else {
        *whit = (nx != ox2 || ny != oy2) as i32;
        return null_mut();
    }
}

/// `int object_to_number_in_list(game_object *who, object_node *list)`  // objects.c:1491
#[export_name = "_Z24object_to_number_in_listP11game_objectP11object_node"]
pub unsafe extern "C" fn object_to_number_in_list(who: GO, mut list: *mut object_node) -> i32 {
    let mut x = 1;
    while !list.is_null() {
        if who == (*list).me {
            return x;
        } else {
            list = (*list).next;
        }
        x += 1;
    }
    0
}

/// `game_object *number_to_object_in_list(long x, object_node *list)`  // objects.c:1503
#[export_name = "_Z24number_to_object_in_listlP11object_node"]
pub unsafe extern "C" fn number_to_object_in_list(mut x: i32, mut list: *mut object_node) -> GO {
    if x == 0 {
        return null_mut();
    }
    x = x.wrapping_sub(1);
    while x != 0 && !list.is_null() {
        list = (*list).next;
        x = x.wrapping_sub(1);
    }
    if !list.is_null() {
        (*list).me
    } else {
        null_mut()
    }
}

/// `void delete_object_list(object_node *first)`  // objects.c:1512
#[export_name = "_Z18delete_object_listP11object_node"]
pub unsafe extern "C" fn delete_object_list(mut first: *mut object_node) {
    while !first.is_null() {
        let n = first;
        first = (*first).next;
        op_delete(n as P); // delete n (object_node has no destructor)
    }
}

/// `long object_list_length(object_node *list)`  // objects.c:1523
#[export_name = "_Z18object_list_lengthP11object_node"]
pub unsafe extern "C" fn object_list_length(mut list: *mut object_node) -> i32 {
    let mut x = 0;
    while !list.is_null() {
        list = (*list).next;
        x += 1;
    }
    x
}

/// `game_object::game_object(int Type, int load)` body, called from shim/objects.cc  // objects.c:1533
#[no_mangle]
pub unsafe extern "C" fn abuse_game_object_ctor(this: GO, ty: i32, load: i32) {
    if ty < 0xffff {
        let t = (**figures.offset(ty as isize)).tv as i32;
        if t != 0 {
            (*this).lvars = jmalloc(t * 4, b"object vars\0".as_ptr() as *const i8) as *mut i32;
            memset((*this).lvars as P, 0, (t * 4) as usize);
        } else {
            (*this).lvars = null_mut();
        }
    } else {
        (*this).lvars = null_mut();
    }

    (*(this as *mut simple_object)).otype = ty as u16;
    if load == 0 {
        game_object_defaults(this);
    }
}

/// `int game_object::reduced_state()`  // objects.c:1551
#[export_name = "_ZN11game_object13reduced_stateEv"]
pub unsafe extern "C" fn game_object_reduced_state(this: GO) -> i32 {
    let s = this as *mut simple_object;
    let mut x: i32 = 0;
    let mut i: i32 = 0;
    while i < (*fig_of(this)).ts as i32 {
        if i as u32 == (*s).state as u32 {
            return x;
        } else if !(*(*fig_of(this)).seq.offset(i as isize)).is_null() {
            x += 1;
        }
        i += 1;
    }
    0
}

/// `void game_object::change_aitype(int new_type)`  // objects.c:1564
#[export_name = "_ZN11game_object13change_aitypeEi"]
pub unsafe extern "C" fn game_object_change_aitype(this: GO, new_type: i32) {
    let s = this as *mut simple_object;
    (*s).Aitype = new_type as u8;
    if (*s).otype < 0xffff {
        let f = get_fun(fig_of(this), OFUN_CHANGE_TYPE);
        if !f.is_null() {
            let o = current_object;
            current_object = this;

            let prof1 = prof_begin();

            eval_user_fun(f, null_mut());

            prof_end_obj(this, prof1);

            current_object = o;
        }
    }
}

/// `void game_object::change_type(int new_type)`  // objects.c:1595
#[export_name = "_ZN11game_object11change_typeEi"]
pub unsafe extern "C" fn game_object_change_type(this: GO, new_type: i32) {
    let s = this as *mut simple_object;
    if !(*this).lvars.is_null() {
        jfree((*this).lvars as P); // free old variable
    }

    if (*s).otype < 0xffff {
        let t = (**figures.offset(new_type as isize)).tv as i32;
        if t != 0 {
            (*this).lvars = jmalloc(t * 4, b"object vars\0".as_ptr() as *const i8) as *mut i32;
            memset((*this).lvars as P, 0, (t * 4) as usize);
        } else {
            (*this).lvars = null_mut();
        }
    } else {
        return;
    }
    (*s).otype = new_type as u16;

    if !get_fun(*figures.offset(new_type as isize), OFUN_CONSTRUCTOR).is_null() {
        let o = current_object;
        current_object = this;

        let m = mark_heap(TMP_SPACE);

        let prof1 = prof_begin();

        eval_function(get_fun(*figures.offset(new_type as isize), OFUN_CONSTRUCTOR), null_mut());
        prof_end_obj(this, prof1);

        restore_heap(m, TMP_SPACE);

        current_object = o;
    }
}

// ---- game_object::picture(), current_sequence(), current_figure(), tx(), ty() (objects.hpp:47,99,115,118,119)
// Shared by the accessor trampolines of collide, cop, clisp and level (PLAN 4.5).

/// `figures[otype]->get_sequence(state)`
pub unsafe fn go_current_sequence(o: *mut game_object) -> *mut sequence {
    let so = &(*o).base;
    let ct = *crate::ports::chars::figures.offset(so.otype as isize);
    ct_get_sequence(ct, so.state)
}

/// `current_sequence()->get_figure(current_frame)` = `cash.fig(seq[current_frame])`
pub unsafe fn go_current_figure(o: *mut game_object) -> *mut figure {
    let seq = go_current_sequence(o);
    let id = *(*seq).seq.offset((*o).base.current_frame as isize);
    crate::ports::cache::cache_list_fig(&raw mut cash as *mut cache_list, id) as *mut figure
}

/// `picture()` = `current_sequence()->get_frame(current_frame, direction)`
pub unsafe fn go_picture(o: *mut game_object) -> *mut trans_image {
    let f = go_current_figure(o);
    if (*o).base.direction > 0 { (*f).forward } else { (*f).backward }
}

/// `tx(x)`: `direction>0 ? x - x_center() : x_center() - x`
pub unsafe fn go_tx(o: *mut game_object, x: i32) -> i32 {
    if (*o).base.direction > 0 { x - game_object_x_center(o) } else { game_object_x_center(o) - x }
}

/// `ty(y)`: `y - picture()->height() + 1`
pub unsafe fn go_ty(o: *mut game_object, y: i32) -> i32 {
    y - (*go_picture(o)).h as i32 + 1
}

/// `picture()->height()` (for the trampolines of cop, clisp and level)
#[no_mangle]
pub unsafe extern "C" fn abuse_cop_go_picture_height(o: *mut c_void) -> i32 { (*go_picture(o as *mut game_object)).h as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_clisp_o_picture_height(o: *mut c_void) -> i32 { (*go_picture(o as *mut game_object)).h as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_level_go_picture_height(o: *mut c_void) -> i32 { (*go_picture(o as *mut game_object)).h as i32 }

// ---- accessors (objects.cc: ptr stack moved from shim/common/tramp_objects.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_objects_ptr_pop(n: i32) { crate::ports::lisp_gc::stack_pop(&raw mut crate::ports::lisp_gc::l_ptr_stack, n); }

#[no_mangle]
pub unsafe extern "C" fn abuse_objects_ptr_push(r: *mut P) { crate::ports::lisp_gc::ptr_push(r) }

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN11game_objectC2Eii"]
pub unsafe extern "C" fn game_object_ctor_c2(this: GO, ty: i32, load: i32) {
    crate::ports::extend::abuse_simple_object_ctor(this as *mut simple_object);
    abuse_game_object_ctor(this, ty, load)
}
#[export_name = "_ZN11game_objectC1Eii"]
pub unsafe extern "C" fn game_object_ctor_c1(this: GO, ty: i32, load: i32) {
    crate::ports::extend::abuse_simple_object_ctor(this as *mut simple_object);
    abuse_game_object_ctor(this, ty, load)
}
#[export_name = "_ZN11game_objectD2Ev"]
pub unsafe extern "C" fn game_object_dtor_d2(this: GO) {
    abuse_game_object_dtor(this)
}
#[export_name = "_ZN11game_objectD1Ev"]
pub unsafe extern "C" fn game_object_dtor_d1(this: GO) {
    abuse_game_object_dtor(this)
}

// ---- profiling helpers (formerly shim/common/tramp_objects.cc): `new time_marker` is operator new plus the
// constructor; the time_marker destructor is trivial, so `delete prof1` is operator delete.
extern "C" {
    #[link_name = "_ZN11time_marker9diff_timeEPS_"] fn prof_diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;
}
unsafe fn abuse_objects_prof_begin() -> *mut time_marker {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<time_marker>() as u32) as *mut time_marker;
    crate::ports::timing::time_marker_ctor_c1(p);
    p
}
unsafe fn prof_end(ty: i32, prof1: *mut time_marker) {
    let mut now = core::mem::MaybeUninit::<time_marker>::uninit();
    crate::ports::timing::time_marker_ctor_c1(now.as_mut_ptr());
    let d = prof_diff_time(now.as_mut_ptr(), prof1);
    crate::ports::profile::profile_add_time(ty, d as f32);
    crate::ports::jmalloc::operator_delete(prof1 as *mut c_void);
}
unsafe fn abuse_objects_prof_end_obj(o: *mut game_object, prof1: *mut time_marker) {
    prof_end((*(o as *mut simple_object)).otype as i32, prof1)
}
unsafe fn abuse_objects_prof_end_type(ty: i32, prof1: *mut time_marker) {
    prof_end(ty, prof1)
}
