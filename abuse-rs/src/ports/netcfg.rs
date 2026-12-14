//! abuse/src/netcfg.c -- literal port of class net_configuration (ctor, restart_state, notify_reset,
//! cfg_error, confirm_inputs(input_manager*), error, center_ifield, get_options, input) and main_net_cfg.
//! The class keeps its C1/C2 symbols as Rust functions; `new`/`delete` of the widgets, virtual calls
//! (ifield::area/read, net_address and net_protocol methods, bFILE::open_failure/delete) and inline
//! accessors (image width/height, JCFont, window_manager::font/black/...) go through
//! shim/common/tramp_netcfg.cc. Non-virtual out-of-line members are called by their mangled names.
//! Notes:
//! - g++ evaluates call arguments right to left: `symbol_str("input_error")` is evaluated before the
//!   `symbol_str("ok_button")` of the nested button (cfg_error), and the same order is kept everywhere.
//! - Integer expressions with `strlen(..)*width/2` are unsigned in C++ (size_t); reproduced with u32.
//! - Preserved C++ bugs: input() deletes game_addr[join_game] `total_games` times (double free when more
//!   than one game was found); the `sprintf` into str[100] and strcpy into name/server_name/game_name
//!   do not check lengths; input() reads `name` after find_address without checking it was written.
//! - No x87 code: the only double is diff_time(), compared with 0.5 and 3; a value that differs from the
//!   C++ unrounded st(0) would have to lie within one ulp of those constants, which microsecond clocks
//!   cannot produce (checked by reading netcfg.o: the compare uses fcomp on st(0)).
//! - Review-only: input() (it needs a live net_protocol: prot is NULL in the self-test and the code calls
//!   prot->reset_find_list() unconditionally), the joining branch and the NET_SERVER/NET_SINGLE returns.
use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use crate::ports::fileman::vfn;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::event::event;
use crate::types::ifield::ifield;
use crate::types::input_manager::input_manager;
use crate::types::net_configuration::net_configuration;
use crate::types::time_marker::time_marker;

type P = *mut c_void;

macro_rules! c {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *mut i8
    };
}

// netcfg.c enum (values are sequential from 1; NET_GAME is explicit)
const NET_OK: i32 = 1;
const NET_CANCEL: i32 = 2;
const NET_SERVER_NAME: i32 = 3;
const NET_NAME: i32 = 4;
const NET_PORT: i32 = 5;
const NET_SERVER_PORT: i32 = 6;
const NET_MAX: i32 = 7;
const NET_MIN: i32 = 8;
const NET_KILLS: i32 = 9;
const CFG_ERR_OK: i32 = 10;
const NET_SERVER: i32 = 11;
const NET_CLIENT: i32 = 12;
const NET_SINGLE: i32 = 13;
const NET_GAME: i32 = 400;
const MIN_1: i32 = 401;
const MIN_2: i32 = 402;
const MIN_3: i32 = 403;
const MIN_4: i32 = 404;
const MIN_5: i32 = 405;
const MIN_6: i32 = 406;
const MIN_7: i32 = 407;
const MIN_8: i32 = 408;
const MAX_2: i32 = 409;
const MAX_3: i32 = 410;
const MAX_4: i32 = 411;
const MAX_5: i32 = 412;
const MAX_6: i32 = 413;
const MAX_7: i32 = 414;
const MAX_8: i32 = 415;
const LVL_2: i32 = 416;
const LVL_4: i32 = 417;
const LVL_8: i32 = 418;
const LEVEL_BOX: i32 = 419;
const MAX_GAMES: i32 = 9;

// net_configuration::state
const SINGLE_PLAYER: i32 = 0;
const SERVER: i32 = 1;
const CLIENT: i32 = 2;
const RESTART_SERVER: i32 = 3;
const RESTART_CLIENT: i32 = 4;
const RESTART_SINGLE: i32 = 5;

// event.hpp / keys.hpp / specs.hpp
const EV_MOUSE_MOVE: i32 = 1;
const EV_KEY: i32 = 4;
const EV_CLOSE_WINDOW: i32 = 256;
const EV_MESSAGE: i32 = 1024;
const JK_ESC: i32 = 27;
const JK_ENTER: i32 = 13;
const SPEC_IMAGE: i32 = 4;
const DEFAULT_PORT: u16 = 20202;
const NET_FIND_ID: i32 = 0x9090; // the id input() asks find_address for

extern "C" {
    #[link_name = "_Z10symbol_strPc"]
    fn symbol_str(name: *mut i8) -> *mut i8;
    #[link_name = "_Z9get_loginv"]
    fn get_login() -> *mut i8;
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(name: *mut i8, mode: *mut i8) -> P;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: P, x: i32, y: i32, l: i32, h: i32, fields: P, name: *mut i8) -> P;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: P, j: P);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: P);
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn wm_get_event(this: P, ev: *mut event);
    #[link_name = "_ZN5image4copyEv"]
    fn image_copy(this: P) -> P;
    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: P, dir: *mut i8, name: *mut i8, ty: i32, keep: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: P, id: i32) -> P;
    #[link_name = "_ZN13input_managerC1EP5imageP14window_managerP6ifield"]
    fn im_ctor(this: P, screen: P, wm: P, first: P);
    #[link_name = "_ZN13input_managerD1Ev"]
    fn im_dtor(this: P);
    #[link_name = "_ZN13input_manager19allow_no_selectionsEv"]
    fn im_allow_no_selections(this: P);
    #[link_name = "_ZN13input_manager13clear_currentEv"]
    fn im_clear_current(this: P);
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: P, buf: P, count: u32) -> i32;
    #[link_name = "_ZN11time_markerC1Ev"]
    fn tm_ctor(this: P);
    #[link_name = "_ZN11time_marker8get_timeEv"]
    fn tm_get_time(this: P);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn tm_diff_time(this: P, other: P) -> f64;
    fn sprintf(buf: *mut i8, fmt: *const i8, ...) -> i32;
    fn sscanf(s: *const i8, fmt: *const i8, ...) -> i32;
    fn strlen(s: *const i8) -> u32;
    fn strcpy(dst: *mut i8, src: *const i8) -> *mut i8;
    fn strstr(haystack: *const i8, needle: *const i8) -> *mut i8;
    static mut screen: P;
    static mut eh: P;
    static mut prot: P;
    static xres: u32;
    static yres: u32;
    static mut start_running: i32;
    static mut lsf: [i8; 256];
    static mut game_name: [i8; 50];
    static mut white_light: *mut u8;
    static mut cash: u8;
}

/// netcfg.c:14 net_configuration *main_net_cfg=NULL;
#[no_mangle]
pub static mut main_net_cfg: *mut net_configuration = null_mut();

// C++ locals with a non-trivial constructor/destructor live in MaybeUninit storage and are
// destroyed by these guards, in the reverse order of declaration (as the C++ scope does).
struct EvGuard(*mut event);
impl Drop for EvGuard {
    fn drop(&mut self) {
        unsafe { abuse_netcfg_event_dtor(self.0) }
    }
}
struct ImGuard(*mut input_manager);
impl Drop for ImGuard {
    fn drop(&mut self) {
        unsafe { im_dtor(self.0 as P) }
    }
}

/// netcfg.c:24 `event ev;` (the constructor is inline in event.hpp; placement-new in the shim)
unsafe fn new_event(storage: *mut MaybeUninit<event>) -> EvGuard {
    abuse_netcfg_event_init((*storage).as_mut_ptr());
    EvGuard((*storage).as_mut_ptr())
}

/// `input_manager inm(screen,eh,first);`
unsafe fn new_im(storage: *mut MaybeUninit<input_manager>, first: P) -> ImGuard {
    im_ctor((*storage).as_mut_ptr() as P, screen, eh, first);
    ImGuard((*storage).as_mut_ptr())
}

/// `time_marker t;`
unsafe fn new_tm(storage: *mut MaybeUninit<time_marker>) -> *mut time_marker {
    tm_ctor((*storage).as_mut_ptr() as P);
    (*storage).as_mut_ptr()
}

#[export_name = "_ZN17net_configurationC1Ev"]
pub unsafe extern "C" fn net_configuration_ctor_c1(this: *mut net_configuration) {
    net_configuration_ctor(this)
}

#[export_name = "_ZN17net_configurationC2Ev"]
pub unsafe extern "C" fn net_configuration_ctor_c2(this: *mut net_configuration) {
    net_configuration_ctor(this)
}

/// netcfg.c:32 net_configuration::net_configuration()
unsafe fn net_configuration_ctor(this: *mut net_configuration) {
    strcpy((*this).name.as_mut_ptr(), get_login());
    strcpy((*this).server_name.as_mut_ptr(), c!("My Netgame"));
    (*this).min_players = 2;
    (*this).max_players = 8;
    (*this).kills = 25;
    (*this).port = DEFAULT_PORT;
    (*this).server_port = DEFAULT_PORT;
    (*this).state = SINGLE_PLAYER;
}

/// netcfg.c:60 void net_configuration::cfg_error(char *msg)
#[export_name = "_ZN17net_configuration9cfg_errorEPc"]
pub unsafe extern "C" fn net_configuration_cfg_error(_this: *mut net_configuration, msg: *mut i8) {
    // g++ evaluates the last argument first: symbol_str("input_error") before symbol_str("ok_button")
    let title = symbol_str(c!("input_error"));
    let fl = frame_left();
    let ft = frame_top();
    let ok_label = symbol_str(c!("ok_button"));
    let btn = abuse_netcfg_new_button(fl, ft + 30, CFG_ERR_OK, ok_label, null_mut());
    let info = abuse_netcfg_new_info_field(fl, ft, 0, msg, btn);
    let j = wm_new_window(eh, -1, 0, -1, -1, info, title);
    let mut ev_s = MaybeUninit::<event>::uninit();
    let _ev = new_event(&mut ev_s);
    let ev = ev_s.as_mut_ptr();
    loop {
        wm_flush_screen(eh);
        loop {
            wm_get_event(eh, ev);
            if !((*ev).ty == EV_MOUSE_MOVE && abuse_netcfg_wm_event_waiting(eh) != 0) {
                break;
            }
        }
        if !((*ev).ty != EV_MESSAGE
            || (*ev).message_id != CFG_ERR_OK
            || (*ev).ty == EV_CLOSE_WINDOW
            || ((*ev).ty == EV_KEY && (*ev).key == JK_ESC))
        {
            break;
        }
    }
    wm_close_window(eh, j);
    wm_flush_screen(eh);
}

/// netcfg.c:90 int net_configuration::restart_state()
#[export_name = "_ZN17net_configuration13restart_stateEv"]
pub unsafe extern "C" fn net_configuration_restart_state(this: *mut net_configuration) -> i32 {
    match (*this).state {
        RESTART_SERVER | RESTART_CLIENT | RESTART_SINGLE => 1,
        _ => 0,
    }
}

/// netcfg.c:102 int net_configuration::notify_reset()
#[export_name = "_ZN17net_configuration12notify_resetEv"]
pub unsafe extern "C" fn net_configuration_notify_reset(this: *mut net_configuration) -> i32 {
    match (*this).state {
        RESTART_SERVER => (*this).state = SERVER,
        RESTART_CLIENT => (*this).state = CLIENT,
        RESTART_SINGLE => (*this).state = SINGLE_PLAYER,
        _ => {}
    }
    1
}

unsafe fn cash_ptr() -> P {
    addr_of_mut!(cash) as P
}

unsafe fn cache_image(name: *mut i8, id: i32) -> P {
    // cash.img(cash.reg("art/frame.spe", name, SPEC_IMAGE, 1))
    cache_img(cash_ptr(), cache_reg(cash_ptr(), c!("art/frame.spe"), name, SPEC_IMAGE, 1))
}

/// `((ifield *)(i->get(id)->read()))->id`: read() returns the selected field, cast as in netcfg.c
unsafe fn read_ifield_id(i: P, id: i32) -> i32 {
    (*(abuse_netcfg_ifield_read(abuse_netcfg_im_get(i, id)) as *mut ifield)).id
}

/// netcfg.c:264 `void net_configuration::error(char *message)`
#[export_name = "_ZN17net_configuration5errorEPc"]
pub unsafe extern "C" fn net_configuration_error(_this: *mut net_configuration, message: *mut i8) {
    let screen_backup = image_copy(screen);
    let ns = cache_image(c!("net_screen"), 0);
    let ns_w = abuse_netcfg_image_width(ns);
    let ns_h = abuse_netcfg_image_height(ns);
    // unsigned in C++ (globals.c): (xres+1)/2 - ns_w/2 wraps as u32
    let x = ((xres.wrapping_add(1)) / 2).wrapping_sub((ns_w / 2) as u32) as i32;
    let y = ((yres.wrapping_add(1)) / 2).wrapping_sub((ns_h / 2) as u32) as i32;
    abuse_netcfg_image_put(ns, screen, x, y);
    let fnt = abuse_netcfg_wm_font(eh);
    let remap = white_light.add(30 * 256);
    let mut sl = abuse_netcfg_image_scan_line(screen, 0);
    let mut xx = abuse_netcfg_image_width(screen).wrapping_mul(abuse_netcfg_image_height(screen));
    while xx != 0 {
        *sl = *remap.add(*sl as usize);
        xx -= 1;
        sl = sl.add(1);
    }
    // int fx=x+ns_w/2-strlen(message)*fnt->width()/2 (the product and the quotient are unsigned)
    let fx = ((x + ns_w / 2) as u32).wrapping_sub(strlen(message).wrapping_mul(abuse_netcfg_font_width(fnt) as u32) / 2) as i32;
    let fy = y + ns_h / 2 - abuse_netcfg_font_height(fnt);
    abuse_netcfg_font_put_string(fnt, screen, fx + 1, fy + 1, message, abuse_netcfg_wm_black(eh));
    abuse_netcfg_font_put_string(fnt, screen, fx, fy, message, abuse_netcfg_wm_bright_color(eh));
    {
        let ok = symbol_str(c!("ok_button"));
        let bx = ((x + ns_w / 2) as u32)
            .wrapping_sub(strlen(ok).wrapping_mul(abuse_netcfg_font_width(fnt) as u32) / 2)
            .wrapping_sub(3) as i32;
        let by = y + ns_h / 2 + abuse_netcfg_font_height(fnt) * 3;
        let sb = abuse_netcfg_new_button(bx, by, NET_SERVER, ok, null_mut());
        let mut inm_s = MaybeUninit::<input_manager>::uninit();
        let _ig = new_im(&mut inm_s, sb);
        let im = inm_s.as_mut_ptr() as P;
        im_allow_no_selections(im);
        im_clear_current(im);
        let mut done = 0;
        let mut ev_s = MaybeUninit::<event>::uninit();
        let _eg = new_event(&mut ev_s);
        let ev = ev_s.as_mut_ptr();
        loop {
            wm_flush_screen(eh);
            loop {
                wm_get_event(eh, ev);
                if !((*ev).ty == EV_MOUSE_MOVE && abuse_netcfg_wm_event_waiting(eh) != 0) {
                    break;
                }
            }
            abuse_netcfg_im_handle_event(im, ev, eh);
            if ((*ev).ty == EV_KEY && ((*ev).key == JK_ESC || (*ev).key == JK_ENTER)) || (*ev).ty == EV_MESSAGE {
                done = 1;
            }
            if done != 0 {
                break;
            }
        }
    }
    abuse_netcfg_image_put(screen_backup, screen, 0, 0);
    wm_flush_screen(eh);
    abuse_netcfg_delete_image(screen_backup);
}

/// netcfg.c:144 `ifield *net_configuration::center_ifield(ifield *i,int x1, int x2, ifield *place_below)`
#[export_name = "_ZN17net_configuration13center_ifieldEP6ifieldiiS1_"]
pub unsafe extern "C" fn net_configuration_center_ifield(
    _this: *mut net_configuration,
    i: *mut ifield,
    x1: i32,
    x2: i32,
    place_below: *mut ifield,
) -> *mut ifield {
    let mut x_1: i32 = 0;
    let mut y_1: i32 = 0;
    let mut x_2: i32 = 0;
    let mut y_2: i32 = 0;
    abuse_netcfg_ifield_area(i as P, &mut x_1, &mut y_1, &mut x_2, &mut y_2, eh);
    (*i).x = (x1 + x2) / 2 - (x_2 - x_1) / 2;
    if !place_below.is_null() {
        abuse_netcfg_ifield_area(place_below as P, &mut x_1, &mut y_1, &mut x_2, &mut y_2, eh);
        (*i).y = y_2 + 2;
    }
    i
}

/// netcfg.c:169 int net_configuration::confirm_inputs(input_manager *i, int server)
#[export_name = "_ZN17net_configuration14confirm_inputsEP13input_manageri"]
pub unsafe extern "C" fn net_configuration_confirm_inputs(
    this: *mut net_configuration,
    i_mgr: *mut input_manager,
    server: i32,
) -> i32 {
    let i = i_mgr as P;
    if server != 0 {
        let mut kl: i32 = 0;
        if sscanf(abuse_netcfg_ifield_read(abuse_netcfg_im_get(i, NET_KILLS)), c!("%d"), &mut kl as *mut i32) != 1
            || kl < 1
            || kl > 99
        {
            net_configuration_error(this, symbol_str(c!("kill_error")));
            return 0;
        }

        let nm = abuse_netcfg_ifield_read(abuse_netcfg_im_get(i, NET_NAME));
        if !strstr(nm, c!("\"")).is_null() {
            net_configuration_error(this, symbol_str(c!("name_error")));
            return 0;
        }
        strcpy((*this).name.as_mut_ptr(), nm);

        (*this).min_players = (read_ifield_id(i, NET_MIN) - MIN_1 + 1) as i8;
        (*this).max_players = (read_ifield_id(i, NET_MAX) - MAX_2 + 2) as i8;
        if (*this).max_players < (*this).min_players {
            net_configuration_error(this, symbol_str(c!("max_error")));
            return 0;
        }

        let s_nm = abuse_netcfg_ifield_read(abuse_netcfg_im_get(i, NET_SERVER_NAME));
        if !strstr(s_nm, c!("\"")).is_null() {
            net_configuration_error(this, symbol_str(c!("game_error")));
            return 0;
        }

        strcpy(addr_of_mut!(game_name) as *mut i8, s_nm);

        let mut fp = open_file(c!("addon/deathmat/gamename.lsp"), c!("wb"));
        if abuse_netcfg_bfile_open_failure(fp) == 0 {
            let mut buf = [0i8; 100];
            sprintf(buf.as_mut_ptr(), c!("(setq gamename \"%s\")\n"), addr_of_mut!(game_name) as *mut i8);
            bfile_write(fp, buf.as_mut_ptr() as P, strlen(buf.as_ptr()) + 1);
        }
        abuse_netcfg_bfile_delete(fp);
        strcpy(addr_of_mut!(lsf) as *mut i8, c!("addon/deathmat/deathmat.lsp"));

        fp = open_file(c!("addon/deathmat/levelset.lsp"), c!("wb"));
        if abuse_netcfg_bfile_open_failure(fp) == 0 {
            let mut buf = [0i8; 100];
            if read_ifield_id(i, LEVEL_BOX) == LVL_2 {
                sprintf(buf.as_mut_ptr(), c!("(load \"addon/deathmat/small.lsp\")\n"));
            } else if read_ifield_id(i, LEVEL_BOX) == LVL_4 {
                sprintf(buf.as_mut_ptr(), c!("(load \"addon/deathmat/medium.lsp\")\n"));
            } else {
                sprintf(buf.as_mut_ptr(), c!("(load \"addon/deathmat/large.lsp\")\n"));
            }
            bfile_write(fp, buf.as_mut_ptr() as P, strlen(buf.as_ptr()) + 1);
        }
        abuse_netcfg_bfile_delete(fp);

        (*this).kills = kl as i16;
    } else {
        let nm = abuse_netcfg_ifield_read(abuse_netcfg_im_get(i, NET_NAME));
        if !strstr(nm, c!("\"")).is_null() {
            net_configuration_error(this, symbol_str(c!("name_error")));
            return 0;
        }
        strcpy((*this).name.as_mut_ptr(), nm);
    }

    let fp = open_file(c!("addon/deathmat/username.lsp"), c!("wb"));
    if abuse_netcfg_bfile_open_failure(fp) == 0 {
        let mut buf = [0i8; 100];
        sprintf(buf.as_mut_ptr(), c!("(setq username \"%s\")\n"), (*this).name.as_mut_ptr());
        bfile_write(fp, buf.as_mut_ptr() as P, strlen(buf.as_ptr()) + 1);
    }
    abuse_netcfg_bfile_delete(fp);
    1
}

unsafe fn center(this: *mut net_configuration, i: P, x1: i32, x2: i32, below: P) -> P {
    net_configuration_center_ifield(this, i as *mut ifield, x1, x2, below as *mut ifield) as P
}

unsafe fn button_box_new(x: i32, y: i32, id: i32, n: i32, first: P, next: P) -> P {
    abuse_netcfg_new_button_box(x, y, id, n, first, next)
}

/// netcfg.c:310 int net_configuration::get_options(int server)
#[export_name = "_ZN17net_configuration11get_optionsEi"]
pub unsafe extern "C" fn net_configuration_get_options(this: *mut net_configuration, server: i32) -> i32 {
    let ns = cache_image(c!("net_screen"), 0);
    let ns_w = abuse_netcfg_image_width(ns);
    let ns_h = abuse_netcfg_image_height(ns);
    let x = ((xres.wrapping_add(1)) / 2).wrapping_sub((ns_w / 2) as u32) as i32;
    let y = ((yres.wrapping_add(1)) / 2).wrapping_sub((ns_h / 2) as u32) as i32;
    abuse_netcfg_image_put(ns, screen, x, y);
    let fnt = abuse_netcfg_wm_font(eh);
    let ok_image = image_copy(cache_image(c!("dev_ok"), 0));
    let cancel_image = image_copy(cache_image(c!("cancel"), 0));

    let name_p = addr_of_mut!((*this).name) as *mut i8;
    let game_p = addr_of_mut!(game_name) as *mut i8;
    let pw = c!("************************");
    let mut list: P = null_mut();

    if server != 0 {
        let s = symbol_str(c!("your_name"));
        let tf = abuse_netcfg_new_text_field(x, y + 30, NET_NAME, s, pw, name_p, list);
        list = center(this, tf, x, x + ns_w, null_mut());
        let s = symbol_str(c!("server_name"));
        let tf = abuse_netcfg_new_text_field(0, 0, NET_SERVER_NAME, s, pw, game_p, list);
        list = center(this, tf, x, x + ns_w, list);
        let s = symbol_str(c!("min_play"));
        let inf = abuse_netcfg_new_info_field(0, 0, 0, s, list);
        list = center(this, inf, x, x + ns_w, list);

        let b = button_box_new(0, 0, NET_MIN, 1, null_mut(), list);
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_8, c!("8"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_7, c!("7"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_6, c!("6"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_5, c!("5"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_4, c!("4"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_3, c!("3"), null_mut()));
        let r = abuse_netcfg_new_button(0, 0, MIN_2, c!("2"), null_mut());
        abuse_netcfg_button_push(r);
        abuse_netcfg_button_box_add(b, r);
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MIN_1, c!("1"), null_mut()));
        abuse_netcfg_button_box_arrange(b, eh);
        center(this, b, x, x + ns_w, list);
        abuse_netcfg_button_box_arrange(b, eh);
        list = b;

        let s = symbol_str(c!("max_play"));
        let inf = abuse_netcfg_new_info_field(0, 0, 0, s, list);
        list = center(this, inf, x, x + ns_w, list);

        let b = button_box_new(0, 0, NET_MAX, 1, null_mut(), list);
        let q = abuse_netcfg_new_button(0, 0, MAX_8, c!("8"), null_mut());
        abuse_netcfg_button_push(q);
        abuse_netcfg_button_box_add(b, q);
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MAX_7, c!("7"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MAX_6, c!("6"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MAX_5, c!("5"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MAX_4, c!("4"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MAX_3, c!("3"), null_mut()));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, MAX_2, c!("2"), null_mut()));
        abuse_netcfg_button_box_arrange(b, eh);
        center(this, b, x, x + ns_w, list);
        abuse_netcfg_button_box_arrange(b, eh);
        list = b;

        let s = symbol_str(c!("level_size"));
        let inf = abuse_netcfg_new_info_field(0, 0, 0, s, list);
        list = center(this, inf, x, x + ns_w, list);

        let b = button_box_new(0, 0, LEVEL_BOX, 1, null_mut(), list);
        let s = symbol_str(c!("lvl_8"));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, LVL_8, s, null_mut()));
        let s = symbol_str(c!("lvl_4"));
        abuse_netcfg_button_box_add(b, abuse_netcfg_new_button(0, 0, LVL_4, s, null_mut()));
        let s = symbol_str(c!("lvl_2"));
        let q = abuse_netcfg_new_button(0, 0, LVL_2, s, null_mut());
        abuse_netcfg_button_push(q);
        abuse_netcfg_button_box_add(b, q);
        abuse_netcfg_button_box_arrange(b, eh);
        center(this, b, x, x + ns_w, list);
        abuse_netcfg_button_box_arrange(b, eh);
        list = b;

        let s = symbol_str(c!("kills_to_win"));
        let tf = abuse_netcfg_new_text_field(0, 0, NET_KILLS, s, c!("***"), c!("25") as *mut i8, list);
        list = center(this, tf, x, x + ns_w, list);
    } else {
        let s = symbol_str(c!("your_name"));
        let tf = abuse_netcfg_new_text_field(x, y + 80, NET_NAME, s, pw, name_p, list);
        list = center(this, tf, x, x + ns_w, null_mut());
    }

    let fh = abuse_netcfg_font_height(fnt);
    list = abuse_netcfg_new_button_img(x + 80 - 17, y + ns_h - 20 - fh, NET_OK, ok_image, list);
    list = abuse_netcfg_new_button_img(x + 80 + 17, y + ns_h - 20 - fh, NET_CANCEL, cancel_image, list);

    let mut ret = 0;
    {
        let mut im_storage = MaybeUninit::<input_manager>::uninit();
        let _im = new_im(&mut im_storage as *mut _, list);
        let im = im_storage.as_mut_ptr() as P;
        im_allow_no_selections(im);
        im_clear_current(im);

        let mut ev_storage = MaybeUninit::<event>::uninit();
        let ev_guard = new_event(&mut ev_storage as *mut _);
        let ev = ev_guard.0;
        let mut done = 0;
        loop {
            wm_flush_screen(eh);
            loop {
                wm_get_event(eh, ev);
                if !((*ev).ty == EV_MOUSE_MOVE && abuse_netcfg_wm_event_waiting(eh) != 0) {
                    break;
                }
            }
            abuse_netcfg_im_handle_event(im, ev, eh);
            if (*ev).ty == EV_MESSAGE {
                match (*ev).message_id {
                    NET_OK => {
                        if net_configuration_confirm_inputs(this, im as *mut input_manager, server) != 0 {
                            ret = 1;
                            done = 1;
                        } else {
                            abuse_netcfg_button_push(abuse_netcfg_im_get(im, NET_OK));
                            abuse_netcfg_im_redraw(im);
                        }
                    }
                    NET_CANCEL => done = 1,
                    _ => {}
                }
            }
            if (*ev).ty == EV_KEY && (*ev).key == JK_ESC {
                done = 1;
            }
            if done != 0 {
                break;
            }
        }
    }
    abuse_netcfg_delete_image(ok_image);
    abuse_netcfg_delete_image(cancel_image);
    ret
}

/// netcfg.c:426 int net_configuration::input()  -- pulls up the networking dialog
#[export_name = "_ZN17net_configuration5inputEv"]
pub unsafe extern "C" fn net_configuration_input(this: *mut net_configuration) -> i32 {
    let mut ret = 0;
    abuse_netcfg_image_clear(screen);

    let ns = cache_image(c!("net_screen"), 0);
    let ns_w = abuse_netcfg_image_width(ns);
    let ns_h = abuse_netcfg_image_height(ns);
    let x = ((xres.wrapping_add(1)) / 2).wrapping_sub((ns_w / 2) as u32) as i32;
    let y = ((yres.wrapping_add(1)) / 2).wrapping_sub((ns_h / 2) as u32) as i32;
    abuse_netcfg_image_put(ns, screen, x, y);
    let nw_s = symbol_str(c!("Networking"));
    let fnt = abuse_netcfg_wm_font(eh);

    // unsigned in C++: strlen (size_t) * width / 2 wraps the sum
    let fw = abuse_netcfg_font_width(fnt);
    let fh = abuse_netcfg_font_height(fnt);
    let t = (strlen(nw_s).wrapping_mul(fw as u32)) / 2;
    let px = ((x + ns_w / 2) as u32).wrapping_sub(t) as i32;
    abuse_netcfg_font_put_string(fnt, screen, px, y + 21 / 2 - fh / 2, nw_s, abuse_netcfg_wm_medium_color(eh));
    {
        let server_str = symbol_str(c!("server"));
        let mut sb = abuse_netcfg_new_button(x + 40, y + ns_h - 23 - fh, NET_SERVER, server_str, null_mut());

        if !main_net_cfg.is_null() && ((*main_net_cfg).state == CLIENT || (*main_net_cfg).state == SERVER) {
            let s = symbol_str(c!("single_play"));
            sb = abuse_netcfg_new_button(x + 40, y + ns_h - 9 - fh, NET_SINGLE, s, sb);
        }

        let mut im_storage = MaybeUninit::<input_manager>::uninit();
        let _im = new_im(&mut im_storage as *mut _, sb);
        let im = im_storage.as_mut_ptr() as P;
        im_allow_no_selections(im);
        im_clear_current(im);

        let mut ev_storage = MaybeUninit::<event>::uninit();
        let ev_guard = new_event(&mut ev_storage as *mut _);
        let ev = ev_guard.0;
        let mut done = 0;
        let mut button_y: i32 = 25;
        let mut total_games: i32 = 0;
        let mut game_addr: [P; (MAX_GAMES + 1) as usize] = [null_mut(); (MAX_GAMES + 1) as usize];
        let mut join_game: i32 = -1;
        let mut start_storage = MaybeUninit::<time_marker>::uninit();
        let start = new_tm(&mut start_storage);
        let mut now_storage = MaybeUninit::<time_marker>::uninit();
        let now = new_tm(&mut now_storage);
        let mut name = [0i8; 256];

        loop {
            if abuse_netcfg_wm_event_waiting(eh) != 0 {
                loop {
                    wm_get_event(eh, ev);
                    if !((*ev).ty == EV_MOUSE_MOVE && abuse_netcfg_wm_event_waiting(eh) != 0) {
                        break;
                    }
                }
                abuse_netcfg_im_handle_event(im, ev, eh);
                if (*ev).ty == EV_MESSAGE {
                    match (*ev).message_id {
                        NET_CANCEL => done = 1,
                        NET_SERVER => done = 1,
                        NET_SINGLE => done = 1,
                        id => {
                            if id >= NET_GAME && id < NET_GAME + MAX_GAMES {
                                join_game = id - NET_GAME;
                                done = 1;
                            }
                        }
                    }
                } else if (*ev).ty == EV_KEY && (*ev).key == JK_ESC {
                    done = 1;
                }
            }

            wm_flush_screen(eh);

            tm_get_time(now as P);
            if total_games < MAX_GAMES && tm_diff_time(now as P, start as P) > 0.5 {
                tm_get_time(start as P);
                let find = abuse_netcfg_find_address(prot, NET_FIND_ID, name.as_mut_ptr());
                if !find.is_null() {
                    let bw = (strlen(name.as_ptr()).wrapping_mul(fw as u32)) as i32;
                    let bt = abuse_netcfg_new_button(
                        x + ns_w / 2 - bw / 2,
                        y + button_y,
                        NET_GAME + total_games,
                        name.as_mut_ptr(),
                        null_mut(),
                    );
                    abuse_netcfg_im_add(im, bt);
                    abuse_netcfg_set_port(find, (*this).server_port as i32);
                    game_addr[total_games as usize] = find;
                    total_games += 1;
                    button_y += fh + 10;
                    abuse_netcfg_im_redraw(im);
                }
            }
            if done != 0 {
                break;
            }
        }

        abuse_netcfg_reset_find_list(prot);

        if join_game >= 0 {
            if net_configuration_get_options(this, 0) != 0 {
                let mut still_there: i32 = 1;
                let mut start2_storage = MaybeUninit::<time_marker>::uninit();
                let start2 = new_tm(&mut start2_storage);
                let mut now2_storage = MaybeUninit::<time_marker>::uninit();
                let now2 = new_tm(&mut now2_storage);
                loop {
                    tm_get_time(now2 as P);
                    let mut name2 = [0i8; 256];
                    let find = abuse_netcfg_find_address(prot, NET_FIND_ID, name2.as_mut_ptr());
                    if !find.is_null() {
                        if abuse_netcfg_addr_equal(find, game_addr[join_game as usize]) != 0 {
                            still_there = 1;
                        }
                        abuse_netcfg_delete_addr(find);
                    }
                    if !(tm_diff_time(now2 as P, start2 as P) < 3.0 && still_there == 0) {
                        break;
                    }
                }

                if still_there != 0 {
                    abuse_netcfg_store_string(
                        game_addr[join_game as usize],
                        addr_of_mut!((*this).server_name) as *mut i8,
                        100,
                    );
                    (*this).state = RESTART_CLIENT;
                    ret = 1;
                } else {
                    net_configuration_error(this, symbol_str(c!("not_there")));
                }

                abuse_netcfg_reset_find_list(prot);
                for _ in 0..total_games {
                    // preserved C++ bug: deletes game_addr[join_game] on every pass
                    abuse_netcfg_delete_addr(game_addr[join_game as usize]);
                }
            }
        } else if (*ev).ty == EV_MESSAGE && (*ev).message_id == NET_SERVER {
            if net_configuration_get_options(this, 1) != 0 {
                (*this).state = RESTART_SERVER;
                return 1;
            } else {
                return 0;
            }
        } else if (*ev).ty == EV_MESSAGE && (*ev).message_id == NET_SINGLE {
            (*this).state = RESTART_SINGLE;
            start_running = 0;
            strcpy(addr_of_mut!(lsf) as *mut i8, c!("abuse.lsp"));
            return 1;
        }
    }

    ret
}

// ---- accessors (netcfg.cc: window/font/image size reads moved from shim/common/tramp_netcfg.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_font_height(f: P) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).th }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_font_width(f: P) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).tl }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_image_height(im: P) -> i32 { (*(im as *mut crate::types::image::image)).h as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_image_width(im: P) -> i32 { (*(im as *mut crate::types::image::image)).w as i32 }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_wm_black(wm: P) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).bk }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_wm_bright_color(wm: P) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).hi }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_wm_font(wm: P) -> P { (*(wm as *mut crate::types::window_manager::window_manager)).fnt as *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_netcfg_wm_medium_color(wm: P) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).med }

// ---- the forwards of tramp_netcfg.cc, now in Rust. Virtual calls go through the vtable slots of ifield (area 0,
// read 6, D0 10), image (D0 2), bFILE (open_failure 6, D0 9) and net_protocol / net_address (find_address 10,
// reset_find_list 11, set_port 2, equal 1, store_string 6). `new X(args)` is operator new plus the exported
// constructor. event_init is `new (ev) event()`: zero-fill.
extern "C" {
    #[link_name = "_ZN10text_fieldC1EiiiPcS0_S0_P6ifield"] fn nc_text_field_ctor(p: P, x: i32, y: i32, id: i32, label: *mut i8, tmpl: *mut i8, value: *mut i8, next: P);
    #[link_name = "_ZN10button_boxC1EiiiiP6buttonP6ifield"] fn nc_button_box_ctor(p: P, x: i32, y: i32, id: i32, n: i32, b: P, next: P);
    #[link_name = "_ZN6buttonC1EiiiP5imageP6ifield"] fn nc_button_img_ctor(p: P, x: i32, y: i32, id: i32, im: P, next: P);
    #[link_name = "_ZN6button4pushEv"] fn nc_button_push(this: P);
    #[link_name = "_ZN10button_box10add_buttonEP6button"] fn nc_button_box_add(this: P, b: P);
    #[link_name = "_ZN10button_box18arrange_left_rightEP14window_manager"] fn nc_button_box_arrange(this: P, wm: P);
    #[link_name = "_ZN13input_manager3getEi"] fn nc_im_get(this: P, id: i32) -> P;
    #[link_name = "_ZN13input_manager3addEP6ifield"] fn nc_im_add(this: P, f: P);
    #[link_name = "_ZN13input_manager6redrawEv"] fn nc_im_redraw(this: P);
    #[link_name = "_ZN13input_manager12handle_eventER5eventP7jwindowP14window_manager"] fn nc_im_handle_event(this: P, ev: *mut event, j: P, wm: P);
    #[link_name = "_ZN5image4copyEv"] fn nc_image_copy(this: P) -> P;
    #[link_name = "_ZN5image5clearEs"] fn nc_image_clear(this: P, c: i16);
    #[link_name = "_ZN5image9put_imageEPS_ssc"] fn nc_image_put(this: P, dst: P, x: i16, y: i16, t: i8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"] fn nc_font_put_string(this: P, dst: P, x: i32, y: i32, st: *mut i8, color: i32);
    #[link_name = "_ZN13event_handler13event_waitingEv"] fn nc_event_waiting(eh: P) -> i32;
}
unsafe fn abuse_netcfg_ifield_area(i: P, x1: *mut i32, y1: *mut i32, x2: *mut i32, y2: *mut i32, wm: P) {
    vfn::<unsafe extern "C" fn(P, *mut i32, *mut i32, *mut i32, *mut i32, P)>(i, 0)(i, x1, y1, x2, y2, wm)
}
unsafe fn abuse_netcfg_ifield_read(i: P) -> *mut i8 {
    vfn::<unsafe extern "C" fn(P) -> *mut i8>(i, 6)(i)
}
/// `delete i` on an ifield: the virtual deleting destructor (slot 10)
unsafe fn abuse_netcfg_delete_ifield(i: P) {
    if !i.is_null() { vfn::<unsafe extern "C" fn(P)>(i, 10)(i) }
}
unsafe fn abuse_netcfg_new_text_field(x: i32, y: i32, id: i32, label: *mut i8, tmpl: *mut i8, value: *mut i8, next: P) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::text_field::text_field>() as u32);
    nc_text_field_ctor(p, x, y, id, label, tmpl, value, next);
    p
}
unsafe fn abuse_netcfg_new_info_field(x: i32, y: i32, id: i32, label: *mut i8, next: P) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::info_field::info_field>() as u32);
    crate::ports::input::info_field_ctor_c1(p as *mut crate::types::info_field::info_field, x, y, id, label, next as *mut crate::types::ifield::ifield);
    p
}
unsafe fn abuse_netcfg_new_button(x: i32, y: i32, id: i32, label: *mut i8, next: P) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::button::button>() as u32);
    crate::ports::input::abuse_input_button_ctor_text(p as *mut crate::types::button::button, x, y, id, label, next as *mut crate::types::ifield::ifield);
    p
}
unsafe fn abuse_netcfg_new_button_img(x: i32, y: i32, id: i32, im: P, next: P) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::button::button>() as u32);
    nc_button_img_ctor(p, x, y, id, im, next);
    p
}
unsafe fn abuse_netcfg_new_button_box(x: i32, y: i32, id: i32, n: i32, b: P, next: P) -> P {
    let p = crate::ports::jmalloc::operator_new(size_of::<crate::types::button_box::button_box>() as u32);
    nc_button_box_ctor(p, x, y, id, n, b, next);
    p
}
unsafe fn abuse_netcfg_button_push(b: P) { nc_button_push(b) }
unsafe fn abuse_netcfg_button_box_add(b: P, x: P) { nc_button_box_add(b, x) }
unsafe fn abuse_netcfg_button_box_arrange(b: P, wm: P) { nc_button_box_arrange(b, wm) }
unsafe fn abuse_netcfg_im_get(i: P, id: i32) -> P { nc_im_get(i, id) }
unsafe fn abuse_netcfg_im_add(i: P, f: P) { nc_im_add(i, f) }
unsafe fn abuse_netcfg_im_redraw(i: P) { nc_im_redraw(i) }
unsafe fn abuse_netcfg_im_handle_event(i: P, ev: *mut event, wm: P) { nc_im_handle_event(i, ev, null_mut(), wm) }
/// bFILE::open_failure (slot 6) and the deleting destructor (slot 9)
unsafe fn abuse_netcfg_bfile_open_failure(f: P) -> i32 {
    vfn::<unsafe extern "C" fn(P) -> i32>(f, 6)(f)
}
unsafe fn abuse_netcfg_bfile_delete(f: P) {
    if !f.is_null() { vfn::<unsafe extern "C" fn(P)>(f, 9)(f) }
}
/// image is virtual: `delete im` is the deleting destructor (slot 2)
unsafe fn abuse_netcfg_delete_image(im: P) {
    if !im.is_null() { vfn::<unsafe extern "C" fn(P)>(im, 2)(im) }
}
unsafe fn abuse_netcfg_image_copy(im: P) -> P { nc_image_copy(im) }
/// image::scan_line(y) = data + y*w
unsafe fn abuse_netcfg_image_scan_line(im: P, y: i32) -> *mut u8 {
    let img = im as *mut crate::types::image::image;
    (*img).data.offset((y * (*img).w as i32) as isize)
}
unsafe fn abuse_netcfg_image_put(src: P, dst: P, x: i32, y: i32) { nc_image_put(src, dst, x as i16, y as i16, 0) }
unsafe fn abuse_netcfg_font_put_string(f: P, dst: P, x: i32, y: i32, st: *mut i8, color: i32) {
    nc_font_put_string(f, dst, x, y, st, color)
}
/// window_manager::event_waiting forwards to its event_handler member
unsafe fn abuse_netcfg_wm_event_waiting(wm: P) -> i32 {
    nc_event_waiting((*(wm as *mut crate::types::window_manager::window_manager)).eh as P)
}
/// new (ev) event(): zero the block
unsafe fn abuse_netcfg_event_init(ev: *mut event) {
    core::ptr::write_bytes(ev as *mut u8, 0, size_of::<event>());
}
/// ~event() has no work to do
unsafe fn abuse_netcfg_event_dtor(_ev: *mut event) {}
unsafe fn abuse_netcfg_event_set_key(ev: *mut event, ty: i32, key: i32) { (*ev).ty = ty; (*ev).key = key }
/// EV_MESSAGE is 1024 (id.hpp)
unsafe fn abuse_netcfg_event_set_msg(ev: *mut event, id: i32) {
    (*ev).ty = 1024;
    (*ev).message_id = id;
    (*ev).message_data = null_mut();
}
/// net_protocol::find_address (slot 10), reset_find_list (slot 11)
unsafe fn abuse_netcfg_find_address(p: P, port: i32, name: *mut i8) -> P {
    vfn::<unsafe extern "C" fn(P, i32, *mut i8) -> P>(p, 10)(p, port, name)
}
unsafe fn abuse_netcfg_reset_find_list(p: P) {
    vfn::<unsafe extern "C" fn(P)>(p, 11)(p)
}
/// net_address: set_port (slot 2), equal (slot 1), store_string (slot 6); delete is operator delete
unsafe fn abuse_netcfg_set_port(a: P, port: i32) {
    vfn::<unsafe extern "C" fn(P, i32)>(a, 2)(a, port)
}
unsafe fn abuse_netcfg_addr_equal(a: P, b: P) -> i32 {
    vfn::<unsafe extern "C" fn(P, P) -> i32>(a, 1)(a, b)
}
unsafe fn abuse_netcfg_store_string(a: P, st: *mut i8, len: i32) {
    vfn::<unsafe extern "C" fn(P, *mut i8, i32)>(a, 6)(a, st, len)
}
unsafe fn abuse_netcfg_delete_addr(a: P) {
    if !a.is_null() { crate::ports::jmalloc::operator_delete(a) }
}
unsafe fn abuse_netcfg_image_clear(im: P) { nc_image_clear(im, 0) }
