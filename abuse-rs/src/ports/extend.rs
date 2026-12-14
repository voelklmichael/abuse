//! extend.c -- literal port. simple_object ctor is defined in shim/extend.cc and forwards here;
//! default_simple lives in the shim (static init). Non-inline C++ members below.
use crate::types::simple_object::{game_object, light_source, morph_char, simple_object};
use core::ffi::c_void;

const KNOWN_FLAG: i32 = 8;
const STOPPED: i32 = 2; // chars.hpp: character_state, stopped

extern "C" {
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, name: *const i8) -> *mut c_void;
}

// byte offsets of view::focus and light_source::known (checked against the C++ layout by layout_frozen.rs)
#[inline(always)]
unsafe fn focus_off() -> usize { core::mem::offset_of!(crate::types::view::view, focus) }
#[inline(always)]
unsafe fn known_off() -> usize { core::mem::offset_of!(crate::types::light_source::light_source, known) }

/// `simple_object::simple_object()` body, called from shim (C1/C2)  // extend.c:91
/// `link` is left untouched, as in the C++ ctor (it is never initialised there).
#[no_mangle]
pub unsafe extern "C" fn abuse_simple_object_ctor(this: *mut simple_object) {
    let o = this;
    (*o).x = 0;
    (*o).y = 0;
    (*o).last_x = 0;
    (*o).last_y = 0;
    (*o).active = 0;
    (*o).direction = 1;
    (*o).otype = 0;
    (*o).state = STOPPED;
    (*o).current_frame = 0;

    (*o).Fade_dir = 0;
    (*o).Fade_count = 0;
    (*o).Fade_max = 16;

    (*o).tobjs = 0;
    (*o).tlights = 0;
    (*o).objs = core::ptr::null_mut();
    (*o).lights = core::ptr::null_mut();
    (*o).Frame_dir = 1;
    (*o).mc = core::ptr::null_mut();
    (*o).Controller = core::ptr::null_mut();

    (*o).Flags = 0;
    (*o).Xvel = 0;
    (*o).Yvel = 0;
    (*o).Xacel = 0;
    (*o).Yacel = 0;
    (*o).Fx = 0;
    (*o).Fy = 0;
    (*o).Fxvel = 0;
    (*o).Fyvel = 0;
    (*o).Fxacel = 0;
    (*o).Fyacel = 0;
    (*o).Aitype = 0;
    (*o).Aistate = 0;
    (*o).Aistate_time = 0;
    (*o).Hp = 0;
    (*o).Mp = 0;
    (*o).Fmp = 0;
    (*o).grav_on = 1;
    (*o).targetable_on = 1;
}

/// `void simple_object::add_light(light_source *ls)`  // extend.c:39
#[export_name = "_ZN13simple_object9add_lightEP12light_source"]
pub unsafe extern "C" fn simple_object_add_light(this: *mut simple_object, ls: *mut light_source) {
    if ls.is_null() {
        return;
    }
    *(ls as *mut u8).add(known_off()) = 1;
    let mut i: i32 = 0;
    while i < (*this).tlights as i32 {
        if *(*this).lights.add(i as usize) == ls {
            return;
        }
        i += 1;
    }
    (*this).tlights = (*this).tlights.wrapping_add(1);
    let n = (*this).tlights as u32;
    (*this).lights = jrealloc(
        (*this).lights as *mut c_void,
        n.wrapping_mul(4) as i32,
        b"Light list\0".as_ptr() as *const i8,
    ) as *mut *mut light_source;
    *(*this).lights.add(n as usize - 1) = ls;
}

/// `void simple_object::add_object(game_object *o)`  // extend.c:49
#[export_name = "_ZN13simple_object10add_objectEP11game_object"]
pub unsafe extern "C" fn simple_object_add_object(this: *mut simple_object, o: *mut game_object) {
    if o.is_null() {
        return;
    }
    let mut i: i32 = 0;
    while i < (*this).tobjs as i32 {
        if *(*this).objs.add(i as usize) == o {
            return;
        }
        i += 1;
    }
    abuse_game_object_set_flags(o, (abuse_game_object_flags(o) as i32 | KNOWN_FLAG) as u8);
    (*this).tobjs = (*this).tobjs.wrapping_add(1);
    let n = (*this).tobjs as u32;
    (*this).objs = jrealloc(
        (*this).objs as *mut c_void,
        n.wrapping_mul(4) as i32,
        b"Object list\0".as_ptr() as *const i8,
    ) as *mut *mut game_object;
    *(*this).objs.add(n as usize - 1) = o;
}

/// `void simple_object::remove_light(light_source *ls)`  // extend.c:60
#[export_name = "_ZN13simple_object12remove_lightEP12light_source"]
pub unsafe extern "C" fn simple_object_remove_light(this: *mut simple_object, ls: *mut light_source) {
    let mut i: i32 = 0;
    while i < (*this).tlights as i32 {
        if *(*this).lights.add(i as usize) == ls {
            (*this).tlights = (*this).tlights.wrapping_sub(1);
            let mut j: i32 = i;
            while j < (*this).tlights as i32 {
                // don't even think about it :)
                *(*this).lights.add(j as usize) = *(*this).lights.add(j as usize + 1);
                j += 1;
            }
            (*this).lights = jrealloc(
                (*this).lights as *mut c_void,
                ((*this).tlights as u32).wrapping_mul(4) as i32,
                b"object's lights\0".as_ptr() as *const i8,
            ) as *mut *mut light_source;
            return;
        }
        i += 1;
    }
}

/// `void simple_object::remove_object(game_object *o)`  // extend.c:75
#[export_name = "_ZN13simple_object13remove_objectEP11game_object"]
pub unsafe extern "C" fn simple_object_remove_object(this: *mut simple_object, o: *mut game_object) {
    let mut i: i32 = 0;
    while i < (*this).tobjs as i32 {
        if *(*this).objs.add(i as usize) == o {
            (*this).tobjs = (*this).tobjs.wrapping_sub(1);
            let mut j: i32 = i;
            while j < (*this).tobjs as i32 {
                // don't even think about it :)
                *(*this).objs.add(j as usize) = *(*this).objs.add(j as usize + 1);
                j += 1;
            }
            (*this).objs = jrealloc(
                (*this).objs as *mut c_void,
                ((*this).tobjs as u32).wrapping_mul(4) as i32,
                b"object's lights\0".as_ptr() as *const i8,
            ) as *mut *mut game_object;
            return;
        }
        i += 1;
    }
}

/// `void simple_object::set_morph_status(morph_char *Mc)`  // extend.c:125
#[export_name = "_ZN13simple_object16set_morph_statusEP10morph_char"]
pub unsafe extern "C" fn simple_object_set_morph_status(this: *mut simple_object, mc: *mut morph_char) {
    (*this).mc = mc;
}

/// `void simple_object::clean_up()`  // extend.c:130
#[export_name = "_ZN13simple_object8clean_upEv"]
pub unsafe extern "C" fn simple_object_clean_up(this: *mut simple_object) {
    if (*this).tlights != 0 {
        jfree((*this).lights as *mut c_void);
    }
    if (*this).tobjs != 0 {
        jfree((*this).objs as *mut c_void);
    }
    let c = (*this).Controller;
    if !c.is_null() {
        // Controller->focus=NULL (view::focus is at a layout-checked byte offset)
        *((c as *mut u8).add(focus_off()) as *mut *mut game_object) = core::ptr::null_mut();
    }
}

// ---- accessors (were shim/common/tramp_extend.cc, PLAN 4.5) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_game_object_flags(o: *mut game_object) -> u8 { (*o).base.Flags }
#[no_mangle]
pub unsafe extern "C" fn abuse_game_object_set_flags(o: *mut game_object, f: u8) { (*o).base.Flags = f; }

// ---- Itanium entry points and globals for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN13simple_objectC2Ev"]
pub unsafe extern "C" fn simple_object_ctor_c2(this: *mut simple_object) {
    abuse_simple_object_ctor(this)
}
#[export_name = "_ZN13simple_objectC1Ev"]
pub unsafe extern "C" fn simple_object_ctor_c1(this: *mut simple_object) {
    abuse_simple_object_ctor(this)
}

/// The C++ global `simple_object default_simple` (was shim/extend.cc). Built by `static_init` at the start of
/// game_main, as the C++ static initialiser ran before main.
#[no_mangle]
pub static mut default_simple: simple_object = unsafe { core::mem::zeroed() };

pub unsafe fn static_init() {
    abuse_simple_object_ctor(&raw mut default_simple);
}
