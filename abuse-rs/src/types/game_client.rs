//! abuse/src/net/unix/gclient.hpp: class game_client : game_handler (virtual). Fields mirrored; the vtable and
//! the virtual methods stay in shim/gclient.cc.
use core::ffi::c_void;

#[repr(C)]
pub struct game_client {
    pub _vptr: *const c_void,
    pub client_sock: *mut c_void,
    pub wait_local_input: i32,
    pub server_data_port: *mut c_void,
}

layout_check!(abuse_layout_game_client, game_client, [client_sock, wait_local_input, server_data_port]);
