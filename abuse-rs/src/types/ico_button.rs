//! abuse/inc/gui.hpp: class ico_button : public ifield (virtual => vptr at 0, sizeof 64).
//! Its ctor, set_act_id and the virtual area/draw/handle_event are in shim/gui.cc (forwarders);
//! the logic is in ports/gui.rs. The C++ ctor does not initialise `act`.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::ifield::ifield;

#[repr(C)]
pub struct ico_button {
    pub base: ifield,
    pub up: i32,
    pub act: i32,
    pub u: i32,
    pub d: i32,
    pub ua: i32,
    pub da: i32,
    pub activate_id: i32,
    pub key: [i8; 16],
}

layout_check!(abuse_layout_ico_button, ico_button,
    [up, act, u, d, ua, da, activate_id, key]);
