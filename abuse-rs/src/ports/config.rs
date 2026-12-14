//! abuse/src/config.c -- literal port. Key bindings (player keyboard/joystick symbols, key names,
//! get_movement, key_bindings) and get_keycode. No class is touched directly: `the_game->key_down`
//! (inline in game.hpp) is called through shim/common/tramp_config.cc.
//!
//! Preserved C++ bugs (see the comments at the functions):
//! - key_bindings(): `b3` is assigned twice (`b3=...b3; b3=...b4;`), so the caller's `b4` is never written.
//! - get_movement(): for player >= key_players, `b4` is not written (only x,y,b1,b2,b3 are zeroed).
//! - config_cleanup(): frees key_map but does not clear it (a second call double-frees).
//! - get_key_bindings() for joystick players leaves key_map[i].left..b1 uninitialised (jmalloc memory).
use core::ffi::c_void;
use core::ptr::null_mut;

const JK_MAX_KEY: i32 = 284;
const L_CONS_CELL: i32 = 1;
const L_SYMBOL: i32 = 3;

extern "C" {
    static mut eh: *mut c_void;
    static mut the_game: *mut c_void;
    static l_undefined: *mut c_void;

    fn tolower(c: i32) -> i32;
    fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    fn strcpy(dst: *mut u8, src: *const u8) -> *mut u8;
    fn strcmp(a: *const u8, b: *const u8) -> i32;

    #[link_name = "_Z10joy_statusRiS_S_S_S_"]
    fn joy_status(b1: *mut i32, b2: *mut i32, b3: *mut i32, xv: *mut i32, yv: *mut i32);
    #[link_name = "_Z11find_symbolPc"]
    fn find_symbol(name: *mut u8) -> *mut c_void;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut u8) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z11symbol_namePv"]
    fn symbol_name(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(s: *mut c_void) -> *mut u8;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *mut u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z8key_nameiPc"]
    fn key_name(key: i32, buffer: *mut u8);
}

// lisp.hpp: item_type(c) ((c) ? *((ltype *)c) : (ltype)L_CONS_CELL), ltype = long (32 bit)
#[inline]
unsafe fn item_type(c: *mut c_void) -> i32 {
    if c.is_null() { L_CONS_CELL } else { *(c as *const i32) }
}

// config.c:7 (struct player_keys: 9 ints, joy first)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlayerKeys {
    pub joy: i32,
    pub left: i32,
    pub right: i32,
    pub up: i32,
    pub down: i32,
    pub b1: i32,
    pub b2: i32,
    pub b3: i32,
    pub b4: i32,
}

// config.c:3-5
#[no_mangle]
pub static mut key_players: i32 = 0;
#[no_mangle]
pub static mut morph_detail: i32 = 1; // MEDIUM_DETAIL
#[no_mangle]
pub static mut key_map: *mut PlayerKeys = null_mut();

// config.c:17 -- 0 = unbound, 1 = keyboard, 2 = joystick
#[export_name = "_Z18binding_for_playeri"]
pub unsafe extern "C" fn binding_for_player(player: i32) -> i32 {
    let mut tmp = [0u8; 40];
    sprintf(tmp.as_mut_ptr(), b"player%d\0".as_ptr(), player);
    let f = find_symbol(tmp.as_mut_ptr());
    if !f.is_null() && symbol_value(f) != l_undefined {
        let what = symbol_value(f);
        if what == make_find_symbol(b"keyboard\0".as_ptr() as *mut u8) {
            return 1;
        } else if what == make_find_symbol(b"joystick\0".as_ptr() as *mut u8) {
            return 2;
        }
    }
    0
}

// config.c:33 -- the key index for "player<i>-<dir>" (symbol name, '_' read as ' ', lowercased), 0 if none
#[export_name = "_Z15get_key_bindingPci"]
pub unsafe extern "C" fn get_key_binding(dir: *mut u8, i: i32) -> i32 {
    let mut tmp = [0u8; 100];
    let mut kn = [0u8; 50];
    sprintf(tmp.as_mut_ptr(), b"player%d-%s\0".as_ptr(), i, dir);
    let f = find_symbol(tmp.as_mut_ptr());
    if f.is_null() || symbol_value(f) == l_undefined {
        return 0;
    }
    let k = symbol_value(f);
    if item_type(k) != L_SYMBOL {
        return 0;
    }
    // SCADALISP not defined: lstring_value(symbol_name(k))
    strcpy(tmp.as_mut_ptr(), lstring_value(symbol_name(k)));

    let mut c = tmp.as_mut_ptr();
    while *c != 0 {
        *c = tolower(*c as i8 as i32) as u8;
        if *c == b'_' {
            *c = b' ';
        }
        c = c.add(1);
    }
    let mut j: i32 = 0;
    while j < JK_MAX_KEY {
        key_name(j, kn.as_mut_ptr());
        let mut c = kn.as_mut_ptr();
        while *c != 0 {
            *c = tolower(*c as i8 as i32) as u8;
            c = c.add(1);
        }
        if strcmp(kn.as_ptr(), tmp.as_ptr()) == 0 {
            return j;
        }
        j = j.wrapping_add(1);
    }
    0
}

// config.c:53
#[export_name = "_Z16get_key_bindingsv"]
pub unsafe extern "C" fn get_key_bindings() {
    if !key_map.is_null() {
        jfree(key_map as *mut c_void);
    }
    key_map = null_mut();

    key_players = 0;
    while binding_for_player(key_players.wrapping_add(1)) != 0 {
        key_players = key_players.wrapping_add(1);
    }
    if key_players != 0 {
        key_map = jmalloc(
            (core::mem::size_of::<PlayerKeys>() as i32).wrapping_mul(key_players),
            b"key bindings\0".as_ptr() as *mut u8,
        ) as *mut PlayerKeys;
        let mut i: i32 = 0;
        while i < key_players {
            let km = key_map.add(i as usize);
            (*km).joy = (binding_for_player(i.wrapping_add(1)) == 2) as i32;
            if (*km).joy == 0 {
                (*km).left = get_key_binding(b"left\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).right = get_key_binding(b"right\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).up = get_key_binding(b"up\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).down = get_key_binding(b"down\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).b4 = get_key_binding(b"b4\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).b3 = get_key_binding(b"b3\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).b2 = get_key_binding(b"b2\0".as_ptr() as *mut u8, i.wrapping_add(1));
                (*km).b1 = get_key_binding(b"b1\0".as_ptr() as *mut u8, i.wrapping_add(1));
            }
            i = i.wrapping_add(1);
        }
    } else {
        key_map = null_mut();
    }
}

// config.c:83 -- is_pressed(x) is the_game->key_down(x)
#[inline]
unsafe fn is_pressed(key: i32) -> i32 {
    abuse_config_key_down(the_game, key)
}

// config.c:87
#[export_name = "_Z12get_movementiRiS_S_S_S_S_"]
pub unsafe extern "C" fn get_movement(
    player: i32,
    x: *mut i32,
    y: *mut i32,
    b1: *mut i32,
    b2: *mut i32,
    b3: *mut i32,
    b4: *mut i32,
) {
    if player < key_players {
        let km = key_map.add(player as usize);
        if (*km).joy != 0 {
            joy_status(b1, b2, b3, x, y);
            *b3 = (*b1 != 0 && *b2 != 0) as i32;
            *b4 = 0;
        } else if eh.is_null() {
            *x = 0;
            *y = 0;
            *b1 = 0;
            *b2 = 0;
            *b3 = 0;
            *b4 = 0;
        } else {
            if is_pressed((*km).left) != 0 {
                *x = -1;
            } else if is_pressed((*km).right) != 0 {
                *x = 1;
            } else {
                *x = 0;
            }

            if is_pressed((*km).up) != 0 {
                *y = -1;
            } else if is_pressed((*km).down) != 0 {
                *y = 1;
            } else {
                *y = 0;
            }

            *b1 = (is_pressed((*km).b1) != 0) as i32;
            *b2 = (is_pressed((*km).b2) != 0) as i32;
            *b3 = (is_pressed((*km).b3) != 0) as i32;
            *b4 = (is_pressed((*km).b4) != 0) as i32;
        }
    } else {
        // C++ does not write b4 on this path (preserved)
        *x = 0;
        *y = 0;
        *b1 = 0;
        *b2 = 0;
        *b3 = 0;
    }
}

// config.c:121
#[export_name = "_Z12key_bindingsiRiS_S_S_S_S_S_S_"]
pub unsafe extern "C" fn key_bindings(
    player: i32,
    left: *mut i32,
    right: *mut i32,
    up: *mut i32,
    down: *mut i32,
    b1: *mut i32,
    b2: *mut i32,
    b3: *mut i32,
    b4: *mut i32,
) {
    let km = key_map.add(player as usize);
    *left = (*km).left;
    *right = (*km).right;
    *up = (*km).up;
    *down = (*km).down;
    *b1 = (*km).b1;
    *b2 = (*km).b2;
    *b3 = (*km).b3;
    // C++ bug, preserved: the next line overwrites b3 and b4 is never written
    *b3 = (*km).b4;
    let _ = b4;
}

// config.c:136 -- frees key_map but does not clear it (preserved)
#[export_name = "_Z14config_cleanupv"]
pub unsafe extern "C" fn config_cleanup() {
    if !key_map.is_null() {
        jfree(key_map as *mut c_void);
    }
}

// config.c:144 -- -1 means not a valid key code
#[export_name = "_Z11get_keycodePc"]
pub unsafe extern "C" fn get_keycode(s: *mut u8) -> i32 {
    if *s == 0 {
        return -1;
    } else if *s.add(1) == 0 {
        return *s as i8 as i32;
    } else {
        let mut buf = [0u8; 20];
        let mut j: i32 = 256;
        while j < JK_MAX_KEY {
            key_name(j, buf.as_mut_ptr());
            let mut c = buf.as_mut_ptr();
            while *c != 0 {
                if *c == b' ' {
                    *c = b'_';
                } else {
                    *c = tolower(*c as i8 as i32) as u8;
                }
                c = c.add(1);
            }
            if strcmp(s, buf.as_ptr()) == 0 {
                return j;
            }
            j = j.wrapping_add(1);
        }
    }
    -1
}

/// game::key_down(key) = keymap[key/8] & (1 << (key%8)); the masked bit, not 0/1 (was shim/common/tramp_config.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_config_key_down(g: *mut c_void, key: i32) -> i32 {
    let km = (*(g as *mut crate::types::game::game)).keymap;
    (km[(key / 8) as usize] as i32) & (1 << (key % 8))
}
