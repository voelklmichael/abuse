//! imlib/include/jwindow.hpp: class window_manager (no virtuals, members public).
use super::fonts::JCFont;
use super::image::{image, palette};
use super::jwindow::jwindow;
use core::ffi::c_void;

#[repr(C)]
pub struct window_manager {
    pub eh: *mut c_void, // event_handler *
    pub first: *mut jwindow,
    pub grab: *mut jwindow,
    pub screen: *mut image,
    pub mouse_pic: *mut image,
    pub mouse_save: *mut image,
    pub pal: *mut palette,
    pub hi: i32,
    pub med: i32,
    pub low: i32,
    pub bk: i32,
    pub key_state: [i32; 512],
    pub state: i32, // enum { inputing, dragging }
    pub drag_mousex: i32,
    pub drag_mousey: i32,
    pub frame_suppress: i32,
    pub drag_window: *mut jwindow,
    pub fnt: *mut JCFont,
    pub wframe_fnt: *mut JCFont,
}

layout_check!(abuse_layout_window_manager, window_manager,
    [eh, first, grab, screen, mouse_pic, mouse_save, pal, hi, med, low, bk, key_state, state,
     drag_mousex, drag_mousey, frame_suppress, drag_window, fnt, wframe_fnt]);
