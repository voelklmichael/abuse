//! imlib/filesel.c -- literal port of file_picker (its vtable, constructor and the virtuals are here) and file_dialog.
//! C++ behaviour kept as is:
//! - note_selection: `char st[200]` / `nm[200]` get `"%s/%s"` of cd (up to 199 bytes) and a name: an over-long pair
//!   overflows the buffer (g++ __sprintf_chk aborts, the Rust sprintf does not; not reachable by the selftest).
//! - draw_item: `char st[100]` gets `"<%s>"`; the same caveat for names of 97 bytes or more.
//! - a directory whose chdir fails (removed after it was listed) makes cd the process cwd (getcwd of the unchanged cwd).
//! - file_dialog allocates in g++ order (the nested `new` arguments are evaluated right to left, so the picker is
//!   built first); only the allocation addresses differ from the nested-new order, which nothing observes.
//! No floating point in this file.
use core::ffi::{c_char, c_int, c_void};
use core::ptr::null_mut;
use crate::types::file_picker::file_picker;
use crate::types::ifield::ifield;
use crate::types::image::image;
use crate::types::scroller::spicker;
use crate::types::window_manager::window_manager;
use crate::ports::input::{abuse_input_button_ctor_text, abuse_input_text_field_ctor_text, info_field_ctor_c1};
use crate::ports::jmalloc::operator_new;
use crate::ports::scroller::{sc_area, sc_draw, sc_draw_first, sc_find, sc_handle_event, sc_read, sc_remap,
    sc_selectable, sc_unlink, sp_area_config, sp_d0, sp_d1, sp_draw_background, sp_handle_down, sp_handle_inside_event,
    sp_handle_left, sp_handle_right, sp_handle_up, sp_note_noop, sp_ok_to_select, sp_scroll_event, sp_set_x,
    spicker_ctor_c2, ScrollerVt, SpickerVt};
use crate::types::button::button;
use crate::types::info_field::info_field;
use crate::types::text_field::text_field;

extern "C" {
    #[link_name = "_Z13get_directoryPcRPS_RiS1_S2_"]
    fn get_directory(path: *mut c_char, files: *mut *mut *mut c_char, tfiles: *mut c_int,
                     dirs: *mut *mut *mut c_char, tdirs: *mut c_int);
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_ZN7spicker11reconfigureEv"]
    fn spicker_reconfigure(this: *mut file_picker);
    #[link_name = "_ZN13input_manager3getEi"]
    fn input_get(this: *mut c_void, id: c_int) -> *mut c_void;
    #[link_name = "_ZN10text_field11change_dataEPciiP5imageP14window_manager"]
    fn text_change_data(this: *mut c_void, data: *mut c_char, cursor: c_int, active: c_int,
                        screen: *mut image, wm: *mut c_void);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut c_void, screen: *mut image, x: c_int, y: c_int, st: *const c_char, color: c_int);
    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut c_void, x: c_int, y: c_int, l: c_int, h: c_int, fields: *mut c_void,
                     name: *mut c_char) -> *mut c_void;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> c_int;
    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> c_int;

    fn getcwd(buf: *mut c_char, size: usize) -> *mut c_char;
    fn chdir(path: *const c_char) -> c_int;
    fn strlen(s: *const c_char) -> usize;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;


    // shim/common/tramp_filesel.cc (virtual dispatch stays in C++)
}

// filesel.c:9 layout of file_picker (shim/filesel.cc holds the table; checked at startup)
layout_check!(abuse_layout_file_picker, file_picker,
    [x, y, id, next, l, h, drag, vert, last_click, t, sx, r, c, m, last_sel, cur_sel, select, f, d, tf, td, wid, sid, cd]);

const DOT: *const c_char = b".\0".as_ptr() as *const c_char;

// ---- file_picker: vtable, constructor and the window_manager/JCFont accessors (were in shim/filesel.cc) ----

unsafe extern "C" fn fp_total(this: *mut c_void) -> c_int {
    let f = this as *mut file_picker;
    (*f).tf + (*f).td
}
unsafe extern "C" fn fp_item_width(this: *mut c_void, wm: *mut c_void) -> c_int {
    let f = this as *mut file_picker;
    (*(*(wm as *mut window_manager)).fnt).tl * (*f).wid
}
unsafe extern "C" fn fp_item_height(_this: *mut c_void, wm: *mut c_void) -> c_int {
    (*(*(wm as *mut window_manager)).fnt).th + 1
}
unsafe extern "C" fn fp_draw_item(this: *mut c_void, wm: *mut c_void, screen: *mut image, x: c_int, y: c_int, num: c_int, active: c_int) {
    abuse_filesel_draw_item(this as *mut file_picker, wm, screen, x, y, num, active)
}
unsafe extern "C" fn fp_note_selection(this: *mut c_void, wm: *mut c_void, screen: *mut image, inm: *mut c_void, x: c_int) {
    abuse_filesel_note_selection(this as *mut file_picker, wm, screen, inm, x)
}
/// ~file_picker() { free_up(); } then the spicker destructor
unsafe extern "C" fn fp_d1(this: *mut c_void) { file_picker_free_up(this as *mut file_picker); sp_d1(this) }
unsafe extern "C" fn fp_d0(this: *mut c_void) { file_picker_free_up(this as *mut file_picker); sp_d0(this) }

/// file_picker's vtable: the spicker slots with total, item_width, item_height, draw_item, note_selection and the
/// destructors overridden
pub static FILE_PICKER_VT: SpickerVt = SpickerVt {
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
        d1: fp_d1,
        d0: fp_d0,
        activate_on_mouse_move: crate::ports::scroller::sc_activate_on_mouse_move,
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
    draw_item: fp_draw_item,
    total: fp_total,
    item_width: fp_item_width,
    item_height: fp_item_height,
    note_selection: fp_note_selection,
    note_new_current: sp_note_noop,
    ok_to_select: sp_ok_to_select,
};

/// `new file_picker(X, Y, ID, Rows, Next)`: spicker(X,Y,0,Rows,1,1,0,Next), then the vptr, then the ctor body
unsafe fn abuse_filesel_new_picker(x: c_int, y: c_int, id: c_int, rows: c_int, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<file_picker>() as u32) as *mut c_void;
    spicker_ctor_c2(p as *mut spicker, x, y, 0, rows, 1, 1, 0, next);
    *(p as *mut *mut c_void) = FILE_PICKER_VT.vptr() as *mut c_void;
    abuse_filesel_ctor(p as *mut file_picker, id);
    p
}
unsafe fn abuse_filesel_new_button(x: c_int, y: c_int, id: c_int, text: *mut c_char, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<button>() as u32) as *mut button;
    abuse_input_button_ctor_text(p, x, y, id, text, next as *mut ifield);
    p as *mut c_void
}
unsafe fn abuse_filesel_new_text(x: c_int, y: c_int, id: c_int, prompt: *mut c_char, format: *mut c_char,
                                 data: *mut c_char, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<text_field>() as u32) as *mut text_field;
    abuse_input_text_field_ctor_text(p, x, y, id, prompt, format, data, next as *mut ifield);
    p as *mut c_void
}
unsafe fn abuse_filesel_new_info(x: c_int, y: c_int, id: c_int, info: *mut c_char, next: *mut c_void) -> *mut c_void {
    let p = operator_new(core::mem::size_of::<info_field>() as u32) as *mut info_field;
    info_field_ctor_c1(p, x, y, id, info, next as *mut ifield);
    p as *mut c_void
}
unsafe fn abuse_filesel_wm_font(wm: *mut c_void) -> *mut c_void { (*(wm as *mut window_manager)).fnt as *mut c_void }
unsafe fn abuse_filesel_wm_black(wm: *mut c_void) -> c_int { (*(wm as *mut window_manager)).bk }
unsafe fn abuse_filesel_wm_bright(wm: *mut c_void) -> c_int { (*(wm as *mut window_manager)).hi }
unsafe fn abuse_filesel_wm_medium(wm: *mut c_void) -> c_int { (*(wm as *mut window_manager)).med }
unsafe fn abuse_filesel_font_height(wm: *mut c_void) -> c_int { (*(*(wm as *mut window_manager)).fnt).th }

// filesel.c:26 file_picker::free_up
#[export_name = "_ZN11file_picker7free_upEv"]
pub unsafe extern "C" fn file_picker_free_up(this: *mut file_picker) {
    let mut i: c_int = 0;
    while i < (*this).tf {
        jfree(*(*this).f.add(i as usize) as *mut c_void);
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < (*this).td {
        jfree(*(*this).d.add(i as usize) as *mut c_void);
        i = i.wrapping_add(1);
    }
    if (*this).tf != 0 {
        jfree((*this).f as *mut c_void);
    }
    if (*this).td != 0 {
        jfree((*this).d as *mut c_void);
    }
}

// filesel.c:37 file_picker::note_selection (virtual; forwarded from shim/filesel.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_filesel_note_selection(this: *mut file_picker, wm: *mut c_void, screen: *mut image,
                                                      inm: *mut c_void, x: c_int) {
    if x < (*this).td {
        if strcmp(*(*this).d.add(x as usize), DOT) != 0 {
            let (mut x1, mut y1, mut x2, mut y2): (c_int, c_int, c_int, c_int) = (0, 0, 0, 0);
            abuse_filesel_varea(this as *mut c_void, &mut x1, &mut y1, &mut x2, &mut y2, wm);
            image_bar(screen, x1 as i16, y1 as i16, x2 as i16, y2 as i16, abuse_filesel_wm_medium(wm) as u8);

            let mut st = [0 as c_char; 200];
            let mut curdir = [0 as c_char; 200];
            sprintf(st.as_mut_ptr(), b"%s/%s\0".as_ptr() as *const c_char, (*this).cd.as_ptr(), *(*this).d.add(x as usize));
            getcwd(curdir.as_mut_ptr(), 200);
            chdir(st.as_ptr());
            getcwd((*this).cd.as_mut_ptr(), 200);
            chdir(curdir.as_ptr());

            file_picker_free_up(this);
            get_directory((*this).cd.as_mut_ptr(), &mut (*this).f, &mut (*this).tf, &mut (*this).d, &mut (*this).td);
            (*this).wid = 0;
            let mut i: c_int = 0;
            while i < (*this).tf {
                if strlen(*(*this).f.add(i as usize)) > (*this).wid as usize {
                    (*this).wid = strlen(*(*this).f.add(i as usize)) as c_int;
                }
                i = i.wrapping_add(1);
            }
            i = 0;
            while i < (*this).td {
                if strlen(*(*this).d.add(i as usize)).wrapping_add(2) > (*this).wid as usize {
                    (*this).wid = strlen(*(*this).d.add(i as usize)).wrapping_add(2) as c_int;
                }
                i = i.wrapping_add(1);
            }
            (*this).sx = 0;

            spicker_reconfigure(this);
            abuse_filesel_vdraw_first(this as *mut c_void, screen, wm);
        }
    } else {
        let mut nm = [0 as c_char; 200];
        sprintf(nm.as_mut_ptr(), b"%s/%s\0".as_ptr() as *const c_char, (*this).cd.as_ptr(),
                *(*this).f.add((x - (*this).td) as usize));
        let link = input_get(inm, (*this).sid);
        text_change_data(link, nm.as_mut_ptr(), strlen(nm.as_ptr()) as c_int, 1, screen, wm);
    }
}

// filesel.c:79 file_picker::draw_item (virtual; forwarded from shim/filesel.cc)
#[no_mangle]
pub unsafe extern "C" fn abuse_filesel_draw_item(this: *mut file_picker, wm: *mut c_void, screen: *mut image,
                                                 x: c_int, y: c_int, num: c_int, active: c_int) {
    if active != 0 {
        let iw = abuse_filesel_vitem_width(this as *mut c_void, wm);
        let ih = abuse_filesel_vitem_height(this as *mut c_void, wm);
        image_bar(screen, x as i16, y as i16, x.wrapping_add(iw).wrapping_sub(1) as i16,
                  y.wrapping_add(ih).wrapping_sub(1) as i16, abuse_filesel_wm_black(wm) as u8);
    }
    let font = abuse_filesel_wm_font(wm);
    if num < (*this).td {
        let mut st = [0 as c_char; 100];
        sprintf(st.as_mut_ptr(), b"<%s>\0".as_ptr() as *const c_char, *(*this).d.add(num as usize));
        jcfont_put_string(font, screen, x, y, st.as_ptr(), abuse_filesel_wm_bright(wm));
    } else {
        jcfont_put_string(font, screen, x, y, *(*this).f.add((num - (*this).td) as usize),
                          abuse_filesel_wm_bright(wm));
    }
}

// filesel.c:93 file_picker::file_picker (body; the spicker base and the vptr are set by abuse_filesel_new_picker)
#[no_mangle]
pub unsafe extern "C" fn abuse_filesel_ctor(this: *mut file_picker, id: c_int) {
    (*this).sid = id;
    strcpy((*this).cd.as_mut_ptr(), DOT);
    get_directory((*this).cd.as_mut_ptr(), &mut (*this).f, &mut (*this).tf, &mut (*this).d, &mut (*this).td);
    (*this).wid = 0;
    let mut i: c_int = 0;
    while i < (*this).tf {
        if strlen(*(*this).f.add(i as usize)) > (*this).wid as usize {
            (*this).wid = strlen(*(*this).f.add(i as usize)) as c_int;
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < (*this).td {
        if strlen(*(*this).d.add(i as usize)).wrapping_add(2) > (*this).wid as usize {
            (*this).wid = strlen(*(*this).d.add(i as usize)).wrapping_add(2) as c_int;
        }
        i = i.wrapping_add(1);
    }
    spicker_reconfigure(this);
}

// filesel.c:111 file_dialog
#[export_name = "_Z11file_dialogP14window_managerPcS1_iS1_iS1_S1_i"]
pub unsafe extern "C" fn file_dialog(wm: *mut c_void, prompt: *mut c_char, def: *mut c_char, ok_id: c_int,
                                     ok_name: *mut c_char, cancel_id: c_int, cancel_name: *mut c_char,
                                     filename_str: *mut c_char, filename_id: c_int) -> *mut c_void {
    let wl = frame_left();
    let wh = frame_top();
    let wh2 = wh.wrapping_add(5).wrapping_add(abuse_filesel_font_height(wm)).wrapping_add(5);
    let wh3 = wh2.wrapping_add(abuse_filesel_font_height(wm)).wrapping_add(12);
    // g++ evaluates the nested new-expression arguments right to left: picker, cancel, ok, text, info
    let picker = abuse_filesel_new_picker(wl.wrapping_add(15),
                                          wh3.wrapping_add(abuse_filesel_font_height(wm)).wrapping_add(10),
                                          filename_id, 8, null_mut());
    let cancel = abuse_filesel_new_button(wl.wrapping_add(100), wh3, cancel_id, cancel_name, picker);
    let ok = abuse_filesel_new_button(wl.wrapping_add(50), wh3, ok_id, ok_name, cancel);
    let text = abuse_filesel_new_text(wl, wh2, filename_id, b">\0".as_ptr() as *mut c_char,
                                      b"****************************************\0".as_ptr() as *mut c_char,
                                      def, ok);
    let info = abuse_filesel_new_info(wl.wrapping_add(5), wh.wrapping_add(5), 0, prompt, text);
    wm_new_window(wm, 0, 0, -1, -1, info, filename_str)
}

// ---- filesel virtual calls (formerly shim/common/tramp_filesel.cc): scroller area (0), draw_first (1), spicker item_width (23), item_height (24).
pub(crate) unsafe fn abuse_filesel_varea(o: *mut c_void, x1: *mut c_int, y1: *mut c_int, x2: *mut c_int, y2: *mut c_int, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_int, *mut c_int, *mut c_int, *mut c_int, *mut c_void)>(o as *mut c_void, 0)(o as *mut c_void, x1, y1, x2, y2, wm)
}
pub(crate) unsafe fn abuse_filesel_vdraw_first(o: *mut c_void, screen: *mut image, wm: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, *mut c_void)>(o as *mut c_void, 1)(o as *mut c_void, screen, wm)
}
pub(crate) unsafe fn abuse_filesel_vitem_width(o: *mut c_void, wm: *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(o as *mut c_void, 23)(o as *mut c_void, wm)
}
pub(crate) unsafe fn abuse_filesel_vitem_height(o: *mut c_void, wm: *mut c_void) -> c_int {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(o as *mut c_void, 24)(o as *mut c_void, wm)
}
