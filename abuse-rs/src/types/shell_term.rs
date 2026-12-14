//! abuse/inc/console.hpp: class shell_term : public console. Virtual prompt/execute => vptr at 0, console base at 4.
//! Its ctor and vtable stay in C++ (shim/console.cc); the methods are in ports/console.rs.
use super::console::console;
use core::ffi::c_void;

#[repr(C)]
pub struct shell_term {
    pub vptr: *const c_void,
    pub base: console,
    pub shcmd: [i8; 300],
}
layout_check!(abuse_layout_shell_term, shell_term, [shcmd]);
