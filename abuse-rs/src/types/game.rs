//! abuse/inc/game.hpp: class game (no virtuals, so no vptr; sizeof 672). Only the constructor and
//! destructor are C++ (shim/game.cc); every method of game.c is in ports/game.rs.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use super::fonts::JCFont;
use super::jwindow::jwindow;
use super::view::view;

#[repr(C)]
pub struct game {
    pub fnt: *mut JCFont,
    pub finished: i32,
    pub bg_top: i32,
    pub fg_top: i32,
    pub bright_color: i32,
    pub med_color: i32,
    pub dark_color: i32,
    pub morph_bright_color: i32,
    pub morph_med_color: i32,
    pub morph_dark_color: i32,
    pub last_time: i32,
    pub fps: i32,
    pub mapname: [i8; 100],
    pub command: [i8; 200],
    pub help_text: [i8; 200],
    pub refresh: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub help_text_frames: i32,
    pub has_joystick: i32,
    pub no_delay: i32,
    pub top_menu: *mut jwindow,
    pub joy_win: *mut jwindow,
    pub last_input: *mut jwindow,
    pub game_font: *mut JCFont,
    pub keymap: [u8; 512 / 8],
    pub nplayers: i32,
    pub first_view: *mut view,
    pub old_view: *mut view,
    pub state: i32,
    pub zoom: i32,
}

layout_check!(
    abuse_layout_game,
    game,
    [fnt, finished, bg_top, fg_top, bright_color, med_color, dark_color, morph_bright_color, morph_med_color,
     morph_dark_color, last_time, fps, mapname, command, help_text, refresh, mousex, mousey, help_text_frames,
     has_joystick, no_delay, top_menu, joy_win, last_input, game_font, keymap, nplayers, first_view, old_view,
     state, zoom]
);
