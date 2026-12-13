//! imlib/include/guistat.hpp: class gui_status_manager (virtual => vptr at 0). The ctor, vtable and the virtual
//! methods are C++ forwarders in shim/guistat.cc; the logic is in ports/guistat.rs.
use core::ffi::c_void;

#[repr(C)]
pub struct gui_status_manager {
    pub vptr: *const c_void,
    pub wm: *mut c_void,    // window_manager*
    pub title: [u8; 40],
    pub last_perc: i32,
    pub first: *mut c_void, // gui_status_node* (class private to guistat.c)
}

layout_check!(abuse_layout_gui_status_manager, gui_status_manager, [wm, title, last_perc, first]);
