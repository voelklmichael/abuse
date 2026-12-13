//! abuse/src/innet.c -- literal port of the network glue (net_init, the NF_* file calls, service_net_request,
//! request_server_entry, net_reload, get_inputs_from_server, become_server and the rest of the file).
//!
//! Globals with external linkage (base, local_base, comm_sock, game_sock, game_face, net_server, prot,
//! join_array, local_client_number) are defined here under their C++ names. Everything that is a `new`/`delete`
//! expression, a virtual call, an inline member of another engine class or a widget constructor goes through
//! shim/innet.cc (one-line forwards); the remaining out-of-line C++ functions are called by their mangled names.
//! Opaque C++ objects are `*mut c_void` on this side.
//!
//! Kept as in C++:
//! - net_init's `-min_players` branch reads argv[i+1] after an i++ without a bound check.
//! - request_server_entry and become_server delete game_sock / comm_sock without clearing them first.
//! - net_reload returns without closing the hold window when reload_start() fails.
//! - net_reload's `int st` loop over object_names has no effect and is not ported (the C++ compiler drops it too).
//! - lstl/lltl are the identity on this little-endian build.
#![allow(non_snake_case, non_upper_case_globals, dead_code)]
use core::ffi::{c_char, c_int, c_long, c_void};
use core::mem::{size_of, zeroed, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut, null_mut};

use crate::types::base_memory_struct::base_memory_struct;
use crate::types::event::event;
use crate::types::net_configuration::net_configuration;
use crate::types::net_packet::net_packet;
use crate::types::net_protocol::net_protocol;
use crate::types::simple_object::game_object;
use crate::types::time_marker::time_marker;
use crate::types::view::view;

// netface.hpp / netcfg.hpp / netdrv constants
const DEFAULT_COMM_PORT: c_int = 20202;
const MAX_JOINERS: usize = 32;
const INPUT_COLLECTING: i16 = 0;
const INPUT_PROCESSING: i16 = 1;
const INPUT_RELOAD: i16 = 2;
const CLIENT_NFS: u8 = 50;
const CLIENT_ABUSE: u8 = 51;
const CLIENT_CRC_WAITER: u8 = 52;
const CLIENT_LSF_WAITER: u8 = 53;
// net_configuration::state
const NET_SERVER: i32 = 1;
const NET_CLIENT: i32 = 2;
// net_protocol::debug_type
const DB_IMPORTANT_EVENT: i32 = 2;
// net_socket::socket_type
const SOCKET_SECURE: c_int = 0;
const SOCKET_FAST: c_int = 1;
const NET_CRC_FILENAME: &[u8] = b"#net_crc\0";
const NET_STARTFILE: &[u8] = b"netstart.spe\0";

#[repr(C)]
pub struct join_struct {
    pub client_id: c_int,
    pub name: [c_char; 100],
    pub next: *mut join_struct,
}
layout_check!(abuse_layout_join_struct, join_struct, [client_id, name, next]);

// ---- globals defined by innet.c
#[export_name = "base"]
pub static mut base: *mut base_memory_struct = null_mut();
#[export_name = "local_base"]
pub static mut local_base: base_memory_struct = unsafe { zeroed() };
#[export_name = "net_server"]
pub static mut net_server: *mut c_void = null_mut();
#[export_name = "prot"]
pub static mut prot: *mut net_protocol = null_mut();
#[export_name = "comm_sock"]
pub static mut comm_sock: *mut c_void = null_mut();
#[export_name = "game_sock"]
pub static mut game_sock: *mut c_void = null_mut();
#[export_name = "game_face"]
pub static mut game_face: *mut c_void = null_mut();
#[export_name = "local_client_number"]
pub static mut local_client_number: c_int = 0;
#[export_name = "join_array"]
pub static mut join_array: *mut join_struct = null_mut();

extern "C" {
    static mut stderr: *mut c_void;
    static mut registered: c_int;
    static mut lsf: [c_char; 256];
    static mut main_net_cfg: *mut net_configuration;
    static mut yres: c_int;
    static mut current_start_type: u16;
    static mut current_level: *mut c_void;
    static mut player_list: *mut view;
    static mut fman: *mut c_void;
    #[link_name = "_ZN12net_protocol5firstE"]
    static mut net_protocol_first: *mut net_protocol;

    fn fprintf(stream: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn printf(fmt: *const c_char, ...) -> c_int;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    fn atoi(s: *const c_char) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn unlink(path: *const c_char) -> c_int;
    fn exit(code: c_int) -> !;

    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut c_char) -> *mut c_char;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const c_char, ...) -> c_int;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: c_long, name: *const c_char) -> *mut c_void;
    #[link_name = "_Z9get_loginv"]
    fn get_login() -> *mut c_char;
    #[link_name = "_Z9set_loginPc"]
    fn set_login(name: *mut c_char);
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *mut c_char, perm: *mut c_char) -> *mut c_void;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> c_int;
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> c_int;
    #[link_name = "_Z6createillii"]
    fn create(ty: c_int, x: c_long, y: c_long, skip: c_int, aitype: c_int) -> *mut game_object;
    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_marker_ctor(this: *mut time_marker);
    #[link_name = "_ZN11time_marker8get_timeEv"]
    fn time_marker_get_time(this: *mut time_marker);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn time_marker_diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;

    // shim/innet.cc
    fn abuse_innet_new_net_configuration() -> *mut c_void;
    fn abuse_innet_new_file_manager(argc: c_int, argv: *mut *mut c_char, p: *mut net_protocol) -> *mut c_void;
    fn abuse_innet_delete_file_manager(f: *mut c_void);
    fn abuse_innet_fman_process_net(f: *mut c_void);
    fn abuse_innet_fman_set_default_fs(f: *mut c_void, a: *mut c_void);
    fn abuse_innet_fman_add_nfs_client(f: *mut c_void, s: *mut c_void);
    fn abuse_innet_fman_open(f: *mut c_void, filename: *mut *mut c_char, mode: *mut c_char) -> c_int;
    fn abuse_innet_fman_tell(f: *mut c_void, fd: c_int) -> c_long;
    fn abuse_innet_fman_seek(f: *mut c_void, fd: c_int, off: c_long) -> c_long;
    fn abuse_innet_fman_read(f: *mut c_void, fd: c_int, buf: *mut c_void, n: usize) -> c_int;
    fn abuse_innet_fman_close(f: *mut c_void, fd: c_int) -> c_long;
    fn abuse_innet_fman_file_size(f: *mut c_void, fd: c_int) -> c_long;
    fn abuse_innet_new_game_handler() -> *mut c_void;
    fn abuse_innet_new_game_server() -> *mut c_void;
    fn abuse_innet_new_game_client(s: *mut c_void, a: *mut c_void) -> *mut c_void;
    fn abuse_innet_delete_game_handler(g: *mut c_void);
    fn abuse_innet_gh_game_start_wait(g: *mut c_void);
    fn abuse_innet_gh_process_net(g: *mut c_void) -> c_int;
    fn abuse_innet_gh_add_client(g: *mut c_void, ty: c_int, s: *mut c_void, a: *mut c_void) -> c_int;
    fn abuse_innet_gh_start_reload(g: *mut c_void) -> c_int;
    fn abuse_innet_gh_end_reload(g: *mut c_void, disconnect: c_int) -> c_int;
    fn abuse_innet_gh_kill_slackers(g: *mut c_void) -> c_int;
    fn abuse_innet_gh_add_engine_input(g: *mut c_void);
    fn abuse_innet_gh_input_missing(g: *mut c_void) -> c_int;
    fn abuse_innet_delete_socket(s: *mut c_void);
    fn abuse_innet_delete_address(a: *mut c_void);
    fn abuse_innet_sock_read(s: *mut c_void, buf: *mut c_void, size: c_int, addr: *mut *mut c_void) -> c_int;
    fn abuse_innet_sock_write(s: *mut c_void, buf: *const c_void, size: c_int, addr: *mut c_void) -> c_int;
    fn abuse_innet_sock_ready_to_read(s: *mut c_void) -> c_int;
    fn abuse_innet_sock_read_selectable(s: *mut c_void);
    fn abuse_innet_sock_accept(s: *mut c_void, addr: *mut *mut c_void) -> *mut c_void;
    fn abuse_innet_addr_copy(a: *mut c_void) -> *mut c_void;
    fn abuse_innet_addr_set_port(a: *mut c_void, port: c_int);
    fn abuse_innet_proto_installed(p: *mut net_protocol) -> c_int;
    fn abuse_innet_proto_name(p: *mut net_protocol) -> *mut c_char;
    fn abuse_innet_proto_select(p: *mut net_protocol, block: c_int) -> c_int;
    fn abuse_innet_proto_cleanup(p: *mut net_protocol);
    fn abuse_innet_proto_set_debug(p: *mut net_protocol, level: c_int);
    fn abuse_innet_proto_get_node_address(p: *mut net_protocol, sn: *mut *mut c_char, port: c_int, force: c_int) -> *mut c_void;
    fn abuse_innet_proto_connect(p: *mut net_protocol, a: *mut c_void, ty: c_int) -> *mut c_void;
    fn abuse_innet_proto_create_listen(p: *mut net_protocol, port: c_int, ty: c_int) -> *mut c_void;
    fn abuse_innet_proto_start_notify(p: *mut net_protocol, port: c_int, data: *const c_void, len: c_int) -> *mut c_void;
    fn abuse_innet_new_level(w: c_int, h: c_int, name: *mut c_char) -> *mut c_void;
    fn abuse_innet_new_level_from(sd: *mut c_void, fp: *mut c_void, name: *mut c_char) -> *mut c_void;
    fn abuse_innet_delete_level(l: *mut c_void);
    fn abuse_innet_level_tick(l: *mut c_void) -> u32;
    fn abuse_innet_level_save(l: *mut c_void, name: *mut c_char, x: c_int);
    fn abuse_innet_level_random_start(l: *mut c_void, dist: c_int, exclude: *mut view) -> *mut game_object;
    fn abuse_innet_level_add_object(l: *mut c_void, o: *mut game_object);
    fn abuse_innet_level_add_object_after(l: *mut c_void, o: *mut game_object, who: *mut game_object);
    fn abuse_innet_new_view(o: *mut game_object, prev: *mut view, client_id: c_int) -> *mut view;
    fn abuse_innet_set_controller(o: *mut game_object, v: *mut view);
    fn abuse_innet_new_spec_directory(fp: *mut c_void) -> *mut c_void;
    fn abuse_innet_delete_spec_directory(sd: *mut c_void);
    fn abuse_innet_spec_find(sd: *mut c_void, name: *mut c_char) -> *mut c_void;
    fn abuse_innet_bfile_open_failure(fp: *mut c_void) -> c_int;
    fn abuse_innet_delete_bfile(fp: *mut c_void);
    fn abuse_innet_new_time_marker() -> *mut time_marker;
    fn abuse_innet_delete_time_marker(t: *mut time_marker);
    fn abuse_innet_show_help(st: *const c_char);
    fn abuse_innet_need_refresh();
    fn abuse_innet_reset_keymap();
    fn abuse_innet_write_crc_file(name: *const c_char) -> c_int;
    fn abuse_innet_new_window(x: c_int, y: c_int, w: c_int, h: c_int, f: *mut c_void, title: *mut c_char) -> *mut c_void;
    fn abuse_innet_close_window(j: *mut c_void);
    fn abuse_innet_flush_screen();
    fn abuse_innet_event_waiting() -> c_int;
    fn abuse_innet_get_event(ev: *mut event);
    fn abuse_innet_font_height() -> c_int;
    fn abuse_innet_new_info_field(x: c_int, y: c_int, w: c_int, text: *mut c_char, child: *mut c_void) -> *mut c_void;
    fn abuse_innet_new_button(x: c_int, y: c_int, id: c_int, text: *mut c_char, child: *mut c_void) -> *mut c_void;
    fn abuse_innet_const_net_disconnect() -> c_int;
    fn abuse_innet_const_ev_message() -> c_int;
    fn abuse_innet_event_message_id(ev: *mut event) -> c_int;
}

// ---- net_packet inline members (netface.hpp): size is a little-endian u16 at offset 0, data starts at 5
unsafe fn np_size(p: *const net_packet) -> u16 {
    core::ptr::read_unaligned(p as *const u16)
}
unsafe fn np_reset(p: *mut net_packet) {
    core::ptr::write_unaligned(p as *mut u16, 0);
}
unsafe fn np_data(p: *mut net_packet) -> *mut u8 {
    (p as *mut u8).add(5)
}
const PACKET_PREFIX_SIZE: usize = 5;

unsafe fn sock_write_all(s: *mut c_void, buf: *const c_void, n: c_int) -> c_int {
    abuse_innet_sock_write(s, buf, n, null_mut())
}

// ---- net_init
#[export_name = "_Z8net_initiPPc"]
pub unsafe extern "C" fn net_init(argc: c_int, argv: *mut *mut c_char) -> c_int {
    let mut x: c_int = 0;
    let mut db_level: c_int = 0;
    base = addr_of_mut!(local_base);
    local_client_number = 0;

    if main_net_cfg.is_null() {
        main_net_cfg = abuse_innet_new_net_configuration() as *mut net_configuration;
    }
    if registered == 0 {
        return 0;
    }

    let arg = |i: c_int| *argv.add(i as usize);
    let mut i: c_int = 1;
    while i < argc {
        let a = arg(i);
        if strcmp(a, b"-nonet\0".as_ptr() as *const c_char) == 0 {
            return 0;
        } else if strcmp(a, b"-port\0".as_ptr() as *const c_char) == 0 {
            if i == argc - 1 || sscanf(arg(i + 1), b"%d\0".as_ptr() as *const c_char, &mut x as *mut c_int) == 0 || x < 1 || x > 0x7fff {
                fprintf(stderr, b"bad value following -port, use 1..32000\n\0".as_ptr() as *const c_char);
                return 0;
            } else {
                (*main_net_cfg).port = x as u16;
            }
        } else if strcmp(a, b"-net\0".as_ptr() as *const c_char) == 0 && i < argc - 1 {
            i += 1;
            strcpy((*main_net_cfg).server_name.as_mut_ptr(), arg(i));
            (*main_net_cfg).state = NET_CLIENT;
        } else if strcmp(a, b"-ndb\0".as_ptr() as *const c_char) == 0 {
            if i == argc - 1 || sscanf(arg(i + 1), b"%d\0".as_ptr() as *const c_char, &mut x as *mut c_int) == 0 || x < 1 || x > 3 {
                fprintf(stderr, b"bad value following -ndb, use 1..3\n\0".as_ptr() as *const c_char);
                return 0;
            } else {
                db_level = x;
            }
        } else if strcmp(a, b"-server\0".as_ptr() as *const c_char) == 0 {
            (*main_net_cfg).state = NET_SERVER;
        } else if strcmp(a, b"-min_players\0".as_ptr() as *const c_char) == 0 {
            i += 1;
            let x = atoi(arg(i));
            if x >= 1 && x <= 8 {
                (*main_net_cfg).min_players = x as i8;
            } else {
                fprintf(stderr, b"bad value for min_players use 1..8\n\0".as_ptr() as *const c_char);
            }
        }
        i += 1;
    }

    // find a usable protocol from the installed list
    let mut n = net_protocol_first;
    let mut usable: *mut net_protocol = null_mut();
    while !n.is_null() {
        fprintf(
            stderr,
            b"Protocol %s : \0".as_ptr() as *const c_char,
            if abuse_innet_proto_installed(n) != 0 { b"Installed\0".as_ptr() } else { b"Not_installed\0".as_ptr() },
        );
        fprintf(stderr, b"%s\n\0".as_ptr() as *const c_char, abuse_innet_proto_name(n));
        if abuse_innet_proto_installed(n) != 0 {
            usable = n;
        }
        n = (*n).next;
    }

    if usable.is_null() {
        fprintf(stderr, b"No network protocols installed\n\0".as_ptr() as *const c_char);
        return 0;
    }
    prot = usable;
    abuse_innet_proto_set_debug(prot, db_level);
    if (*main_net_cfg).state == NET_SERVER {
        set_login((*main_net_cfg).name.as_mut_ptr());
    }

    comm_sock = null_mut();
    game_sock = null_mut();
    if (*main_net_cfg).state == NET_CLIENT {
        dprintf(
            b"Attempting to locate server %s, please wait\n\0".as_ptr() as *const c_char,
            (*main_net_cfg).server_name.as_ptr(),
        );
        let mut sn = (*main_net_cfg).server_name.as_mut_ptr();
        net_server = abuse_innet_proto_get_node_address(prot, &mut sn, DEFAULT_COMM_PORT, 0);
        if net_server.is_null() {
            dprintf(symbol_str(b"unable_locate\0".as_ptr() as *mut c_char));
            exit(0);
        }
        dprintf(b"Server located!  Please wait while data loads....\n\0".as_ptr() as *const c_char);
    }

    fman = abuse_innet_new_file_manager(argc, argv, prot);
    game_face = abuse_innet_new_game_handler();
    join_array = jmalloc((size_of::<join_struct>() * MAX_JOINERS) as c_long, b"join array\0".as_ptr() as *const c_char) as *mut join_struct;
    let b = &mut *base;
    b.join_list = null_mut();
    b.mem_lock = 0;
    b.calc_crcs = 0;
    b.get_lsf = 0;
    b.wait_reload = 0;
    b.need_reload = 0;
    b.input_state = INPUT_COLLECTING;
    b.current_tick = 0;
    np_reset(addr_of_mut!(b.packet));
    1
}

#[export_name = "_Z9net_startv"]
pub unsafe extern "C" fn net_start() -> c_int {
    (!main_net_cfg.is_null() && (*main_net_cfg).state == NET_CLIENT) as c_int
}

#[export_name = "_Z8kill_netv"]
pub unsafe extern "C" fn kill_net() -> c_int {
    if !game_face.is_null() {
        abuse_innet_delete_game_handler(game_face);
        game_face = null_mut();
    }
    if !join_array.is_null() {
        jfree(join_array as *mut c_void);
        join_array = null_mut();
    }
    if !game_sock.is_null() {
        abuse_innet_delete_socket(game_sock);
        game_sock = null_mut();
    }
    if !comm_sock.is_null() {
        abuse_innet_delete_socket(comm_sock);
        comm_sock = null_mut();
    }
    abuse_innet_delete_file_manager(fman);
    fman = null_mut();
    if !net_server.is_null() {
        abuse_innet_delete_address(net_server);
        net_server = null_mut();
    }
    if !prot.is_null() {
        abuse_innet_proto_cleanup(prot);
        prot = null_mut();
        1
    } else {
        0
    }
}

#[export_name = "_Z10net_uninitv"]
pub unsafe extern "C" fn net_uninit() {
    kill_net();
}

// ---- NF_* file server interface
#[export_name = "_Z18NF_set_file_serverP11net_address"]
pub unsafe extern "C" fn NF_set_file_server_addr(addr: *mut c_void) -> c_int {
    if !prot.is_null() {
        abuse_innet_fman_set_default_fs(fman, addr);
        let sock = abuse_innet_proto_connect(prot, addr, SOCKET_SECURE);
        if sock.is_null() {
            printf(b"set_file_server::connect failed\n\0".as_ptr() as *const c_char);
            return 0;
        }
        let mut cmd: u8 = CLIENT_CRC_WAITER;
        let failed_write = abuse_innet_sock_write(sock, addr_of!(cmd) as *const c_void, 1, null_mut()) != 1
            && printf(b"set_file_server::writefailed\n\0".as_ptr() as *const c_char) != 0;
        let failed_read = !failed_write && {
            abuse_innet_sock_read(sock, addr_of_mut!(cmd) as *mut c_void, 1, null_mut()) != 1
                && printf(b"set_file_server::read failed\n\0".as_ptr() as *const c_char) != 0
        };
        if failed_write || failed_read {
            abuse_innet_delete_socket(sock);
            return 0;
        }
        abuse_innet_delete_socket(sock);
        cmd as c_int
    } else {
        0
    }
}

#[export_name = "_Z18NF_set_file_serverPc"]
pub unsafe extern "C" fn NF_set_file_server_name(name: *mut c_char) -> c_int {
    if !prot.is_null() {
        let mut n = name;
        let addr = abuse_innet_proto_get_node_address(prot, &mut n, DEFAULT_COMM_PORT, 0);
        if !addr.is_null() {
            let ret = NF_set_file_server_addr(addr);
            abuse_innet_delete_address(addr);
            ret
        } else {
            0
        }
    } else {
        0
    }
}

#[export_name = "_Z12NF_open_filePcS_"]
pub unsafe extern "C" fn NF_open_file(mut filename: *mut c_char, mode: *mut c_char) -> c_int {
    if !prot.is_null() {
        abuse_innet_fman_open(fman, &mut filename, mode)
    } else {
        -2
    }
}

#[export_name = "_Z8NF_closei"]
pub unsafe extern "C" fn NF_close(fd: c_int) -> c_long {
    if !prot.is_null() {
        abuse_innet_fman_close(fman, fd)
    } else {
        0
    }
}

#[export_name = "_Z7NF_readiPvl"]
pub unsafe extern "C" fn NF_read(fd: c_int, buf: *mut c_void, size: c_long) -> c_long {
    if !prot.is_null() {
        abuse_innet_fman_read(fman, fd, buf, size as usize) as c_long
    } else {
        0
    }
}

#[export_name = "_Z13NF_filelengthi"]
pub unsafe extern "C" fn NF_filelength(fd: c_int) -> c_long {
    if !prot.is_null() {
        abuse_innet_fman_file_size(fman, fd)
    } else {
        0
    }
}

#[export_name = "_Z7NF_seekil"]
pub unsafe extern "C" fn NF_seek(fd: c_int, offset: c_long) -> c_long {
    if !prot.is_null() {
        abuse_innet_fman_seek(fman, fd, offset)
    } else {
        0
    }
}

#[export_name = "_Z7NF_telli"]
pub unsafe extern "C" fn NF_tell(fd: c_int) -> c_long {
    if !prot.is_null() {
        abuse_innet_fman_tell(fman, fd)
    } else {
        0
    }
}

// ---- service_net_request
#[export_name = "_Z19service_net_requestv"]
pub unsafe extern "C" fn service_net_request() {
    if prot.is_null() {
        return;
    }
    if abuse_innet_proto_select(prot, 0) != 0 {
        // anything happening net-wise?
        if !comm_sock.is_null() && abuse_innet_sock_ready_to_read(comm_sock) != 0 {
            // new connection?
            let mut addr: *mut c_void = null_mut();
            let new_sock = abuse_innet_sock_accept(comm_sock, &mut addr);
            if !new_sock.is_null() {
                let mut client_type: u8 = 0;
                if abuse_innet_sock_read(new_sock, addr_of_mut!(client_type) as *mut c_void, 1, null_mut()) != 1 {
                    abuse_innet_delete_address(addr);
                    abuse_innet_delete_socket(new_sock);
                } else {
                    match client_type {
                        CLIENT_NFS => {
                            abuse_innet_delete_address(addr);
                            abuse_innet_fman_add_nfs_client(fman, new_sock);
                        }
                        CLIENT_CRC_WAITER => {
                            abuse_innet_write_crc_file(NET_CRC_FILENAME.as_ptr() as *const c_char); // return 0 on failure
                            client_type = 1; // confirmation byte
                            abuse_innet_sock_write(new_sock, addr_of!(client_type) as *const c_void, 1, null_mut());
                            abuse_innet_delete_socket(new_sock); // done with this socket now
                            abuse_innet_delete_address(addr);
                        }
                        CLIENT_LSF_WAITER => {
                            let len = strlen(addr_of!(lsf) as *const c_char) as u8;
                            abuse_innet_sock_write(new_sock, addr_of!(len) as *const c_void, 1, null_mut());
                            abuse_innet_sock_write(new_sock, addr_of!(lsf) as *const c_void, len as c_int, null_mut());
                            abuse_innet_delete_socket(new_sock);
                            abuse_innet_delete_address(addr);
                        }
                        _ => {
                            if abuse_innet_gh_add_client(game_face, client_type as c_int, new_sock, addr) == 0 {
                                abuse_innet_delete_address(addr);
                                abuse_innet_delete_socket(new_sock);
                            }
                        }
                    }
                }
            }
        }
        if abuse_innet_gh_process_net(game_face) == 0 {
            abuse_innet_delete_game_handler(game_face);
            game_face = abuse_innet_new_game_handler();
        }
        abuse_innet_fman_process_net(fman);
    }
}

// ---- get_remote_lsf: filename should be 256 bytes
#[export_name = "_Z14get_remote_lsfP11net_addressPc"]
pub unsafe extern "C" fn get_remote_lsf(addr: *mut c_void, filename: *mut c_char) -> c_int {
    if !prot.is_null() {
        let sock = abuse_innet_proto_connect(prot, addr, SOCKET_SECURE);
        if sock.is_null() {
            return 0;
        }
        let mut ctype: u8 = CLIENT_LSF_WAITER;
        let mut len: u8 = 0;
        if abuse_innet_sock_write(sock, addr_of!(ctype) as *const c_void, 1, null_mut()) != 1
            || abuse_innet_sock_read(sock, addr_of_mut!(len) as *mut c_void, 1, null_mut()) != 1
            || len == 0
            || abuse_innet_sock_read(sock, filename as *mut c_void, len as c_int, null_mut()) != len as c_int
        {
            abuse_innet_delete_socket(sock);
            return 0;
        }
        abuse_innet_delete_socket(sock);
        1
    } else {
        0
    }
}

#[export_name = "_Z12server_checkv"]
pub unsafe extern "C" fn server_check() {}

// ---- request_server_entry: join a game in progress
#[export_name = "_Z20request_server_entryv"]
pub unsafe extern "C" fn request_server_entry() -> c_int {
    if prot.is_null() || main_net_cfg.is_null() {
        return 0;
    }
    if net_server.is_null() {
        return 0;
    }
    if !game_sock.is_null() {
        abuse_innet_delete_socket(game_sock);
    }
    dprintf(b"Joining game in progress, hang on....\n\0".as_ptr() as *const c_char);

    // this is used for fast game packet transmission
    game_sock = abuse_innet_proto_create_listen(prot, (*main_net_cfg).port as c_int + 1, SOCKET_FAST);
    if game_sock.is_null() {
        if !comm_sock.is_null() {
            abuse_innet_delete_socket(comm_sock);
        }
        comm_sock = null_mut();
        prot = null_mut();
        return 0;
    }
    abuse_innet_sock_read_selectable(game_sock);

    let sock = abuse_innet_proto_connect(prot, net_server, SOCKET_SECURE);
    if sock.is_null() {
        fprintf(stderr, b"unable to connect to server\n\0".as_ptr() as *const c_char);
        return 0;
    }

    let ctype: u8 = CLIENT_ABUSE;
    let mut port: u16 = ((*main_net_cfg).port as c_int + 1) as u16; // lstl(): identity here
    let mut cnum: u16 = 0;
    let mut reg: u8 = 0;

    // send server out game port, is the remote engine registered?
    if abuse_innet_sock_write(sock, addr_of!(ctype) as *const c_void, 1, null_mut()) != 1
        || abuse_innet_sock_read(sock, addr_of_mut!(reg) as *mut c_void, 1, null_mut()) != 1
    {
        abuse_innet_delete_socket(sock);
        return 0;
    }

    if reg == 2 {
        // too many players
        fprintf(stderr, symbol_str(b"max_players\0".as_ptr() as *mut c_char));
        abuse_innet_delete_socket(sock);
        return 0;
    }

    // make sure the two games are both registered or unregistered or sync problems will occur.
    if reg != 0 && registered == 0 {
        fprintf(stderr, symbol_str(b"net_not_reg\0".as_ptr() as *mut c_char));
        abuse_innet_delete_socket(sock);
        return 0;
    }
    if reg == 0 && registered != 0 {
        fprintf(stderr, symbol_str(b"server_not_reg\0".as_ptr() as *mut c_char));
        abuse_innet_delete_socket(sock);
        return 0;
    }

    let mut uname = [0 as c_char; 256];
    if !get_login().is_null() {
        strcpy(uname.as_mut_ptr(), get_login());
    } else {
        strcpy(uname.as_mut_ptr(), b"unknown\0".as_ptr() as *const c_char);
    }
    let mut len: u8 = (strlen(uname.as_ptr()) + 1) as u8;
    let mut nkills: i16 = 0;

    let ok = abuse_innet_sock_write(sock, addr_of!(len) as *const c_void, 1, null_mut()) == 1
        && abuse_innet_sock_write(sock, uname.as_ptr() as *const c_void, len as c_int, null_mut()) == len as c_int
        && abuse_innet_sock_write(sock, addr_of!(port) as *const c_void, 2, null_mut()) == 2
        && abuse_innet_sock_read(sock, addr_of_mut!(port) as *mut c_void, 2, null_mut()) == 2
        && abuse_innet_sock_read(sock, addr_of_mut!(nkills) as *mut c_void, 2, null_mut()) == 2
        && abuse_innet_sock_read(sock, addr_of_mut!(cnum) as *mut c_void, 2, null_mut()) == 2
        && cnum != 0; // read player number (cannot be 0 because 0 is server)
    if !ok {
        abuse_innet_delete_socket(sock);
        return 0;
    }

    // lstl(): identity here
    (*main_net_cfg).kills = nkills;
    let addr = abuse_innet_addr_copy(net_server);
    abuse_innet_addr_set_port(addr, port as c_int);

    abuse_innet_delete_game_handler(game_face);
    game_face = abuse_innet_new_game_client(sock, addr);
    abuse_innet_delete_address(addr);

    local_client_number = cnum as c_int;
    cnum as c_int
}

#[export_name = "_Z12reload_startv"]
pub unsafe extern "C" fn reload_start() -> c_int {
    if !prot.is_null() {
        abuse_innet_gh_start_reload(game_face)
    } else {
        0
    }
}

#[export_name = "_Z10reload_endv"]
pub unsafe extern "C" fn reload_end() -> c_int {
    if !prot.is_null() {
        abuse_innet_gh_end_reload(game_face, 0)
    } else {
        0
    }
}

// ---- net_reload: reload the level for the net game
#[export_name = "_Z10net_reloadv"]
pub unsafe extern "C" fn net_reload() {
    if prot.is_null() {
        return;
    }
    if !net_server.is_null() {
        if !current_level.is_null() {
            abuse_innet_delete_level(current_level);
        }

        if reload_start() == 0 {
            return;
        }

        // make sure server saves the file
        let mut fp: *mut c_void;
        loop {
            fp = open_file(NET_STARTFILE.as_ptr() as *mut c_char, b"rb\0".as_ptr() as *mut c_char);
            if abuse_innet_bfile_open_failure(fp) != 0 {
                abuse_innet_delete_bfile(fp);
                fp = null_mut();
            }
            if !fp.is_null() {
                break;
            }
        }

        let sd = abuse_innet_new_spec_directory(fp);
        let e = abuse_innet_spec_find(sd, b"Copyright 1995 Crack dot Com, All Rights reserved\0".as_ptr() as *mut c_char);
        if e.is_null() {
            abuse_innet_show_help(b"This level is missing copyright information, cannot load\n\0".as_ptr() as *const c_char);
            current_level = abuse_innet_new_level(100, 100, b"untitled\0".as_ptr() as *mut c_char);
            abuse_innet_need_refresh();
        } else {
            current_level = abuse_innet_new_level_from(sd, fp, NET_STARTFILE.as_ptr() as *mut c_char);
        }

        abuse_innet_delete_bfile(fp);
        base_current_tick_set(abuse_innet_level_tick(current_level) as u8);

        reload_end();
        abuse_innet_delete_spec_directory(sd);
    } else if !current_level.is_null() {
        let mut join_list = (*base).join_list as *mut join_struct;

        while !join_list.is_null() {
            // find last player, add one for pn
            let mut f: *mut view = player_list;
            while !f.is_null() && !(*f).next.is_null() {
                f = (*f).next;
            }
            let start_type = current_start_type as c_int;
            let o = create(start_type, 0, 0, 0, 0);
            let start = abuse_innet_level_random_start(current_level, 320, null_mut());
            if !start.is_null() {
                (*o).base.x = (*start).base.x;
                (*o).base.y = (*start).base.y;
            } else {
                (*o).base.x = 100;
                (*o).base.y = 100;
            }

            (*f).next = abuse_innet_new_view(o, null_mut(), (*join_list).client_id);
            strcpy((*(*f).next).name.as_mut_ptr(), (*join_list).name.as_ptr());
            abuse_innet_set_controller(o, (*f).next);

            if !start.is_null() {
                abuse_innet_level_add_object_after(current_level, o, start);
            } else {
                abuse_innet_level_add_object(current_level, o);
            }

            let v = (*f).next;
            (*v).cx1 = 5;
            (*v).cy1 = 5;
            (*v).cx2 = 319 - 5;
            (*v).cy2 = 199 - 5;
            join_list = (*join_list).next;
        }
        (*base).join_list = null_mut();
        abuse_innet_level_save(current_level, NET_STARTFILE.as_ptr() as *mut c_char, 1);
        (*base).mem_lock = 0;

        let btn = abuse_innet_new_button(
            frame_left(),
            frame_top() + abuse_innet_font_height() + 5,
            abuse_innet_const_net_disconnect(),
            symbol_str(b"slack\0".as_ptr() as *mut c_char),
            null_mut(),
        );
        let info = abuse_innet_new_info_field(
            frame_left(),
            frame_top(),
            0,
            symbol_str(b"resync\0".as_ptr() as *mut c_char),
            btn,
        );
        let j = abuse_innet_new_window(0, yres / 2, -1, -1, info, symbol_str(b"hold!\0".as_ptr() as *mut c_char));

        abuse_innet_flush_screen();
        if reload_start() == 0 {
            return;
        }

        // if someone missed the game tick with the RELOAD data in it, make sure they get it
        (*base).input_state = INPUT_RELOAD;

        // wait for all client to reload the level with the new players
        loop {
            service_net_request();
            if abuse_innet_event_waiting() != 0 {
                let mut ev: event = zeroed();
                loop {
                    abuse_innet_get_event(addr_of_mut!(ev));
                    if abuse_innet_event_message_id(addr_of_mut!(ev)) == abuse_innet_const_net_disconnect()
                        && ev.ty == abuse_innet_const_ev_message()
                    {
                        abuse_innet_gh_end_reload(game_face, 1);
                        (*base).input_state = INPUT_PROCESSING;
                    }
                    if abuse_innet_event_waiting() == 0 {
                        break;
                    }
                }
                abuse_innet_flush_screen();
            }
            if reload_end() != 0 {
                break;
            }
        }
        abuse_innet_close_window(j);
        unlink(NET_STARTFILE.as_ptr() as *const c_char);

        abuse_innet_reset_keymap();

        (*base).input_state = INPUT_COLLECTING;
    }
}

// base->current_tick = (x & 0xff)
unsafe fn base_current_tick_set(x: u8) {
    (*base).current_tick = x as i16;
}

#[export_name = "_Z13client_numberv"]
pub unsafe extern "C" fn client_number() -> c_int {
    local_client_number
}

#[export_name = "_Z18send_local_requestv"]
pub unsafe extern "C" fn send_local_request() {
    if !prot.is_null() {
        if !current_level.is_null() {
            (*base).current_tick = (abuse_innet_level_tick(current_level) & 0xff) as i16;
        }
        abuse_innet_gh_add_engine_input(game_face);
    } else {
        (*base).input_state = INPUT_PROCESSING;
    }
}

#[export_name = "_Z13kill_slackersv"]
pub unsafe extern "C" fn kill_slackers() {
    if !prot.is_null() && abuse_innet_gh_kill_slackers(game_face) == 0 {
        abuse_innet_delete_game_handler(game_face);
        game_face = abuse_innet_new_game_handler();
    }
}

// ---- get_inputs_from_server: wait for this tick's input, copy it into buf, return its size
#[export_name = "_Z22get_inputs_from_serverPh"]
pub unsafe extern "C" fn get_inputs_from_server(buf: *mut u8) -> c_int {
    if !prot.is_null() && (*base).input_state != INPUT_PROCESSING {
        // if input is not here, wait on it
        let mut start = MaybeUninit::<time_marker>::uninit();
        time_marker_ctor(start.as_mut_ptr());
        let start = start.as_mut_ptr();

        let mut total_retry: c_int = 0;
        let mut abort: *mut c_void = null_mut();

        while (*base).input_state != INPUT_PROCESSING {
            if prot.is_null() {
                (*base).input_state = INPUT_PROCESSING;
                return 1;
            }
            service_net_request();

            // if this is taking too long, the packet was probably lost, ask for it to be resent
            let mut now = MaybeUninit::<time_marker>::uninit();
            time_marker_ctor(now.as_mut_ptr());
            let now = now.as_mut_ptr();

            if time_marker_diff_time(now, start) > 0.05 {
                if DB_IMPORTANT_EVENT <= (*prot).debug_setting {
                    fprintf(stderr, b"(missed packet)\0".as_ptr() as *const c_char);
                }

                abuse_innet_gh_input_missing(game_face);
                time_marker_get_time(start);

                total_retry += 1;
                if total_retry == 12000 {
                    // 2 minutes and nothing
                    let btn = abuse_innet_new_button(
                        frame_left(),
                        frame_top() + abuse_innet_font_height() + 5,
                        abuse_innet_const_net_disconnect(),
                        symbol_str(b"slack\0".as_ptr() as *mut c_char),
                        null_mut(),
                    );
                    let info = abuse_innet_new_info_field(
                        frame_left(),
                        frame_top(),
                        0,
                        symbol_str(b"waiting\0".as_ptr() as *mut c_char),
                        btn,
                    );
                    abort = abuse_innet_new_window(
                        0,
                        yres / 2,
                        -1,
                        abuse_innet_font_height() * 4,
                        info,
                        symbol_str(b"Error\0".as_ptr() as *mut c_char),
                    );
                    abuse_innet_flush_screen();
                }
            }
            if !abort.is_null() && abuse_innet_event_waiting() != 0 {
                let mut ev: event = zeroed();
                loop {
                    abuse_innet_get_event(addr_of_mut!(ev));
                    if abuse_innet_event_message_id(addr_of_mut!(ev)) == abuse_innet_const_net_disconnect()
                        && ev.ty == abuse_innet_const_ev_message()
                    {
                        kill_slackers();
                        (*base).input_state = INPUT_PROCESSING;
                    }
                    if abuse_innet_event_waiting() == 0 {
                        break;
                    }
                }
                abuse_innet_flush_screen();
            }
        }

        if !abort.is_null() {
            abuse_innet_close_window(abort);
            abuse_innet_reset_keymap();
        }
    }

    let b = base;
    let total = PACKET_PREFIX_SIZE + np_size(addr_of!((*b).packet)) as usize;
    memcpy(
        (*b).last_packet.data.as_mut_ptr() as *mut c_void,
        (*b).packet.data.as_ptr() as *const c_void,
        total,
    );

    let size = np_size(addr_of!((*b).packet)) as c_int;
    memcpy(buf as *mut c_void, np_data(addr_of_mut!((*b).packet)) as *const c_void, size as usize);

    np_reset(addr_of_mut!((*b).packet));
    (*b).mem_lock = 0;

    size
}

// ---- become_server: this game becomes the server for the given player name
#[export_name = "_Z13become_serverPc"]
pub unsafe extern "C" fn become_server(name: *mut c_char) -> c_int {
    if !prot.is_null() && !main_net_cfg.is_null() {
        abuse_innet_delete_game_handler(game_face);

        if !comm_sock.is_null() {
            abuse_innet_delete_socket(comm_sock);
        }
        // this is used for incoming connections
        comm_sock = abuse_innet_proto_create_listen(prot, (*main_net_cfg).port as c_int, SOCKET_SECURE);
        if comm_sock.is_null() {
            prot = null_mut();
            return 0;
        }
        abuse_innet_sock_read_selectable(comm_sock);
        // should we define a new socket for notifiers?
        abuse_innet_proto_start_notify(prot, 0x9090, name as *const c_void, strlen(name) as c_int);

        if !game_sock.is_null() {
            abuse_innet_delete_socket(game_sock);
        }
        // this is used for fast game packet transmission
        game_sock = abuse_innet_proto_create_listen(prot, (*main_net_cfg).port as c_int + 1, SOCKET_FAST);
        if game_sock.is_null() {
            if !comm_sock.is_null() {
                abuse_innet_delete_socket(comm_sock);
            }
            comm_sock = null_mut();
            prot = null_mut();
            return 0;
        }
        abuse_innet_sock_read_selectable(game_sock);

        game_face = abuse_innet_new_game_server();
        local_client_number = 0;
        1
    } else {
        0
    }
}

#[export_name = "_Z14read_new_viewsv"]
pub unsafe extern "C" fn read_new_views() {}

#[export_name = "_Z16wait_min_playersv"]
pub unsafe extern "C" fn wait_min_players() {
    if !game_face.is_null() {
        abuse_innet_gh_game_start_wait(game_face);
    }
}

