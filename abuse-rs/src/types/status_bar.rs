//! abuse/inc/sbar.hpp: class status_bar (no virtuals). Its ctor and the global `sbar` stay in C++ (shim/statbar.cc);
//! the methods are in ports/statbar.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::view::view;

pub const TOTAL_WEAPONS: usize = 8;

#[repr(C)]
pub struct status_bar {
    pub v: *mut view,
    pub need_rf: i8,
    pub changed_cursor: i8,
    pub icon_in_selection: i32,
    pub currently_selected_weapon: i32,
    pub bweap: [i32; TOTAL_WEAPONS],
    pub dweap: [i32; TOTAL_WEAPONS],
    pub sbar: i32,
    pub sbar_select: i32,
    pub sbar_numpad: i32,
    pub bnum: [i32; 30],
}

layout_check!(abuse_layout_status_bar, status_bar,
    [v, need_rf, changed_cursor, icon_in_selection, currently_selected_weapon, bweap, dweap, sbar, sbar_select, sbar_numpad, bnum]);
