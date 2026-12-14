//! stack.hpp: template grow_stack<T> { T **sdata; long son; } (instantiated with void and void*).
//! The GC stacks l_user_stack and l_ptr_stack use this layout (lisp_gc.c:19-20).
use core::ffi::c_void;

#[repr(C)]
pub struct grow_stack {
    pub sdata: *mut *mut c_void,
    pub son: i32,
}

layout_check!(abuse_layout_grow_stack, grow_stack, [sdata, son]);
