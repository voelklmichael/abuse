//! abuse/src/gamma.c -- literal port. The gray_picker class (vtable, ctor, virtuals) and the window_manager and
//! palette accessors that gamma.c used through C++ are defined at the end of this file.
//!
//! x87 notes (g++ -m32 -O2 output, see `objdump -d build/out.headless-O2/abuse/src/gamma.o`):
//! - `log(dg/255.0)/log(16.0/255.0)`: the first log result is divided in 80-bit precision and the
//!   quotient is stored as a double (`gamma`). The divisor is the constant .LC5 folded by g++.
//! - every `pow(...)` result is spilled to a double before it is used (`round_d`).
//! - `(int)(pow*255)`: the product with 255.0 is formed in 80-bit precision and truncated (`trunc_mul255`).
use core::arch::asm;
use core::ffi::c_void;
use core::ptr::{read_volatile, write_volatile};
use crate::types::image::palette;

extern "C" {
    static mut eh: *mut c_void;
    static mut xres: u32;
    static mut yres: u32;
    static mut current_space: i32;
    static mut cash: u8;                    // cache_list cash: only its address is used
    static l_undefined: *mut c_void;
    static ok_button: i32;

    #[link_name = "_Z11find_symbolPc"]
    fn find_symbol(name: *mut u8) -> *mut c_void;
    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(x: *mut c_void) -> i32;
    #[link_name = "_Z15new_lisp_numberl"]
    fn new_lisp_number(x: i32) -> *mut c_void;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut u8) -> *mut c_void;
    #[link_name = "_Z16set_symbol_valuePvS_"]
    fn set_symbol_value(sym: *mut c_void, value: *mut c_void) -> *mut c_void;
    #[link_name = "_Z11lang_stringPc"]
    fn lang_string(symbol: *mut u8) -> *mut u8;
    #[link_name = "_Z9open_FILEPcS_"]
    fn open_file(filename: *mut u8, mode: *mut u8) -> *mut c_void;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(format: *const u8, ...);
    fn fprintf(fp: *mut c_void, format: *const u8, ...) -> i32;
    fn fclose(fp: *mut c_void) -> i32;
    fn log(x: f64) -> f64;
    fn pow(x: f64, y: f64) -> f64;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;

    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut c_void, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *mut u8) -> *mut c_void;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: *mut c_void);
    #[link_name = "_ZN7spicker14first_selectedEv"]
    fn spicker_first_selected(this: *mut c_void) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut c_void;

    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(this: *mut palette) -> *mut palette;
    #[link_name = "_ZN7palette3setEihhh"]
    fn palette_set(this: *mut palette, x: i32, r: u8, g: u8, b: u8);
    #[link_name = "_ZN7palette3getEiRhS0_S0_"]
    fn palette_get(this: *mut palette, x: i32, r: *mut u8, g: *mut u8, b: *mut u8);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN7palette4loadEv"]
    fn palette_load(this: *mut palette);

    #[link_name = "_ZN13event_handler13event_waitingEv"]
    fn event_handler_waiting(this: *mut c_void) -> i32;
    #[link_name = "_ZN14window_manager9get_eventER5event"]
    fn window_get_event(this: *mut c_void, ev: *mut c_void);
    #[link_name = "_ZN13input_manager3getEi"]
    fn input_manager_get(this: *mut c_void, id: i32) -> *mut c_void;
}

// gamma.c:25 / ids: id.hpp, event.hpp, keys.hpp, lisp.hpp (checked with g++ -m32)
const ID_NULL: i32 = 0;
const ID_GREEN_PICKER: i32 = 3398;
const ID_GAMMA_OK: i32 = 3400;
const EV_MOUSE_MOVE: i32 = 1;
const EV_KEY: i32 = 4;
const EV_CLOSE_WINDOW: i32 = 256;
const EV_MESSAGE: i32 = 1024;
const JK_ESC: i32 = 27;
const PERM_SPACE: i32 = 0;

/// .LC5 in gamma.o: log(16.0/255.0) as folded by g++ -m32 (rodata bytes aa 8d 4d fc 3e 26 06 c0)
const LOG_16_255: f64 = f64::from_bits(0xc006_263e_fc4d_8daa);

// gamma.c:37  palette *old_pal=NULL;
#[no_mangle]
pub static mut old_pal: *mut palette = core::ptr::null_mut();

#[inline(always)]
unsafe fn pal_red(p: *mut palette, x: i32) -> u32 { (*(*p).pal.offset(x as isize)).red as u32 }
#[inline(always)]
unsafe fn pal_green(p: *mut palette, x: i32) -> u32 { (*(*p).pal.offset(x as isize)).green as u32 }
#[inline(always)]
unsafe fn pal_blue(p: *mut palette, x: i32) -> u32 { (*(*p).pal.offset(x as isize)).blue as u32 }

/// A store to a C double: rounds an 80-bit x87 value to 53 bits, as the compiled code's `fstpl` does.
#[inline(never)]
unsafe fn round_d(x: f64) -> f64 {
    let mut s: f64 = 0.0;
    write_volatile(&mut s, x);
    read_volatile(&s)
}

/// `(double)(log(a)/LOG_16_255)` as compiled: the return value of log() is divided in 80-bit precision
/// without being spilled, then stored as a double. Rust's own call would round the log result first.
/// The stack is aligned to 16 bytes at the call, as cdecl requires (edi keeps the old esp).
unsafe fn gamma_of(a: f64) -> f64 {
    let mut buf: [f64; 3] = [a, LOG_16_255, 0.0];  // [0]: log argument, [1]: divisor, [2]: result
    asm!(
        "mov edi, esp",
        "and esp, -16",
        "sub esp, 16",
        "mov dword ptr [esp+12], eax",      // keep the buffer address across the call
        "mov ecx, dword ptr [eax]",
        "mov edx, dword ptr [eax+4]",
        "mov dword ptr [esp], ecx",
        "mov dword ptr [esp+4], edx",
        "call {log}",
        "mov eax, dword ptr [esp+12]",
        "fdiv qword ptr [eax+8]",
        "fstp qword ptr [eax+16]",
        "mov esp, edi",
        log = sym log,
        inout("eax") buf.as_mut_ptr() => _,
        out("edi") _,
        clobber_abi("C"),
    );
    buf[2]
}

/// x87 `(int)(p*255.0)` as compiled: the product is exact in 80 bits, truncated by fisttp.
unsafe fn trunc_mul255(p: f64) -> i32 {
    let slot: f64 = p;
    let c: f64 = 255.0;
    let mut out: i32 = 0;
    asm!(
        "fld qword ptr [{p}]",
        "fmul qword ptr [{c}]",
        "fisttp dword ptr [{o}]",
        p = in(reg) &slot as *const f64,
        c = in(reg) &c as *const f64,
        o = in(reg) &mut out as *mut i32,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
    );
    out
}

// gamma.c:45  void gamma_correct(palette *&pal, int force_menu)
#[export_name = "_Z13gamma_correctRP7palettei"]
pub unsafe extern "C" fn gamma_correct(pal: *mut *mut palette, force_menu: i32) {
    let mut dg: i32 = 0;
    let mut old_dg: i32 = 0;
    let mut abort: i32 = 0;

    let gs = find_symbol(b"darkest_gray\0".as_ptr() as *mut u8); // see if user has already done this routine

    if !old_pal.is_null() {
        abuse_gamma_delete_palette(*pal);
        *pal = old_pal;
        old_pal = core::ptr::null_mut();
    }

    if !gs.is_null() && symbol_value(gs) != l_undefined && force_menu == 0 {
        dg = lnumber_value(symbol_value(gs));
    } else {
        if !gs.is_null() && symbol_value(gs) != l_undefined {
            dg = lnumber_value(symbol_value(gs));
            old_dg = dg;
        }

        let gray_pal = palette_copy(*pal);     // load in a fine gray palette they can chose from
        let mut i: i32 = 0;
        let tc: i32 = 32;
        while i < tc {
            let v = (i * 4) as u8;
            palette_set(gray_pal, i, v, v, v);
            i += 1;
        }
        palette_load(gray_pal);

        let wm_bc = abuse_gamma_wm_bright();
        let wm_mc = abuse_gamma_wm_medium();
        let wm_dc = abuse_gamma_wm_dark();

        let mut br_r = (pal_red(*pal, wm_bc) + 20) as i32;
        if br_r > 255 { br_r = 255; }
        let mut br_g = (pal_green(*pal, wm_bc) + 20) as i32;
        if br_g > 255 { br_g = 255; }
        let mut br_b = (pal_blue(*pal, wm_bc) + 20) as i32;
        if br_b > 255 { br_b = 255; }

        let mut md_r = pal_red(*pal, wm_mc).wrapping_sub(20) as i32;
        if md_r < 0 { md_r = 0; }
        let mut md_g = pal_green(*pal, wm_mc).wrapping_sub(20) as i32;
        if md_g < 0 { md_g = 0; }
        let mut md_b = pal_blue(*pal, wm_mc).wrapping_sub(20) as i32;
        if md_b < 0 { md_b = 0; }

        let mut dr_r = pal_red(*pal, wm_dc).wrapping_sub(40) as i32;
        if dr_r < 0 { dr_r = 0; }
        let mut dr_g = pal_green(*pal, wm_dc).wrapping_sub(40) as i32;
        if dr_g < 0 { dr_g = 0; }
        let mut dr_b = pal_blue(*pal, wm_dc).wrapping_sub(40) as i32;
        if dr_b < 0 { dr_b = 0; }

        let c_hi = palette_find_closest(gray_pal, br_r as u8, br_g as u8, br_b as u8);
        let c_med = palette_find_closest(gray_pal, md_r as u8, md_g as u8, md_b as u8);
        let c_low = palette_find_closest(gray_pal, dr_r as u8, dr_g as u8, dr_b as u8);
        abuse_gamma_wm_set_colors(c_hi, c_med, c_low);

        let wl = frame_left();
        let wh = frame_top();
        let sh = abuse_gamma_font_height() + 35;
        // gcc evaluates the info_field before cash.img() and the button constructor
        let info = abuse_gamma_new_info_field(
            wl + 35, wh + 10 + sh * 3, ID_NULL,
            lang_string(b"gamma_msg\0".as_ptr() as *mut u8), core::ptr::null_mut());
        let img = cache_img(core::ptr::addr_of_mut!(cash) as *mut c_void, ok_button);
        let but = abuse_gamma_new_button(wl + 5, wh + 5 + sh * 3, ID_GAMMA_OK, img, info);

        let gp = abuse_gamma_new_picker(wl + 2, wh + 5 + sh * 1, ID_GREEN_PICKER, 0, dg / 4, but);
        abuse_gamma_picker_set_pos(gp, dg / 4);

        let gw = wm_new_window(
            eh,
            (xres / 2).wrapping_sub(190) as i32,
            (yres / 2).wrapping_sub(90) as i32,
            -1, -1, gp, core::ptr::null_mut());

        let mut ev_type: i32 = 0;
        let mut ev_key: i32 = 0;
        let mut ev_id: i32 = 0;
        wm_flush_screen(eh);
        loop {
            loop {
                abuse_gamma_get_event(&mut ev_type, &mut ev_key, &mut ev_id);
                if !(ev_type == EV_MOUSE_MOVE && abuse_gamma_event_waiting() != 0) { break; }
            }
            wm_flush_screen(eh);
            if ev_type == EV_CLOSE_WINDOW { abort = 1; }
            if ev_type == EV_KEY && ev_key == JK_ESC { abort = 1; }
            if !(abort == 0 && (ev_type != EV_MESSAGE || ev_id != ID_GAMMA_OK)) { break; }
        }

        dg = spicker_first_selected(abuse_gamma_picker_of(gw)) * 4;

        wm_close_window(eh, gw);
        wm_flush_screen(eh);

        abuse_gamma_wm_set_colors(wm_bc, wm_mc, wm_dc);
        abuse_gamma_delete_palette(gray_pal);

        if abort == 0 {
            let fp = open_file(b"gamma.lsp\0".as_ptr() as *mut u8, b"wb\0".as_ptr() as *mut u8);
            if !fp.is_null() {
                fprintf(fp, b"(setq darkest_gray %d)\n\0".as_ptr(), dg);
                fclose(fp);
                let sp = current_space;
                current_space = PERM_SPACE;
                // args evaluated right to left in gamma.o: new_lisp_number, make_find_symbol, set_symbol_value
                let v = new_lisp_number(dg);
                let sym = make_find_symbol(b"darkest_gray\0".as_ptr() as *mut u8);
                set_symbol_value(sym, v);
                current_space = sp;
            } else {
                dprintf(b"Unable to write to file gamma.lsp\n\0".as_ptr());
            }
        }
    }

    if abort != 0 { dg = old_dg; }

    if dg < 1 { dg = 1; } else if dg > 128 { dg = 128; }

    // double gamma=log(dg/255.0)/log(16.0/255.0);
    let gamma = gamma_of(round_d(dg as f64 / 255.0));

    old_pal = *pal;
    *pal = abuse_gamma_new_palette();
    let mut i: i32 = 0;
    while i < 256 {
        let mut or: u8 = 0;
        let mut og: u8 = 0;
        let mut ob: u8 = 0;
        palette_get(old_pal, i, &mut or, &mut og, &mut ob);
        let pr = round_d(pow(round_d(or as f64 / 255.0), gamma));
        let pg = round_d(pow(round_d(og as f64 / 255.0), gamma));
        let pb = round_d(pow(round_d(ob as f64 / 255.0), gamma));
        palette_set(*pal, i,
                    trunc_mul255(pr) as u8,
                    trunc_mul255(pg) as u8,
                    trunc_mul255(pb) as u8);
        i += 1;
    }

    palette_load(*pal);
}

// ---- gray_picker (gamma.c) and the accessors gamma.c used through C++ ----
use crate::ports::image::{image_bar, image_rectangle};
use crate::ports::jmalloc::operator_new;
use crate::ports::palette::{palette_ctor_c1_int, palette_dtor_d0};
use crate::ports::scroller::{sc_area, sc_draw, sc_draw_first, sc_find, sc_handle_event, sc_read, sc_remap,
    sc_selectable, sc_unlink, sp_area_config, sp_d0, sp_d1, sp_draw_background, sp_handle_down, sp_handle_inside_event,
    sp_handle_left, sp_handle_right, sp_handle_up, sp_note_noop, sp_ok_to_select, sp_scroll_event, sp_set_x,
    spicker_ctor_c2, spicker_reconfigure, SpickerVt, ScrollerVt};
use crate::types::button::button;
use crate::types::event::event;
use crate::types::ifield::ifield;
use crate::types::image::image;
use crate::types::info_field::info_field;
use crate::types::jwindow::jwindow;
use crate::types::scroller::spicker;
use crate::types::window_manager::window_manager;
use crate::ports::input::button_ctor_c1_vis;
use crate::ports::input::info_field_ctor_c1;
use core::ffi::c_char;

/// sizeof(spicker): gray_picker adds one int (`sc`) after the spicker base
const GRAY_SC_OFFSET: usize = core::mem::size_of::<spicker>();
const GRAY_PICKER_SIZE: usize = GRAY_SC_OFFSET + 4;

unsafe fn gp_sc(this: *mut c_void) -> *mut i32 { (this as *mut u8).add(GRAY_SC_OFFSET) as *mut i32 }

unsafe extern "C" fn gp_draw_item(this: *mut c_void, wm: *mut c_void, screen: *mut image, x: i32, y: i32, num: i32, active: i32) {
    let x2 = x + gp_item_width(this, wm) - 1;
    let y2 = y + gp_item_height(this, wm) - 1;
    let sc = *gp_sc(this);
    image_bar(screen, x as i16, y as i16, x2 as i16, y2 as i16, 0);
    image_bar(screen, x as i16, y as i16, (x2 - 3) as i16, y2 as i16, (sc + num) as u8);
    if active != 0 {
        image_rectangle(screen, x as i16, y as i16, x2 as i16, y2 as i16, 255);
    }
}
unsafe extern "C" fn gp_total(_this: *mut c_void) -> i32 { 32 }
unsafe extern "C" fn gp_item_width(_this: *mut c_void, _wm: *mut c_void) -> i32 { 12 }
unsafe extern "C" fn gp_item_height(_this: *mut c_void, _wm: *mut c_void) -> i32 { 20 }
unsafe extern "C" fn gp_activate_on_mouse_move(_this: *mut c_void) -> i32 { 0 }

/// gray_picker's vtable: the spicker slots with draw_item, total, item_width, item_height and
/// activate_on_mouse_move overridden (the destructors are the spicker ones)
pub static GRAY_PICKER_VT: SpickerVt = SpickerVt {
    s: ScrollerVt {
        off_to_top: 0,
        typeinfo: core::ptr::null(),
        area: sc_area,
        draw_first: sc_draw_first,
        draw: sc_draw,
        handle_event: sc_handle_event,
        selectable: sc_selectable,
        remap: sc_remap,
        read: sc_read,
        find: sc_find,
        unlink: sc_unlink,
        d1: sp_d1,
        d0: sp_d0,
        activate_on_mouse_move: gp_activate_on_mouse_move,
        handle_inside_event: sp_handle_inside_event,
        scroll_event: sp_scroll_event,
        handle_up: sp_handle_up,
        handle_down: sp_handle_down,
        handle_left: sp_handle_left,
        handle_right: sp_handle_right,
        area_config: sp_area_config,
        set_x: sp_set_x,
    },
    draw_background: sp_draw_background,
    draw_item: gp_draw_item,
    total: gp_total,
    item_width: gp_item_width,
    item_height: gp_item_height,
    note_selection: sp_note_noop,
    note_new_current: sp_note_noop,
    ok_to_select: sp_ok_to_select,
};

/// `new gray_picker(X, Y, ID, start, current, Next)`: spicker(X,Y,ID,1,20,0,0,Next), then cur_sel, sc, reconfigure()
unsafe fn gray_picker_new(x: i32, y: i32, id: i32, start: i32, current: i32, next: *mut c_void) -> *mut c_void {
    let p = operator_new(GRAY_PICKER_SIZE as u32) as *mut c_void;
    spicker_ctor_c2(p as *mut spicker, x, y, id, 1, 20, 0, 0, next);
    *(p as *mut *mut c_void) = GRAY_PICKER_VT.vptr() as *mut c_void;
    (*(p as *mut spicker)).cur_sel = current;
    *gp_sc(p) = start;
    spicker_reconfigure(p as *mut spicker);
    (*(p as *mut spicker)).cur_sel = current;
    p
}

unsafe fn wm_ptr() -> *mut window_manager { eh as *mut window_manager }

/// `new palette` (palette(int number_colors=256))
unsafe fn abuse_gamma_new_palette() -> *mut palette {
    let p = operator_new(core::mem::size_of::<palette>() as u32) as *mut palette;
    palette_ctor_c1_int(p, 256);
    p
}
unsafe fn abuse_gamma_delete_palette(p: *mut palette) { palette_dtor_d0(p) }
unsafe fn abuse_gamma_wm_bright() -> i32 { (*wm_ptr()).hi }
unsafe fn abuse_gamma_wm_medium() -> i32 { (*wm_ptr()).med }
unsafe fn abuse_gamma_wm_dark() -> i32 { (*wm_ptr()).low }
unsafe fn abuse_gamma_wm_set_colors(hi: i32, med: i32, low: i32) {
    (*wm_ptr()).hi = hi;
    (*wm_ptr()).med = med;
    (*wm_ptr()).low = low;
}
unsafe fn abuse_gamma_font_height() -> i32 { (*(*wm_ptr()).fnt).th }
unsafe fn abuse_gamma_event_waiting() -> i32 { event_handler_waiting((*wm_ptr()).eh) }
unsafe fn abuse_gamma_get_event(ty: *mut i32, key: *mut i32, id: *mut i32) {
    let mut ev: event = core::mem::zeroed();
    window_get_event(wm_ptr() as *mut c_void, &mut ev as *mut event as *mut c_void);
    *ty = ev.ty;
    *key = ev.key;
    *id = ev.message_id;
}
unsafe fn abuse_gamma_new_info_field(x: i32, y: i32, id: i32, s: *mut u8, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<info_field>() as u32) as *mut info_field;
    info_field_ctor_c1(p, x, y, id, s as *const c_char, next as *mut ifield);
    p as *mut c_void
}
unsafe fn abuse_gamma_new_button(x: i32, y: i32, id: i32, img: *mut c_void, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<button>() as u32) as *mut button;
    button_ctor_c1_vis(p, x, y, id, img as *mut image, next as *mut ifield);
    p as *mut c_void
}
unsafe fn abuse_gamma_new_picker(x: i32, y: i32, id: i32, start: i32, current: i32, next: *mut c_void) -> *mut c_void {
    gray_picker_new(x, y, id, start, current, next)
}
unsafe fn abuse_gamma_picker_set_pos(p: *mut c_void, x: i32) { (*(p as *mut spicker)).cur_sel = x; }
unsafe fn abuse_gamma_picker_of(w: *mut c_void) -> *mut c_void {
    input_manager_get((*(w as *mut jwindow)).inm, ID_GREEN_PICKER)
}
