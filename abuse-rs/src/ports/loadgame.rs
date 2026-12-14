//! abuse/src/loadgame.c -- literal port of load_number_icons, last_savegame_name, create_num_window,
//! get_save_spot, get_savegame_name, show_load_icon and load_game. The C++ objects created or destroyed here
//! (ico_button, image, bFILE) are built by the trampolines in shim/common/tramp_loadgame.cc; C++ methods
//! (window_manager, cache_list, JCFont, image, spec_directory) are called by their mangled names; the mirrors
//! used are types/image.rs, types/event.rs and types/specs.rs. Integer rules: `long` is i32; `xres`/`yres` are
//! `unsigned int`, so the comparisons and subtractions that mix them with int are done in u32 as g++ does.
//! C++ bugs kept: get_save_spot calls fclose(NULL) when the first probed slot is missing (crash in both builds);
//! load_game does not delete thumbnails at index >= total_saved; create_num_window with total_saved 0 would read
//! an uninitialised buts[0] in C++ (the Rust zero-fills it: not a reachable path in the game).
use core::ffi::{c_char, c_void};
use core::mem::MaybeUninit;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::event::event;
use crate::types::image::image;
use crate::types::spec_entry::spec_entry;
use crate::types::specs::spec_directory;

const MAX_SAVE_GAMES: i32 = 5;      // loadgame.c:11
const SPEC_IMAGE: u8 = 4;           // specs.hpp:15
const EV_SPURIOUS: i32 = 32;        // event.hpp
const EV_KEY: i32 = 4;              // event.hpp
const EV_MESSAGE: i32 = 1024;       // event.hpp
const EV_CLOSE_WINDOW: i32 = 256;   // event.hpp
const JK_ESC: i32 = 27;             // keys.hpp
const ID_LOAD_GAME_NUMBER: i32 = 3000;   // id.hpp
const ID_LOAD_GAME_PREVIEW: i32 = 3100;  // id.hpp
const ID_LOAD_PLAYER_GAME: i32 = 3200;   // id.hpp

/// `int last_save_game_number=0;`  // loadgame.c:12
#[no_mangle]
pub static mut last_save_game_number: i32 = 0;

/// `int save_buts[MAX_SAVE_GAMES*3];`  // loadgame.c:14
#[no_mangle]
pub static mut save_buts: [i32; 15] = [0; 15];

extern "C" {
    static mut eh: *mut c_void;             // game.c: window_manager *eh
    static mut the_game: *mut c_void;       // game.c: game *the_game
    static mut console_font: *mut c_void;   // JCFont *console_font
    static mut cash: u8;                    // cache.c: cache_list cash, only its address is used
    static mut xres: u32;                   // video.hpp: unsigned int xres, yres
    static mut yres: u32;
    static mut last_demo_mx: i32;           // demo.c: int last_demo_mx,last_demo_my,last_demo_mbut

    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;                  // jwindow.hpp
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut c_char) -> *mut c_char;   // dev.c
    #[link_name = "_Z9open_FILEPcS_"]
    fn open_file_c(filename: *mut c_char, mode: *mut c_char) -> *mut c_void;   // game.c (FILE*)
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(filename: *mut c_char, mode: *mut c_char) -> *mut c_void;     // specs.c (bFILE*)
    fn fclose(fp: *mut c_void) -> i32;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> i32;
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;

    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_list_reg(this: *mut c_void, filename: *mut c_char, name: *mut c_char, ty: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_list_img(this: *mut c_void, id: i32) -> *mut image;
    #[link_name = "_ZN10ico_button10set_act_idEi"]
    fn ico_button_set_act_id(this: *mut c_void, id: i32);
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn window_manager_new_window(this: *mut c_void, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *mut c_char) -> *mut c_void;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn window_manager_close_window(this: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn window_manager_flush_screen(this: *mut c_void);
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn window_manager_get_event(this: *mut c_void, ev: *mut event);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut c_void, screen: *mut image, x: i32, y: i32, st: *mut c_char, color: i32);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN14spec_directoryC1EP5bFILE"]
    fn spec_directory_ctor(this: *mut spec_directory, fp: *mut c_void);
    #[link_name = "_ZN14spec_directoryD1Ev"]
    fn spec_directory_dtor(this: *mut spec_directory);
    #[link_name = "_ZN14spec_directory4findEPc"]
    fn spec_directory_find(this: *mut spec_directory, name: *mut c_char) -> *mut spec_entry;

}

#[inline]
unsafe fn cash_ptr() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}

#[inline]
unsafe fn eh_ptr() -> *mut c_void {
    eh
}

/// `void load_number_icons()`  // loadgame.c:16
#[export_name = "_Z17load_number_iconsv"]
pub unsafe extern "C" fn load_number_icons() {
    let mut i: i32 = 0;
    while i < MAX_SAVE_GAMES * 3 {
        let mut name = [0 as c_char; 100];
        sprintf(name.as_mut_ptr(), b"nums%04d.pcx\0".as_ptr() as *const c_char, i + 1);
        save_buts[i as usize] = cache_list_reg(cash_ptr(), b"art/icons.spe\0".as_ptr() as *mut c_char,
                                               name.as_mut_ptr(), SPEC_IMAGE as i32, 1);
        i += 1;
    }
}

/// `void last_savegame_name(char *buf)`  // loadgame.c:30
#[export_name = "_Z18last_savegame_namePc"]
pub unsafe extern "C" fn last_savegame_name(buf: *mut c_char) {
    sprintf(buf, b"save%04d.spe\0".as_ptr() as *const c_char,
            last_save_game_number.wrapping_add(MAX_SAVE_GAMES - 1) % MAX_SAVE_GAMES + 1);
}

/// `jwindow *create_num_window(int mx, int total_saved, image **thumb_nails)`  // loadgame.c:36
#[export_name = "_Z17create_num_windowiiPP5image"]
pub unsafe extern "C" fn create_num_window(mx: i32, total_saved: i32, thumb_nails: *mut *mut image) -> *mut c_void {
    // C++ leaves buts[] uninitialised; only buts[0..total_saved) is ever read (except the total_saved==0 case, see above)
    let mut buts: [*mut c_void; MAX_SAVE_GAMES as usize] = [null_mut(); MAX_SAVE_GAMES as usize];
    let mut y: i32 = frame_top();
    let mut x: i32 = 0;
    let ih: i32 = abuse_loadgame_img_height(cache_list_img(cash_ptr(), save_buts[0]));
    let mut i: i32 = 0;
    while i < total_saved {
        if !thumb_nails.is_null() {
            while (*thumb_nails.add(x as usize)).is_null() {
                x += 1;
            }
        }
        let xs = x as usize;
        buts[i as usize] = abuse_loadgame_new_ico_button(frame_left(), y, ID_LOAD_GAME_NUMBER + x,
                                                         save_buts[xs * 3], save_buts[xs * 3],
                                                         save_buts[xs * 3 + 1], save_buts[xs * 3 + 2]);
        ico_button_set_act_id(buts[i as usize], ID_LOAD_GAME_PREVIEW + x);
        x += 1;
        i += 1;
        y = y.wrapping_add(ih);
    }

    let mut j: i32 = 0;
    while j < total_saved - 1 {
        abuse_loadgame_ico_set_next(buts[j as usize], buts[(j + 1) as usize]);
        j += 1;
    }

    // yres/2-(WINDOW_FRAME_TOP+ih*5)/2 is unsigned arithmetic (yres is unsigned int)
    let top = frame_top();
    let yv = (yres / 2).wrapping_sub((top.wrapping_add(ih.wrapping_mul(5)) / 2) as u32) as i32;
    window_manager_new_window(eh_ptr(), mx, yv, -1, -1, buts[0], null_mut())
}

/// `int get_save_spot()`  // loadgame.c:71
#[export_name = "_Z13get_save_spotv"]
pub unsafe extern "C" fn get_save_spot() -> i32 {
    let mut i: i32 = MAX_SAVE_GAMES;
    let mut last_free: i32 = 0;
    while i > 0 {
        let mut name = [0 as c_char; 20];
        sprintf(name.as_mut_ptr(), b"save%04d.spe\0".as_ptr() as *const c_char, i);
        let fp = open_file_c(name.as_mut_ptr(), b"rb\0".as_ptr() as *mut c_char);
        if !fp.is_null() {
            i = 0;
        } else {
            last_free = i;
            i -= 1;
        }
        fclose(fp);   // C++ bug kept: fclose(NULL) when the slot is missing
    }

    if last_free != 0 {
        return last_free;   // if there are any slots not created yet...
    }

    let w: i32 = abuse_loadgame_img_width(cache_list_img(cash_ptr(), save_buts[0]));
    let mut mx: i32 = last_demo_mx.wrapping_sub(w / 2);
    // mx+w+10>xres compares against an unsigned xres; mx=xres-w-10 is unsigned arithmetic
    if ((mx.wrapping_add(w).wrapping_add(10)) as u32) > xres {
        mx = xres.wrapping_sub(w as u32).wrapping_sub(10) as i32;
    }
    if mx < 0 {
        mx = 0;
    }

    let l_win = create_num_window(mx, MAX_SAVE_GAMES, null_mut());
    let mut ev: event = core::mem::zeroed();
    ev.ty = EV_SPURIOUS;
    let mut got_level: i32 = 0;
    let mut quit: i32 = 0;
    loop {
        window_manager_flush_screen(eh_ptr());
        window_manager_get_event(eh_ptr(), &mut ev);
        if ev.ty == EV_MESSAGE && ev.message_id >= ID_LOAD_GAME_NUMBER && ev.message_id < ID_LOAD_GAME_PREVIEW {
            got_level = ev.message_id - ID_LOAD_GAME_NUMBER + 1;
        }
        if ev.ty == EV_CLOSE_WINDOW && ev.window == l_win {
            quit = 1;
        }
        if !(got_level == 0 && quit == 0) {
            break;
        }
    }

    window_manager_close_window(eh_ptr(), l_win);
    abuse_loadgame_reset_keymap(the_game);
    got_level
}

/// `void get_savegame_name(char *buf)`  // loadgame.c:118
#[export_name = "_Z17get_savegame_namePc"]
pub unsafe extern "C" fn get_savegame_name(buf: *mut c_char) {
    let v = last_save_game_number;
    last_save_game_number = v.wrapping_add(1);
    sprintf(buf, b"save%04d.spe\0".as_ptr() as *const c_char, v % MAX_SAVE_GAMES + 1);
}

/// `int show_load_icon()`  // loadgame.c:136
#[export_name = "_Z14show_load_iconv"]
pub unsafe extern "C" fn show_load_icon() -> i32 {
    let mut i: i32 = 0;
    while i < MAX_SAVE_GAMES {
        let mut nm = [0 as c_char; 20];
        sprintf(nm.as_mut_ptr(), b"save%04d.spe\0".as_ptr() as *const c_char, i + 1);
        let fp = open_file(nm.as_mut_ptr(), b"rb\0".as_ptr() as *mut c_char);
        if abuse_loadgame_open_failure(fp) != 0 {
            abuse_loadgame_delete_bfile(fp);
        } else {
            abuse_loadgame_delete_bfile(fp);
            return 1;
        }
        i += 1;
    }
    0
}

/// `int load_game(int show_all, char *title)`  // loadgame.c:150
#[export_name = "_Z9load_gameiPc"]
pub unsafe extern "C" fn load_game(show_all: i32, title: *mut c_char) -> i32 {
    let mut total_saved: i32 = 0;
    let mut thumb_nails: [*mut image; MAX_SAVE_GAMES as usize] = [null_mut(); MAX_SAVE_GAMES as usize];
    let mut max_w: i32 = 160;
    let mut max_h: i32 = 100;
    memset(thumb_nails.as_mut_ptr() as *mut c_void, 0, core::mem::size_of_val(&thumb_nails));

    let mut first: *mut image = null_mut();

    let mut start_num: i32 = 0;
    while start_num < MAX_SAVE_GAMES {
        let mut name = [0 as c_char; 50];
        sprintf(name.as_mut_ptr(), b"save%04d.spe\0".as_ptr() as *const c_char, start_num + 1);
        let mut fail: i32 = 0;
        let fp = open_file(name.as_mut_ptr(), b"rb\0".as_ptr() as *mut c_char);
        if abuse_loadgame_open_failure(fp) != 0 {
            fail = 1;
        } else {
            let mut sd = MaybeUninit::<spec_directory>::uninit();
            spec_directory_ctor(sd.as_mut_ptr(), fp);
            let se = spec_directory_find(sd.as_mut_ptr(), b"thumb nail\0".as_ptr() as *mut c_char);
            if !se.is_null() && (*se).type_ == SPEC_IMAGE {
                let t = abuse_loadgame_new_image_spec(se, fp);
                thumb_nails[start_num as usize] = t;
                if abuse_loadgame_img_width(t) > max_w {
                    max_w = abuse_loadgame_img_width(t);
                }
                if abuse_loadgame_img_height(t) > max_h {
                    max_h = abuse_loadgame_img_height(t);
                }
                if first.is_null() {
                    first = t;
                }
                total_saved += 1;
            } else {
                fail = 1;
            }
            spec_directory_dtor(sd.as_mut_ptr());
        }
        if fail != 0 && show_all != 0 {
            let t = abuse_loadgame_new_image(160, 100);
            thumb_nails[start_num as usize] = t;
            image_clear(t, -1);
            jcfont_put_string(console_font, t, 0, 0, symbol_str(b"no_saved\0".as_ptr() as *mut c_char), -1);
            total_saved += 1;
            if first.is_null() {
                first = t;
            }
        }
        abuse_loadgame_delete_bfile(fp);
        start_num += 1;
    }

    if total_saved == 0 {
        return 0;
    }
    if total_saved > MAX_SAVE_GAMES {
        total_saved = MAX_SAVE_GAMES;
    }

    // C++ computes ih here (cash.img loads the icon); the value is unused in the live code
    let _ih: i32 = abuse_loadgame_img_height(cache_list_img(cash_ptr(), save_buts[0]));

    let l_win = create_num_window(0, total_saved, thumb_nails.as_mut_ptr());
    let preview = window_manager_new_window(eh_ptr(),
                                            abuse_loadgame_win_x(l_win).wrapping_add(abuse_loadgame_win_l(l_win)).wrapping_add(5),
                                            abuse_loadgame_win_y(l_win), max_w, max_h, null_mut(), title);
    image_put_image(first, abuse_loadgame_win_screen(preview),
                    abuse_loadgame_win_x1(preview) as i16, abuse_loadgame_win_y1(preview) as i16, 0);

    let mut ev: event = core::mem::zeroed();
    ev.ty = EV_SPURIOUS;
    let mut got_level: i32 = 0;
    let mut quit: i32 = 0;
    loop {
        window_manager_flush_screen(eh_ptr());
        window_manager_get_event(eh_ptr(), &mut ev);
        if ev.ty == EV_MESSAGE && ev.message_id >= ID_LOAD_GAME_NUMBER && ev.message_id < ID_LOAD_GAME_PREVIEW {
            got_level = ev.message_id - ID_LOAD_GAME_NUMBER + 1;
        }

        if ev.ty == EV_MESSAGE && ev.message_id >= ID_LOAD_GAME_PREVIEW && ev.message_id < ID_LOAD_PLAYER_GAME {
            let draw_num = ev.message_id - ID_LOAD_GAME_PREVIEW;
            abuse_loadgame_win_clear(preview);
            image_put_image(thumb_nails[draw_num as usize], abuse_loadgame_win_screen(preview),
                            abuse_loadgame_win_x1(preview) as i16, abuse_loadgame_win_y1(preview) as i16, 0);
        }

        if ev.ty == EV_CLOSE_WINDOW || (ev.ty == EV_KEY && ev.key == JK_ESC) {
            quit = 1;
        }
        if !(got_level == 0 && quit == 0) {
            break;
        }
    }

    window_manager_close_window(eh_ptr(), l_win);
    window_manager_close_window(eh_ptr(), preview);

    let mut i: i32 = 0;
    while i < total_saved {
        if !thumb_nails[i as usize].is_null() {
            abuse_loadgame_delete_image(thumb_nails[i as usize]);
        }
        i += 1;
    }

    got_level
}

// ---- accessors (loadgame.cc: window and image size reads moved from shim/common/tramp_loadgame.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_img_height(im: *mut image) -> i32 { (*(im as *mut crate::types::image::image)).h as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_img_width(im: *mut image) -> i32 { (*(im as *mut crate::types::image::image)).w as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_win_l(j: *mut c_void) -> i32 { (*(j as *mut crate::types::jwindow::jwindow)).l }

#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_win_screen(j: *mut c_void) -> *mut image { (*(j as *mut crate::types::jwindow::jwindow)).screen }

#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_win_x(j: *mut c_void) -> i32 { (*(j as *mut crate::types::jwindow::jwindow)).x }

#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_win_x1(j: *mut c_void) -> i32 { frame_left() }

#[no_mangle]
pub unsafe extern "C" fn abuse_loadgame_win_y(j: *mut c_void) -> i32 { (*(j as *mut crate::types::jwindow::jwindow)).y }

// ---- operations formerly in shim/common/tramp_loadgame.cc.
extern "C" {
    #[link_name = "_ZN10ico_buttonC1EiiiiiiiP6ifieldiPc"]
    fn loadgame_ico_button_ctor(this: *mut c_void, x: i32, y: i32, id: i32, up: i32, down: i32, upa: i32, downa: i32, next: *mut c_void, act_id: i32, help_key: *mut c_char);
    #[link_name = "_ZN5imageC1EP10spec_entryP5bFILE"]
    fn loadgame_image_ctor_spec(this: *mut c_void, se: *mut spec_entry, fp: *mut crate::types::bfile::bFILE);
    #[link_name = "_ZN5image3barEssssh"]
    fn loadgame_image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
}
/// `new ico_button(x, y, id, up, down, upa, downa, NULL)`.
unsafe fn abuse_loadgame_new_ico_button(x: i32, y: i32, id: i32, up: i32, down: i32, upa: i32, downa: i32) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::ico_button::ico_button>() as u32);
    loadgame_ico_button_ctor(p, x, y, id, up, down, upa, downa, null_mut(), -1, null_mut());
    p
}
/// `((ico_button *)a)->next = (ifield *)b`: ifield is the primary base at offset 0.
unsafe fn abuse_loadgame_ico_set_next(a: *mut c_void, b: *mut c_void) {
    (*(a as *mut crate::types::ifield::ifield)).next = b as *mut crate::types::ifield::ifield;
}
unsafe fn abuse_loadgame_open_failure(f: *mut c_void) -> i32 {
    crate::ports::specs::abuse_bfile_open_failure(f as *mut crate::types::bfile::bFILE)
}
unsafe fn abuse_loadgame_delete_bfile(f: *mut c_void) {
    crate::ports::specs::abuse_bfile_delete(f as *mut crate::types::bfile::bFILE)
}
/// `new image(w, h)`.
unsafe fn abuse_loadgame_new_image(w: i16, h: i16) -> *mut image {
    crate::ports::image::abuse_new_image(w, h)
}
/// `new image(se, fp)`.
unsafe fn abuse_loadgame_new_image_spec(se: *mut spec_entry, fp: *mut c_void) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32);
    loadgame_image_ctor_spec(p, se, fp as *mut crate::types::bfile::bFILE);
    p as *mut image
}
/// `delete im` on an image: deleting destructor (vtable slot 2).
unsafe fn abuse_loadgame_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im as *mut c_void, 2)(im as *mut c_void) }
}
/// game::reset_keymap() is inline: memset(keymap, 0, sizeof keymap).
unsafe fn abuse_loadgame_reset_keymap(g: *mut c_void) {
    (*(g as *mut crate::types::game::game)).keymap = [0; 64];
}
/// `j->clear()`: screen->bar(x1(), y1(), x2(), y2(), 0) with the jwindow frame geometry (jwindow.hpp).
unsafe fn abuse_loadgame_win_clear(j: *mut c_void) {
    let w = j as *mut crate::types::jwindow::jwindow;
    let x1 = crate::ports::jwindow::frame_left() as i16;
    let y1 = crate::ports::jwindow::frame_top() as i16;
    let x2 = ((*w).l - crate::ports::jwindow::frame_right() - 1) as i16;
    let y2 = ((*w).h - crate::ports::jwindow::frame_bottom() - 1) as i16;
    loadgame_image_bar((*w).screen, x1, y1, x2, y2, 0);
}
/// `j->y1()`: the frame top.
unsafe fn abuse_loadgame_win_y1(_j: *mut c_void) -> i32 {
    crate::ports::jwindow::frame_top()
}
