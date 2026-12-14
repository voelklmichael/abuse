//! abuse/src/net/unix/gserver.c -- literal port of game_server (gserver.hpp).
//!
//! The vtable (`_ZTV11game_server`), the constructors and destructors, quit(), the player_client new/delete and
//! `new game_server` are here, and so are the virtual calls on net_socket / net_address / net_protocol, the wait
//! window and its events (vtable slots are listed above their helpers).
//!
//! Kept as in C++ (baseline behaviour, not fixed):
//! - check_collection_complete and process_net read `c->next` after `delete` of a node that was just unlinked
//!   (check_collection_complete frees delete_me nodes, then the loop reads the freed node's next). Literal here.
//! - add_client copies the joiner name with strcpy into join_array[].name (100 bytes); a name of 100 or more
//!   characters overruns it, as in C++.
//! - process_net's "received data from unknown client" branch dereferences player_list when it is NULL (debug only).
//! - net_packet members are inline in C++ and reimplemented here, as in ports/gclient.rs.
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::ports::jmalloc::{operator_delete, operator_new};
use crate::types::base_memory_struct::base_memory_struct;
use crate::types::button::button;
use crate::types::event::event;
use crate::types::game_server::{game_server, player_client};
use crate::types::ifield::ifield;
use crate::types::info_field::info_field;
use crate::types::join_struct::join_struct;
use crate::types::net_configuration::net_configuration;
use crate::types::net_packet::net_packet;
use crate::types::net_protocol::net_protocol;
use crate::types::window_manager::window_manager;

// netface.hpp
const PACKET_MAX_SIZE: c_int = 1024;
const MAX_JOINERS: c_int = 32;
const CLCMD_JOIN_FAILED: u8 = 0;
const CLCMD_RELOAD_START: u8 = 2;
const CLCMD_RELOAD_END: u8 = 3;
const CLCMD_REQUEST_RESEND: u8 = 4;
const CLCMD_UNJOIN: u8 = 5;
const SCMD_DELETE_CLIENT: u8 = 0;
const INPUT_COLLECTING: i16 = 0;
const INPUT_PROCESSING: i16 = 1;
const INPUT_RELOAD: i16 = 2;
const CLIENT_ABUSE: c_int = 51;
// net_protocol::debug_type
const DB_MAJOR_EVENT: c_int = 1;
const DB_IMPORTANT_EVENT: c_int = 2;
const DB_MINOR_EVENT: c_int = 3;
// game_server::player_client flags (gserver.hpp)
const HAS_JOINED: u8 = 1;
const WAIT_RELOAD: u8 = 2;
const WAIT_INPUT: u8 = 4;
const NEED_RELOAD_START_OK: u8 = 8;
const DELETE_ME: u8 = 16;

extern "C" {
    static mut base: *mut base_memory_struct;
    static mut game_sock: *mut c_void;
    static mut prot: *mut c_void;
    static mut main_net_cfg: *mut net_configuration;
    static mut registered: c_int;
    static mut join_array: *mut join_struct;
    static mut stderr: *mut c_void;

    fn fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;

    // gserver.c's extern void service_net_request()
    #[link_name = "_Z19service_net_requestv"]
    fn service_net_request();

    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;

    // window_manager / event_handler / symbols used by the wait window (jwindow.hpp, event.hpp)
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut c_void, x: c_int, y: c_int, l: c_int, h: c_int, fields: *mut c_void, name: *mut c_char) -> *mut c_void;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: *mut c_void);
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn wm_get_event(this: *mut c_void, ev: *mut event);
    #[link_name = "_ZN13event_handler13event_waitingEv"]
    fn eh_event_waiting(this: *mut c_void) -> c_int;
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut c_char) -> *mut c_char;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> c_int;
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> c_int;
}

// ---- C++ operations the port calls through vtables or non-inline members (gserver.cc's shim, now here) ----
// net_socket (sock.hpp) slots: 0 error, 1 ready_to_read, 3 write, 4 read, 7 D0, 8 read_selectable, 9 read_unselectable
// net_address slots: 1 equal, 2 set_port, 4 print. net_address has no virtual destructor, so `delete` is operator delete.
// net_protocol slot 6 is select; debug_level is inline (min_level <= debug_setting).
type FnSelf = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnSelfInt = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnSelfPtr = unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int;
type FnSelfVoid = unsafe extern "C" fn(*mut c_void);
type FnSelfIntVoid = unsafe extern "C" fn(*mut c_void, c_int);
type FnRead = unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut *mut c_void) -> c_int;
type FnWrite = unsafe extern "C" fn(*mut c_void, *const c_void, c_int, *mut c_void) -> c_int;

unsafe fn vf<F: Copy>(obj: *mut c_void, i: usize) -> F {
    crate::ports::fileman::vfn::<F>(obj, i)
}

unsafe fn sock_error(s: *mut c_void) -> c_int { vf::<FnSelf>(s, 0)(s) }
unsafe fn sock_ready_to_read(s: *mut c_void) -> c_int { vf::<FnSelf>(s, 1)(s) }
unsafe fn sock_read(s: *mut c_void, buf: *mut c_void, size: c_int) -> c_int { vf::<FnRead>(s, 4)(s, buf, size, null_mut()) }
unsafe fn sock_read_from(s: *mut c_void, buf: *mut c_void, size: c_int, from: *mut *mut c_void) -> c_int {
    vf::<FnRead>(s, 4)(s, buf, size, from)
}
unsafe fn sock_write(s: *mut c_void, buf: *const c_void, size: c_int, addr: *mut c_void) -> c_int {
    vf::<FnWrite>(s, 3)(s, buf, size, addr)
}
unsafe fn sock_read_selectable(s: *mut c_void) { vf::<FnSelfVoid>(s, 8)(s) }
unsafe fn sock_read_unselectable(s: *mut c_void) { vf::<FnSelfVoid>(s, 9)(s) }
/// `delete s` on a net_socket: the deleting destructor (slot 7) frees the object.
unsafe fn delete_socket(s: *mut c_void) { vf::<FnSelfVoid>(s, 7)(s) }

unsafe fn addr_equal(a: *mut c_void, b: *mut c_void) -> c_int { vf::<FnSelfPtr>(a, 1)(a, b) }
unsafe fn addr_print(a: *mut c_void) { vf::<FnSelfVoid>(a, 4)(a) }
unsafe fn addr_set_port(a: *mut c_void, port: c_int) { vf::<FnSelfIntVoid>(a, 2)(a, port) }
unsafe fn delete_address(a: *mut c_void) { operator_delete(a) }

unsafe fn prot_select(p: *mut c_void, block: c_int) -> c_int { vf::<FnSelfInt>(p, 6)(p, block) }
unsafe fn prot_debug_level(p: *mut c_void, level: c_int) -> c_int {
    (level <= (*(p as *mut net_protocol)).debug_setting) as c_int
}

// ---- the wait window and its event loop (game_start_wait) ----
const EV_MOUSE_MOVE: i32 = 1;
const EV_MESSAGE: i32 = 1024;
const ID_CANCEL: i32 = 3367;
const ID_NULL: i32 = 0;

unsafe fn open_wait_window(missing: c_int) -> *mut c_void {
    let mut msg = [0 as c_char; 100];
    sprintf(msg.as_mut_ptr(), symbol_str(b"min_wait\0".as_ptr() as *mut c_char), missing);
    let eh = crate::ports::game::eh;
    let font = (*eh).fnt;
    let fl = frame_left();
    let ft = frame_top();
    let btn = operator_new(size_of::<button>() as u32) as *mut button;
    crate::ports::input::abuse_input_button_ctor_text(
        btn,
        fl,
        ft + (*font).th * 2,
        ID_CANCEL,
        symbol_str(b"cancel_button\0".as_ptr() as *mut c_char),
        null_mut(),
    );
    let info = operator_new(size_of::<info_field>() as u32) as *mut info_field;
    crate::ports::input::info_field_ctor_c1(info, fl, ft, ID_NULL, msg.as_ptr(), btn as *mut ifield);
    wm_new_window(eh as *mut c_void, 100, 50, -1, -1, info as *mut c_void, null_mut())
}

unsafe fn close_window(w: *mut c_void) {
    wm_close_window(crate::ports::game::eh as *mut c_void, w)
}

unsafe fn flush_screen() {
    wm_flush_screen(crate::ports::game::eh as *mut c_void)
}

// the event block of game_start_wait; returns 1 when the user pressed cancel
unsafe fn poll_wait_events() -> c_int {
    let wm = crate::ports::game::eh as *mut c_void;
    let mut abort = 0;
    if eh_event_waiting((*(wm as *mut window_manager)).eh) != 0 {
        let mut ev: event = core::mem::zeroed();
        loop {
            wm_get_event(wm, &mut ev);
            if !(ev.ty == EV_MOUSE_MOVE && eh_event_waiting((*(wm as *mut window_manager)).eh) != 0) {
                break;
            }
        }
        wm_flush_screen(wm);
        if ev.ty == EV_MESSAGE && ev.message_id == ID_CANCEL {
            abort = 1;
        }
    }
    abort
}

// ---- net_packet inline members (netface.hpp), little endian as in ports/gclient.rs ----

unsafe fn packet_prefix_size() -> c_int {
    5
}
unsafe fn packet_size(p: *const net_packet) -> u16 {
    u16::from_le_bytes([(*p).data[0], (*p).data[1]])
}
unsafe fn set_packet_size(p: *mut net_packet, x: u16) {
    let b = x.to_le_bytes();
    (*p).data[0] = b[0];
    (*p).data[1] = b[1];
}
unsafe fn tick_received(p: *const net_packet) -> u8 {
    (*p).data[4]
}
unsafe fn set_tick_received(p: *mut net_packet, x: u8) {
    (*p).data[4] = x;
}
unsafe fn get_checksum(p: *const net_packet) -> u16 {
    u16::from_le_bytes([(*p).data[2], (*p).data[3]])
}
unsafe fn calc_checksum(p: *mut net_packet) -> u16 {
    let d = addr_of_mut!((*p).data) as *mut u8;
    (d.add(2) as *mut u16).write_unaligned(0);
    let size = packet_prefix_size() + packet_size(p) as c_int;
    let mut c1: u8 = 0;
    let mut c2: u8 = 0;
    for i in 0..size {
        c1 = c1.wrapping_add(*d.add(i as usize));
        c2 = c2.wrapping_add(c1);
    }
    let cs: u16 = ((c1 as u16) << 8) | (c2 as u16);
    (d.add(2) as *mut u16).write_unaligned(cs.to_le());
    cs
}
unsafe fn packet_data(p: *mut net_packet) -> *mut u8 {
    (addr_of_mut!((*p).data) as *mut u8).add(packet_prefix_size() as usize)
}
/// `void net_packet::add_to_packet(void *buf, int size)`
unsafe fn add_to_packet(p: *mut net_packet, buf: *const c_void, size: c_int) {
    if size != 0 && size + packet_size(p) as c_int + packet_prefix_size() < PACKET_MAX_SIZE {
        let dst = packet_data(p).add(packet_size(p) as usize);
        core::ptr::copy(buf as *const u8, dst, size as usize);
        set_packet_size(p, (packet_size(p) as c_int + size) as u16);
    }
}
/// `void net_packet::write_byte(unsigned char x)`
unsafe fn write_byte(p: *mut net_packet, x: u8) {
    add_to_packet(p, addr_of!(x) as *const c_void, 1);
}

// ---- player_client flags (gserver.hpp) ----

unsafe fn has_joined(c: *mut player_client) -> bool {
    (*c).flags & HAS_JOINED != 0
}
unsafe fn set_has_joined(c: *mut player_client, x: bool) {
    set_flag(c, HAS_JOINED, x)
}
unsafe fn wait_input(c: *mut player_client) -> bool {
    (*c).flags & WAIT_INPUT != 0
}
unsafe fn set_wait_input(c: *mut player_client, x: bool) {
    set_flag(c, WAIT_INPUT, x)
}
unsafe fn wait_reload(c: *mut player_client) -> bool {
    (*c).flags & WAIT_RELOAD != 0
}
unsafe fn set_wait_reload(c: *mut player_client, x: bool) {
    set_flag(c, WAIT_RELOAD, x)
}
unsafe fn delete_me(c: *mut player_client) -> bool {
    (*c).flags & DELETE_ME != 0
}
unsafe fn set_delete_me(c: *mut player_client, x: bool) {
    set_flag(c, DELETE_ME, x)
}
unsafe fn need_reload_start_ok(c: *mut player_client) -> bool {
    (*c).flags & NEED_RELOAD_START_OK != 0
}
unsafe fn set_need_reload_start_ok(c: *mut player_client, x: bool) {
    set_flag(c, NEED_RELOAD_START_OK, x)
}
unsafe fn set_flag(c: *mut player_client, flag: u8, x: bool) {
    if x {
        (*c).flags |= flag
    } else {
        (*c).flags &= !flag
    }
}

unsafe fn debug_at_least(level: c_int) -> bool {
    prot_debug_level(prot, level) != 0
}

// ---- game_server members ----

/// `game_server::game_server()`: the vptr, then the body. (game_handler has no data.)
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_ctor(this: *mut game_server) {
    (*this).vptr = GAME_SERVER_VT.vptr() as *mut c_void;
    (*this).player_list = null_mut();
    (*this).waiting_server_input = 1;
    (*this).reload_state = 0;
}

/// `int game_server::total_players()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_total_players(this: *mut game_server) -> c_int {
    let mut fl = (*this).player_list;
    let mut total = 1;
    while !fl.is_null() {
        total += 1;
        fl = (*fl).next;
    }
    total
}

/// `void game_server::game_start_wait()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_game_start_wait(this: *mut game_server) {
    let mut last_count: c_int = 0;
    let mut stat: *mut c_void = null_mut();
    let mut abort = 0;
    while abort == 0 && abuse_gserver_total_players(this) < (*main_net_cfg).min_players as c_int {
        if last_count != abuse_gserver_total_players(this) {
            if !stat.is_null() {
                close_window(stat);
            }
            let missing = (*main_net_cfg).min_players as c_int - abuse_gserver_total_players(this);
            stat = open_wait_window(missing);
            flush_screen();
            last_count = abuse_gserver_total_players(this);
        }
        if poll_wait_events() != 0 {
            abort = 1;
        }
        service_net_request();
    }
    if !stat.is_null() {
        close_window(stat);
        flush_screen();
    }
}

/// `void game_server::check_collection_complete()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_check_collection_complete(this: *mut game_server) {
    let mut got_all = (*this).waiting_server_input == 0;
    let mut add_deletes = false;
    let mut c = (*this).player_list;
    while !c.is_null() && got_all {
        if delete_me(c) {
            add_deletes = true;
        } else if has_joined(c) && wait_input(c) {
            got_all = false;
        }
        c = (*c).next;
    }

    if add_deletes {
        let mut last: *mut player_client = null_mut();
        c = (*this).player_list;
        while !c.is_null() {
            if delete_me(c) {
                write_byte(addr_of_mut!((*base).packet), SCMD_DELETE_CLIENT);
                write_byte(addr_of_mut!((*base).packet), (*c).client_id as u8);
                if wait_reload(c) {
                    set_wait_reload(c, false);
                    abuse_gserver_check_reload_wait(this);
                }
                if !last.is_null() {
                    (*last).next = (*c).next;
                } else {
                    (*this).player_list = (*c).next;
                }
                let d = c;
                c = (*c).next;
                abuse_gserver_delete_player_client(d as *mut c_void);
            } else {
                last = c;
                c = (*c).next;
            }
        }
    }

    if got_all {
        // see if we have input from everyone, if so send it out
        calc_checksum(addr_of_mut!((*base).packet));
        c = (*this).player_list;
        while !c.is_null() {
            // setup for next time, wait for all the input
            if has_joined(c) {
                set_wait_input(c, true);
                let pack = addr_of!((*base).packet);
                sock_write(
                    game_sock,
                    addr_of!((*pack).data) as *const c_void,
                    packet_size(pack) as c_int + packet_prefix_size(),
                    (*c).data_address,
                );
            }
            c = (*c).next;
        }
        (*base).input_state = INPUT_PROCESSING; // tell engine to start processing
        sock_read_unselectable(game_sock); // don't listen until we are ready for next tick's game data
        (*this).waiting_server_input = 1;
    }
}

/// `void game_server::add_engine_input()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_add_engine_input(this: *mut game_server) {
    (*this).waiting_server_input = 0;
    (*base).input_state = INPUT_COLLECTING;
    set_tick_received(addr_of_mut!((*base).packet), (*base).current_tick as u8);
    sock_read_selectable(game_sock); // we can listen for game data now that we have server input
    abuse_gserver_check_collection_complete(this);
}

/// `void game_server::add_client_input(char *buf, int size, player_client *c)`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_add_client_input(this: *mut game_server, buf: *mut c_char, size: c_int, c: *mut c_void) {
    let c = c as *mut player_client;
    if wait_input(c) {
        // don't add if we already have it
        add_to_packet(addr_of_mut!((*base).packet), buf as *const c_void, size);
        set_wait_input(c, false);
        abuse_gserver_check_collection_complete(this);
    }
}

/// `void game_server::check_reload_wait()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_check_reload_wait(this: *mut game_server) {
    let mut d = (*this).player_list;
    while !d.is_null() {
        if wait_reload(d) {
            return; // we are still waiting for someone to reload the game
        }
        d = (*d).next;
    }
    (*base).wait_reload = 0;
}

/// `int game_server::process_client_command(player_client *c)`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_process_client_command(this: *mut game_server, c: *mut c_void) -> c_int {
    let c = c as *mut player_client;
    let mut cmd: u8 = 0;
    if sock_read((*c).comm, addr_of_mut!(cmd) as *mut c_void, 1) != 1 {
        return 0;
    }
    match cmd {
        CLCMD_REQUEST_RESEND => {
            let mut tick: u8 = 0;
            if sock_read((*c).comm, addr_of_mut!(tick) as *mut c_void, 1) != 1 {
                return 0;
            }
            fprintf(
                stderr,
                b"request for resend tick %d (game cur=%d, pack=%d, last=%d)\n\0".as_ptr() as *const c_char,
                tick as c_int,
                (*base).current_tick as c_int,
                tick_received(addr_of!((*base).packet)) as c_int,
                tick_received(addr_of!((*base).last_packet)) as c_int,
            );
            if tick == tick_received(addr_of!((*base).last_packet)) {
                let pack = addr_of!((*base).last_packet);
                sock_write(
                    game_sock,
                    addr_of!((*pack).data) as *const c_void,
                    packet_size(pack) as c_int + packet_prefix_size(),
                    (*c).data_address,
                );
            }
            1
        }
        CLCMD_RELOAD_START => {
            if (*this).reload_state != 0 {
                // already in reload state, notify client ok to start reloading
                if sock_write((*c).comm, addr_of!(cmd) as *const c_void, 1, null_mut()) != 1 {
                    set_delete_me(c, true);
                }
            } else {
                set_need_reload_start_ok(c, true);
            }
            1
        }
        CLCMD_RELOAD_END => {
            set_wait_reload(c, false);
            1
        }
        CLCMD_UNJOIN => {
            sock_write((*c).comm, addr_of!(cmd) as *const c_void, 1, null_mut()); // don't care weither this works or not
            set_delete_me(c, true);
            if (*base).input_state == INPUT_COLLECTING {
                abuse_gserver_check_collection_complete(this);
            }
            0
        }
        _ => 0,
    }
}

/// `int game_server::process_net()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_process_net(this: *mut game_server) -> c_int {
    let mut ret = 0;
    // Any game data waiting?
    if ((*base).input_state == INPUT_COLLECTING || (*base).input_state == INPUT_RELOAD)
        && sock_ready_to_read(game_sock) != 0
    {
        let mut tmp: net_packet = core::mem::zeroed();
        let use_ = addr_of_mut!(tmp);
        let mut from: *mut c_void = null_mut();
        let bytes_received = sock_read_from(
            game_sock,
            addr_of_mut!((*use_).data) as *mut c_void,
            PACKET_MAX_SIZE,
            addr_of_mut!(from),
        );

        if !from.is_null() && bytes_received != 0 {
            // make sure we got a complete packet and the packet was not a previous game tick packet
            if bytes_received == packet_size(use_) as c_int + packet_prefix_size() {
                let rec_crc = get_checksum(use_);
                if rec_crc == calc_checksum(use_) {
                    let mut f = (*this).player_list;
                    let mut found: *mut player_client = null_mut();
                    while found.is_null() && !f.is_null() {
                        if has_joined(f) && addr_equal(from, (*f).data_address) != 0 {
                            found = f;
                        }
                        f = (*f).next;
                    }
                    if !found.is_null() {
                        if (*base).current_tick as c_int == tick_received(use_) as c_int {
                            if debug_at_least(DB_MINOR_EVENT) {
                                fprintf(stderr, b"(got data from %d)\0".as_ptr() as *const c_char, (*found).client_id);
                            }
                            if (*base).input_state != INPUT_RELOAD {
                                abuse_gserver_add_client_input(
                                    this,
                                    packet_data(use_) as *mut c_char,
                                    packet_size(use_) as c_int,
                                    found as *mut c_void,
                                );
                            }
                        } else if tick_received(use_) == tick_received(addr_of!((*base).last_packet)) {
                            if debug_at_least(DB_IMPORTANT_EVENT) {
                                fprintf(stderr, b"(sending old %d)\n\0".as_ptr() as *const c_char, tick_received(use_) as c_int);
                            }
                            // if they are sending stale data we need to send them the last packet so they can catchup
                            let pack = addr_of!((*base).last_packet);
                            sock_write(
                                game_sock,
                                addr_of!((*pack).data) as *const c_void,
                                packet_size(pack) as c_int + packet_prefix_size(),
                                (*found).data_address,
                            );
                        } else if debug_at_least(DB_MAJOR_EVENT) {
                            fprintf(
                                stderr,
                                b"received stale packet (got %d, expected %d)\n\0".as_ptr() as *const c_char,
                                tick_received(use_) as c_int,
                                (*base).current_tick as c_int,
                            );
                        }
                    } else if debug_at_least(DB_MAJOR_EVENT) {
                        fprintf(stderr, b"received data from unknown client\n\0".as_ptr() as *const c_char);
                        printf(b"from address \0".as_ptr() as *const c_char);
                        addr_print(from);
                        printf(b" first addr \0".as_ptr() as *const c_char);
                        addr_print((*(*this).player_list).data_address);
                        printf(b"\n\0".as_ptr() as *const c_char);
                    }
                } else {
                    fprintf(stderr, b"received packet with bad checksum\n\0".as_ptr() as *const c_char);
                }
            } else {
                fprintf(stderr, b"received incomplete packet\n\0".as_ptr() as *const c_char);
            }
        } else if from.is_null() {
            fprintf(stderr, b"received data and no from\n\0".as_ptr() as *const c_char);
        } else {
            fprintf(stderr, b"received 0 byte data\n\0".as_ptr() as *const c_char);
        }
        ret = 1;
        if !from.is_null() {
            delete_address(from);
        }
    }

    // Any client with commands?
    let mut c = (*this).player_list;
    while !c.is_null() {
        if sock_error((*c).comm) != 0
            || (sock_ready_to_read((*c).comm) != 0 && abuse_gserver_process_client_command(this, c as *mut c_void) == 0)
        {
            set_delete_me(c, true);
            abuse_gserver_check_collection_complete(this);
        } else {
            ret = 1;
        }
        c = (*c).next;
    }
    let _ = ret;
    1
}

/// `int game_server::input_missing()` is kept in shim/gserver.cc (returns 1).

/// `int game_server::end_reload(int disconnect)`: notify everyone you've reloaded the level (at server request)
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_end_reload(this: *mut game_server, disconnect: c_int) -> c_int {
    let mut c = (*this).player_list;
    prot_select(prot, 0);
    while !c.is_null() {
        if !delete_me(c) && wait_reload(c) {
            if disconnect != 0 {
                set_delete_me(c, true);
            } else {
                return 0;
            }
        }
        c = (*c).next;
    }
    c = (*this).player_list;
    while !c.is_null() {
        set_has_joined(c, true);
        c = (*c).next;
    }
    (*this).reload_state = 0;
    1
}

/// `int game_server::start_reload()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_start_reload(this: *mut game_server) -> c_int {
    let mut c = (*this).player_list;
    (*this).reload_state = 1;
    prot_select(prot, 0);
    while !c.is_null() {
        // if the client is already waiting for reload state to start, send ok
        if !delete_me(c) && need_reload_start_ok(c) {
            let cmd: u8 = CLCMD_RELOAD_START;
            if sock_write((*c).comm, addr_of!(cmd) as *const c_void, 1, null_mut()) != 1 {
                set_delete_me(c, true);
            }
            set_need_reload_start_ok(c, false);
        }
        set_wait_reload(c, true);
        c = (*c).next;
    }
    1
}

/// `int game_server::isa_client(int client_id)`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_isa_client(this: *mut game_server, client_id: c_int) -> c_int {
    if client_id == 0 {
        return 1;
    }
    let mut c = (*this).player_list;
    while !c.is_null() {
        if (*c).client_id == client_id {
            return 1;
        }
        c = (*c).next;
    }
    0
}

/// `int game_server::add_client(int type, net_socket *sock, net_address *from)`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_add_client(this: *mut game_server, ty: c_int, sock: *mut c_void, from: *mut c_void) -> c_int {
    if ty != CLIENT_ABUSE {
        return 0;
    }
    let cfg = main_net_cfg;
    if abuse_gserver_total_players(this) >= (*cfg).max_players as c_int {
        let too_many: u8 = 2;
        sock_write(sock, addr_of!(too_many) as *const c_void, 1, null_mut());
        return 0;
    }

    let reg: u8 = if registered != 0 { 1 } else { 0 };
    if sock_write(sock, addr_of!(reg) as *const c_void, 1, null_mut()) != 1 {
        return 0;
    }

    let our_port: u16 = ((*cfg).port as c_int + 1) as u16;
    let mut cport: u16 = 0;
    let mut name = [0u8; 256];
    let mut len: u8 = 0;
    let nkills: i16 = (*cfg).kills;

    if sock_read(sock, addr_of_mut!(len) as *mut c_void, 1) != 1
        || sock_read(sock, name.as_mut_ptr() as *mut c_void, len as c_int) != len as c_int
        || sock_read(sock, addr_of_mut!(cport) as *mut c_void, 2) != 2
        || sock_write(sock, addr_of!(our_port) as *const c_void, 2, null_mut()) != 2
        || sock_write(sock, addr_of!(nkills) as *const c_void, 2, null_mut()) != 2
    {
        return 0;
    }

    let mut f: c_int = -1;
    let mut i: c_int = 0;
    while f == -1 && i < MAX_JOINERS {
        if abuse_gserver_isa_client(this, i) == 0 {
            f = i;
            let mut j = (*base).join_list as *mut join_struct;
            while !j.is_null() {
                if (*j).client_id == i {
                    f = -1;
                }
                j = (*j).next;
            }
        }
        i += 1;
    }

    if f == -1 {
        return 0;
    }

    addr_set_port(from, cport as c_int);

    let client_id_wire: u16 = f as u16;
    if sock_write(sock, addr_of!(client_id_wire) as *const c_void, 2, null_mut()) != 2 {
        return 0;
    }
    let client_id = f as usize;

    let slot = join_array.add(client_id);
    (*slot).next = (*base).join_list as *mut join_struct;
    (*base).join_list = slot as *mut c_void;
    (*slot).client_id = client_id as c_int;
    strcpy((*slot).name.as_mut_ptr(), name.as_ptr() as *const c_char);
    (*this).player_list = abuse_gserver_new_player_client(f, sock, from, (*this).player_list) as *mut player_client;

    1
}

/// `int game_server::kill_slackers()`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_kill_slackers(this: *mut game_server) -> c_int {
    let mut c = (*this).player_list;
    while !c.is_null() {
        if wait_input(c) {
            set_delete_me(c, true);
        }
        c = (*c).next;
    }
    abuse_gserver_check_collection_complete(this);
    1
}

// ---- vtable, constructors, destructors, quit(), player_client new/delete, `new game_server` ----

extern "C" {
    #[link_name = "_Znwj"]
    fn gserver_op_new(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn gserver_op_delete(p: *mut c_void);
}

/// `game_server::game_server()` (C2 and C1 are the same body here)
#[export_name = "_ZN11game_serverC2Ev"]
pub unsafe extern "C" fn game_server_ctor_c2(this: *mut game_server) {
    abuse_gserver_ctor(this)
}
#[export_name = "_ZN11game_serverC1Ev"]
pub unsafe extern "C" fn game_server_ctor_c1(this: *mut game_server) {
    abuse_gserver_ctor(this)
}

/// `game_server::~game_server() { quit(); }` (game_handler's virtual destructor is empty)
#[export_name = "_ZN11game_serverD2Ev"]
pub unsafe extern "C" fn game_server_dtor_d2(this: *mut game_server) {
    abuse_gserver_quit(this);
}
#[export_name = "_ZN11game_serverD1Ev"]
pub unsafe extern "C" fn game_server_dtor_d1(this: *mut game_server) {
    abuse_gserver_quit(this);
}
#[export_name = "_ZN11game_serverD0Ev"]
pub unsafe extern "C" fn game_server_dtor_d0(this: *mut game_server) {
    abuse_gserver_quit(this);
    gserver_op_delete(this as *mut c_void);
}

/// `new game_server` (innet's game_handler factory): operator new, then the constructor.
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_new() -> *mut c_void {
    let p = gserver_op_new(core::mem::size_of::<game_server>() as u32) as *mut game_server;
    abuse_gserver_ctor(p);
    p as *mut c_void
}

/// `int game_server::quit()`, kept literal from gserver.c: the loop advances c and then deletes the new c, which
/// is the node after d (a baseline bug, recorded in PLAN.md); the loop then continues from that freed pointer.
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_quit(this: *mut game_server) -> c_int {
    let mut c = (*this).player_list;
    while !c.is_null() {
        c = (*c).next;
        abuse_gserver_delete_player_client(c as *mut c_void);
    }
    (*this).player_list = null_mut();
    1
}

/// `new game_server::player_client(id, comm, data_address, next)`
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_new_player_client(id: c_int, s: *mut c_void, a: *mut c_void, next: *mut player_client) -> *mut c_void {
    let p = gserver_op_new(core::mem::size_of::<player_client>() as u32) as *mut player_client;
    (*p).client_id = id;
    (*p).comm = s;
    (*p).data_address = a;
    (*p).next = next;
    // flags = 0; set_wait_input(1); comm->read_selectable()
    (*p).flags = 0;
    (*p).flags |= 4; // Wait_input
    sock_read_selectable(s);
    p as *mut c_void
}

/// `delete c` for a player_client: ~player_client (delete comm, delete data_address), then operator delete.
/// A NULL node is a no-op, as for C++ delete.
#[no_mangle]
pub unsafe extern "C" fn abuse_gserver_delete_player_client(c: *mut c_void) {
    if c.is_null() {
        return;
    }
    player_client_dtor(c as *mut player_client);
    gserver_op_delete(c);
}

/// `game_server::player_client::~player_client()`: the comm socket and the data address are deleted.
#[export_name = "_ZN11game_server13player_clientD1Ev"]
pub unsafe extern "C" fn player_client_dtor_d1(p: *mut player_client) {
    player_client_dtor(p)
}
#[export_name = "_ZN11game_server13player_clientD2Ev"]
pub unsafe extern "C" fn player_client_dtor_d2(p: *mut player_client) {
    player_client_dtor(p)
}
unsafe fn player_client_dtor(p: *mut player_client) {
    delete_socket((*p).comm);
    delete_address((*p).data_address);
}

// Itanium-named entry points for the members the C++ selftest harness (hl_selftest_gserver.c) calls. Each forwards
// to the port above; the vtable slots use the same functions.
#[export_name = "_ZN11game_server16add_client_inputEPciPNS_13player_clientE"]
pub unsafe extern "C" fn gs_add_client_input_x(this: *mut game_server, buf: *mut c_char, size: c_int, c: *mut c_void) {
    abuse_gserver_add_client_input(this, buf, size, c)
}
#[export_name = "_ZN11game_server10add_clientEiP10net_socketP11net_address"]
pub unsafe extern "C" fn gs_add_client_x(this: *mut game_server, ty: c_int, sock: *mut c_void, from: *mut c_void) -> c_int {
    abuse_gserver_add_client(this, ty, sock, from)
}
#[export_name = "_ZN11game_server16add_engine_inputEv"]
pub unsafe extern "C" fn gs_add_engine_input_x(this: *mut game_server) {
    abuse_gserver_add_engine_input(this)
}
#[export_name = "_ZN11game_server25check_collection_completeEv"]
pub unsafe extern "C" fn gs_check_collection_complete_x(this: *mut game_server) {
    abuse_gserver_check_collection_complete(this)
}
#[export_name = "_ZN11game_server17check_reload_waitEv"]
pub unsafe extern "C" fn gs_check_reload_wait_x(this: *mut game_server) {
    abuse_gserver_check_reload_wait(this)
}
#[export_name = "_ZN11game_server10end_reloadEi"]
pub unsafe extern "C" fn gs_end_reload_x(this: *mut game_server, disconnect: c_int) -> c_int {
    abuse_gserver_end_reload(this, disconnect)
}
#[export_name = "_ZN11game_server13input_missingEv"]
pub unsafe extern "C" fn gs_input_missing_x(_this: *mut game_server) -> c_int {
    1
}
#[export_name = "_ZN11game_server10isa_clientEi"]
pub unsafe extern "C" fn gs_isa_client_x(this: *mut game_server, client_id: c_int) -> c_int {
    abuse_gserver_isa_client(this, client_id)
}
#[export_name = "_ZN11game_server13kill_slackersEv"]
pub unsafe extern "C" fn gs_kill_slackers_x(this: *mut game_server) -> c_int {
    abuse_gserver_kill_slackers(this)
}
#[export_name = "_ZN11game_server22process_client_commandEPNS_13player_clientE"]
pub unsafe extern "C" fn gs_process_client_command_x(this: *mut game_server, c: *mut c_void) -> c_int {
    abuse_gserver_process_client_command(this, c)
}
#[export_name = "_ZN11game_server11process_netEv"]
pub unsafe extern "C" fn gs_process_net_x(this: *mut game_server) -> c_int {
    abuse_gserver_process_net(this)
}
#[export_name = "_ZN11game_server4quitEv"]
pub unsafe extern "C" fn gs_quit_x(this: *mut game_server) -> c_int {
    abuse_gserver_quit(this)
}
#[export_name = "_ZN11game_server12start_reloadEv"]
pub unsafe extern "C" fn gs_start_reload_x(this: *mut game_server) -> c_int {
    abuse_gserver_start_reload(this)
}
#[export_name = "_ZN11game_server13total_playersEv"]
pub unsafe extern "C" fn gs_total_players_x(this: *mut game_server) -> c_int {
    abuse_gserver_total_players(this)
}
#[export_name = "_ZN11game_server15game_start_waitEv"]
pub unsafe extern "C" fn gs_game_start_wait_x(this: *mut game_server) {
    abuse_gserver_game_start_wait(this)
}

/// game_server's vtable (ghandler.hpp order): game_server overrides every slot, so there are no new virtuals.
#[export_name = "_ZTV11game_server"]
pub static GAME_SERVER_VT: crate::ports::gclient::GameHandlerVt = crate::ports::gclient::GameHandlerVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    process_net: gs_process_net,
    add_engine_input: gs_add_engine_input,
    input_missing: gs_input_missing,
    start_reload: gs_start_reload,
    end_reload: gs_end_reload,
    add_client: gs_add_client,
    kill_slackers: gs_kill_slackers,
    quit: gs_quit,
    game_start_wait: gs_game_start_wait,
    d1: gs_d1,
    d0: gs_d0,
};

unsafe extern "C" fn gs_process_net(this: *mut c_void) -> c_int {
    abuse_gserver_process_net(this as *mut game_server)
}
unsafe extern "C" fn gs_add_engine_input(this: *mut c_void) {
    abuse_gserver_add_engine_input(this as *mut game_server)
}
/// `int game_server::input_missing()` returns 1 (the baseline C++ body).
unsafe extern "C" fn gs_input_missing(_this: *mut c_void) -> c_int {
    1
}
unsafe extern "C" fn gs_start_reload(this: *mut c_void) -> c_int {
    abuse_gserver_start_reload(this as *mut game_server)
}
unsafe extern "C" fn gs_end_reload(this: *mut c_void, disconnect: c_int) -> c_int {
    abuse_gserver_end_reload(this as *mut game_server, disconnect)
}
unsafe extern "C" fn gs_add_client(this: *mut c_void, ty: c_int, sock: *mut c_void, from: *mut c_void) -> c_int {
    abuse_gserver_add_client(this as *mut game_server, ty, sock, from)
}
unsafe extern "C" fn gs_kill_slackers(this: *mut c_void) -> c_int {
    abuse_gserver_kill_slackers(this as *mut game_server)
}
unsafe extern "C" fn gs_quit(this: *mut c_void) -> c_int {
    abuse_gserver_quit(this as *mut game_server)
}
unsafe extern "C" fn gs_game_start_wait(this: *mut c_void) {
    abuse_gserver_game_start_wait(this as *mut game_server)
}
unsafe extern "C" fn gs_d1(this: *mut c_void) {
    game_server_dtor_d2(this as *mut game_server)
}
unsafe extern "C" fn gs_d0(this: *mut c_void) {
    game_server_dtor_d0(this as *mut game_server)
}
