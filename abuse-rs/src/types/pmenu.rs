//! imlib/include/pmenu.hpp: classes pmenu_item, psub_menu and pmenu (no virtuals; members private by default).
use super::jwindow::jwindow;
use super::window_manager::window_manager;
use core::ffi::c_char;

#[repr(C)]
pub struct pmenu_item {
    pub hotkey: i32,
    pub n: *mut c_char,
    pub on_off: *mut c_char,
    pub sub: *mut psub_menu,
    pub id: i32,
    pub xp: i32,
    pub next: *mut pmenu_item,
}

#[repr(C)]
pub struct psub_menu {
    pub first: *mut pmenu_item,
    pub next: *mut psub_menu,
    pub active: i32,
    pub wm: *mut window_manager,
    pub win: *mut jwindow,
}

#[repr(C)]
pub struct pmenu {
    pub wm: *mut window_manager,
    pub bar: *mut jwindow,
    pub top: *mut pmenu_item,
    pub active: *mut pmenu_item,
}

layout_check!(abuse_layout_pmenu_item, pmenu_item, [hotkey, n, on_off, sub, id, xp, next]);
layout_check!(abuse_layout_psub_menu, psub_menu, [first, next, active, wm, win]);
layout_check!(abuse_layout_pmenu, pmenu, [wm, bar, top, active]);
