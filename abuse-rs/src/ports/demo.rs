//! abuse/src/demo.c -- literal port. demo_manager (record/play of input packets), get_event, event_waiting
//! and the three last_demo_* globals. The C++ objects it touches are reached by their mangled names (the
//! non-virtual members that demo.o calls) or through shim/common/tramp_demo.cc (virtual or inline members).
//! No shim/demo.cc: demo_manager has no virtuals and its static initialiser (state=NORMAL, skip_next=0) is
//! all-zero, which the Rust static gives. Floating point: none. Argument order: every call that mixes
//! several reads with a side effect is checked against demo.o (save_packet, game_to_mouse, process_packet_
//! commands): no argument has a side effect, so g++'s right-to-left order does not change anything.
//! The C++ strcpy into char[100] is __strcpy_chk (fortified); it is called the same way.
use crate::types::demo_manager::demo_manager;
use crate::types::event::event;
use crate::types::view::view;
use core::ffi::{c_char, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};

const NORMAL: i32 = 0;      // demo_manager::NORMAL
const RECORDING: i32 = 1;   // demo_manager::RECORDING
const PLAYING: i32 = 2;     // demo_manager::PLAYING
const RUN_STATE: i32 = 0;   // game.hpp
const MENU_STATE: i32 = 6;  // game.hpp
const EDIT_MODE: i32 = 1;   // id.hpp
const EV_KEY: i32 = 4;      // event.hpp
const JK_ENTER: i32 = 13;   // keys.hpp
const SCMD_SYNC: u8 = 11;   // netface.hpp: enum { SCMD_DELETE_CLIENT=0, ..., SCMD_CHAT_KEYPRESS, SCMD_SYNC }

#[no_mangle]
pub static mut demo_man: demo_manager = demo_manager { initial_difficulty: null_mut(), record_file: null_mut(), skip_next: 0, state: NORMAL };
#[no_mangle]
pub static mut last_demo_mx: i32 = 0;
#[no_mangle]
pub static mut last_demo_my: i32 = 0;
#[no_mangle]
pub static mut last_demo_mbut: i32 = 0;

extern "C" {
    #[link_name = "_ZN13event_handler13event_waitingEv"] fn ev_waiting(this: *mut c_void) -> i32;
    static mut current_level: *mut c_void;     // level*
    static mut player_list: *mut view;
    static mut the_game: *mut c_void;          // game*
    static mut dev: i32;
    static mut rand_on: u16;
    static mut idle_ticks: i32;
    static mut small_render: *mut c_void;      // image*
    static mut l_difficulty: *mut c_void;
    static mut l_easy: *mut c_void;
    static mut l_medium: *mut c_void;
    static mut l_hard: *mut c_void;
    static mut l_extreme: *mut c_void;
    static mut l_undefined: *mut c_void;

    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *const c_char, mode: *const c_char) -> *mut crate::types::bfile::bFILE;
    #[link_name = "_Z16toggle_edit_modev"]
    fn toggle_edit_mode();
    #[link_name = "_Z9make_syncv"]
    fn make_sync() -> i32; // ushort in eax: only the low 16 bits are valid
    #[link_name = "_Z23process_packet_commandsPhi"]
    fn process_packet_commands(pk: *mut u8, size: i32);
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z16set_symbol_valuePvS_"]
    fn set_symbol_value(sym: *mut c_void, value: *mut c_void) -> *mut c_void;
    #[link_name = "_ZN4game10load_levelEPc"]
    fn game_load_level(this: *mut c_void, name: *mut c_char);
    #[link_name = "_ZN4game9set_stateEi"]
    fn game_set_state(this: *mut c_void, state: i32);
    #[link_name = "_ZN4game9show_helpEPc"]
    fn game_show_help(this: *mut c_void, st: *const c_char);
    #[link_name = "_ZN4game13game_to_mouseEllP4viewRlS2_"]
    fn game_to_mouse(this: *mut c_void, gamex: i32, gamey: i32, which: *mut view, x: *mut i32, y: *mut i32);
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn window_manager_get_event(this: *mut c_void, ev: *mut event);
    #[link_name = "_ZN4view12local_playerEv"]
    fn view_local_player(this: *mut view) -> i32;
    #[link_name = "_ZN4view9get_inputEv"]
    fn view_get_input(this: *mut view);
    #[link_name = "_ZN4view12reset_playerEv"]
    fn view_reset_player(this: *mut view);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut crate::types::bfile::bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut crate::types::bfile::bFILE, buf: *const c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE10write_byteEh"]
    fn bfile_write_byte(this: *mut crate::types::bfile::bFILE, x: u8);
    #[link_name = "_ZN5level16set_tick_counterEm"]
    fn level_set_tick_counter(this: *mut c_void, x: u32);
    fn __strcpy_chk(dst: *mut c_char, src: *const c_char, dstlen: usize) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32;

    // tramp_demo.cc
}

// demo.c:19 void get_event(event &ev, window_manager *wm)
#[export_name = "_Z9get_eventR5eventP14window_manager"]
pub unsafe extern "C" fn get_event(ev: *mut event, wm: *mut c_void) {
    window_manager_get_event(wm, ev);
    if (*ev).ty == EV_KEY {
        if (*addr_of_mut!(demo_man)).state == PLAYING {
            demo_set_state(addr_of_mut!(demo_man), NORMAL, null_mut());
        } else if (*ev).key == JK_ENTER && (*addr_of_mut!(demo_man)).state == RECORDING {
            demo_set_state(addr_of_mut!(demo_man), NORMAL, null_mut());
            game_show_help(the_game, c"Finished recording".as_ptr());
        }
    }
    last_demo_mx = (*ev).mouse_move_x;
    last_demo_my = (*ev).mouse_move_y;
    last_demo_mbut = (*ev).mouse_button;
    idle_ticks = 0;
}

// demo.c:46 int event_waiting(window_manager *wm)
#[export_name = "_Z13event_waitingP14window_manager"]
pub unsafe extern "C" fn event_waiting(wm: *mut c_void) -> i32 {
    abuse_demo_wm_event_waiting(wm)
}

// demo.c:51 int demo_manager::start_recording(char *filename)
#[export_name = "_ZN12demo_manager15start_recordingEPc"]
pub unsafe extern "C" fn demo_start_recording(this: *mut demo_manager, filename: *mut c_char) -> i32 {
    if current_level.is_null() {
        return 0;
    }
    (*this).record_file = open_file(filename, c"wb".as_ptr());
    if abuse_demo_bfile_open_failure((*this).record_file) != 0 {
        abuse_demo_bfile_delete((*this).record_file);
        return 0;
    }

    let mut name = MaybeUninit::<[c_char; 100]>::uninit();
    let name = name.as_mut_ptr() as *mut c_char;
    __strcpy_chk(name, abuse_demo_level_name(current_level), 100);
    let rf = (*this).record_file;

    game_load_level(the_game, name);
    bfile_write(rf, c"DEMO,VERSION:2".as_ptr() as *const c_void, 14);
    bfile_write_byte(rf, (strlen(name) + 1) as u8);
    bfile_write(rf, name as *const c_void, (strlen(name) + 1) as u32);

    if symbol_value(l_difficulty) != l_undefined {
        if symbol_value(l_difficulty) == l_easy {
            bfile_write_byte(rf, 0);
        } else if symbol_value(l_difficulty) == l_medium {
            bfile_write_byte(rf, 1);
        } else if symbol_value(l_difficulty) == l_hard {
            bfile_write_byte(rf, 2);
        } else {
            bfile_write_byte(rf, 3);
        }
    } else {
        bfile_write_byte(rf, 3);
    }

    (*this).state = RECORDING;
    demo_reset_game(this);
    1
}

// demo.c:88 void demo_manager::do_inputs()
#[export_name = "_ZN12demo_manager9do_inputsEv"]
pub unsafe extern "C" fn demo_do_inputs(this: *mut demo_manager) {
    let dm = addr_of_mut!(demo_man);
    if (*this).state == RECORDING {
        abuse_demo_pk_reset(); // reset input buffer
        let mut p = player_list; // get current inputs
        while !p.is_null() {
            if view_local_player(p) != 0 {
                view_get_input(p);
            }
            p = (*p).next;
        }
        abuse_demo_pk_write_byte(SCMD_SYNC);
        let sync = make_sync() as u16;
        abuse_demo_pk_write_short(sync);
        demo_save_packet(dm, abuse_demo_pk_data() as *mut c_void, abuse_demo_pk_size());
        process_packet_commands(abuse_demo_pk_data(), abuse_demo_pk_size());
    } else if (*this).state == PLAYING {
        let mut buf = [0u8; 1500];
        let mut size: i32 = 0;
        if demo_get_packet(dm, buf.as_mut_ptr() as *mut c_void, &mut size) != 0 {
            // get starting inputs
            process_packet_commands(buf.as_mut_ptr(), size);
            let mut mx: i32 = 0;
            let mut my: i32 = 0;
            let pl = player_list;
            game_to_mouse(the_game, (*pl).pointer_x, (*pl).pointer_y, pl, &mut mx, &mut my);
            let small = !small_render.is_null();
            abuse_demo_set_mouse_position(if small { mx.wrapping_mul(2) } else { mx }, if small { my.wrapping_mul(2) } else { my });
        } else {
            demo_set_state(dm, NORMAL, null_mut());
            return;
        }
    }
}

// demo.c:115 void demo_manager::reset_game()
#[export_name = "_ZN12demo_manager10reset_gameEv"]
pub unsafe extern "C" fn demo_reset_game(_this: *mut demo_manager) {
    if (dev & EDIT_MODE) != 0 {
        toggle_edit_mode();
    }
    game_set_state(the_game, RUN_STATE);
    rand_on = 0;

    let mut v = player_list;
    while !v.is_null() {
        if !(*v).focus.is_null() {
            view_reset_player(v);
        }
        v = (*v).next;
    }

    last_demo_mx = 0;
    last_demo_my = 0;
    last_demo_mbut = 0;
    level_set_tick_counter(current_level, 0);
}

// demo.c:132 int demo_manager::start_playing(char *filename)
#[export_name = "_ZN12demo_manager13start_playingEPc"]
pub unsafe extern "C" fn demo_start_playing(this: *mut demo_manager, filename: *mut c_char) -> i32 {
    let mut sig = [0u8; 15];
    (*this).record_file = open_file(filename, c"rb".as_ptr());
    if abuse_demo_bfile_open_failure((*this).record_file) != 0 {
        abuse_demo_bfile_delete((*this).record_file);
        return 0;
    }
    let mut name = [0 as c_char; 100];
    let mut nsize: i8 = 0;
    let mut diff: i8 = 0;
    let rf = (*this).record_file;
    if bfile_read(rf, sig.as_mut_ptr() as *mut c_void, 14) != 14
        || memcmp(sig.as_ptr() as *const c_void, c"DEMO,VERSION:2".as_ptr() as *const c_void, 14) != 0
        || bfile_read(rf, addr_of_mut!(nsize) as *mut c_void, 1) != 1
        || bfile_read(rf, name.as_mut_ptr() as *mut c_void, nsize as i32 as u32) != nsize as i32
        || bfile_read(rf, addr_of_mut!(diff) as *mut c_void, 1) != 1
    {
        abuse_demo_bfile_delete(rf);
        return 0;
    }

    let mut tname = [0 as c_char; 100];
    __strcpy_chk(tname.as_mut_ptr(), name.as_ptr(), 100);
    let mut c = tname.as_mut_ptr();
    while *c != 0 {
        if *c == b'\\' as c_char {
            *c = b'/' as c_char;
        }
        c = c.add(1);
    }

    let probe = open_file(tname.as_ptr(), c"rb".as_ptr()); // see if the level still exsist?
    if abuse_demo_bfile_open_failure(probe) != 0 {
        abuse_demo_bfile_delete(rf);
        abuse_demo_bfile_delete(probe);
        return 0;
    }
    abuse_demo_bfile_delete(probe);

    game_load_level(the_game, tname.as_mut_ptr());
    (*this).initial_difficulty = l_difficulty;

    match diff {
        0 => {
            set_symbol_value(l_difficulty, l_easy);
        }
        1 => {
            set_symbol_value(l_difficulty, l_medium);
        }
        2 => {
            set_symbol_value(l_difficulty, l_hard);
        }
        3 => {
            set_symbol_value(l_difficulty, l_extreme);
        }
        _ => {}
    }

    (*this).state = PLAYING;
    demo_reset_game(this);
    1
}

// demo.c:200 int demo_manager::set_state(demo_state new_state, char *filename)
#[export_name = "_ZN12demo_manager9set_stateENS_10demo_stateEPc"]
pub unsafe extern "C" fn demo_set_state(this: *mut demo_manager, new_state: i32, filename: *mut c_char) -> i32 {
    if new_state == (*this).state {
        return 1;
    }

    match (*this).state {
        RECORDING => {
            abuse_demo_bfile_delete((*this).record_file);
        }
        PLAYING => {
            abuse_demo_bfile_delete((*this).record_file);
            l_difficulty = (*this).initial_difficulty;
            game_set_state(the_game, MENU_STATE);
            abuse_demo_push_null_event();

            let mut v = player_list;
            while !v.is_null() {
                // reset all the players
                if !(*v).focus.is_null() {
                    view_reset_player(v);
                    abuse_demo_focus_set_aistate0(v);
                }
                v = (*v).next;
            }
            abuse_demo_level_delete(current_level);
            current_level = null_mut();
            abuse_demo_reset_keymap();
            abuse_demo_set_input_processing();
        }
        _ => {}
    }

    match new_state {
        RECORDING => demo_start_recording(this, filename),
        PLAYING => demo_start_playing(this, filename),
        NORMAL => {
            (*this).state = NORMAL;
            1
        }
        _ => 1,
    }
}

// demo.c:267 int demo_manager::save_packet(void *packet, int packet_size)
#[export_name = "_ZN12demo_manager11save_packetEPvi"]
pub unsafe extern "C" fn demo_save_packet(this: *mut demo_manager, packet: *mut c_void, packet_size: i32) -> i32 {
    if (*this).state == RECORDING {
        let mut ps: u16 = packet_size as u16; // lstl(): identity on a little-endian host
        let rf = (*this).record_file;
        if bfile_write(rf, addr_of_mut!(ps) as *const c_void, 2) != 2
            || bfile_write(rf, packet, packet_size as u32) != packet_size
        {
            demo_set_state(this, NORMAL, null_mut());
            return 0;
        }
        1
    } else {
        0
    }
}

// demo.c:289 int demo_manager::get_packet(void *packet, int &packet_size)
#[export_name = "_ZN12demo_manager10get_packetEPvRi"]
pub unsafe extern "C" fn demo_get_packet(this: *mut demo_manager, packet: *mut c_void, packet_size: *mut i32) -> i32 {
    if (*this).state == PLAYING {
        let mut ps: u16 = 0;
        let rf = (*this).record_file;
        // ps=lstl(ps): identity on a little-endian host
        if bfile_read(rf, addr_of_mut!(ps) as *mut c_void, 2) != 2 {
            demo_set_state(this, NORMAL, null_mut());
            return 0;
        }
        if bfile_read(rf, packet, ps as u32) != ps as i32 {
            demo_set_state(this, NORMAL, null_mut());
            return 0;
        }
        *packet_size = ps as i32;
        return 1;
    }
    0
}

// ---- accessors (demo.cc: mouse, event and focus accessors moved from shim/common/tramp_demo.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_demo_focus_set_aistate0(v: *mut view) { (*((*v).focus as *mut crate::types::simple_object::game_object)).base.Aistate = 0; }

#[no_mangle]
pub unsafe extern "C" fn abuse_demo_set_mouse_position(x: i32, y: i32) { let ev = (*crate::ports::game::eh).eh as *mut crate::types::event_handler::event_handler; if !(*ev).mouse.is_null() { crate::ports::mouse::jcmouse_set_position((*ev).mouse, x, y); } }

#[no_mangle]
pub unsafe extern "C" fn abuse_demo_wm_event_waiting(wm: *mut c_void) -> i32 { ev_waiting((*(wm as *mut crate::types::window_manager::window_manager)).eh) }

// ---- formerly shim/common/tramp_demo.cc. The net_packet members (netface.hpp) are written here: data[0..2] is the
// little-endian packet size (lstl is the identity on this build), data[5..] the payload.
const DEMO_PREFIX: usize = 5;
const DEMO_PACKET_MAX: i32 = 500;
pub(crate) unsafe fn demo_pk() -> *mut crate::types::net_packet::net_packet {
    &mut (*crate::ports::innet::base).packet as *mut crate::types::net_packet::net_packet
}
unsafe fn demo_pk_size_of(p: *mut crate::types::net_packet::net_packet) -> u16 {
    u16::from_le_bytes([(*p).data[0], (*p).data[1]])
}
unsafe fn demo_pk_set_size(p: *mut crate::types::net_packet::net_packet, x: u16) {
    let b = x.to_le_bytes();
    (*p).data[0] = b[0];
    (*p).data[1] = b[1];
}
/// net_packet::add_to_packet(buf, size)
pub(crate) unsafe fn demo_pk_add(buf: *const u8, size: usize) {
    let p = demo_pk();
    let cur = demo_pk_size_of(p) as usize;
    if size != 0 && (size as i32) + (cur as i32) + (DEMO_PREFIX as i32) < DEMO_PACKET_MAX {
        core::ptr::copy_nonoverlapping(buf, (*p).data.as_mut_ptr().add(cur + DEMO_PREFIX), size);
        demo_pk_set_size(p, (cur + size) as u16);
    }
}
unsafe fn abuse_demo_bfile_open_failure(f: *mut crate::types::bfile::bFILE) -> i32 {
    crate::ports::specs::abuse_bfile_open_failure(f)
}
unsafe fn abuse_demo_bfile_delete(f: *mut crate::types::bfile::bFILE) {
    crate::ports::specs::abuse_bfile_delete(f)
}
/// `lev->name()`: the Name member (level.hpp).
unsafe fn abuse_demo_level_name(lev: *mut c_void) -> *const c_char {
    (*(lev as *mut crate::types::level::level)).Name as *const c_char
}
/// `delete lev`: level's destructor (D1) then operator delete.
extern "C" {
    #[link_name = "_ZN5levelD1Ev"]
    fn demo_level_dtor_d1(this: *mut c_void);
}
unsafe fn abuse_demo_level_delete(lev: *mut c_void) {
    if !lev.is_null() { demo_level_dtor_d1(lev); crate::ports::jmalloc::operator_delete(lev) }
}
unsafe fn abuse_demo_pk_reset() {
    demo_pk_set_size(demo_pk(), 0);
}
unsafe fn abuse_demo_pk_write_byte(x: u8) {
    demo_pk_add(&x as *const u8, 1);
}
unsafe fn abuse_demo_pk_write_short(x: u16) {
    let b = x.to_le_bytes();
    demo_pk_add(b.as_ptr(), 2);
}
unsafe fn abuse_demo_pk_data() -> *mut u8 {
    (*demo_pk()).data.as_mut_ptr().add(DEMO_PREFIX)
}
unsafe fn abuse_demo_pk_size() -> i32 {
    demo_pk_size_of(demo_pk()) as i32
}
/// eh->push_event(new event(ID_NULL, NULL)) (ID_NULL is 0).
unsafe fn abuse_demo_push_null_event() {
    crate::ports::game::abuse_game_push_new_event(crate::ports::game::eh, 0, core::ptr::null_mut())
}
unsafe fn abuse_demo_reset_keymap() {
    (*crate::ports::game::the_game).keymap = [0; 64];
}
/// base->input_state = INPUT_PROCESSING (1).
unsafe fn abuse_demo_set_input_processing() {
    (*crate::ports::innet::base).input_state = 1;
}
