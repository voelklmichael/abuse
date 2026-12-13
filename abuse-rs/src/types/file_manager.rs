//! abuse/src/net/unix/fileman.hpp: class file_manager and its nested classes nfs_client and remote_file.
//! file_manager has no virtual functions; its nested classes are plain members. The C++ side keeps the constructors
//! and destructors that only delete or close (shim/fileman.cc).
use core::ffi::{c_int, c_long, c_void};

#[repr(C)]
pub struct nfs_client {
    pub sock: *mut c_void,
    pub file_fd: c_int,
    pub size_to_read: c_long,
    pub size: c_long,
    pub next: *mut nfs_client,
}
layout_check!(abuse_layout_file_manager_nfs_client, nfs_client, [sock, file_fd, size_to_read, size, next]);

#[repr(C)]
pub struct remote_file {
    pub sock: *mut c_void,
    pub size: c_long,
    pub open_local: c_int,
    pub next: *mut remote_file,
}
layout_check!(abuse_layout_file_manager_remote_file, remote_file, [sock, size, open_local, next]);

#[repr(C)]
pub struct file_manager {
    pub default_fs: *mut c_void,
    pub no_security: c_int,
    pub nfs_list: *mut nfs_client,
    pub remote_list: *mut remote_file,
    pub proto: *mut c_void,
}
layout_check!(abuse_layout_file_manager, file_manager, [default_fs, no_security, nfs_list, remote_list, proto]);
