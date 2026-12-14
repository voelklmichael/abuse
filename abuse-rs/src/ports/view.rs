//! abuse/src/view.c -- literal port of class `view` (player viewport/input state) and the packet
//! command processor. The ctor/dtor of `view` stay in C++ (shim/view.cc forwards to
//! `abuse_view_ctor` / `abuse_view_dtor`); the field mirror is types/view.rs.
//! game_object, level, game, status_bar, demo_manager and the net packet are reached through
//! shim/common/tramp_view.cc (inline methods and new/delete of C++ classes); out-of-line C++
//! functions are called directly by their mangled names (nm of the baseline view.o).
//!
//! Notes:
//! - No floating point in this file (checked: no x87 instruction in the baseline view.o).
//! - Argument order: every call here has at most one argument with a side effect (checked in the
//!   disassembly of view.o: get_input, add_chat_key, process_packet_commands, reset_player), so
//!   right-to-left evaluation does not matter anywhere.
//! - Preserved C++ bugs: `set_local_players` dereferences `last` (NULL) in the "too many local players"
//!   branch; `process_packet_commands` has a `defualt :` label (typo) so the "Unknown net command"
//!   dprintf is dead code, and the missing-client dprintf passes no argument for its `%d`.
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null_mut};
use crate::types::view::{suggest_struct, view, view_area_controller, view_object_node};

type P = *mut c_void;

const SHIFT_DOWN_DEFAULT: i32 = 15;
const SHIFT_RIGHT_DEFAULT: i32 = 0;

// netface.hpp
const SCMD_DELETE_CLIENT: u8 = 0;
const SCMD_VIEW_RESIZE: u8 = 1;
const SCMD_SET_INPUT: u8 = 2;
const SCMD_WEAPON_CHANGE: u8 = 3;
const SCMD_END_OF_PACKET: u8 = 4;
const SCMD_RELOAD: u8 = 5;
const SCMD_KEYPRESS: u8 = 6;
const SCMD_KEYRELEASE: u8 = 7;
const SCMD_EXT_KEYPRESS: u8 = 8;
const SCMD_EXT_KEYRELEASE: u8 = 9;
const SCMD_CHAT_KEYPRESS: u8 = 10;
const SCMD_SYNC: u8 = 11;

// keys.hpp / event.hpp / id.hpp / lisp.hpp / demo.hpp / chars.hpp
const JK_BACKSPACE: i32 = 8;
const JK_ENTER: i32 = 13;
const JK_CTRL_L: i32 = 260;
const JK_CTRL_R: i32 = 261;
const JK_HOME: i32 = 268;
const JK_INSERT: i32 = 281;
const JK_PAGEUP: i32 = 282;
const EV_KEY: i32 = 4;
const EDIT_MODE: i32 = 1;
const TMP_SPACE: i32 = 1;
const DEMO_NORMAL: i32 = 0;
const DEMO_PLAYING: i32 = 2;

// class event: shared mirror (types/event.rs)
use crate::types::event::event;

extern "C" {
    #[link_name = "_ZN11game_object9set_stateE15character_statei"]
    fn view_go_set_state(o: *mut c_void, s: i32, frame_direction: i32);
    static mut base: P;
    static mut chat: P;
    static mut current_level: P;
    static mut current_object: P;
    static mut current_start_type: u16;
    static mut demo_man: u8;
    static mut dev: i32;
    static mut figures: P;
    static mut last_demo_mbut: i32;
    static mut last_demo_mx: i32;
    static mut last_demo_my: i32;
    static mut l_chat_input: P;
    static mut l_get_local_input: P;
    static mut l_switch_to_powerful: P;
    static l_undefined: P;
    static mut rand_on: u16;
    static mut sbar: u8;
    static mut screen: P;
    static mut small_render: P;
    static mut the_game: P;
    static mut total_weapons: i32;
    static mut view_shift_disabled: i8;
    static mut xres: u32;
    static mut yres: u32;

    #[link_name = "_Z10net_reloadv"]
    fn net_reload();
    #[link_name = "_Z12get_movementiRiS_S_S_S_S_"]
    fn get_movement(n: i32, x: *mut i32, y: *mut i32, b1: *mut i32, b2: *mut i32, b3: *mut i32, b4: *mut i32);
    #[link_name = "_Z12restore_heapPvi"]
    fn restore_heap(m: P, space: i32);
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: P) -> P;
    #[link_name = "_Z13client_numberv"]
    fn client_number() -> i32;
    #[link_name = "_Z13eval_functionP11lisp_symbolPv"]
    fn eval_function(sym: P, arg: P) -> P;
    #[link_name = "_Z13eval_user_funP11lisp_symbolPv"]
    fn eval_user_fun(sym: P, arg: P) -> P;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(x: P) -> i32;
    #[link_name = "_Z13playing_statei"]
    fn playing_state(state: i32) -> i32;
    #[link_name = "_Z14push_onto_listPvRS_"]
    fn push_onto_list(x: P, list: *mut P);
    #[link_name = "_Z15new_lisp_stringPc"]
    fn new_lisp_string(s: *mut i8) -> P;
    #[link_name = "_Z15symbol_functionPv"]
    fn symbol_function(sym: P) -> P;
    #[link_name = "_Z24object_to_number_in_listP11game_objectP11object_node"]
    fn object_to_number_in_list(o: P, first: *mut view_object_node) -> i32;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: P);
    #[link_name = "_Z6createillii"]
    fn create(ty: i32, x: i32, y: i32, skip_constructor: i32, aitype: i32) -> P;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const u8, ...);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *const u8) -> P;
    #[link_name = "_Z9mark_heapi"]
    fn mark_heap(space: i32) -> P;
    #[link_name = "_ZN10status_bar11draw_healthEP5imagei"]
    fn sbar_draw_health(this: P, screen: P, amount: i32);
    #[link_name = "_ZN10status_bar6redrawEP5image"]
    fn sbar_redraw(this: P, screen: P);
    #[link_name = "_ZN10status_bar9draw_ammoEP5imageiii"]
    fn sbar_draw_ammo(this: P, screen: P, weapon_num: i32, amount: i32, light: i32);
    #[link_name = "_ZN11game_object8defaultsEv"]
    fn obj_defaults(this: P);
    #[link_name = "_ZN12chat_console7put_allEPc"]
    fn chat_put_all(this: P, s: *mut i8);
    #[link_name = "_ZN12chat_console9draw_userEPc"]
    fn chat_draw_user(this: P, s: *mut i8);
    #[link_name = "_ZN4game13mouse_to_gameEllRlS0_P4view"]
    fn mouse_to_game(this: P, x: i32, y: i32, gx: *mut i32, gy: *mut i32, v: *mut view);
    #[link_name = "_ZN5image6resizeEss"]
    fn image_resize(this: P, w: i16, h: i16);
    #[link_name = "_ZN5level13delete_objectEP11game_object"]
    fn level_delete_object(this: P, o: P);
    #[link_name = "_ZN5level16get_random_startEiP4view"]
    fn level_get_random_start(this: P, minx: i32, v: P) -> P;


    fn memset(d: P, c: i32, n: usize) -> P;
    fn memcpy(d: P, s: *const c_void, n: usize) -> P;
    fn puts(s: *const u8) -> i32;
    fn strcpy(d: *mut i8, s: *const u8) -> *mut i8;
    fn strlen(s: *const i8) -> usize;
    fn strncpy(d: *mut i8, s: *const i8, n: usize) -> *mut i8;
}

// ---- globals (view.c:21-23, 168) ----
#[no_mangle]
pub static mut player_list: *mut view = null_mut();
#[no_mangle]
pub static mut morph_sel_frame_color: i32 = 0;
#[no_mangle]
pub static mut cur_user_name: [i8; 20] = [0; 20];

#[inline(always)]
unsafe fn car(x: P) -> P {
    (*(x as *mut crate::types::cons_cell::cons_cell)).car
}
#[inline(always)]
unsafe fn cdr(x: P) -> P {
    (*(x as *mut crate::types::cons_cell::cons_cell)).cdr
}

// view.hpp inline: set_key_down
#[inline(always)]
unsafe fn set_key_down(v: *mut view, key: i32, x: i32) {
    let p = (*v).keymap.as_mut_ptr().offset((key / 8) as isize);
    if x != 0 {
        *p |= (1u32 << (key % 8)) as u8;
    } else {
        *p &= !((1u32 << (key % 8)) as u8);
    }
}

#[inline(always)]
unsafe fn sbar_p() -> P {
    addr_of_mut!(sbar) as P
}

// view.c:25 view::~view()  (the C++ dtor forwards here)
#[no_mangle]
pub unsafe extern "C" fn abuse_view_dtor(this: *mut view) {
    if view_local_player(this) != 0 {
        abuse_view_sbar_associate(null_mut());
    }
    if total_weapons != 0 {
        jfree((*this).weapons as P);
        jfree((*this).last_weapons as P);
    }
}

// view.c:40
#[export_name = "_ZN4view8add_ammoEii"]
pub unsafe extern "C" fn view_add_ammo(this: *mut view, weapon_type: i32, total: i32) {
    if weapon_type >= total_weapons || weapon_type < 0 {
        puts(b"weapon out of range\0".as_ptr());
        return;
    }
    let w = (*this).weapons.offset(weapon_type as isize);
    if *w == -1 {
        return;
    }
    *w = (*w).wrapping_add(total);
    if *w < 0 {
        *w = 0;
    }
    if *w > 999 {
        *w = 999;
    }
    if view_weapon_total(this, (*this).current_weapon) == 0 && (*this).current_weapon != 0 {
        (*this).suggest.send_weapon_change = 1;
        let sv = symbol_value(l_switch_to_powerful);
        if sv != l_undefined && !sv.is_null() {
            let mut x = total_weapons - 1;
            while x > 0 && (x == 3 || *(*this).weapons.offset(x as isize) <= 0) {
                x -= 1;
            }
            (*this).suggest.new_weapon = x;
        } else {
            (*this).suggest.new_weapon = 0;
        }
    }
}

// view.c:71
#[export_name = "_ZN4view11give_weaponEi"]
pub unsafe extern "C" fn view_give_weapon(this: *mut view, ty: i32) {
    if ty >= total_weapons || ty < 0 {
        puts(b"weapon out of range\0".as_ptr());
        return;
    }
    let w = (*this).weapons.offset(ty as isize);
    if *w == -1 {
        *w = 0;
        abuse_view_sbar_need_refresh();
    }
}

// view.c:85
#[export_name = "_ZN4view12weapon_totalEi"]
pub unsafe extern "C" fn view_weapon_total(this: *mut view, ty: i32) -> i32 {
    if ty >= total_weapons || ty < 0 {
        puts(b"weapon out of range\0".as_ptr());
        return 0;
    }
    if (*this).god != 0 {
        100
    } else if *(*this).weapons.offset(ty as isize) == -1 {
        0
    } else {
        *(*this).weapons.offset(ty as isize)
    }
}

// view.c:98
#[export_name = "_ZN4view4xoffEv"]
pub unsafe extern "C" fn view_xoff(this: *mut view) -> i32 {
    let v = &mut *this;
    if !v.focus.is_null() {
        let x = v.last_x.wrapping_sub(v.cx2.wrapping_sub(v.cx1).wrapping_add(1) / 2).wrapping_add(v.shift_right).wrapping_add(v.pan_x);
        if x < 0 { 0 } else { x }
    } else {
        v.pan_x
    }
}

// view.c:108
#[export_name = "_ZN4view17interpolated_xoffEv"]
pub unsafe extern "C" fn view_interpolated_xoff(this: *mut view) -> i32 {
    let v = &mut *this;
    if !v.focus.is_null() {
        let x = (v.last_last_x.wrapping_add(v.last_x) / 2)
            .wrapping_sub(v.cx2.wrapping_sub(v.cx1).wrapping_add(1) / 2)
            .wrapping_add(v.shift_right)
            .wrapping_add(v.pan_x);
        if x < 0 { 0 } else { x }
    } else {
        v.pan_x
    }
}

// view.c:119
#[export_name = "_ZN4view4yoffEv"]
pub unsafe extern "C" fn view_yoff(this: *mut view) -> i32 {
    let v = &mut *this;
    if !v.focus.is_null() {
        let y = v.last_y.wrapping_sub(v.cy2.wrapping_sub(v.cy1).wrapping_add(1) / 2).wrapping_sub(v.shift_down).wrapping_add(v.pan_y);
        if y < 0 { 0 } else { y }
    } else {
        v.pan_y
    }
}

// view.c:130
#[export_name = "_ZN4view17interpolated_yoffEv"]
pub unsafe extern "C" fn view_interpolated_yoff(this: *mut view) -> i32 {
    let v = &mut *this;
    if !v.focus.is_null() {
        let y = (v.last_y.wrapping_add(v.last_last_y) / 2)
            .wrapping_sub(v.cy2.wrapping_sub(v.cy1).wrapping_add(1) / 2)
            .wrapping_sub(v.shift_down)
            .wrapping_add(v.pan_y);
        if y < 0 { 0 } else { y }
    } else {
        v.pan_y
    }
}

// view.c:141
#[export_name = "_ZN4view13update_scrollEv"]
pub unsafe extern "C" fn view_update_scroll(this: *mut view) {
    let v = &mut *this;
    if !v.focus.is_null() {
        v.last_last_x = v.last_x;
        v.last_last_y = v.last_y;
        let fx = abuse_view_obj_x(v.focus);
        if fx > v.last_x {
            if fx.wrapping_sub(v.last_x) >= v.no_xright {
                v.last_x = fx.wrapping_sub(v.no_xright);
            }
        } else if fx < v.last_x {
            if v.last_x.wrapping_sub(fx) >= v.no_xleft {
                v.last_x = fx.wrapping_add(v.no_xleft);
            }
        }
        let fy = abuse_view_obj_y(v.focus);
        if fy > v.last_y {
            if fy.wrapping_sub(v.last_y) >= v.no_ybottom {
                v.last_y = fy.wrapping_sub(v.no_ybottom);
            }
        } else if fy < v.last_y {
            if v.last_y.wrapping_sub(fy) >= v.no_ytop {
                v.last_y = fy.wrapping_add(v.no_ytop);
            }
        }
    }
}

// view.c:181 (HEADLESS branch)
#[export_name = "_Z9get_loginv"]
pub unsafe extern "C" fn get_login() -> *const u8 {
    b"headless\0".as_ptr()
}

// view.c:192
#[export_name = "_Z9set_loginPc"]
pub unsafe extern "C" fn set_login(name: *mut i8) {
    strncpy(addr_of_mut!(cur_user_name) as *mut i8, name, 20);
}

// view.c:195 view::view()  (the C++ ctor forwards here)
#[no_mangle]
pub unsafe extern "C" fn abuse_view_ctor(this: *mut view, focus: P, next: *mut view, number: i32) {
    let v = &mut *this;
    v.chat_buf[0] = 0;

    v.draw_solid = -1;
    v.no_xleft = 0;
    v.no_xright = 0;
    v.no_ytop = 0;
    v.no_ybottom = 0;
    if !focus.is_null() {
        v.last_x = abuse_view_obj_x(focus);
        v.last_y = abuse_view_obj_y(focus);
    } else {
        v.last_y = 0;
        v.last_x = 0;
    }

    v.last_last_x = v.last_x;
    v.last_last_y = v.last_y;
    v.last_ammo = -1;
    v.last_hp = -1;
    v.last_type = -1;
    v.secrets = 0;
    v.tsecrets = 0;
    v.kills = 0;
    v.tkills = 0;

    memset(v.keymap.as_mut_ptr() as P, 0, 64); // reset_keymap()

    v.ambient = 32;
    v.current_weapon = 0;

    strcpy(v.name.as_mut_ptr(), get_login());
    v.suggest.send_view = 0;
    v.suggest.send_weapon_change = 0;

    v.god = 0;

    v.player_number = number;
    v.cx1 = 0;
    v.cy1 = 0;
    v.cx2 = 100;
    v.cy2 = 100;
    v.focus = focus;
    v.next = next;
    v.shift_down = SHIFT_DOWN_DEFAULT;
    v.shift_right = SHIFT_RIGHT_DEFAULT;
    v.x_suggestion = 0;
    v.y_suggestion = 0;
    v.b1_suggestion = 0;
    v.b2_suggestion = 0;
    v.b3_suggestion = 0;
    v.b4_suggestion = 0;
    v.pointer_x = 0;
    v.pointer_y = 0;

    v.pan_x = 0;
    v.pan_y = 0;
    v.last_type = 0;
    v.freeze_time = 0;

    if total_weapons != 0 {
        v.weapons = jmalloc(total_weapons.wrapping_mul(4), b"weapon array\0".as_ptr()) as *mut i32;
        v.last_weapons = jmalloc(total_weapons.wrapping_mul(4), b"last weapon array\0".as_ptr()) as *mut i32;
        memset(v.weapons as P, 0xff, (total_weapons as u32).wrapping_mul(4) as usize);
        memset(v.last_weapons as P, 0xff, (total_weapons as u32).wrapping_mul(4) as usize);
    }

    if total_weapons != 0 {
        *v.weapons = 0;
    }
    if view_local_player(this) != 0 {
        abuse_view_sbar_associate(this);
    }
    abuse_view_sbar_need_refresh();
}

// view.c:270
#[export_name = "_ZN4view8x_centerEv"]
pub unsafe extern "C" fn view_x_center(this: *mut view) -> i32 {
    let v = &mut *this;
    if v.focus.is_null() {
        v.cx1.wrapping_add(v.cx2) / 2
    } else {
        abuse_view_obj_x(v.focus)
    }
}

// view.c:278
#[export_name = "_ZN4view8y_centerEv"]
pub unsafe extern "C" fn view_y_center(this: *mut view) -> i32 {
    let v = &mut *this;
    if v.focus.is_null() {
        v.cy1.wrapping_add(v.cy2) / 2
    } else {
        abuse_view_obj_y(v.focus)
    }
}

// view.c:286
#[export_name = "_ZN4view21draw_character_damageEv"]
pub unsafe extern "C" fn view_draw_character_damage(this: *mut view) {
    if !(*this).focus.is_null() && view_drawable(this) != 0 {
        if (*this).last_hp != abuse_view_obj_hp((*this).focus) as i32 {
            view_draw_hp(this);
        }
        let mut i = 0;
        while i < total_weapons {
            let w = *(*this).weapons.offset(i as isize);
            if w != *(*this).last_weapons.offset(i as isize) {
                *(*this).last_weapons.offset(i as isize) = w;
                sbar_draw_ammo(sbar_p(), screen, i, w, ((*this).current_weapon == i) as i32);
            }
            i += 1;
        }
    }
}

// view.c:303
#[export_name = "_Z9make_syncv"]
pub unsafe extern "C" fn make_sync() -> u16 {
    let mut x: u16 = 0;
    if current_level.is_null() {
        return 0;
    }
    let mut f = player_list;
    while !f.is_null() {
        if !(*f).focus.is_null() {
            x ^= (abuse_view_obj_x((*f).focus) & 0xffff) as u16;
            x ^= (abuse_view_obj_y((*f).focus) & 0xffff) as u16;
        }
        f = (*f).next;
    }
    x ^= rand_on;
    x
}

// view.c:326
#[export_name = "_ZN4view9get_inputEv"]
pub unsafe extern "C" fn view_get_input(this: *mut view) {
    let mut sug_x: i32 = 0;
    let mut sug_y: i32 = 0;
    let mut sug_b1: i32 = 0;
    let mut sug_b2: i32 = 0;
    let mut sug_b3: i32 = 0;
    let mut sug_b4: i32 = 0;
    let mut sug_px: i32 = 0;
    let mut sug_py: i32 = 0;

    if symbol_function(l_get_local_input) != l_undefined {
        let mut ret = eval_function(l_get_local_input, null_mut());
        sug_x = lnumber_value(car(ret));
        ret = cdr(ret);
        sug_y = lnumber_value(car(ret));
        ret = cdr(ret);
        if !car(ret).is_null() { sug_b1 = 1; } else { sug_b1 = 0; }
        ret = cdr(ret);
        if !car(ret).is_null() { sug_b2 = 1; } else { sug_b2 = 0; }
        ret = cdr(ret);
        let x = lnumber_value(car(ret));
        ret = cdr(ret);
        if x < 0 { sug_b3 = 1; } else { sug_b3 = 0; }
        if x > 0 { sug_b4 = 1; } else { sug_b4 = 0; }

        let bx = lnumber_value(car(ret));
        ret = cdr(ret);
        let by = lnumber_value(car(ret));
        let _ = cdr(ret);
        mouse_to_game(the_game, bx, by, &mut sug_px, &mut sug_py, this);
    } else {
        get_movement(0, &mut sug_x, &mut sug_y, &mut sug_b1, &mut sug_b2, &mut sug_b3, &mut sug_b4);
        if !(*this).focus.is_null() {
            mouse_to_game(the_game, last_demo_mx, last_demo_my, &mut sug_px, &mut sug_py, this);
            if last_demo_mbut & 1 != 0 { sug_b2 = 1; }
            if last_demo_mbut & 2 != 0 { sug_b1 = 1; }
        } else {
            sug_py = 0;
            sug_px = 0;
        }
    }

    let v = &mut *this;
    if v.suggest.send_view != 0 {
        abuse_view_packet_write_byte(SCMD_VIEW_RESIZE);
        abuse_view_packet_write_byte(v.player_number as u8);
        abuse_view_packet_write_long(v.suggest.cx1 as u32);
        abuse_view_packet_write_long(v.suggest.cy1 as u32);
        abuse_view_packet_write_long(v.suggest.cx2 as u32);
        abuse_view_packet_write_long(v.suggest.cy2 as u32);

        abuse_view_packet_write_long(v.suggest.pan_x as u32);
        abuse_view_packet_write_long(v.suggest.pan_y as u32);
        abuse_view_packet_write_long(v.suggest.shift_down as u32);
        abuse_view_packet_write_long(v.suggest.shift_right as u32);
    }

    if v.suggest.send_weapon_change != 0 {
        abuse_view_packet_write_byte(SCMD_WEAPON_CHANGE);
        abuse_view_packet_write_byte(v.player_number as u8);
        abuse_view_packet_write_long(v.suggest.new_weapon as u32);
    }

    abuse_view_packet_write_byte(SCMD_SET_INPUT);
    abuse_view_packet_write_byte(v.player_number as u8);

    let mut mflags: u8 = 0;
    if sug_x > 0 {
        mflags |= 1;
    } else if sug_x < 0 {
        mflags |= 2;
    }

    if sug_y > 0 {
        mflags |= 4;
    } else if sug_y < 0 {
        mflags |= 8;
    }

    if sug_b1 != 0 { mflags |= 16; }
    if sug_b2 != 0 { mflags |= 32; }
    if sug_b3 != 0 { mflags |= 64; }
    if sug_b4 != 0 { mflags |= 128; }

    abuse_view_packet_write_byte(mflags);

    abuse_view_packet_write_short(sug_px as i16 as u16);
    abuse_view_packet_write_short(sug_py as i16 as u16);
}

// view.c:408  (view::add_chat_key is exported: it is public in view.hpp)
#[export_name = "_ZN4view12add_chat_keyEi"]
pub unsafe extern "C" fn view_add_chat_key(this: *mut view, key: i32) {
    let v = &mut *this;
    let cb = v.chat_buf.as_mut_ptr();
    let len = strlen(cb) as i32;
    if key == JK_BACKSPACE {
        if len != 0 {
            *cb.offset((len - 1) as isize) = 0;
            if view_local_player(this) != 0 && !chat.is_null() {
                chat_draw_user(chat, cb);
            }
        }
    } else if key != JK_ENTER {
        *cb.offset(len as isize) = key as i8;
        *cb.offset((len + 1) as isize) = 0;
        if view_local_player(this) != 0 && !chat.is_null() {
            chat_draw_user(chat, cb);
        }
    }

    if len > 38 || key == JK_ENTER {
        if symbol_function(l_chat_input) != l_undefined {
            let o = current_object;
            current_object = v.focus;

            let m = mark_heap(TMP_SPACE);
            let mut list: P = null_mut();
            push_onto_list(new_lisp_string(cb), &mut list);
            eval_function(l_chat_input, list);
            restore_heap(m, TMP_SPACE);

            current_object = o;
        } else if !chat.is_null() {
            chat_put_all(chat, cb);
        }
        *cb = 0;
        if view_local_player(this) != 0 && !chat.is_null() {
            chat_draw_user(chat, cb);
        }
    }
}

// view.c:453
#[export_name = "_ZN4view13process_inputEcRPh"]
pub unsafe extern "C" fn view_process_input(this: *mut view, cmd: i8, pk: *mut *mut u8) -> i32 {
    let v = &mut *this;
    match cmd as u8 {
        SCMD_CHAT_KEYPRESS => {
            let k = **pk;
            *pk = (*pk).add(1);
            view_add_chat_key(this, k as i32);
        }
        SCMD_VIEW_RESIZE => {
            let mut x = [0i32; 8];
            memcpy(x.as_mut_ptr() as P, *pk as *const c_void, 8 * 4);
            *pk = (*pk).add(8 * 4);
            v.cx1 = x[0];
            v.cy1 = x[1];
            v.cx2 = x[2];
            v.cy2 = x[3];

            v.pan_x = x[4];
            v.pan_y = x[5];
            v.shift_down = x[6];
            v.shift_right = x[7];
            if !small_render.is_null() {
                image_resize(
                    small_render,
                    v.cx2.wrapping_sub(v.cx1).wrapping_add(1) as i16,
                    v.cy2.wrapping_sub(v.cy1).wrapping_add(1) as i16,
                );
            }

            v.suggest.send_view = 0;
            if view_local_player(this) != 0 {
                abuse_view_game_draw_default();
            }
            return 1;
        }
        SCMD_WEAPON_CHANGE => {
            let mut x: i32 = 0;
            memcpy(&mut x as *mut i32 as P, *pk as *const c_void, 4);
            *pk = (*pk).add(4);
            v.current_weapon = x;

            if view_local_player(this) != 0 {
                abuse_view_sbar_need_refresh();
            }
            v.suggest.send_weapon_change = 0;
            return 1;
        }
        SCMD_SET_INPUT => {
            let x = **pk;
            *pk = (*pk).add(1);

            if x & 1 != 0 {
                v.x_suggestion = 1;
            } else if x & 2 != 0 {
                v.x_suggestion = -1;
            } else {
                v.x_suggestion = 0;
            }

            if x & 4 != 0 {
                v.y_suggestion = 1;
            } else if x & 8 != 0 {
                v.y_suggestion = -1;
            } else {
                v.y_suggestion = 0;
            }

            v.b1_suggestion = (x & 16 != 0) as i32;
            v.b2_suggestion = (x & 32 != 0) as i32;
            v.b3_suggestion = (x & 64 != 0) as i32;
            v.b4_suggestion = (x & 128 != 0) as i32;

            let mut p = [0u16; 2];
            memcpy(p.as_mut_ptr() as P, *pk as *const c_void, 2 * 2);
            *pk = (*pk).add(2 * 2);

            v.pointer_x = p[0] as i16 as i32;
            v.pointer_y = p[1] as i16 as i32;

            return 1;
        }
        SCMD_KEYPRESS => {
            let k = **pk;
            *pk = (*pk).add(1);
            set_key_down(this, k as i32, 1);
        }
        SCMD_EXT_KEYPRESS => {
            let k = **pk;
            *pk = (*pk).add(1);
            set_key_down(this, k as i32 + 256, 1);
        }
        SCMD_KEYRELEASE => {
            let k = **pk;
            *pk = (*pk).add(1);
            set_key_down(this, k as i32, 0);
        }
        SCMD_EXT_KEYRELEASE => {
            let k = **pk;
            *pk = (*pk).add(1);
            set_key_down(this, k as i32 + 256, 0);
        }
        _ => {}
    }
    1
}

// view.c:529
#[export_name = "_ZN4view12local_playerEv"]
pub unsafe extern "C" fn view_local_player(this: *mut view) -> i32 {
    ((*this).player_number == client_number()) as i32
}

// view.c:534
#[export_name = "_ZN4view11next_weaponEv"]
pub unsafe extern "C" fn view_next_weapon(this: *mut view) {
    let mut c = (*this).current_weapon;

    while c < total_weapons - 1 {
        c += 1;
        if view_weapon_total(this, c) > 0 {
            (*this).suggest.send_weapon_change = 1;
            (*this).suggest.new_weapon = c;
            return;
        }
    }

    c = 0;
    while c != (*this).current_weapon {
        if view_weapon_total(this, c) > 0 {
            (*this).suggest.send_weapon_change = 1;
            (*this).suggest.new_weapon = c;
            return;
        }
        c += 1;
    }
}

// view.c:562
#[export_name = "_ZN4view11last_weaponEv"]
pub unsafe extern "C" fn view_last_weapon(this: *mut view) {
    let mut c = (*this).current_weapon;

    while c >= 1 {
        c -= 1;
        if view_weapon_total(this, c) > 0 || c == 0 {
            (*this).suggest.send_weapon_change = 1;
            (*this).suggest.new_weapon = c;
            return;
        }
    }

    c = total_weapons - 1;
    while c != (*this).current_weapon {
        if view_weapon_total(this, c) > 0 || c == 0 {
            (*this).suggest.send_weapon_change = 1;
            (*this).suggest.new_weapon = c;
            return;
        }
        c -= 1;
    }
}

// view.c:592
#[export_name = "_ZN4view12handle_eventER5event"]
pub unsafe extern "C" fn view_handle_event(this: *mut view, ev: *mut event) -> i32 {
    if (*ev).ty == EV_KEY {
        let key = (*ev).key;
        match key {
            0x31..=0x37 => {
                // '1'..'7'
                if (dev & EDIT_MODE) == 0 && view_weapon_total(this, key - 0x31) > 0 {
                    (*this).suggest.send_weapon_change = 1;
                    (*this).suggest.new_weapon = key - 0x31;
                }
            }
            JK_HOME | JK_CTRL_L | JK_CTRL_R => {
                if total_weapons != 0 {
                    view_last_weapon(this);
                }
                return 1;
            }
            JK_PAGEUP | JK_INSERT => {
                if total_weapons != 0 {
                    view_next_weapon(this);
                }
                return 1;
            }
            _ => {}
        }
    }
    0
}

// view.c:625
#[export_name = "_ZN4view7draw_hpEv"]
pub unsafe extern "C" fn view_draw_hp(this: *mut view) {
    if !(*this).focus.is_null() {
        let h = abuse_view_obj_hp((*this).focus) as i32;
        (*this).last_hp = h;
        sbar_draw_health(sbar_p(), screen, abuse_view_obj_hp((*this).focus) as i32);
    } else {
        sbar_draw_health(sbar_p(), screen, 0);
    }
}

// view.c:636
#[export_name = "_ZN4view8drawableEv"]
pub unsafe extern "C" fn view_drawable(this: *mut view) -> i32 {
    view_local_player(this)
}

// view.c:642
#[export_name = "_Z23recalc_local_view_spacev"]
pub unsafe extern "C" fn recalc_local_view_space() {
    if !screen.is_null() {
        let t = total_local_players();
        if t == 0 {
            return;
        }

        let xres_i = (if !small_render.is_null() { xres / 2 } else { xres }) as i32;
        let yres_i = (if !small_render.is_null() { yres / 2 } else { yres }) as i32;

        let h = yres_i / t;
        let mut w = h.wrapping_mul(320) / 200;
        let mut y = 5;
        if w < 300 {
            w = 300;
        }

        let mut f = player_list;
        while !f.is_null() {
            if view_local_player(f) != 0 {
                let s: &mut suggest_struct = &mut (*f).suggest;
                s.cx1 = xres_i / 2 - w / 2;
                s.cx2 = xres_i / 2 + w / 2;
                if s.cx1 < 2 {
                    s.cx1 = 2;
                }
                if s.cx2 > xres_i - 2 {
                    s.cx2 = xres_i - 2;
                }

                s.cy1 = y;
                s.cy2 = h - (if total_weapons != 0 { 33 } else { 0 });

                s.shift_down = (*f).shift_down;
                s.shift_right = (*f).shift_right;
                s.pan_x = (*f).pan_x;
                s.pan_y = (*f).pan_y;
                s.send_view = 1;

                if (*player_list).next.is_null() {
                    (*f).cx1 = s.cx1;
                    (*f).cy1 = s.cy1;
                    (*f).cx2 = s.cx2;
                    (*f).cy2 = s.cy2;
                    s.send_view = 0;
                }
                y += h;
            }
            f = (*f).next;
        }
    }
}

// view.c:691
#[export_name = "_Z17set_local_playersi"]
pub unsafe extern "C" fn set_local_players(mut total: i32) {
    let mut rdw = 0;
    if total < 1 {
        return;
    }

    let mut last: *mut view = null_mut();
    let mut f = player_list;
    while !f.is_null() {
        if total != 0 && view_local_player(f) != 0 {
            total -= 1;
        } else if total == 0 && view_local_player(f) != 0 {
            // too many local players, delete this one
            // (C++ bug preserved: `last` is NULL on the first pass, so this dereferences NULL)
            let mut n = core::ptr::read_volatile(addr_of!((*last).next));
            while !n.is_null() && view_local_player(n) == 0 {
                n = (*n).next;
            }

            if !last.is_null() {
                (*last).next = n;
            } else if !n.is_null() {
                player_list = n;
            }
            last = f;
            rdw = 1;
        }
        f = (*f).next;
    }

    while total != 0 {
        // see if we need to add new players
        let o = create(current_start_type as i32, 50, 50, 0, 0);
        let v: *mut view;
        if player_list.is_null() {
            player_list = abuse_view_new(o, null_mut(), 0);
            v = player_list;
        } else {
            let mut f = player_list;
            while !f.is_null() && !(*f).next.is_null() {
                f = (*f).next;
            }
            (*f).next = abuse_view_new(o, null_mut(), (*f).player_number + 1);
            v = (*f).next;
        }
        (*v).cx1 = 320 / 2 - 155;
        (*v).cy1 = 200 / 2 - 95;
        (*v).cx2 = 320 / 2 + 155;
        (*v).cy2 = 200 / 2 + (if total_weapons != 0 { 60 } else { 95 });
        abuse_view_obj_set_controller((*v).focus, v);
        total -= 1;
        rdw = 1;
    }
    if rdw != 0 {
        recalc_local_view_space();
    }
}

// view.c:744
#[export_name = "_Z19total_local_playersv"]
pub unsafe extern "C" fn total_local_players() -> i32 {
    let mut t = 0;
    let mut f = player_list;
    while !f.is_null() {
        if view_local_player(f) != 0 {
            t += 1;
        }
        f = (*f).next;
    }
    t
}

// view.c:753
#[export_name = "_ZN4view11resize_viewEllll"]
pub unsafe extern "C" fn view_resize_view(this: *mut view, cx1: i32, cy1: i32, cx2: i32, cy2: i32) {
    let v = &mut *this;
    if v.cx1 != cx1 || v.cx2 != cx2 || v.cy1 != cy1 || v.cy2 != cy2 {
        v.cx1 = cx1;
        v.cy1 = cy1;
        v.cx2 = cx2;
        v.cy2 = cy2;
        if playing_state(abuse_view_game_state()) != 0 && view_local_player(this) != 0 {
            abuse_view_game_draw(0);
        }
    }
}

// view.c:765
#[export_name = "_ZN4view9set_inputEiiiiiiii"]
pub unsafe extern "C" fn view_set_input(this: *mut view, cx: i32, cy: i32, b1: i32, b2: i32, b3: i32, b4: i32, px: i32, py: i32) {
    let v = &mut *this;
    v.x_suggestion = cx;
    v.y_suggestion = cy;
    v.b1_suggestion = b1;
    v.b2_suggestion = b2;
    v.b3_suggestion = b3;
    v.b4_suggestion = b4;
    v.pointer_x = px;
    v.pointer_y = py;
}

// view.c:779
#[export_name = "_ZN4view12reset_playerEv"]
pub unsafe extern "C" fn view_reset_player(this: *mut view) {
    let v = &mut *this;
    if !v.focus.is_null() {
        let start: P = if !current_level.is_null() {
            level_get_random_start(current_level, 320, abuse_view_obj_controller(v.focus))
        } else {
            null_mut()
        };
        obj_defaults(v.focus);
        if !start.is_null() {
            abuse_view_obj_set_x(v.focus, abuse_view_obj_x(start));
            abuse_view_obj_set_y(v.focus, abuse_view_obj_y(start));
            dprintf(b"reset position to %d %d\n\0".as_ptr(), abuse_view_obj_x(start), abuse_view_obj_y(start));
        }
        abuse_view_obj_set_state_stopped(v.focus);
        memset(v.weapons as P, 0xff, (total_weapons as u32).wrapping_mul(4) as usize);
        memset(v.last_weapons as P, 0xff, (total_weapons as u32).wrapping_mul(4) as usize);

        v.shift_down = SHIFT_DOWN_DEFAULT;
        v.shift_right = SHIFT_RIGHT_DEFAULT;

        if total_weapons != 0 {
            *v.weapons = 0; // give him the first weapon
        }
        v.current_weapon = 0;

        memset(abuse_view_obj_lvars(v.focus) as P, 0, (abuse_view_obj_tv(v.focus) as u32).wrapping_mul(4) as usize);
        abuse_view_obj_set_aistate(v.focus, 0);
        if !abuse_view_obj_ctor_fun(v.focus).is_null() {
            let o = current_object;
            current_object = v.focus;
            eval_user_fun(abuse_view_obj_ctor_fun(v.focus), null_mut());
            current_object = o;
        }
        sbar_redraw(sbar_p(), screen);

        let mut i = 0;
        while i < abuse_view_obj_total_objects(v.focus) {
            // reset the vars for the attached objects
            let o = abuse_view_obj_get_object(v.focus, i);
            memset(abuse_view_obj_lvars(o) as P, 0, (abuse_view_obj_tv(o) as u32).wrapping_mul(4) as usize);
            i += 1;
        }
    }
}

// view.c:828
#[export_name = "_Z18make_player_onodesi"]
pub unsafe extern "C" fn make_player_onodes(player_num: i32) -> *mut view_object_node {
    let mut first: *mut view_object_node = null_mut();
    let mut last: *mut view_object_node = null_mut();
    let mut o = player_list;
    while !o.is_null() {
        if !(*o).focus.is_null() && (player_num == -1 || (*o).player_number == player_num) {
            if object_to_number_in_list((*o).focus, first) == 0 {
                let q = abuse_view_new_object_node((*o).focus, null_mut());
                if !first.is_null() {
                    (*last).next = q;
                } else {
                    first = q;
                }
                last = q;
            }
            let mut i = 0;
            while i < abuse_view_obj_total_objects((*o).focus) {
                let p = abuse_view_obj_get_object((*o).focus, i);

                if object_to_number_in_list(p, first) == 0 {
                    let q = abuse_view_new_object_node(p, null_mut());
                    if !first.is_null() {
                        (*last).next = q;
                    } else {
                        first = q;
                    }
                    last = q;
                }
                i += 1;
            }
        }
        o = (*o).next;
    }
    first
}

// view.c:885
const TVV: i32 = 44;
static VV_NAMES: [&[u8]; 44] = [
    b"view.cx1\0", b"view.cy1\0", b"view.cx2\0", b"view.cy2\0",
    b"view.shift_down\0", b"view.shift_right\0",
    b"view.god\0",
    b"view.player_number\0",
    b"view.draw_solid\0",
    b"view.lives\0",
    b"view.current_weapon\0",
    b"view.x_suggestion\0", b"view.y_suggestion\0",
    b"view.b1_suggestion\0", b"view.b2_suggestion\0", b"view.b3_suggestion\0", b"view.b4_suggestion\0",
    b"view.pan_x\0", b"view.pan_y\0",
    b"view.no_xleft\0", b"view.no_xright\0", b"view.no_ytop\0", b"view.no_ybottom\0",
    b"view.last_x\0", b"view.last_y\0", b"view.last_left\0", b"view.last_right\0", b"view.last_up\0", b"view.last_down\0",
    b"view.last_b1\0", b"view.last_b2\0", b"view.last_b3\0", b"view.last_b4\0",
    b"view.last_hp\0",
    b"view.secrets\0", b"view.kills\0", b"view.tsecrets\0", b"view.tkills\0",
    b"view.ambient\0",
    b"view.pointer_x\0", b"view.pointer_y\0",
    b"view.last_last_x\0", b"view.last_last_y\0",
    b"view.freeze_time\0",
];

// view.c:908
#[export_name = "_Z15total_view_varsv"]
pub unsafe extern "C" fn total_view_vars() -> i32 {
    TVV
}

// view.c:912 (no bounds check, as in C++)
#[export_name = "_Z17get_view_var_namei"]
pub unsafe extern "C" fn get_view_var_name(num: i32) -> *const u8 {
    (*VV_NAMES.as_ptr().offset(num as isize)).as_ptr()
}

// view.c:915  (enum order of V_*)
#[export_name = "_ZN4view18get_view_var_valueEi"]
pub unsafe extern "C" fn view_get_view_var_value(this: *mut view, num: i32) -> i32 {
    let v = &mut *this;
    match num {
        0 => v.cx1,
        1 => v.cy1,
        2 => v.cx2,
        3 => v.cy2,
        4 => v.shift_down,
        5 => v.shift_right,
        6 => v.god,
        7 => v.player_number,
        8 => v.draw_solid,
        10 => v.current_weapon,
        11 => v.x_suggestion,
        12 => v.y_suggestion,
        13 => v.b1_suggestion,
        14 => v.b2_suggestion,
        15 => v.b3_suggestion,
        16 => v.b4_suggestion,
        17 => v.pan_x,
        18 => v.pan_y,
        19 => v.no_xleft,
        20 => v.no_xright,
        21 => v.no_ytop,
        22 => v.no_ybottom,
        23 => v.last_x,
        24 => v.last_y,
        25 => v.last_left,
        26 => v.last_right,
        27 => v.last_up,
        28 => v.last_down,
        29 => v.last_b1,
        30 => v.last_b2,
        31 => v.last_b3,
        32 => v.last_b4,
        33 => v.last_hp,
        34 => v.secrets,
        35 => v.kills,
        36 => v.tsecrets,
        37 => v.tkills,
        38 => v.ambient as i32,
        39 => v.pointer_x,
        40 => v.pointer_y,
        41 => v.last_last_x,
        42 => v.last_last_y,
        43 => v.freeze_time,
        _ => 0,
    }
}

// view.c:970
#[export_name = "_ZN4view18set_view_var_valueEil"]
pub unsafe extern "C" fn view_set_view_var_value(this: *mut view, num: i32, x: i32) -> i32 {
    let v = &mut *this;
    match num {
        0 => v.cx1 = x,
        1 => v.cy1 = x,
        2 => v.cx2 = x,
        3 => v.cy2 = x,
        4 => v.shift_down = x,
        5 => v.shift_right = x,
        6 => v.god = x,
        7 => {
            v.player_number = x;
            if view_local_player(this) != 0 {
                abuse_view_sbar_associate(this);
            }
        }
        8 => v.draw_solid = x,
        10 => {
            v.current_weapon = x;
            abuse_view_sbar_need_refresh();
        }
        11 => v.x_suggestion = x,
        12 => v.y_suggestion = x,
        13 => v.b1_suggestion = x,
        14 => v.b2_suggestion = x,
        15 => v.b3_suggestion = x,
        16 => v.b4_suggestion = x,
        17 => v.pan_x = x,
        18 => v.pan_y = x,
        19 => v.no_xleft = x,
        20 => v.no_xright = x,
        21 => v.no_ytop = x,
        22 => v.no_ybottom = x,
        23 => v.last_x = x,
        24 => v.last_y = x,
        25 => v.last_left = x,
        26 => v.last_right = x,
        27 => v.last_up = x,
        28 => v.last_down = x,
        29 => v.last_b1 = x,
        30 => v.last_b2 = x,
        31 => v.last_b3 = x,
        32 => v.last_b4 = x,
        33 => v.last_hp = x,
        34 => v.secrets = x,
        35 => v.kills = x,
        36 => v.tsecrets = x,
        37 => v.tkills = x,
        38 => v.ambient = x as i16,
        39 => v.pointer_x = x,
        40 => v.pointer_y = x,
        41 => v.last_last_x = x,
        42 => v.last_last_y = x,
        43 => v.freeze_time = x,
        _ => {}
    }
    1
}

// view.c:1025
#[export_name = "_ZN4view18configure_for_areaEP15area_controller"]
pub unsafe extern "C" fn view_configure_for_area(this: *mut view, a: *mut view_area_controller) {
    let v = &mut *this;
    let a = &mut *a;
    if a.ambient >= 0 && a.ambient != v.ambient as i32 {
        if v.ambient as i32 > a.ambient {
            v.ambient = (v.ambient as i32).wrapping_sub(a.ambient_speed) as i16;
            if (v.ambient as i32) < a.ambient {
                v.ambient = a.ambient as i16;
            }
        } else {
            v.ambient = (v.ambient as i32).wrapping_add(a.ambient_speed) as i16;
            if v.ambient as i32 > a.ambient {
                v.ambient = a.ambient as i16;
            }
        }
    }

    if view_shift_disabled == 0 {
        if a.view_xoff != v.pan_x {
            if v.pan_x > a.view_xoff {
                v.pan_x = v.pan_x.wrapping_sub(a.view_xoff_speed);
                if v.pan_x < a.view_xoff {
                    v.pan_x = a.view_xoff;
                }
            } else {
                v.pan_x = v.pan_x.wrapping_add(a.view_xoff_speed);
                if v.pan_x > a.view_xoff {
                    v.pan_x = a.view_xoff;
                }
            }
        }

        if a.view_yoff != v.pan_y {
            if v.pan_y > a.view_yoff {
                v.pan_y = v.pan_y.wrapping_sub(a.view_yoff_speed);
                if v.pan_y < a.view_yoff {
                    v.pan_y = a.view_yoff;
                }
            } else {
                v.pan_y = v.pan_y.wrapping_add(a.view_yoff_speed);
                if v.pan_y > a.view_yoff {
                    v.pan_y = a.view_yoff;
                }
            }
        }
    }
}

// view.c:1080
#[export_name = "_Z23process_packet_commandsPhi"]
pub unsafe extern "C" fn process_packet_commands(mut pk: *mut u8, size: i32) {
    let mut sync_short: i32 = -1;

    if size == 0 {
        return;
    }
    *pk.offset(size as isize) = SCMD_END_OF_PACKET;

    let mut cmd: u8;
    let mut already_reloaded = 0;

    loop {
        cmd = *pk;
        pk = pk.add(1);
        match cmd {
            SCMD_WEAPON_CHANGE | SCMD_SET_INPUT | SCMD_VIEW_RESIZE | SCMD_KEYPRESS | SCMD_KEYRELEASE
            | SCMD_EXT_KEYPRESS | SCMD_EXT_KEYRELEASE | SCMD_CHAT_KEYPRESS => {
                let player_num = *pk;
                pk = pk.add(1);

                let mut v = player_list;
                while !v.is_null() && (*v).player_number != player_num as i32 {
                    v = (*v).next;
                }
                if !v.is_null() {
                    if (*v).player_number == player_num as i32 {
                        view_process_input(v, cmd as i8, &mut pk);
                    }
                } else {
                    dprintf(b"Evil error : bad player number in packet\n\0".as_ptr());
                    return;
                }
            }
            SCMD_RELOAD => {
                if already_reloaded == 0 {
                    net_reload();
                    already_reloaded = 1;
                }
            }
            SCMD_SYNC => {
                let mut x: u16 = 0;
                memcpy(&mut x as *mut u16 as P, pk as *const c_void, 2);
                pk = pk.add(2);
                if abuse_view_demo_state() == DEMO_PLAYING {
                    sync_short = make_sync() as i32;
                }

                if sync_short == -1 {
                    sync_short = x as i32;
                } else if x as i32 != sync_short && already_reloaded == 0 {
                    dprintf(
                        b"out of sync %d (packet=%d, calced=%d)\n\0".as_ptr(),
                        abuse_view_tick_counter(),
                        x as i32,
                        sync_short,
                    );
                    if abuse_view_demo_state() == DEMO_NORMAL {
                        net_reload();
                    }
                    already_reloaded = 1;
                }
            }
            SCMD_DELETE_CLIENT => {
                let player_num = *pk;
                pk = pk.add(1);
                let mut v = player_list;
                let mut last: *mut view = null_mut();
                while !v.is_null() && (*v).player_number != player_num as i32 {
                    last = v;
                    v = (*v).next;
                }
                if v.is_null() {
                    // C++ passes no argument for the %d
                    dprintf(b"evil : delete client %d, but no such client\n\0".as_ptr());
                } else {
                    // make a list of all objects associated with this player
                    let mut on = make_player_onodes(player_num as i32);
                    while !on.is_null() {
                        level_delete_object(current_level, (*on).me);
                        let l = on;
                        on = (*on).next;
                        abuse_view_delete_object_node(l);
                    }

                    (*v).focus = null_mut();
                    if !last.is_null() {
                        (*last).next = (*v).next;
                    } else {
                        player_list = (*player_list).next;
                    }

                    abuse_view_delete(v);
                }
            }
            // `defualt :` (sic) in view.c is a plain label: the "Unknown net command" dprintf is dead code
            _ => {}
        }
        if cmd == SCMD_END_OF_PACKET {
            break;
        }
    }
}

// ---- accessors (were shim/common/tramp_view.cc, PLAN 4.5; new/delete, demo, sbar, packet and draw stay C++ for now) ----
use crate::ports::objects::get_fun;
use crate::types::simple_object::game_object;
use crate::types::character_type::character_type;

#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_x(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.x }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_y(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.y }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_set_x(o: *mut c_void, v: i32) { (*(o as *mut game_object)).base.x = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_set_y(o: *mut c_void, v: i32) { (*(o as *mut game_object)).base.y = v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_hp(o: *mut c_void) -> u16 { (*(o as *mut game_object)).base.Hp }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_controller(o: *mut c_void) -> *mut c_void { (*(o as *mut game_object)).base.Controller as *mut c_void }
/// simple_object::set_controller(view *v) { Controller=v; }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_set_controller(o: *mut c_void, v: *mut view) { (*(o as *mut game_object)).base.Controller = v as *mut crate::types::simple_object::view; }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_set_aistate(o: *mut c_void, s: u16) { (*(o as *mut game_object)).base.Aistate = s; }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_total_objects(o: *mut c_void) -> i32 { (*(o as *mut game_object)).base.tobjs as i32 }
/// game_object::get_object(i) with its bounds check (shared with ant)
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_get_object(o: *mut c_void, i: i32) -> *mut c_void {
    crate::ports::ant::abuse_ant_get_object(o, i)
}
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_lvars(o: *mut c_void) -> *mut i32 { (*(o as *mut game_object)).lvars }
/// figures[otype]->tv
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_tv(o: *mut c_void) -> i32 {
    let ct = *crate::ports::chars::figures.offset((*(o as *mut game_object)).base.otype as isize) as *mut character_type;
    (*ct).tv as i32
}
/// figures[otype]->get_fun(OFUN_CONSTRUCTOR), OFUN_CONSTRUCTOR = 7
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_ctor_fun(o: *mut c_void) -> *mut c_void {
    let ct = *crate::ports::chars::figures.offset((*(o as *mut game_object)).base.otype as isize) as *mut character_type;
    get_fun(ct, 7)
}
/// game_object::set_state(stopped) with the default frame_direction 1; stopped = 2 (chars.hpp)
#[no_mangle]
pub unsafe extern "C" fn abuse_view_obj_set_state_stopped(o: *mut c_void) { view_go_set_state(o, 2, 1); }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_tick_counter() -> u32 { (*crate::ports::level::current_level).ctick }
#[no_mangle]
pub unsafe extern "C" fn abuse_view_game_state() -> i32 { (*crate::ports::game::the_game).state }

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN4viewC2EP11game_objectPS_i"]
pub unsafe extern "C" fn view_ctor_c2(this: *mut view, focus: *mut c_void, next: *mut view, number: i32) {
    abuse_view_ctor(this, focus, next, number)
}
#[export_name = "_ZN4viewC1EP11game_objectPS_i"]
pub unsafe extern "C" fn view_ctor_c1(this: *mut view, focus: *mut c_void, next: *mut view, number: i32) {
    abuse_view_ctor(this, focus, next, number)
}
#[export_name = "_ZN4viewD2Ev"]
pub unsafe extern "C" fn view_dtor_d2(this: *mut view) {
    abuse_view_dtor(this)
}
#[export_name = "_ZN4viewD1Ev"]
pub unsafe extern "C" fn view_dtor_d1(this: *mut view) {
    abuse_view_dtor(this)
}

// ---- view and object_node new/delete (formerly shim/common/tramp_view.cc). `new view(...)` is operator new plus
// the exported constructor; `delete v` calls the exported D1 then operator delete. object_node has no members
// with a destructor: its constructor only stores me and next.
pub(crate) unsafe fn abuse_view_new(focus: P, next: *mut view, number: i32) -> *mut view {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<view>() as u32) as *mut view;
    view_ctor_c1(p, focus, next, number);
    p
}
pub(crate) unsafe fn abuse_view_delete(v: *mut view) {
    if !v.is_null() { view_dtor_d1(v); crate::ports::jmalloc::operator_delete(v as *mut c_void) }
}
unsafe fn abuse_view_new_object_node(me: P, next: *mut view_object_node) -> *mut view_object_node {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<view_object_node>() as u32) as *mut view_object_node;
    (*p).me = me;
    (*p).next = next;
    p
}
unsafe fn abuse_view_delete_object_node(o: *mut view_object_node) {
    if !o.is_null() { crate::ports::jmalloc::operator_delete(o as *mut c_void) }
}

// ---- formerly shim/common/tramp_view.cc. game::draw(scene_mode = 0) (game.hpp), sbar.associate/need_refresh (inline
// writes of statbar's sbar), demo_man.current_state() (its state field), and base->packet writes (netface.hpp).
extern "C" {
    #[link_name = "_ZN4game4drawEi"]
    fn view_game_draw_link(this: *mut c_void, scene_mode: i32);
}
unsafe fn abuse_view_game_draw_default() {
    view_game_draw_link(crate::ports::game::the_game as *mut c_void, 0)
}
unsafe fn abuse_view_game_draw(scene_mode: i32) {
    view_game_draw_link(crate::ports::game::the_game as *mut c_void, scene_mode)
}
unsafe fn abuse_view_sbar_associate(v: *mut view) {
    (*core::ptr::addr_of_mut!(crate::ports::statbar::sbar)).v = v as *mut crate::types::view::view;
}
unsafe fn abuse_view_sbar_need_refresh() {
    (*core::ptr::addr_of_mut!(crate::ports::statbar::sbar)).need_rf = 1;
}
unsafe fn abuse_view_demo_state() -> i32 {
    crate::ports::demo::demo_man.state
}
unsafe fn abuse_view_packet_write_byte(x: u8) {
    crate::ports::demo::demo_pk_add(&x as *const u8, 1);
}
unsafe fn abuse_view_packet_write_short(x: u16) {
    let b = x.to_le_bytes();
    crate::ports::demo::demo_pk_add(b.as_ptr(), 2);
}
unsafe fn abuse_view_packet_write_long(x: u32) {
    let b = x.to_le_bytes();
    crate::ports::demo::demo_pk_add(b.as_ptr(), 4);
}
