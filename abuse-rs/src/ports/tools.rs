//! imlib/tools.c -- literal port. ctor/dtor/vtable of tool_picker are in shim/tools.cc.
use crate::types::tool_picker::tool_picker_tail;
use core::ffi::c_void;

extern "C" {
    // shim/common/tramp_tools.cc: &tool_picker::map (the offset comes from the C++ class)
    fn abuse_tools_tail(t: *mut c_void) -> *mut tool_picker_tail;
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(p: *mut c_void) -> *mut c_void;
    #[link_name = "_ZN7spicker11reconfigureEv"]
    fn spicker_reconfigure(t: *mut c_void);
    #[link_name = "_ZN8scroller10draw_firstEP5imageP14window_manager"]
    fn scroller_draw_first(t: *mut c_void, screen: *mut c_void, wm: *mut c_void);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(im: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32, color: i32);

    fn abuse_tools_delete_palette(p: *mut c_void);
    fn abuse_tools_delete_filter(f: *mut c_void);
    fn abuse_tools_delete_visual(v: *mut c_void);
    fn abuse_tools_new_filter(a: *mut c_void, b: *mut c_void) -> *mut c_void;
    fn abuse_tools_vis_width(v: *mut c_void, wm: *mut c_void) -> i32;
    fn abuse_tools_vis_height(v: *mut c_void, wm: *mut c_void) -> i32;
    fn abuse_tools_vis_draw(v: *mut c_void, s: *mut c_void, x: i32, y: i32, wm: *mut c_void, f: *mut c_void);
}

// tools.c:5 (body of ~tool_picker; base destructors run in the shim)
#[no_mangle]
pub unsafe extern "C" fn abuse_tools_dtor(t: *mut c_void) {
    let p = abuse_tools_tail(t);
    abuse_tools_delete_palette((*p).old_pal as *mut c_void);
    abuse_tools_delete_filter((*p).map as *mut c_void);
    let mut i = 0;
    while i < (*p).total_icons {
        abuse_tools_delete_visual(*(*p).icons.offset(i as isize) as *mut c_void);
        i += 1;
    }
}

// tools.c:12
#[export_name = "_ZN11tool_picker5remapEP7paletteP14window_managerP5image"]
pub unsafe extern "C" fn tool_picker_remap(t: *mut c_void, pal: *mut c_void, wm: *mut c_void, screen: *mut c_void) {
    let p = abuse_tools_tail(t);
    abuse_tools_delete_filter((*p).map as *mut c_void);
    (*p).map = abuse_tools_new_filter((*p).old_pal as *mut c_void, pal) as *mut u8;
    scroller_draw_first(t, screen, wm);
}

// tools.c:19 (body of constructor, after spicker base init)
#[no_mangle]
pub unsafe extern "C" fn abuse_tools_ctor(
    t: *mut c_void,
    icons: *mut *mut u8,
    ids: *mut i32,
    total_ic: i32,
    icon_palette: *mut c_void,
    pal: *mut c_void,
    wm: *mut c_void,
) {
    let p = abuse_tools_tail(t);
    (*p).ih = 0;
    (*p).iw = 0;
    (*p).icons = icons;
    (*p).ids = ids;
    (*p).total_icons = total_ic;
    let mut i = 0;
    while i < total_ic {
        let ic = *icons.offset(i as isize) as *mut c_void;
        if abuse_tools_vis_width(ic, wm) > (*p).iw {
            (*p).iw = abuse_tools_vis_width(ic, wm);
        }
        if abuse_tools_vis_height(ic, wm) > (*p).ih {
            (*p).ih = abuse_tools_vis_height(ic, wm);
        }
        i += 1;
    }
    (*p).map = abuse_tools_new_filter(icon_palette, pal) as *mut u8;
    (*p).old_pal = palette_copy(icon_palette) as *mut u8;
    spicker_reconfigure(t);
}

// tools.c:37
#[no_mangle]
pub unsafe extern "C" fn abuse_tools_draw_item(
    t: *mut c_void,
    wm: *mut c_void,
    screen: *mut c_void,
    x: i32,
    y: i32,
    num: i32,
    active: i32,
) {
    let p = abuse_tools_tail(t);
    let x2 = x.wrapping_add((*p).iw).wrapping_sub(1) as i16 as i32;
    let y2 = y.wrapping_add((*p).ih).wrapping_sub(1) as i16 as i32;
    if active == 0 {
        image_bar(screen, x as i16 as i32, y as i16 as i32, x2, y2, abuse_tools_wm_black(wm) as u8 as i32);
    } else {
        image_bar(screen, x as i16 as i32, y as i16 as i32, x2, y2, abuse_tools_wm_bright(wm) as u8 as i32);
    }
    abuse_tools_vis_draw(*(*p).icons.offset(num as isize) as *mut c_void, screen, x, y, wm, (*p).map as *mut c_void);
}

// ---- accessors (tools.cc: tool-picker tail and window-manager colours moved from shim/common/tramp_tools.cc (PLAN 4.5)) ----

#[no_mangle]
pub unsafe extern "C" fn abuse_tools_wm_black(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).bk }

#[no_mangle]
pub unsafe extern "C" fn abuse_tools_wm_bright(wm: *mut c_void) -> i32 { (*(wm as *mut crate::types::window_manager::window_manager)).hi }
