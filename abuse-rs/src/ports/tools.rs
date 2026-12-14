//! imlib/tools.c -- literal port. ctor/dtor/vtable of tool_picker are in shim/tools.cc.
use crate::types::tool_picker::tool_picker_tail;
use core::ffi::c_void;

extern "C" {
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(p: *mut c_void) -> *mut c_void;
    #[link_name = "_ZN7spicker11reconfigureEv"]
    fn spicker_reconfigure(t: *mut c_void);
    #[link_name = "_ZN8scroller10draw_firstEP5imageP14window_manager"]
    fn scroller_draw_first(t: *mut c_void, screen: *mut c_void, wm: *mut c_void);
    #[link_name = "_ZN5image3barEssssh"]
    fn image_bar(im: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32, color: i32);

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

// ---- tool_picker's vtable, constructor and destructors (were in shim/tools.cc). The tool_picker tail (map, icons,
// ids, total_icons, iw, ih, old_pal) follows the spicker base, which is abuse_layout_spicker[0] = 72 bytes. The
// vtable is the spicker layout with draw_item, total, item_width, item_height and note_new_current replaced. ----
use crate::ports::scroller::{ScrollerVt, SpickerVt, sc_area, sc_draw_first, sc_draw, sc_handle_event, sc_selectable,
    sc_remap, sc_read, sc_find, sc_unlink, sc_activate_on_mouse_move, sp_d1, sp_draw_background, sp_handle_inside_event,
    sp_scroll_event, sp_handle_up, sp_handle_down, sp_handle_left, sp_handle_right, sp_area_config, sp_set_x,
    sp_note_noop, sp_ok_to_select};
const TOOL_TAIL_OFFSET: usize = 72;
unsafe fn tool_tail(this: *mut c_void) -> *mut tool_picker_tail {
    (this as *mut u8).add(TOOL_TAIL_OFFSET) as *mut tool_picker_tail
}
extern "C" {
}
unsafe extern "C" fn tp_draw_item(this: *mut c_void, wm: *mut c_void, screen: *mut crate::types::image::image, x: i32, y: i32, num: i32, active: i32) {
    abuse_tools_draw_item(this, wm, screen as *mut c_void, x, y, num, active)
}
unsafe extern "C" fn tp_total(this: *mut c_void) -> i32 {
    (*tool_tail(this)).total_icons
}
unsafe extern "C" fn tp_item_width(this: *mut c_void, _wm: *mut c_void) -> i32 {
    (*tool_tail(this)).iw
}
unsafe extern "C" fn tp_item_height(this: *mut c_void, _wm: *mut c_void) -> i32 {
    (*tool_tail(this)).ih
}
unsafe extern "C" fn tp_note_new_current(this: *mut c_void, wm: *mut c_void, _screen: *mut crate::types::image::image, _inm: *mut c_void, x: i32) {
    let id = *(*tool_tail(this)).ids.add(x as usize);
    abuse_tools_push_id_event(wm, id)
}
unsafe extern "C" fn tp_d1(this: *mut c_void) {
    abuse_tools_dtor(this);
    sp_d1(this)
}
unsafe extern "C" fn tp_d0(this: *mut c_void) {
    tp_d1(this);
    tool_op_delete(this);
}
extern "C" {
    #[link_name = "_ZdlPv"]
    fn tool_op_delete(p: *mut c_void);
}

#[export_name = "_ZTV11tool_picker"]
pub static TOOL_PICKER_VT: SpickerVt = SpickerVt {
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
        d1: tp_d1,
        d0: tp_d0,
        activate_on_mouse_move: sc_activate_on_mouse_move,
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
    draw_item: tp_draw_item,
    total: tp_total,
    item_width: tp_item_width,
    item_height: tp_item_height,
    note_selection: sp_note_noop,
    note_new_current: tp_note_new_current,
    ok_to_select: sp_ok_to_select,
};

/// `tool_picker::tool_picker(X, Y, ID, show_h, Icons, Ids, total_ic, icon_palette, pal, wm, Next) : spicker(X,Y,ID,show_h,1,1,0,Next)`
#[export_name = "_ZN11tool_pickerC2EiiiiPP13visual_objectPiiP7paletteS5_P14window_managerP6ifield"]
pub unsafe extern "C" fn tool_picker_ctor_c2(this: *mut c_void, x: i32, y: i32, id: i32, show_h: i32, icons: *mut *mut c_void,
                                             ids: *mut i32, total_ic: i32, icon_palette: *mut c_void, pal: *mut c_void,
                                             wm: *mut c_void, next: *mut c_void) {
    crate::ports::scroller::spicker_ctor_c2(this as *mut crate::types::scroller::spicker, x, y, id, show_h, 1, 1, 0, next);
    *(this as *mut *mut c_void) = TOOL_PICKER_VT.vptr() as *mut c_void;
    abuse_tools_ctor(this, icons as *mut *mut u8, ids, total_ic, icon_palette, pal, wm)
}
#[export_name = "_ZN11tool_pickerC1EiiiiPP13visual_objectPiiP7paletteS5_P14window_managerP6ifield"]
pub unsafe extern "C" fn tool_picker_ctor_c1(this: *mut c_void, x: i32, y: i32, id: i32, show_h: i32, icons: *mut *mut c_void,
                                             ids: *mut i32, total_ic: i32, icon_palette: *mut c_void, pal: *mut c_void,
                                             wm: *mut c_void, next: *mut c_void) {
    tool_picker_ctor_c2(this, x, y, id, show_h, icons, ids, total_ic, icon_palette, pal, wm, next)
}
#[export_name = "_ZN11tool_pickerD2Ev"]
pub unsafe extern "C" fn tool_picker_dtor_d2(this: *mut c_void) {
    tp_d1(this)
}
#[export_name = "_ZN11tool_pickerD1Ev"]
pub unsafe extern "C" fn tool_picker_dtor_d1(this: *mut c_void) {
    tp_d1(this)
}


// ---- formerly shim/common/tramp_tools.cc. tool_picker's tail starts at &map = sizeof(spicker) = 72 (layout_frozen).
extern "C" {
    #[link_name = "_ZN6filterC1EP7paletteS1_"]
    fn tools_filter_ctor_pal(this: *mut c_void, from: *mut c_void, to: *mut c_void);
}
unsafe fn abuse_tools_tail(t: *mut c_void) -> *mut crate::types::tool_picker::tool_picker_tail {
    (t as *mut u8).add(72) as *mut crate::types::tool_picker::tool_picker_tail
}
unsafe fn abuse_tools_delete_palette(p: *mut c_void) {
    crate::ports::palette::palette_d0(p)
}
/// `delete f` on a filter: ~filter() { jfree(fdat); } then operator delete (no virtuals).
unsafe fn abuse_tools_delete_filter(f: *mut c_void) {
    if f.is_null() { return; }
    crate::ports::jmalloc::jfree((*(f as *mut crate::types::filter::filter)).fdat as *mut c_void);
    crate::ports::jmalloc::operator_delete(f);
}
/// `delete v` on a visual_object: no virtual destructor and no destructor body, so operator delete only.
unsafe fn abuse_tools_delete_visual(v: *mut c_void) {
    if !v.is_null() { crate::ports::jmalloc::operator_delete(v) }
}
unsafe fn abuse_tools_new_filter(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::filter::filter>() as u32);
    tools_filter_ctor_pal(p, a, b);
    p
}
unsafe fn abuse_tools_vis_width(v: *mut c_void, wm: *mut c_void) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(v, 1)(v, wm)
}
unsafe fn abuse_tools_vis_height(v: *mut c_void, wm: *mut c_void) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(v, 2)(v, wm)
}
unsafe fn abuse_tools_vis_draw(v: *mut c_void, s: *mut c_void, x: i32, y: i32, wm: *mut c_void, f: *mut c_void) {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void, *mut c_void, i32, i32, *mut c_void, *mut c_void)>(v, 0)(v, s, x, y, wm, f)
}
/// `wm->push_event(new event(id, NULL))`
unsafe fn abuse_tools_push_id_event(wm: *mut c_void, id: i32) {
    crate::ports::game::abuse_game_push_new_event(wm as *mut crate::types::window_manager::window_manager, id, core::ptr::null_mut())
}
