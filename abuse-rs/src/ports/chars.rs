//! chars.c -- literal port.  The ctor/dtor bodies are called from shim/chars.cc.
//! p_ref RAII guards become explicit push/pop pairs on l_ptr_stack (abuse_chars_push_ref/pop_ref),
//! popped at the same scope exits as the C++ destructors.  `sequence`, `named_field` and `cache_list`
//! stay in C++ and are reached through shim/common/tramp_chars.cc (or directly, for non-virtual methods).
//! Literal bugs are kept: see the lbreak calls with missing varargs (add_state, add_var).
use crate::types::cons_cell::cons_cell;
use crate::types::character_type::character_type;
use crate::types::lisp_symbol::lisp_symbol;
use crate::types::simple_object::simple_object;
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{addr_of_mut, null_mut};
use crate::ports::jmalloc::{operator_delete, operator_new};

const L_CONS_CELL: i32 = 1;
const L_NUMBER: i32 = 2;
const L_SYMBOL: i32 = 3;
const L_OBJECT_VAR: i32 = 12; // lisp.hpp enum: L_OBJECT_VAR
const PERM_SPACE: i32 = 0; // lisp.hpp enum: PERM_SPACE

const MAX_STATE: i32 = 11; // chars.hpp: running+1
const TOTAL_ABILITIES: usize = 10;
const TOTAL_CFLAGS: usize = 11;
const TOTAL_OFUNS: usize = 11;
const TOTAL_OBJECT_VARS: usize = 28; // objects.hpp
const CFLAG_IS_WEAPON: i32 = 1;
const CFLAG_CACHED_IN: i32 = 8;
const STOPPED: i32 = 2; // chars.hpp: character_state, stopped
const FLINCH_UP: i32 = 7;
const FLINCH_DOWN: i32 = 8;
const PTR: i32 = 4; // sizeof(void *) on i686

#[repr(C)]
struct ObjDesc {
    name: *mut i8,
    ty: i32,
}

#[repr(C)]
struct LispObjectVar {
    ty: i32,
    number: i32,
}

extern "C" {
    static mut current_object: *mut c_void; // objects.hpp game_object *
    static mut current_space: i32;
    static mut total_objects: i32;
    static mut object_descriptions: [ObjDesc; TOTAL_OBJECT_VARS];
    static mut l_undefined: *mut c_void;
    static mut ability_names: [*mut i8; TOTAL_ABILITIES];

    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, name: *const i8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z11symbol_namePv"]
    fn symbol_name(s: *mut c_void) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(s: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(v: *mut c_void) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(v: *mut c_void) -> *mut i8;
    #[link_name = "_Z14small_ptr_sizePv"]
    fn small_ptr_size(p: *mut c_void) -> i32;
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(n: i32) -> *mut c_void;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut i8) -> *mut c_void;
    #[link_name = "_Z17set_symbol_numberPvl"]
    fn set_symbol_number(s: *mut c_void, n: i32) -> *mut c_void;
    #[link_name = "_Z12add_c_objectPvs"]
    fn add_c_object(s: *mut c_void, n: i16) -> *mut lisp_symbol;
    #[link_name = "_Z4lcarPv"]
    fn lcar(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4lcdrPv"]
    fn lcdr(c: *mut c_void) -> *mut c_void;
    #[link_name = "_Z5assocPvS_"]
    fn assoc(item: *mut c_void, list: *mut c_void) -> *mut c_void;
    #[link_name = "_Z4evalPv"]
    fn eval(prog: *mut c_void) -> *mut c_void;
    #[link_name = "_Z6lprintPv"]
    fn lprint(i: *mut c_void);
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const i8, ...);
    #[link_name = "_Z19get_ability_default7ability"]
    fn get_ability_default(a: i32) -> i32;
    #[link_name = "_ZN8sequence8cache_inEv"]
    fn sequence_cache_in(this: *mut c_void);

    fn lbreak(fmt: *const i8, ...);
    fn exit(code: i32) -> !;
    fn printf(fmt: *const i8, ...) -> i32;
    fn strcpy(d: *mut i8, s: *const i8) -> *mut i8;
    fn strcmp(a: *const i8, b: *const i8) -> i32;
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;

    // seq.hpp / cache.hpp: exported by ports/seq.rs and ports/cache.rs
    #[link_name = "_ZN8sequenceC1EPcPvS1_"] fn sequence_ctor_c1(this: *mut c_void, fname: *mut i8, e: *mut c_void, next: *mut c_void);
    #[link_name = "_ZN8sequenceD1Ev"] fn sequence_dtor_d1(this: *mut c_void);
    #[link_name = "_ZN10cache_list3regEPcS0_ii"] fn cash_reg(this: *mut c_void, filename: *mut i8, name: *mut i8, ty: i32, rm_dups: i32) -> i32;
    static mut cash: u8; // cache_list cash: only its address is used as `this`
}

// chars.c:15-16
#[no_mangle]
pub static mut figures: *mut *mut character_type = null_mut();
// chars.c:22-23
#[no_mangle]
pub static mut total_weapons: i32 = 0;
#[no_mangle]
pub static mut weapon_types: *mut i32 = null_mut();

// chars.c:25  char *state_names[MAX_STATE]
#[no_mangle]
pub static mut state_names: [*mut i8; MAX_STATE as usize] = [
    b"dead\0".as_ptr() as *mut i8,
    b"dieing\0".as_ptr() as *mut i8,
    b"stopped\0".as_ptr() as *mut i8,
    b"start_run_jump\0".as_ptr() as *mut i8,
    b"run_jump\0".as_ptr() as *mut i8,
    b"run_jump_fall\0".as_ptr() as *mut i8,
    b"end_run_jump\0".as_ptr() as *mut i8,
    b"flinch_up\0".as_ptr() as *mut i8,
    b"flinch_down\0".as_ptr() as *mut i8,
    b"morph_pose\0".as_ptr() as *mut i8,
    b"running\0".as_ptr() as *mut i8,
];

// chars.c:46  char *cflag_names[TOTAL_CFLAGS]
#[no_mangle]
pub static mut cflag_names: [*mut i8; TOTAL_CFLAGS] = [
    b"hurt_all\0".as_ptr() as *mut i8,
    b"is_weapon\0".as_ptr() as *mut i8,
    b"stoppable\0".as_ptr() as *mut i8,
    b"can_block\0".as_ptr() as *mut i8,
    b"hurtable\0".as_ptr() as *mut i8,
    b"pushable\0".as_ptr() as *mut i8,
    b"unlistable\0".as_ptr() as *mut i8,
    b"add_front\0".as_ptr() as *mut i8,
    b"cached_in\0".as_ptr() as *mut i8,
    b"need_cache_in\0".as_ptr() as *mut i8,
    b"unactive_shield\0".as_ptr() as *mut i8,
];

// chars.c:49  char *ofun_names[TOTAL_OFUNS]
#[no_mangle]
pub static mut ofun_names: [*mut i8; TOTAL_OFUNS] = [
    b"ai_fun\0".as_ptr() as *mut i8,
    b"move_fun\0".as_ptr() as *mut i8,
    b"draw_fun\0".as_ptr() as *mut i8,
    b"map_draw_fun\0".as_ptr() as *mut i8,
    b"damage_fun\0".as_ptr() as *mut i8,
    b"next_state_fun\0".as_ptr() as *mut i8,
    b"user_fun\0".as_ptr() as *mut i8,
    b"constructor\0".as_ptr() as *mut i8,
    b"reload_fun\0".as_ptr() as *mut i8,
    b"get_cache_list_fun\0".as_ptr() as *mut i8,
    b"type_change_fun\0".as_ptr() as *mut i8,
];

// lisp.hpp: item_type(c) = c ? *(ltype*)c : L_CONS_CELL
#[inline(always)]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

// lisp.hpp: CAR(x) / CDR(x) macros (direct cons_cell field access, not the lcar/lcdr functions)
#[inline(always)]
unsafe fn car(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).car
}
#[inline(always)]
unsafe fn cdr(x: *mut c_void) -> *mut c_void {
    (*(x as *mut cons_cell)).cdr
}

#[inline(always)]
unsafe fn push_ref(r: *mut *mut c_void) {
    abuse_chars_push_ref(r);
}
#[inline(always)]
unsafe fn pop_ref() {
    abuse_chars_pop_ref();
}

// chars.hpp: get_cflag / set_cflag
#[inline(always)]
unsafe fn get_cflag(t: *mut character_type, name: i32) -> i32 {
    ((*t).cflags as i32) & (1 << name)
}

#[inline(always)]
unsafe fn seq_at(t: *mut character_type, i: i32) -> *mut c_void {
    *(*t).seq.offset(i as isize)
}

// chars.c:57  int character_type::add_state(void *symbol)
#[export_name = "_ZN14character_type9add_stateEPv"]
pub unsafe extern "C" fn character_type_add_state(t: *mut character_type, symbol: *mut c_void) -> i32 {
    if item_type(symbol) != L_SYMBOL {
        lprint(symbol);
        lbreak(b"is not a symbol (in def_char)\0".as_ptr() as *const i8);
        exit(0);
    }

    let val = symbol_value(symbol);

    let mut num: i32;
    if val != l_undefined {
        if item_type(val) != L_NUMBER {
            lprint(symbol);
            dprintf(b"expecting symbol value to be a number, instead got : \0".as_ptr() as *const i8);
            lprint(val);
            lbreak(b"\0".as_ptr() as *const i8);
            exit(0);
        }
        num = lnumber_value(val);
    } else {
        num = (*t).ts as i32;
        if num < MAX_STATE {
            num = MAX_STATE;
        }
        let sp = current_space;
        current_space = PERM_SPACE;
        set_symbol_number(symbol, num);
        current_space = sp;
    }

    if num < (*t).ts as i32 && !seq_at(t, num).is_null() {
        lprint(symbol);
        // C++ passes one vararg for "%d ... %s": the %s reads a missing argument (kept as is)
        lbreak(
            b"symbol has been assigned value %d, but value already in use by state %s\nuse a different symbol for this state\n\0"
                .as_ptr() as *const i8,
            lstring_value(symbol_name(*(*t).seq_syms.offset(num as isize))),
        );
        exit(0);
    } else if num >= (*t).ts as i32 {
        (*t).seq = jrealloc((*t).seq as *mut c_void, PTR * (num + 1), b"state list\0".as_ptr() as *const i8)
            as *mut *mut c_void;
        (*t).seq_syms = jrealloc((*t).seq_syms as *mut c_void, PTR * (num + 1), b"state sym list\0".as_ptr() as *const i8)
            as *mut *mut c_void;

        let ts = (*t).ts as i32;
        memset((*t).seq.offset(ts as isize) as *mut c_void, 0, (PTR * ((num + 1) - ts)) as usize);
        memset((*t).seq_syms.offset(ts as isize) as *mut c_void, 0, (PTR * ((num + 1) - ts)) as usize);

        (*t).ts = (num + 1) as u16;
    }

    *(*t).seq_syms.offset(num as isize) = symbol;
    num
}

// chars.c:95  int flinch_state(character_state state)
#[export_name = "_Z12flinch_state15character_state"]
pub unsafe extern "C" fn flinch_state(state: i32) -> i32 {
    if state == FLINCH_UP || state == FLINCH_DOWN {
        1
    } else {
        0
    }
}

// chars.c:103  int character_type::cache_in()  (returns false if out of cache memory)
#[export_name = "_ZN14character_type8cache_inEv"]
pub unsafe extern "C" fn character_type_cache_in(t: *mut character_type) -> i32 {
    if get_cflag(t, CFLAG_CACHED_IN) != 0 {
        return 1;
    }
    (*t).cflags = ((*t).cflags as i32 | (1 << CFLAG_CACHED_IN)) as u16;

    for i in 0..(*t).ts as i32 {
        if !seq_at(t, i).is_null() {
            sequence_cache_in(seq_at(t, i));
        }
    }
    1
}

// chars.c:115  void character_type::add_sequence(character_state which, sequence *new_seq)
#[export_name = "_ZN14character_type12add_sequenceE15character_stateP8sequence"]
pub unsafe extern "C" fn character_type_add_sequence(t: *mut character_type, which: i32, new_seq: *mut c_void) {
    if !seq_at(t, which).is_null() {
        abuse_chars_delete_sequence(seq_at(t, which));
    }
    *(*t).seq.offset(which as isize) = new_seq;
}

// chars.c:123  void *l_obj_get(long number)  (exten lisp function switches on number)
#[export_name = "_Z9l_obj_getl"]
pub unsafe extern "C" fn l_obj_get(number: i32) -> *mut c_void {
    let t = *figures.offset((*(current_object as *mut simple_object)).otype as isize);
    if ((*t).tiv as i32) <= number || (*(*t).vars.offset(number as isize)).is_null() {
        lbreak(b"access : variable does not exsist for this class\n\0".as_ptr() as *const i8);
        return null_mut();
    }
    let lv = abuse_chars_obj_lvars(current_object);
    new_lisp_number(*lv.offset(*(*t).var_index.offset(number as isize) as isize))
}

// chars.c:135  void l_obj_set(long number, void *arg)
#[export_name = "_Z9l_obj_setlPv"]
pub unsafe extern "C" fn l_obj_set(number: i32, arg: *mut c_void) {
    let t = *figures.offset((*(current_object as *mut simple_object)).otype as isize);
    if ((*t).tiv as i32) <= number || (*(*t).vars.offset(number as isize)).is_null() {
        lbreak(b"set : variable does not exsist for this class\n\0".as_ptr() as *const i8);
        return;
    }
    let lv = abuse_chars_obj_lvars(current_object);
    *lv.offset(*(*t).var_index.offset(number as isize) as isize) = lnumber_value(arg);
}

// chars.c:145  void l_obj_print(long number)
#[export_name = "_Z11l_obj_printl"]
pub unsafe extern "C" fn l_obj_print(number: i32) {
    let t = *figures.offset((*(current_object as *mut simple_object)).otype as isize);
    if ((*t).tiv as i32) <= number || (*(*t).vars.offset(number as isize)).is_null() {
        lbreak(b"access : variable does not exsist for this class\n\0".as_ptr() as *const i8);
        return;
    }
    let lv = abuse_chars_obj_lvars(current_object);
    dprintf(b"%d\0".as_ptr() as *const i8, *lv.offset(*(*t).var_index.offset(number as isize) as isize));
}

// chars.c:155  void character_type::add_var(void *symbol, void *name)
#[export_name = "_ZN14character_type7add_varEPvS0_"]
pub unsafe extern "C" fn character_type_add_var(t: *mut character_type, symbol: *mut c_void, name: *mut c_void) {
    // First see if the variable has been defined for another object
    // if so report a conflict if any occur
    let s = symbol as *mut lisp_symbol;
    if (*s).value != l_undefined && item_type((*s).value) != L_OBJECT_VAR {
        lprint(symbol);
        lbreak(b"symbol already has a value, cannot instantiate an object varible\0".as_ptr() as *const i8);
        exit(0);
    } else if (*s).value != l_undefined {
        let index = (*((*s).value as *mut LispObjectVar)).number;
        if index < (*t).tiv as i32 {
            if !(*(*t).vars.offset(index as isize)).is_null() {
                // C++ passes args in this order: name, symbol name, index, name, vars[index] name, name
                lbreak(
                    b"While defining object %s :\n  var '%s' was previously defined by another\n  with index %d, but %s has a var listed '%s' with same index\n  try moving definition of %s before previously declared object\0"
                        .as_ptr() as *const i8,
                    lstring_value(symbol_name(name)),
                    lstring_value(symbol_name(symbol)),
                    index,
                    lstring_value(symbol_name(name)),
                    lstring_value(symbol_name(*(*t).vars.offset(index as isize))),
                    lstring_value(symbol_name(name)),
                );
                exit(0);
            } else {
                *(*t).var_index.offset(index as isize) = (*t).tv as i16;
                *(*t).vars.offset(index as isize) = symbol;
                (*t).tv = (*t).tv.wrapping_add(1);
            }
        } else {
            let new_total = index + 1;
            (*t).vars = jrealloc((*t).vars as *mut c_void, PTR * new_total, b"variable name list\0".as_ptr() as *const i8)
                as *mut *mut c_void;
            (*t).var_index = jrealloc(
                (*t).var_index as *mut c_void,
                2 * new_total,
                b"variable index\0".as_ptr() as *const i8,
            ) as *mut i16;
            let tiv = (*t).tiv as i32;
            memset((*t).vars.offset(tiv as isize) as *mut c_void, 0, ((new_total - tiv) * PTR) as usize);
            memset((*t).var_index.offset(tiv as isize) as *mut c_void, 0, ((new_total - tiv) * 2) as usize);
            (*t).tiv = new_total as u16;

            *(*t).var_index.offset(index as isize) = (*t).tv as i16;
            *(*t).vars.offset(index as isize) = symbol;
            (*t).tv = (*t).tv.wrapping_add(1);
        }
    } else {
        // Nope, looks like we have to add the variable ourself and define the assesor funs
        // locate a free index in the index list
        let mut free_index = (*t).tiv as i32;
        for i in 0..(*t).tiv as i32 {
            if (*(*t).vars.offset(i as isize)).is_null() && i < (*t).tiv as i32 {
                free_index = i;
            }
        }
        if free_index == (*t).tiv as i32 {
            let new_total = free_index + 1;
            (*t).vars = jrealloc((*t).vars as *mut c_void, PTR * new_total, b"variable name list\0".as_ptr() as *const i8)
                as *mut *mut c_void;
            (*t).var_index = jrealloc(
                (*t).var_index as *mut c_void,
                2 * new_total,
                b"variable index\0".as_ptr() as *const i8,
            ) as *mut i16;
            let tiv = (*t).tiv as i32;
            memset((*t).vars.offset(tiv as isize) as *mut c_void, 0, ((new_total - tiv) * PTR) as usize);
            memset((*t).var_index.offset(tiv as isize) as *mut c_void, 0, ((new_total - tiv) * 2) as usize);
            (*t).tiv = new_total as u16;
        }

        // create the var and add to var list
        let sp = current_space;
        current_space = PERM_SPACE;

        add_c_object(symbol, free_index as i16);

        *(*t).vars.offset(free_index as isize) = symbol;
        *(*t).var_index.offset(free_index as isize) = (*t).tv as i16;
        (*t).tv = (*t).tv.wrapping_add(1);
        current_space = sp;
    }
}

// chars.c:228  long character_type::isa_var_name(char *name)
#[export_name = "_ZN14character_type12isa_var_nameEPc"]
pub unsafe extern "C" fn character_type_isa_var_name(t: *mut character_type, name: *mut i8) -> i32 {
    for i in 0..TOTAL_OBJECT_VARS {
        if strcmp(object_descriptions[i].name, name) == 0 {
            return 1;
        }
    }
    for i in 0..(*t).tiv as i32 {
        if strcmp(lstring_value(symbol_name(*(*t).vars.offset(i as isize))), name) == 0 {
            return 1;
        }
    }
    0
}

// chars.c:245  character_type::character_type(void *args, void *name)  (called from shim/chars.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_chars_ctor(t: *mut character_type, args: *mut c_void, name: *mut c_void) {
    let mut args_ref = args;
    push_ref(&raw mut args_ref); // p_ref r2(args)

    (*t).ts = 0;
    (*t).tv = 0;
    (*t).seq = null_mut();
    (*t).seq_syms = null_mut();
    (*t).vars = null_mut();
    (*t).var_index = null_mut();
    (*t).tiv = 0;

    let l_abil = make_find_symbol(b"abilities\0".as_ptr() as *mut i8);
    let l_funs = make_find_symbol(b"funs\0".as_ptr() as *mut i8);
    let l_states = make_find_symbol(b"states\0".as_ptr() as *mut i8);
    let l_flags = make_find_symbol(b"flags\0".as_ptr() as *mut i8);
    let l_range = make_find_symbol(b"range\0".as_ptr() as *mut i8);
    let l_draw_range = make_find_symbol(b"draw_range\0".as_ptr() as *mut i8);
    let l_fields = make_find_symbol(b"fields\0".as_ptr() as *mut i8);
    let l_logo = make_find_symbol(b"logo\0".as_ptr() as *mut i8);
    let l_vars = make_find_symbol(b"vars\0".as_ptr() as *mut i8);

    // destory all hopes of fun
    (*t).fun_table = [null_mut(); 11];
    (*t).fields = null_mut();
    (*t).cflags = 0;
    (*t).morph_mask = -1;
    (*t).morph_power = 0;
    (*t).total_fields = 0;
    (*t).logo = -1;
    (*t).rangex = 0;
    (*t).rangey = 0;
    (*t).draw_rangex = 0;
    (*t).draw_rangey = 0;

    for i in 0..TOTAL_ABILITIES {
        (*t).abil[i] = get_ability_default(i as i32);
    }
    let mut field = args;
    push_ref(&raw mut field); // p_ref r7(field)
    while !field.is_null() {
        let mut f = car(car(field));
        push_ref(&raw mut f); // p_ref r1(f)

        if f == l_abil {
            let mut l = cdr(car(field));
            push_ref(&raw mut l); // p_ref r4(l)
            for i in 0..TOTAL_ABILITIES {
                let mut ab = assoc(make_find_symbol(ability_names[i]), l);
                push_ref(&raw mut ab); // p_ref r5(ab)
                if !ab.is_null() {
                    (*t).abil[i] = lnumber_value(eval(lcar(lcdr(ab))));
                }
                pop_ref();
            }
            pop_ref();
        } else if f == l_funs {
            let mut l = cdr(car(field));
            push_ref(&raw mut l);
            for i in 0..TOTAL_OFUNS {
                let mut ab = assoc(make_find_symbol(ofun_names[i]), l);
                push_ref(&raw mut ab);
                if !ab.is_null() && !lcar(lcdr(ab)).is_null() {
                    (*t).fun_table[i] = lcar(lcdr(ab));
                }
                pop_ref();
            }
            pop_ref();
        } else if f == l_flags {
            let mut l = cdr(car(field));
            push_ref(&raw mut l);
            for i in 0..TOTAL_CFLAGS {
                let mut ab = assoc(make_find_symbol(cflag_names[i]), l);
                push_ref(&raw mut ab);
                if !ab.is_null() && !eval(lcar(lcdr(ab))).is_null() {
                    (*t).cflags = ((*t).cflags as i32 | (1 << i)) as u16;
                }
                pop_ref();
            }
            pop_ref();

            if get_cflag(t, CFLAG_IS_WEAPON) != 0 {
                // if this is a weapon add to weapon array
                total_weapons = total_weapons.wrapping_add(1);
                weapon_types = jrealloc(
                    weapon_types as *mut c_void,
                    4 * total_weapons,
                    b"weapon map\0".as_ptr() as *const i8,
                ) as *mut i32;
                *weapon_types.offset((total_weapons - 1) as isize) = total_objects;
            }
        } else if f == l_range {
            (*t).rangex = lnumber_value(eval(lcar(lcdr(lcar(field)))));
            (*t).rangey = lnumber_value(eval(lcar(lcdr(lcdr(lcar(field))))));
        } else if f == l_draw_range {
            (*t).draw_rangex = lnumber_value(eval(lcar(lcdr(lcar(field)))));
            (*t).draw_rangey = lnumber_value(eval(lcar(lcdr(lcdr(lcar(field))))));
        } else if f == l_states {
            let mut l = cdr(car(field));
            push_ref(&raw mut l); // p_ref r4(l)
            let mut fname = [0i8; 100]; // char fn[100]
            strcpy(fname.as_mut_ptr(), lstring_value(eval(car(l))));
            l = cdr(l);
            while !l.is_null() {
                let index = character_type_add_state(t, car(car(l)));
                let e = eval(car(cdr(car(l))));
                let mem = abuse_chars_new_sequence(fname.as_mut_ptr(), e);
                *(*t).seq.offset(index as isize) = mem;
                l = cdr(l);
            }
            pop_ref();
        } else if f == l_fields {
            let mut mf = cdr(car(field));
            push_ref(&raw mut mf); // p_ref r4(mf)
            while !mf.is_null() {
                let real = lstring_value(eval(lcar(car(mf))));
                let fake = lstring_value(eval(lcar(lcdr(car(mf)))));
                if character_type_isa_var_name(t, real) == 0 {
                    lprint(field);
                    lbreak(b"fields : no such var name \"%s\"\n\0".as_ptr() as *const i8, name);
                    exit(0);
                }
                (*t).total_fields += 1;
                (*t).fields = jrealloc(
                    (*t).fields as *mut c_void,
                    PTR * (*t).total_fields,
                    b"named_fields\0".as_ptr() as *const i8,
                ) as *mut *mut c_void;
                *(*t).fields.offset(((*t).total_fields - 1) as isize) = abuse_chars_new_named_field(real, fake);
                mf = lcdr(mf);
            }
            pop_ref();
        } else if f == l_logo {
            let fname = lstring_value(eval(car(cdr(car(field)))));
            let o = lstring_value(eval(car(cdr(cdr(car(field))))));
            (*t).logo = abuse_chars_reg_logo(fname, o) as i32;
        } else if f == l_vars {
            let mut l = cdr(car(field));
            push_ref(&raw mut l); // p_ref r8(l)
            while !l.is_null() {
                character_type_add_var(t, car(l), name);
                l = cdr(l);
            }
            pop_ref();
        } else {
            lprint(lcar(field));
            lbreak(b"Unknown field for character definiltion\0".as_ptr() as *const i8);
            exit(0);
        }

        pop_ref(); // end of loop body: p_ref r1(f)
        field = cdr(field);
    }

    if seq_at(t, STOPPED).is_null() {
        lbreak(
            b"object (%s) has no stopped state, please define one!\n\0".as_ptr() as *const i8,
            lstring_value(symbol_name(name)),
        );
    }

    // the commented-out C++ tail (old sa/range/fields/logo parsing) is not ported
    pop_ref(); // p_ref r7(field)
    pop_ref(); // p_ref r2(args)
}

// chars.c:359  sequence *character_type::get_sequence(character_state s)
#[export_name = "_ZN14character_type12get_sequenceE15character_state"]
pub unsafe extern "C" fn character_type_get_sequence(t: *mut character_type, s: i32) -> *mut c_void {
    if !seq_at(t, s).is_null() {
        seq_at(t, s)
    } else {
        seq_at(t, STOPPED)
    }
}

// chars.c:378  character_type::~character_type()  (called from shim/chars.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_chars_dtor(t: *mut character_type) {
    for i in 0..(*t).ts as i32 {
        if !seq_at(t, i).is_null() {
            abuse_chars_delete_sequence(seq_at(t, i));
        }
    }
    if (*t).ts != 0 {
        jfree((*t).seq as *mut c_void);
    }

    if (*t).total_fields != 0 {
        for i in 0..(*t).total_fields {
            abuse_chars_delete_named_field(*(*t).fields.offset(i as isize));
        }
        jfree((*t).fields as *mut c_void);
    }

    if (*t).ts != 0 {
        jfree((*t).seq_syms as *mut c_void);
    }

    if (*t).tiv != 0 {
        jfree((*t).vars as *mut c_void);
        jfree((*t).var_index as *mut c_void);
    }
}

// chars.c:406  void chk_sizes()
#[export_name = "_Z9chk_sizesv"]
pub unsafe extern "C" fn chk_sizes() {
    for i in 0..total_objects {
        character_type_check_sizes(*figures.offset(i as isize));
    }
}

// chars.c:412  void character_type::check_sizes()
#[export_name = "_ZN14character_type11check_sizesEv"]
pub unsafe extern "C" fn character_type_check_sizes(t: *mut character_type) {
    for i in 0..(*t).ts as i32 {
        if !seq_at(t, i).is_null() && small_ptr_size(seq_at(t, i)) != 8 {
            printf(b"bad size for state %d\n\0".as_ptr() as *const i8, i);
        }
    }
}

// ---- accessors (chars.cc: game_object lvars and ptr stack moved from shim/common/tramp_chars.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_chars_obj_lvars(o: *mut c_void) -> *mut i32 { (*(o as *mut crate::types::simple_object::game_object)).lvars }

#[no_mangle]
pub unsafe extern "C" fn abuse_chars_pop_ref() { crate::ports::lisp_gc::ptr_pop1() }

#[no_mangle]
pub unsafe extern "C" fn abuse_chars_push_ref(r: *mut *mut c_void) { crate::ports::lisp_gc::ptr_push(r) }

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN14character_typeC2EPvS0_"]
pub unsafe extern "C" fn chars_ctor_c2(t: *mut character_type, args: *mut c_void, name: *mut c_void) {
    abuse_chars_ctor(t, args, name)
}
#[export_name = "_ZN14character_typeC1EPvS0_"]
pub unsafe extern "C" fn chars_ctor_c1(t: *mut character_type, args: *mut c_void, name: *mut c_void) {
    abuse_chars_ctor(t, args, name)
}
#[export_name = "_ZN14character_typeD2Ev"]
pub unsafe extern "C" fn chars_dtor_d2(t: *mut character_type) {
    abuse_chars_dtor(t)
}
#[export_name = "_ZN14character_typeD1Ev"]
pub unsafe extern "C" fn chars_dtor_d1(t: *mut character_type) {
    abuse_chars_dtor(t)
}

// ---- sequence, named_field and the logo registration (formerly shim/common/tramp_chars.cc). `new sequence(fn, e,
// NULL)` is operator new plus the exported constructor. named_field has no C++ symbol of its own: its constructor
// and destructor are inline in chars.hpp (strdup-style jmalloc copies of the two names), so they are written here.
const SPEC_IMAGE_CHARS: i32 = 4; // specs.hpp SPEC_IMAGE

unsafe fn abuse_chars_new_sequence(fname: *mut i8, e: *mut c_void) -> *mut c_void {
    let p = operator_new(size_of::<crate::types::sequence::sequence>() as u32);
    sequence_ctor_c1(p, fname, e, null_mut());
    p
}
unsafe fn abuse_chars_delete_sequence(s: *mut c_void) {
    if !s.is_null() { sequence_dtor_d1(s); operator_delete(s) }
}
/// jmalloc(strlen(s)+1) copy of a NUL-terminated name, as chars.hpp's named_field constructor does.
unsafe fn named_field_copy(s: *const i8) -> *mut i8 {
    let n = core::ffi::CStr::from_ptr(s).to_bytes().len() + 1;
    let d = crate::ports::jmalloc::jmalloc(n as i32, b"var_name\0".as_ptr()) as *mut i8;
    core::ptr::copy_nonoverlapping(s, d, n);
    d
}
unsafe fn abuse_chars_new_named_field(real: *mut i8, fake: *mut i8) -> *mut c_void {
    let p = operator_new(2 * size_of::<*mut i8>() as u32) as *mut *mut i8;
    *p = named_field_copy(real);
    *p.add(1) = named_field_copy(fake);
    p as *mut c_void
}
/// ~named_field(): jfree(real_name); jfree(descript_name); then the operator delete of `delete f`.
unsafe fn abuse_chars_delete_named_field(f: *mut c_void) {
    if f.is_null() { return }
    let p = f as *mut *mut i8;
    jfree(*p as *mut c_void);
    jfree(*p.add(1) as *mut c_void);
    operator_delete(f)
}
/// cash.reg(fn, o, SPEC_IMAGE, 1)
unsafe fn abuse_chars_reg_logo(fname: *mut i8, o: *mut i8) -> i32 {
    cash_reg(addr_of_mut!(cash) as *mut c_void, fname, o, SPEC_IMAGE_CHARS, 1)
}
