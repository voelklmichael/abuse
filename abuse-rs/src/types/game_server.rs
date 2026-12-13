//! abuse/src/net/unix/gserver.hpp: class game_server (vptr, player_list, waiting_server_input, reload_state) and
//! its nested class player_client. The C++ side keeps the vtable (shim/gserver.cc).
use core::ffi::{c_int, c_void};

#[repr(C)]
pub struct player_client {
    pub flags: u8,
    pub comm: *mut c_void,
    pub client_id: c_int,
    pub data_address: *mut c_void,
    pub next: *mut player_client,
}
layout_check!(abuse_layout_game_server_player_client, player_client, [flags, comm, client_id, data_address, next]);

#[repr(C)]
pub struct game_server {
    pub vptr: *mut c_void,
    pub player_list: *mut player_client,
    pub waiting_server_input: c_int,
    pub reload_state: c_int,
}
layout_check!(abuse_layout_game_server, game_server, [player_list, waiting_server_input, reload_state]);
