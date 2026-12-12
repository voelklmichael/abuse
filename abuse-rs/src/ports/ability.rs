//! ability.c -- literal port.
use crate::types::character_type::character_type;

extern "C" {
    /// chars.c:15  `character_type **figures;`
    static mut figures: *mut *mut character_type;
}

pub const TOTAL_ABILITIES: usize = 10;

// ability.c:31  char *ability_names[TOTAL_ABILITIES]
#[no_mangle]
pub static mut ability_names: [*mut i8; TOTAL_ABILITIES] = [
    b"start_hp\0".as_ptr() as *mut i8,
    b"start_accel\0".as_ptr() as *mut i8,
    b"stop_accel\0".as_ptr() as *mut i8,
    b"jump_xvel\0".as_ptr() as *mut i8,
    b"jump_yvel\0".as_ptr() as *mut i8,
    b"run_top_speed\0".as_ptr() as *mut i8,
    b"jump_top_speed\0".as_ptr() as *mut i8,
    b"tint_color\0".as_ptr() as *mut i8,
    b"push_xrange\0".as_ptr() as *mut i8,
    b"walk_top_speed\0".as_ptr() as *mut i8,
];

// ability.c:40  long abil_def[TOTAL_ABILITIES]  (long = 32 bit on i686)
#[no_mangle]
pub static mut abil_def: [i32; TOTAL_ABILITIES] = [6, 3, 4, 2, -16, 10, 6, 0, 0, 6];

/// `long get_ability_default(ability a)`  // ability.c:47
#[export_name = "_Z19get_ability_default7ability"]
pub unsafe extern "C" fn get_ability_default(a: i32) -> i32 {
    *(&raw const abil_def as *const i32).offset(a as isize)
}

/// `long get_ability(int who, ability a)`  // ability.c:51
#[export_name = "_Z11get_abilityi7ability"]
pub unsafe extern "C" fn get_ability(who: i32, a: i32) -> i32 {
    let ch: *mut character_type = *(figures).offset(who as isize);
    *(*ch).abil.as_ptr().offset(a as isize)
}

