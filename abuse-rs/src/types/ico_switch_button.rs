//! abuse/inc/gui.hpp: class ico_switch_button : public ifield (virtual => vptr at 0, sizeof 32).
//! Ctor, dtor and the virtual area/unlink/handle_event are in shim/gui.cc (forwarders); logic in ports/gui.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::ifield::ifield;

#[repr(C)]
pub struct ico_switch_button {
    pub base: ifield,
    pub blist: *mut ifield,
    pub cur_but: *mut ifield,
    pub act: i32,
}

layout_check!(abuse_layout_ico_switch_button, ico_switch_button,
    [blist, cur_but, act]);
