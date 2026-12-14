//! abuse/src/help.c -- literal port of help_handle_event and draw_help.
use core::ffi::c_void;

// help.c:6-7 (globals defined here)
#[no_mangle]
pub static mut total_help_screens: i32 = 0;
#[no_mangle]
pub static mut help_screens: *mut i32 = core::ptr::null_mut();
// help.c:11  static int help_page=0;
static mut help_page: i32 = 0;

extern "C" {
    static mut the_game: *mut c_void;      // game*
    static mut main_net_cfg: *mut c_void;  // net_configuration*
    static mut screen: *mut c_void;        // image*
    static mut xres: u32;
    static mut yres: u32;
    static mut cash: u8;                   // cache_list cash (address only)
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut c_void;
    #[link_name = "_ZN4game4drawEi"]
    fn game_draw(this: *mut c_void, scene_mode: i32);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut c_void, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut c_void, screen: *mut c_void, x: i16, y: i16, transparent: i8);
}

// game.hpp:30,28  net_configuration enum (netcfg.hpp:9)  event.hpp:5  keys.hpp
const HELP_STATE: i32 = 2;
const RUN_STATE: i32 = 0;
const NET_SERVER: i32 = 1;
const NET_CLIENT: i32 = 2;
const EV_KEY: i32 = 4;
const JK_ESC: i32 = 27;
const JK_F1: i32 = 271;

/// `void draw_help()`  // help.c:17
#[export_name = "_Z9draw_helpv"]
pub unsafe extern "C" fn draw_help() {
    let im = cache_img(&raw mut cash as *mut c_void, *help_screens.add(help_page as usize));
    let w = abuse_image_width(im);
    let h = abuse_image_height(im);
    let x1 = (xres / 2).wrapping_sub((w / 2) as u32) as i32;
    let y1 = (yres / 2).wrapping_sub((h / 2) as u32) as i32;
    let x2 = x1.wrapping_add(w);
    let y2 = y1.wrapping_add(h);
    image_put_image(im, screen, x1 as i16, y1 as i16, 0);
    image_bar(screen, 0, 0, x1.wrapping_sub(1) as i16, yres as i16, 0);
    image_bar(screen, 0, 0, xres as i16, y1.wrapping_sub(1) as i16, 0);
    image_bar(screen, x2 as i16, y1 as i16, xres as i16, yres as i16, 0);
    image_bar(screen, x1 as i16, y2 as i16, x2 as i16, yres as i16, 0);
}

/// `void help_handle_event(event &ev)`  // help.c:33
#[export_name = "_Z17help_handle_eventR5event"]
pub unsafe extern "C" fn help_handle_event(ev: *mut c_void) {
    if !abuse_ev_window(ev).is_null() {
        return; // window!=NULL
    }
    let g = the_game;
    if abuse_game_state(g) != HELP_STATE {
        if abuse_ev_type(ev) == EV_KEY
            && (abuse_ev_key(ev) == b'h' as i32 || abuse_ev_key(ev) == b'?' as i32 || abuse_ev_key(ev) == JK_F1)
            && !help_screens.is_null()
        {
            let n = main_net_cfg;
            if n.is_null() || (abuse_netcfg_state(n) != NET_SERVER && abuse_netcfg_state(n) != NET_CLIENT) {
                abuse_game_set_state(g, HELP_STATE);
                help_page = 0;
            }
        }
    } else if abuse_ev_type(ev) == EV_KEY {
        if abuse_ev_key(ev) == JK_ESC || help_page >= total_help_screens.wrapping_sub(1) {
            abuse_game_set_state(g, RUN_STATE);
            game_draw(g, 0);
        } else {
            help_page = help_page.wrapping_add(1);
        }
    }
}

// ---- accessors (were shim/common/tramp_help.cc, PLAN 4.5) ----
use crate::types::event::event;
use crate::types::game::game;
use crate::types::image::image;
use crate::types::net_configuration::net_configuration;

#[no_mangle]
pub unsafe extern "C" fn abuse_ev_type(ev: *mut c_void) -> i32 { (*(ev as *mut event)).ty }
#[no_mangle]
pub unsafe extern "C" fn abuse_ev_key(ev: *mut c_void) -> i32 { (*(ev as *mut event)).key }
#[no_mangle]
pub unsafe extern "C" fn abuse_ev_window(ev: *mut c_void) -> *mut c_void { (*(ev as *mut event)).window }
#[no_mangle]
pub unsafe extern "C" fn abuse_game_state(g: *mut c_void) -> i32 { (*(g as *mut game)).state }
#[no_mangle]
pub unsafe extern "C" fn abuse_game_set_state(g: *mut c_void, s: i32) { (*(g as *mut game)).state = s; }
#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_state(n: *mut c_void) -> i32 { (*(n as *mut net_configuration)).state }
#[no_mangle]
pub unsafe extern "C" fn abuse_image_width(im: *mut c_void) -> i32 { (*(im as *mut image)).w as i32 }
#[no_mangle]
pub unsafe extern "C" fn abuse_image_height(im: *mut c_void) -> i32 { (*(im as *mut image)).h as i32 }
