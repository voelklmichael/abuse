//! abuse/src/net/unix/gclient.c -- literal port of game_client (gclient.hpp).
//!
//! The constructor, destructor and the virtual methods (process_net, input_missing, add_engine_input,
//! start_reload, end_reload, kill_slackers, quit) stay in shim/gclient.cc, which owns the vtable and forwards
//! to the `abuse_gclient_*` functions below. process_server_command is non-virtual and is exported under its
//! C++ name. Virtual calls on net_socket / net_address go through shim/common/tramp_gclient.cc.
//!
//! Notes on C++ behaviour kept as is:
//! - process_server_command: the default-branch-free `fprintf(stderr,"resending client packet %d to server\n")`
//!   has no argument (stderr only, not compared).
//! - process_net: `net_packet tmp` is uninitialised in C++; the port zero-fills it. The bytes read by the size and
//!   checksum tests are always filled by the read in the selftest inputs.
//! - the 3 s busy wait in process_server_command (time_marker loop) is kept.
//! - net_packet methods are inline in C++ (weak symbols); reimplemented here byte for byte (little endian,
//!   lstl/lltl are the identity on this build).
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};
use crate::types::base_memory_struct::base_memory_struct;
use crate::types::game_client::game_client;
use crate::types::net_configuration::net_configuration;
use crate::types::net_packet::net_packet;
use crate::types::net_protocol::net_protocol;
use crate::types::time_marker::time_marker;

// netface.hpp
const PACKET_MAX_SIZE: i32 = 1024;
const CLCMD_RELOAD_START: u8 = 2;
const CLCMD_RELOAD_END: u8 = 3;
const CLCMD_REQUEST_RESEND: u8 = 4;
const CLCMD_UNJOIN: u8 = 5;
const INPUT_COLLECTING: i16 = 0;
const INPUT_PROCESSING: i16 = 1;
// net_protocol::debug_type
const DB_IMPORTANT_EVENT: i32 = 2;
// net_configuration::state
const RESTART_SINGLE: i32 = 5;

extern "C" {
    static mut base: *mut base_memory_struct;
    static mut game_sock: *mut c_void;
    static mut prot: *mut net_protocol;
    static mut main_net_cfg: *mut net_configuration;
    static mut lsf: [c_char; 256];
    static mut start_running: i32;
    static mut stderr: *mut c_void;

    fn fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;

    #[link_name = "_Z8kill_netv"]
    fn kill_net() -> c_int;

    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_marker_ctor(this: *mut time_marker);
    #[link_name = "_ZN11time_marker8get_timeEv"]
    fn time_marker_get_time(this: *mut time_marker);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn time_marker_diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;

    // shim/common/tramp_gclient.cc
}

// ---- net_packet inline members (netface.hpp) ----

/// `unsigned short net_packet::packet_size()`
unsafe fn packet_size(p: *const net_packet) -> u16 {
    u16::from_le_bytes([(*p).data[0], (*p).data[1]])
}

fn packet_prefix_size() -> i32 {
    5
}

/// `unsigned char net_packet::tick_received()`
unsafe fn tick_received(p: *const net_packet) -> u8 {
    (*p).data[4]
}

/// `void net_packet::set_tick_received(unsigned char x)`
unsafe fn set_tick_received(p: *mut net_packet, x: u8) {
    (*p).data[4] = x;
}

/// `unsigned short net_packet::get_checksum()`
unsafe fn get_checksum(p: *const net_packet) -> u16 {
    u16::from_le_bytes([(*p).data[2], (*p).data[3]])
}

/// `unsigned short net_packet::calc_checksum()`
unsafe fn calc_checksum(p: *mut net_packet) -> u16 {
    let d = addr_of_mut!((*p).data) as *mut u8;
    (d.add(2) as *mut u16).write_unaligned(0);
    let size = packet_prefix_size() + packet_size(p) as i32;
    let mut c1: u8 = 0;
    let mut c2: u8 = 0;
    let mut i = 0;
    while i < size {
        c1 = c1.wrapping_add(*d.add(i as usize));
        c2 = c2.wrapping_add(c1);
        i += 1;
    }
    let cs: u16 = ((c1 as u16) << 8) | (c2 as u16);
    (d.add(2) as *mut u16).write_unaligned(cs);
    cs
}

// ---- game_client members ----

/// `int game_client::process_server_command()`  (gclient.c:14)
#[export_name = "_ZN11game_client22process_server_commandEv"]
pub unsafe extern "C" fn process_server_command(this: *mut game_client) -> c_int {
    let mut cmd: u8 = 0;
    if abuse_gclient_sock_read((*this).client_sock, addr_of_mut!(cmd) as *mut c_void, 1) != 1 {
        return 0;
    }
    match cmd {
        CLCMD_REQUEST_RESEND => {
            let mut tick: u8 = 0;
            if abuse_gclient_sock_read((*this).client_sock, addr_of_mut!(tick) as *mut c_void, 1) != 1 {
                return 0;
            }
            fprintf(stderr_ptr(),
                b"request for resend tick %d (game cur=%d, pack=%d, last=%d)\n\0".as_ptr() as *const c_char,
                tick as c_int,
                (*base).current_tick as c_int,
                tick_received(addr_of!((*base).packet)) as c_int,
                tick_received(addr_of!((*base).last_packet)) as c_int);

            if tick == tick_received(addr_of!((*base).packet)) && (*this).wait_local_input == 0 {
                fprintf(stderr_ptr(), b"resending client packet %d to server\n\0".as_ptr() as *const c_char);
                let pack = addr_of_mut!((*base).packet);
                abuse_gclient_sock_write(game_sock, addr_of!((*pack).data) as *const c_void,
                    packet_size(pack) as c_int + packet_prefix_size(), (*this).server_data_port);
                let mut now = time_marker { seconds: 0, micro_seconds: 0 };
                let mut start = time_marker { seconds: 0, micro_seconds: 0 };
                time_marker_ctor(&mut now);
                time_marker_ctor(&mut start);
                while time_marker_diff_time(&mut now, &mut start) < 3.0 {
                    time_marker_get_time(&mut now);
                }
            }
            1
        }
        _ => {
            fprintf(stderr_ptr(), b"unknown command from server %d\n\0".as_ptr() as *const c_char, cmd as c_int);
            0
        }
    }
}

#[inline]
unsafe fn stderr_ptr() -> *mut c_void {
    stderr
}

/// `int game_client::process_net()`  (gclient.c:72), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_process_net(this: *mut game_client) -> c_int {
    if abuse_gclient_sock_error((*this).client_sock) != 0 {
        return 0;
    }
    if abuse_gclient_sock_ready_to_read(game_sock) != 0 {
        // net_packet tmp: zero-filled here (uninitialised in C++; see the module note)
        let mut tmp = net_packet { data: [0u8; 1024] };
        let tmp_p = addr_of_mut!(tmp);
        let bytes_received = abuse_gclient_sock_read(game_sock, addr_of_mut!((*tmp_p).data) as *mut c_void,
            PACKET_MAX_SIZE);
        if bytes_received == packet_size(tmp_p) as c_int + packet_prefix_size() {
            let rec_crc = get_checksum(tmp_p);
            if rec_crc == calc_checksum(tmp_p) {
                if (*base).current_tick == tick_received(tmp_p) as i16 {
                    (*base).packet = tmp;
                    (*this).wait_local_input = 1;
                    (*base).input_state = INPUT_PROCESSING;
                }
            } else {
                fprintf(stderr_ptr(), b"received packet with bad checksum\n\0".as_ptr() as *const c_char);
            }
        } else {
            fprintf(stderr_ptr(), b"incomplete packet, read %d, should be %d\n\0".as_ptr() as *const c_char,
                bytes_received, packet_size(tmp_p) as c_int + packet_prefix_size());
        }
    }

    if abuse_gclient_sock_ready_to_read((*this).client_sock) != 0 {
        if process_server_command(this) == 0 {
            (*main_net_cfg).state = RESTART_SINGLE;
            start_running = 0;
            strcpy(addr_of_mut!(lsf) as *mut c_char, b"abuse.lsp\0".as_ptr() as *const c_char);
            (*this).wait_local_input = 1;
            (*base).input_state = INPUT_PROCESSING;
            return 0;
        }
    }
    1
}

/// `int game_client::input_missing()`  (gclient.c:118), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_input_missing(this: *mut game_client) -> c_int {
    if (*prot).debug_setting >= DB_IMPORTANT_EVENT {
        fprintf(stderr_ptr(), b"(resending %d)\n\0".as_ptr() as *const c_char,
            tick_received(addr_of!((*base).packet)) as c_int);
    }
    let pack = addr_of_mut!((*base).packet);
    abuse_gclient_sock_write(game_sock, addr_of!((*pack).data) as *const c_void,
        packet_size(pack) as c_int + packet_prefix_size(), (*this).server_data_port);
    1
}

/// `void game_client::add_engine_input()`  (gclient.c:136), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_add_engine_input(this: *mut game_client) {
    let pack = addr_of_mut!((*base).packet);
    (*base).input_state = INPUT_COLLECTING;
    (*this).wait_local_input = 0;
    set_tick_received(pack, (*base).current_tick as u8);
    calc_checksum(pack);
    abuse_gclient_sock_write(game_sock, addr_of!((*pack).data) as *const c_void,
        packet_size(pack) as c_int + packet_prefix_size(), (*this).server_data_port);
}

/// `int game_client::end_reload(int disconnect)`  (gclient.c:157), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_end_reload(this: *mut game_client, _disconnect: c_int) -> c_int {
    let mut cmd: u8 = CLCMD_RELOAD_END;
    if abuse_gclient_sock_write((*this).client_sock, addr_of_mut!(cmd) as *mut c_void, 1, null_mut()) != 1 {
        return 0;
    }
    1
}

/// `int game_client::start_reload()`  (gclient.c:164), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_start_reload(this: *mut game_client) -> c_int {
    let mut cmd: u8 = CLCMD_RELOAD_START;
    if abuse_gclient_sock_write((*this).client_sock, addr_of_mut!(cmd) as *mut c_void, 1, null_mut()) != 1 {
        return 0;
    }
    if abuse_gclient_sock_read((*this).client_sock, addr_of_mut!(cmd) as *mut c_void, 1) != 1 {
        return 0;
    }
    1
}

/// `int game_client::kill_slackers()`  (gclient.c:177), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_kill_slackers(_this: *mut game_client) -> c_int {
    if (*base).input_state == INPUT_COLLECTING {
        (*base).input_state = INPUT_PROCESSING;
    }
    kill_net();
    0
}

/// `int game_client::quit()`  (gclient.c:189), virtual, forwarded from shim/gclient.cc
#[no_mangle]
pub unsafe extern "C" fn abuse_gclient_quit(this: *mut game_client) -> c_int {
    let mut cmd: u8 = CLCMD_UNJOIN;
    if abuse_gclient_sock_write((*this).client_sock, addr_of_mut!(cmd) as *mut c_void, 1, null_mut()) != 1 {
        return 0;
    }
    if abuse_gclient_sock_read((*this).client_sock, addr_of_mut!(cmd) as *mut c_void, 1) != 1 {
        return 0;
    }
    1
}

/// `game_client::game_client(net_socket *client_sock, net_address *server_addr)` body  (gclient.c:~199);
/// the member initialiser `client_sock(client_sock)` is done by shim/gclient.cc.
#[export_name = "_ZN11game_clientC2EP10net_socketP11net_address"]
pub unsafe extern "C" fn abuse_gclient_ctor(this: *mut game_client, client_sock: *mut c_void, server_addr: *mut c_void) {
    // game_handler (no data) then game_client: the vptr, then the member initialiser client_sock(s)
    (*this)._vptr = GAME_CLIENT_VT.vptr();
    (*this).client_sock = client_sock;
    (*this).server_data_port = abuse_gclient_addr_copy(server_addr);
    abuse_gclient_sock_read_selectable((*this).client_sock);
    (*this).wait_local_input = 1;
}

/// `game_client::~game_client()` body: delete client_sock; delete server_data_port.
#[export_name = "_ZN11game_clientD2Ev"]
pub unsafe extern "C" fn abuse_gclient_dtor(this: *mut game_client) {
    abuse_gclient_delete_socket((*this).client_sock);
    abuse_gclient_delete_address((*this).server_data_port);
}

#[export_name = "_ZN11game_clientC1EP10net_socketP11net_address"]
pub unsafe extern "C" fn gclient_ctor_c1(this: *mut game_client, client_sock: *mut c_void, server_addr: *mut c_void) {
    abuse_gclient_ctor(this, client_sock, server_addr)
}

#[export_name = "_ZN11game_clientD1Ev"]
pub unsafe extern "C" fn gclient_dtor_d1(this: *mut game_client) {
    abuse_gclient_dtor(this)
}

// ---- game_client's vtable (ghandler.hpp:13-26 game_handler, then game_client's overrides). Slots: process_net,
// add_engine_input, input_missing, start_reload, end_reload, add_client, kill_slackers, quit, game_start_wait,
// ~game_handler (D1, D0). add_client and game_start_wait are game_handler's inline defaults (return 0; no-op).
#[repr(C)]
pub struct GameHandlerVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub process_net: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub add_engine_input: unsafe extern "C" fn(*mut c_void),
    pub input_missing: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub start_reload: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub end_reload: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    pub add_client: unsafe extern "C" fn(*mut c_void, c_int, *mut c_void, *mut c_void) -> c_int,
    pub kill_slackers: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub quit: unsafe extern "C" fn(*mut c_void) -> c_int,
    pub game_start_wait: unsafe extern "C" fn(*mut c_void),
    pub d1: unsafe extern "C" fn(*mut c_void),
    pub d0: unsafe extern "C" fn(*mut c_void),
}
unsafe impl Sync for GameHandlerVt {}
impl GameHandlerVt {
    pub fn vptr(&'static self) -> *const c_void {
        (self as *const GameHandlerVt as *const u8).wrapping_add(8) as *const c_void
    }
}

unsafe extern "C" fn gc_process_net(this: *mut c_void) -> c_int { abuse_gclient_process_net(this as *mut game_client) }
unsafe extern "C" fn gc_add_engine_input(this: *mut c_void) { abuse_gclient_add_engine_input(this as *mut game_client) }
unsafe extern "C" fn gc_input_missing(this: *mut c_void) -> c_int { abuse_gclient_input_missing(this as *mut game_client) }
unsafe extern "C" fn gc_start_reload(this: *mut c_void) -> c_int { abuse_gclient_start_reload(this as *mut game_client) }
unsafe extern "C" fn gc_end_reload(this: *mut c_void, disconnect: c_int) -> c_int { abuse_gclient_end_reload(this as *mut game_client, disconnect) }
unsafe extern "C" fn gc_add_client(_this: *mut c_void, _t: c_int, _sock: *mut c_void, _from: *mut c_void) -> c_int { 0 }
unsafe extern "C" fn gc_kill_slackers(this: *mut c_void) -> c_int { abuse_gclient_kill_slackers(this as *mut game_client) }
unsafe extern "C" fn gc_quit(this: *mut c_void) -> c_int { abuse_gclient_quit(this as *mut game_client) }
unsafe extern "C" fn gc_game_start_wait(_this: *mut c_void) {}
unsafe extern "C" fn gc_d1(this: *mut c_void) { abuse_gclient_dtor(this as *mut game_client) }
unsafe extern "C" fn gc_d0(this: *mut c_void) {
    abuse_gclient_dtor(this as *mut game_client);
    gclient_op_delete(this);
}
extern "C" {
    #[link_name = "_ZdlPv"]
    fn gclient_op_delete(p: *mut c_void);
}
#[export_name = "_ZTV11game_client"]
pub static GAME_CLIENT_VT: GameHandlerVt = GameHandlerVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    process_net: gc_process_net,
    add_engine_input: gc_add_engine_input,
    input_missing: gc_input_missing,
    start_reload: gc_start_reload,
    end_reload: gc_end_reload,
    add_client: gc_add_client,
    kill_slackers: gc_kill_slackers,
    quit: gc_quit,
    game_start_wait: gc_game_start_wait,
    d1: gc_d1,
    d0: gc_d0,
};

// ---- socket and address calls (formerly shim/common/tramp_gclient.cc): net_socket error (0), ready_to_read (1),
// write (3), read (4, the address argument defaults to NULL), read_selectable (8), deleting destructor (7);
// net_address copy (5) and operator delete.
unsafe fn abuse_gclient_sock_error(s: *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> c_int>(s, 0)(s)
}
unsafe fn abuse_gclient_sock_ready_to_read(s: *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> c_int>(s, 1)(s)
}
unsafe fn abuse_gclient_sock_read(s: *mut c_void, buf: *mut c_void, size: c_int) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, *mut c_void) -> c_int>(s, 4)(s, buf, size, core::ptr::null_mut())
}
unsafe fn abuse_gclient_sock_write(s: *mut c_void, buf: *const c_void, size: c_int, addr: *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *const c_void, c_int, *mut c_void) -> c_int>(s, 3)(s, buf, size, addr)
}
unsafe fn abuse_gclient_sock_read_selectable(s: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(s, 8)(s)
}
unsafe fn abuse_gclient_addr_copy(a: *mut c_void) -> *mut c_void {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void) -> *mut c_void>(a, 5)(a)
}
unsafe fn abuse_gclient_delete_socket(s: *mut c_void) {
    if !s.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(s, 7)(s) }
}
unsafe fn abuse_gclient_delete_address(a: *mut c_void) {
    if !a.is_null() { crate::ports::jmalloc::operator_delete(a) }
}
