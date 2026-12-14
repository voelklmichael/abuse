//! dev.hpp: class dev_controll (no virtuals). Fields in declaration order (public and private alike).
//! Pointers to classes that are not mirrored here are opaque `*mut c_void`.
#![allow(non_snake_case, dead_code)]
use crate::types::time_marker::time_marker;
use core::ffi::{c_char, c_void};

#[repr(C)]
pub struct dev_controll {
    pub edit_object: *mut c_void,
    pub selected_object: *mut c_void,
    pub ai_object: *mut c_void,
    pub search_object: *mut c_void,
    pub link_object: *mut c_void,
    pub edit_light: *mut c_void,
    pub selected_light: *mut c_void,
    pub pal_wins: *mut *mut c_void,
    pub pwin_list: *mut *mut c_char,
    pub total_pals: i32,
    pub state: i32,
    pub area_x1: i32,
    pub area_y1: i32,
    pub area_x2: i32,
    pub area_y2: i32,
    pub current_area: *mut c_void,
    pub last_area_click: time_marker,
    pub backw: *mut c_void,
    pub forew: *mut c_void,
    pub commandw: *mut c_void,
    pub modew: *mut c_void,
    pub omenu: *mut c_void,
    pub oedit: *mut c_void,
    pub ledit: *mut c_void,
    pub music_window: *mut c_void,
    pub pmenu: *mut c_void,
    pub show_menu: *mut c_void,
    pub lightw: *mut c_void,
    pub aiw: *mut c_void,
    pub ambw: *mut c_void,
    pub tbw: *mut c_void,
    pub area_win: *mut c_void,
    pub search_window: *mut c_void,
    pub memprof: *mut c_void,
    pub fg_w: i32,
    pub bg_w: i32,
    pub fg_scale: i32,
    pub bg_scale: i32,
    pub yellow: i32,
}

layout_check!(
    abuse_layout_dev_controll,
    dev_controll,
    [edit_object, selected_object, ai_object, search_object, link_object, edit_light, selected_light,
     pal_wins, pwin_list, total_pals, state, area_x1, area_y1, area_x2, area_y2, current_area,
     last_area_click, backw, forew, commandw, modew, omenu, oedit, ledit, music_window, pmenu, show_menu,
     lightw, aiw, ambw, tbw, area_win, search_window, memprof, fg_w, bg_w, fg_scale, bg_scale, yellow]
);
