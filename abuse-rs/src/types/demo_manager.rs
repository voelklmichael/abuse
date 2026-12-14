//! original/abuse/inc/demo.hpp: class demo_manager (no virtuals; i386 layout, 16 bytes).
//! state is `enum demo_state { NORMAL, RECORDING, PLAYING }` (4 bytes).
use crate::types::bfile::bFILE;
use core::ffi::c_void;

#[repr(C)]
pub struct demo_manager {
    pub initial_difficulty: *mut c_void,
    pub record_file: *mut bFILE,
    pub skip_next: i32,
    pub state: i32,
}

layout_check!(abuse_layout_demo_manager, demo_manager, [initial_difficulty, record_file, skip_next, state]);
