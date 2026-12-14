//! imlib/guistat.c -- literal port. The ctor, vtable and virtual methods of gui_status_manager are C++
//! forwarders in shim/guistat.cc; the node class (private to guistat.c) is a Rust struct allocated with
//! operator new (32 bytes, as guistat.o), its ctor and dtor are reproduced by hand in the same order.
//! Object access to window_manager/jwindow/JCFont/visual_object goes through shim/common/tramp_guistat.cc.
//! Integer rules: `long` is 32 bit; the C++ wraps (-fwrapv), so every expression uses wrapping ops.
//! x87: the only double is `time_marker::diff_time`. guistat.o compares the st0 value with 1.0 unrounded
//! (fcomip); the Rust stores it as f64 (fstpl) first. The two agree for every value diff_time returns
//! (s + k/1e6 with |k| < 1e6: the value is exactly 1.0 or at least 1e-6 away from it), so the branch is the same.
use core::ffi::c_void;
use core::ptr::null_mut;
use crate::types::fonts::JCFont;
use crate::types::gui_status_manager::gui_status_manager;
use crate::types::image::image;
use crate::types::time_marker::time_marker;

extern "C" {

    static mut xres: u32; // globals / video.hpp: unsigned xres

    #[link_name = "_Z9frame_topv"]
    fn frame_top() -> i32;
    #[link_name = "_Z12frame_bottomv"]
    fn frame_bottom() -> i32;
    #[link_name = "_Z10frame_leftv"]
    fn frame_left() -> i32;
    #[link_name = "_Z11frame_rightv"]
    fn frame_right() -> i32;

    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut u8;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Znwj"]
    fn operator_new(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);
    fn strlen(s: *const u8) -> usize;
    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;

    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_marker_ctor(this: *mut time_marker);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;

    #[link_name = "_ZN14window_manager10new_windowEiiiiP6ifieldPc"]
    fn wm_new_window(this: *mut c_void, x: i32, y: i32, l: i32, h: i32, fields: *mut c_void, name: *const u8) -> *mut c_void;
    #[link_name = "_ZN14window_manager12close_windowEP7jwindow"]
    fn wm_close_window(this: *mut c_void, j: *mut c_void);
    #[link_name = "_ZN14window_manager12flush_screenEv"]
    fn wm_flush_screen(this: *mut c_void);

    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(this: *mut image, x1: i16, y1: i16, x2: i16, y2: i16, color: u8);
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn jcfont_put_string(this: *mut JCFont, screen: *mut image, x: i32, y: i32, st: *mut u8, color: i32);

}

/// class gui_status_node (guistat.c:5). Members in declaration order; 32 bytes (operator new(0x20) in push).
#[repr(C)]
pub struct gui_status_node {
    pub name: *mut u8,
    pub next: *mut gui_status_node,
    pub show: *mut c_void,     // visual_object*
    pub stat_win: *mut c_void, // jwindow*
    pub wm: *mut c_void,       // window_manager*
    pub last_update: i32,
    pub last_time: time_marker,
}

/// `gui_status_node::~gui_status_node()` (guistat.c:27), out-of-line D1 and D2 (both T in guistat.o).
/// The node itself is not freed here (pop does that).
unsafe fn node_dtor(this: *mut gui_status_node) {
    jfree((*this).name as *mut c_void);
    if !(*this).show.is_null() {
        operator_delete((*this).show); // visual_object has no virtual dtor: plain operator delete
    }
    if !(*this).stat_win.is_null() {
        wm_close_window((*this).wm, (*this).stat_win);
        wm_flush_screen((*this).wm);
    }
}

#[export_name = "_ZN15gui_status_nodeD1Ev"]
pub unsafe extern "C" fn gui_status_node_dtor_d1(this: *mut gui_status_node) {
    node_dtor(this)
}

#[export_name = "_ZN15gui_status_nodeD2Ev"]
pub unsafe extern "C" fn gui_status_node_dtor_d2(this: *mut gui_status_node) {
    node_dtor(this)
}

/// `void gui_status_manager::draw_bar(gui_status_node *whom, int perc)`  (guistat.c:43)
#[export_name = "_ZN18gui_status_manager8draw_barEP15gui_status_nodei"]
pub unsafe extern "C" fn gui_status_manager_draw_bar(this: *mut gui_status_manager, whom: *mut gui_status_node, perc: i32) {
    let wm = (*this).wm;
    let sw = (*whom).stat_win;
    // long l=x2()-x1()-6; long h=font->height();   (32-bit long arithmetic)
    let x1 = abuse_guistat_win_x1(sw);
    let x2 = abuse_guistat_win_x2(sw);
    let l: i32 = x2.wrapping_sub(x1).wrapping_sub(6);
    let h: i32 = (*abuse_guistat_wm_font(wm)).th;
    let y2 = abuse_guistat_win_y2(sw);
    let scr = abuse_guistat_win_screen(sw);

    image_bar(
        scr,
        x1.wrapping_add(1) as i16,
        y2.wrapping_sub(h).wrapping_sub(1) as i16,
        x2.wrapping_sub(1) as i16,
        y2.wrapping_sub(1) as i16,
        abuse_guistat_wm_black(wm) as u8,
    );
    image_bar(
        scr,
        x1.wrapping_add(2) as i16,
        y2.wrapping_sub(h) as i16,
        x2.wrapping_sub(2) as i16,
        y2.wrapping_sub(2) as i16,
        abuse_guistat_wm_dark(wm) as u8,
    );
    if perc != 0 {
        image_bar(
            scr,
            x1.wrapping_add(3) as i16,
            y2.wrapping_sub(h).wrapping_add(1) as i16,
            // x1()+l*perc/100: l*perc is a 32-bit long product, the division is signed 32-bit
            x1.wrapping_add(l.wrapping_mul(perc) / 100) as i16,
            y2.wrapping_sub(3) as i16,
            abuse_guistat_wm_bright(wm) as u8,
        );
    }
}

/// `void gui_status_manager::push(char *name, visual_object *show)`  (guistat.c:62)
/// new gui_status_node: operator new(32), then the ctor: last_time is default-constructed (time_marker()),
/// then name = strcpy(jmalloc(strlen+1)), then the fields. The guistat.o order is kept.
pub unsafe fn push(this: *mut gui_status_manager, name: *mut u8, show: *mut c_void) {
    let n = operator_new(core::mem::size_of::<gui_status_node>() as u32) as *mut gui_status_node;
    time_marker_ctor(&mut (*n).last_time);
    let len = strlen(name) as i32 + 1;
    let m = jmalloc(len, b"status name\0".as_ptr());
    (*n).name = strcpy(m, name);
    (*n).next = (*this).first as *mut gui_status_node;
    (*n).show = show;
    (*n).stat_win = null_mut();
    (*n).wm = (*this).wm;
    (*n).last_update = 0;
    (*this).first = n as *mut c_void;
}

/// `gui_status_manager::gui_status_manager(window_manager *WM)`  (guistat.c:67); vptr is set by the shim.
pub unsafe fn ctor(this: *mut gui_status_manager, wm: *mut c_void) {
    (*this).wm = wm;
    (*this).first = null_mut();
    // strcpy(title,"STATUS"): title[0..7] including the NUL; the rest of the buffer is left as it is
    let s = b"STATUS\0";
    let mut i = 0;
    while i < s.len() {
        (*this).title[i] = s[i];
        i += 1;
    }
    (*this).last_perc = 0;
}

/// `void gui_status_manager::update(int percentage)`  (guistat.c:75; the disassembly is the .part.0 clone)
pub unsafe fn update(this: *mut gui_status_manager, percentage: i32) {
    (*this).last_perc = percentage;
    let first = (*this).first as *mut gui_status_node;
    if first.is_null() {
        return;
    }
    if (*first).stat_win.is_null() {
        // time_marker now; if (now.diff_time(&first->last_time)>1)   (guistat.o: fcomip with 1.0, jbe skips; NaN skips)
        let mut now = time_marker { seconds: 0, micro_seconds: 0 };
        time_marker_ctor(&mut now);
        if diff_time(&mut now, &mut (*first).last_time) > 1.0 {
            let wm = (*this).wm;
            let font = abuse_guistat_wm_font(wm);
            // long wx=xres/2, wy=10, len1=strlen*width+10, len2=0, len3, h1=height+5, h2=show? height : 0
            let mut wx: i32 = (xres / 2) as i32;
            let mut wy: i32 = 10;
            let len1: i32 = (strlen((*first).name) as u32).wrapping_mul((*font).tl as u32).wrapping_add(10) as i32;
            let mut len2: i32 = 0;
            let h1: i32 = (*font).th.wrapping_add(5);
            let show = (*first).show;
            let h2: i32 = if show.is_null() { 0 } else { abuse_guistat_show_height(show, wm) };
            if !show.is_null() {
                len2 = abuse_guistat_show_width(show, wm) / 2;
            }
            let len3: i32 = if len2 > len1 { len2 } else { len1 };
            wx = wx.wrapping_sub(len3 / 2);

            let mut p = (*first).next;
            while !p.is_null() && (*p).stat_win.is_null() {
                p = (*p).next;
            }
            if !p.is_null() {
                let pw = (*p).stat_win;
                wy = abuse_guistat_win_y(pw)
                    .wrapping_add(abuse_guistat_win_y2(pw))
                    .wrapping_add(5);
            }

            let mx = frame_left();
            let my = frame_top();
            (*first).stat_win = wm_new_window(
                wm,
                wx,
                wy,
                len3,
                h1.wrapping_mul(2).wrapping_add(h2),
                null_mut(),
                b"status\0".as_ptr(),
            );
            jcfont_put_string(
                font,
                abuse_guistat_win_screen((*first).stat_win),
                mx.wrapping_add(1),
                my.wrapping_add(1),
                (*first).name,
                abuse_guistat_wm_black(wm),
            );
            jcfont_put_string(
                font,
                abuse_guistat_win_screen((*first).stat_win),
                mx,
                my,
                (*first).name,
                abuse_guistat_wm_bright(wm),
            );
            if !(*first).show.is_null() {
                let sw = (*first).stat_win;
                let sx = (abuse_guistat_win_x2(sw).wrapping_sub(abuse_guistat_win_x1(sw)) / 2)
                    .wrapping_sub(abuse_guistat_show_width((*first).show, wm) / 2);
                abuse_guistat_show_draw(
                    (*first).show,
                    abuse_guistat_win_screen(sw),
                    sx,
                    my.wrapping_add(h1),
                    wm,
                    null_mut(),
                );
            }
            gui_status_manager_draw_bar(this, first, percentage);
            wm_flush_screen(wm);
        }
    } else if percentage > (*first).last_update {
        (*first).last_update = percentage;
        gui_status_manager_draw_bar(this, first, percentage);
        wm_flush_screen((*this).wm);
    }
}

/// `void gui_status_manager::force_display()`  (guistat.c:120)
pub unsafe fn force_display(this: *mut gui_status_manager) {
    update(this, (*this).last_perc);
}

/// `void gui_status_manager::pop()`  (guistat.c:125); CONDITION is compiled out (NO_CHECK).
pub unsafe fn pop(this: *mut gui_status_manager) {
    let p = (*this).first as *mut gui_status_node;
    (*this).first = (*p).next as *mut c_void;
    node_dtor(p);
    operator_delete(p as *mut c_void);
}

// ---- forwarders called by shim/guistat.cc ----

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_ctor(this: *mut gui_status_manager, wm: *mut c_void) {
    ctor(this, wm)
}

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_push(this: *mut gui_status_manager, name: *mut u8, show: *mut c_void) {
    push(this, name, show)
}

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_update(this: *mut gui_status_manager, percentage: i32) {
    update(this, percentage)
}

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_pop(this: *mut gui_status_manager) {
    pop(this)
}

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_force_display(this: *mut gui_status_manager) {
    force_display(this)
}

// ---- accessors (guistat.cc: window manager and window reads moved from shim/common/tramp_guistat.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_win_screen(j: *mut c_void) -> *mut image { (*(j as *mut crate::types::jwindow::jwindow)).screen }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_win_x1(j: *mut c_void) -> i32 { frame_left() }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_win_x2(j: *mut c_void) -> i32 { (*(j as *mut crate::types::jwindow::jwindow)).l - frame_right() - 1 }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_win_y(j: *mut c_void) -> i32 { (*(j as *mut crate::types::jwindow::jwindow)).y }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_win_y2(j: *mut c_void) -> i32 { (*(j as *mut crate::types::jwindow::jwindow)).h - frame_bottom() - 1 }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_wm_black(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).bk }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_wm_bright(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).hi }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_wm_dark(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).low }

#[no_mangle]
pub unsafe extern "C" fn abuse_guistat_wm_font(wm: *mut c_void) -> *mut JCFont { (*(wm as *mut crate::types::window_manager::window_manager)).fnt as *mut crate::types::fonts::JCFont }

// ---- gui_status_manager's vtable and Itanium entry points (were in shim/guistat.cc). The slots are the four
// status_manager virtuals in declaration order (push, update, pop, force_display); there is no virtual destructor.
#[export_name = "_ZTV18gui_status_manager"]
pub static GUI_STATUS_VT: crate::ports::status::StatusVt = crate::ports::status::StatusVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    push: gui_status_push_slot,
    update: gui_status_update_slot,
    pop: gui_status_pop_slot,
    force_display: gui_status_force_slot,
};
unsafe extern "C" fn gui_status_push_slot(this: *mut c_void, name: *mut u8, show: *mut c_void) {
    abuse_guistat_push(this as *mut gui_status_manager, name, show)
}
unsafe extern "C" fn gui_status_update_slot(this: *mut c_void, percentage: i32) {
    abuse_guistat_update(this as *mut gui_status_manager, percentage)
}
unsafe extern "C" fn gui_status_pop_slot(this: *mut c_void) {
    abuse_guistat_pop(this as *mut gui_status_manager)
}
unsafe extern "C" fn gui_status_force_slot(this: *mut c_void) {
    abuse_guistat_force_display(this as *mut gui_status_manager)
}

/// `gui_status_manager::gui_status_manager(window_manager *WM)`: the vptr, then the body.
#[export_name = "_ZN18gui_status_managerC2EP14window_manager"]
pub unsafe extern "C" fn gui_status_manager_ctor_c2(this: *mut gui_status_manager, wm: *mut c_void) {
    (*this).vptr = GUI_STATUS_VT.vptr();
    abuse_guistat_ctor(this, wm)
}
#[export_name = "_ZN18gui_status_managerC1EP14window_manager"]
pub unsafe extern "C" fn gui_status_manager_ctor_c1(this: *mut gui_status_manager, wm: *mut c_void) {
    gui_status_manager_ctor_c2(this, wm)
}

// ---- visual_object virtuals (formerly shim/common/tramp_guistat.cc): draw 0, width 1, height 2 (visobj.hpp).
pub(crate) unsafe fn abuse_guistat_show_width(show: *mut c_void, wm: *mut c_void) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(show, 1)(show, wm)
}
pub(crate) unsafe fn abuse_guistat_show_height(show: *mut c_void, wm: *mut c_void) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(show, 2)(show, wm)
}
pub(crate) unsafe fn abuse_guistat_show_draw(show: *mut c_void, screen: *mut image, x: i32, y: i32, wm: *mut c_void, f: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut image, i32, i32, *mut c_void, *mut c_void)>(show, 0)(show, screen, x, y, wm, f)
}
