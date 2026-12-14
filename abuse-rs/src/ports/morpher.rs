//! morpher.c -- literal port.  morph_char ctor/draw are defined in shim/morpher.cc and forward here.
use crate::types::character_type::character_type;
use crate::types::figure::figure;
use crate::types::filter::color_filter;
use crate::types::image::{image, palette};
use crate::types::morph_char::morph_char;
use crate::types::sequence::sequence;
use crate::types::simple_object::{game_object, simple_object, view};
use crate::types::supmorph::{smorph_player, super_morph};
use crate::types::timage::trans_image;
use core::ffi::c_void;

const MORPH_POSE: i32 = 9; // objects.hpp: enum character_state, morph_pose
const HIGH_DETAIL: i32 = 0; // config.hpp
const MEDIUM_DETAIL: i32 = 1;
const LOW_DETAIL: i32 = 2;
const POOR_DETAIL: i32 = 3;

extern "C" {
    #[link_name = "figures"]
    static mut FIGURES: *mut *mut character_type;
    #[link_name = "morph_detail"]
    static mut MORPH_DETAIL: i32;
    #[link_name = "pal"]
    static mut PAL: *mut palette;
    #[link_name = "screen"]
    static mut SCREEN: *mut image;
    #[link_name = "color_table"]
    static mut COLOR_TABLE: *mut color_filter;
    #[link_name = "the_game"]
    static mut THE_GAME: *mut c_void;
    #[link_name = "cash"]
    static mut CASH: u8; // cache_list cash; only its address is used as `this`

    #[link_name = "_ZN10cache_list3figEi"]
    fn cache_fig(this: *mut c_void, id: i32) -> *mut figure;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut image;
    #[link_name = "_ZN14character_type12get_sequenceE15character_state"]
    fn character_type_get_sequence(this: *mut character_type, s: i32) -> *mut sequence;
    #[link_name = "_ZN11trans_imageC1EP5imagePc"]
    fn trans_image_ctor(this: *mut trans_image, im: *mut image, name: *const u8);
    #[link_name = "_ZN11trans_image10make_imageEv"]
    fn trans_image_make_image(this: *mut trans_image) -> *mut image;
    #[link_name = "_ZN11super_morphC1EP11trans_imageS1_iPFviE"]
    fn super_morph_ctor(this: *mut super_morph, h1: *mut trans_image, h2: *mut trans_image,
                        aneal_steps: i32, stat_fun: Option<unsafe extern "C" fn(i32)>);
    #[link_name = "_ZN13smorph_playerC1EP11super_morphP7paletteP5imageS5_ii"]
    fn smorph_player_ctor(this: *mut smorph_player, m: *mut super_morph, pal: *mut palette,
                          i1: *mut image, i2: *mut image, frames: i32, dir: i32);
    #[link_name = "_ZN13smorph_player4showEP5imageiiP12color_filterP7palettei"]
    fn smorph_player_show(this: *mut smorph_player, screen: *mut image, x: i32, y: i32,
                          fil: *mut color_filter, pal: *mut palette, blur_threshold: i32) -> i32;
    #[link_name = "_ZN4game13game_to_mouseEllP4viewRlS2_"]
    fn game_to_mouse(this: *mut c_void, gamex: i32, gamey: i32, which: *mut view, x: *mut i32, y: *mut i32);
    #[link_name = "_Znwj"]
    fn op_new(size: u32) -> *mut c_void;
    // real C++ destructors (virtual image dtor, jfree in trans_image/super_morph): shim/common/tramp_morpher.cc
}

#[inline(always)]
unsafe fn cash() -> *mut c_void {
    &raw mut CASH as *mut c_void
}

// objects.hpp game_object::... / chars.hpp: `has_sequence` is inline in the header
#[inline(always)]
unsafe fn has_sequence(t: *mut character_type, s: i32) -> bool {
    s < (*t).ts as i32 && !(*(*t).seq.wrapping_offset(s as isize)).is_null()
}

// seq.hpp: `figure *get_figure(short current) { return cash.fig(seq[current]); }` (inline in C++)
#[inline(always)]
pub(crate) unsafe fn get_figure(s: *mut sequence, current: i16) -> *mut figure {
    cache_fig(cash(), *(*s).seq.wrapping_offset(current as isize))
}

// items.hpp: `short height() { return h; }` on trans_image, `int height() { return forward->height(); }` on figure
#[inline(always)]
unsafe fn figure_height(f: *mut figure) -> i32 {
    (*(*f).forward).h as i32
}

/// `void morph_char::draw(game_object *who, view *v)`  // morpher.c:6
#[no_mangle]
pub unsafe extern "C" fn abuse_morph_char_draw(this: *mut morph_char, who: *mut game_object, v: *mut view) {
    let m = &mut *this;
    let who_o = who as *mut simple_object;
    if m.fleft != 0 {
        let mut rx: i32 = 0;
        let mut ry: i32 = 0;
        game_to_mouse(THE_GAME, (*who_o).x.wrapping_sub(m.cx >> 16), (*who_o).y.wrapping_sub(m.cy >> 16), v, &mut rx, &mut ry);
        smorph_player_show(m.mor, SCREEN, rx, ry, COLOR_TABLE, PAL, 1000);
        m.cx = m.cx.wrapping_add(m.dcx);
        m.cy = m.cy.wrapping_add(m.dcy);
        m.fleft = m.fleft.wrapping_sub(1);
    }
}

/// `morph_char::morph_char(game_object*, int, void(*)(int), int, int)`  // morpher.c:24
#[no_mangle]
pub unsafe extern "C" fn abuse_morph_char_ctor(this: *mut morph_char, who: *mut game_object, to_type: i32,
                                               stat_fun: Option<unsafe extern "C" fn(i32)>, mut anneal: i32, frames: i32) {
    let m = &mut *this;
    let who_o = who as *mut simple_object;
    m.mor = core::ptr::null_mut();
    let t1 = *FIGURES.wrapping_offset((*who_o).otype as isize);
    let t2 = *FIGURES.wrapping_offset(to_type as isize);
    if !has_sequence(t1, MORPH_POSE) || (*t1).morph_mask < 0 ||
       !has_sequence(t2, MORPH_POSE) || (*t2).morph_mask < 0 {
        m.fleft = 0;
    } else {
        if anneal == -1 {
            match MORPH_DETAIL {
                HIGH_DETAIL => { anneal = 30; }
                MEDIUM_DETAIL => { anneal = 15; }
                LOW_DETAIL => { anneal = 8; }
                POOR_DETAIL => { anneal = 3; }
                _ => {}
            }
        }

        m.fleft = frames;
        // new trans_image(cash.img(..), "morph tmp") twice; operator new before ctor, as g++ does
        let h1 = op_new(core::mem::size_of::<trans_image>() as u32) as *mut trans_image;
        trans_image_ctor(h1, cache_img(cash(), (*t1).morph_mask), b"morph tmp\0".as_ptr());
        let h2 = op_new(core::mem::size_of::<trans_image>() as u32) as *mut trans_image;
        trans_image_ctor(h2, cache_img(cash(), (*t2).morph_mask), b"morph tmp\0".as_ptr());
        // new super_morph(h1,h2,anneal,stat_fun)
        let sm = op_new(core::mem::size_of::<super_morph>() as u32) as *mut super_morph;
        super_morph_ctor(sm, h1, h2, anneal, stat_fun);
        if (*sm).t != 0 {
            abuse_morpher_delete_trans_image(h1);
            abuse_morpher_delete_trans_image(h2);
            let f1 = get_figure(character_type_get_sequence(t1, MORPH_POSE), 0);
            let f2 = get_figure(character_type_get_sequence(t2, MORPH_POSE), 0);
            let i1 = trans_image_make_image((*f1).forward);
            let i2 = trans_image_make_image((*f2).forward);

            // new smorph_player(sm, pal, i1, i2, fleft, who->direction)
            let mor = op_new(core::mem::size_of::<smorph_player>() as u32) as *mut smorph_player;
            smorph_player_ctor(mor, sm, PAL, i1, i2, m.fleft, (*who_o).direction as i32);
            m.mor = mor;
            abuse_morpher_delete_image(i2);
            abuse_morpher_delete_image(i1);
            abuse_morpher_delete_super_morph(sm);

            let xf1 = (*f1).xcfg as i32;
            let xf2 = (*f2).xcfg as i32;
            if (*who_o).direction > 0 {
                m.cx = xf1.wrapping_shl(16);
                m.dcx = (xf2.wrapping_sub(xf1).wrapping_shl(16)) / m.fleft.wrapping_sub(1);
            } else {
                m.cx = ((*mor).w.wrapping_sub(xf1)).wrapping_shl(16);
                m.dcx = ((xf1.wrapping_sub(xf2)).wrapping_shl(16)) / m.fleft.wrapping_sub(1);
            }
            m.cy = (figure_height(f1).wrapping_sub(1)).wrapping_shl(16);
            m.dcy = ((figure_height(f2).wrapping_sub(figure_height(f1))).wrapping_shl(16)) / m.fleft.wrapping_sub(1);
        } else {
            // C++ only deletes sm here: h1/h2 leak (preserved from the C++ else branch)
            abuse_morpher_delete_super_morph(sm);
            m.fleft = 0;
        }
    }
}

// ---- morph_char's vtable and Itanium entry points (were in shim/morpher.cc). Its only virtual is the destructor
// (draw is not virtual), so the table is D1, D0 after the two header words. ----
extern "C" {
    #[link_name = "_ZdlPv"]
    fn morpher_op_delete(p: *mut c_void);
}

#[repr(C)]
pub struct MorphCharVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub d1: unsafe extern "C" fn(*mut morph_char),
    pub d0: unsafe extern "C" fn(*mut morph_char),
}
unsafe impl Sync for MorphCharVt {}
impl MorphCharVt {
    pub fn vptr(&'static self) -> *mut c_void {
        (self as *const MorphCharVt as *const u8).wrapping_add(8) as *mut c_void
    }
}

#[export_name = "_ZTV10morph_char"]
pub static MORPH_CHAR_VT: MorphCharVt = MorphCharVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    d1: morph_char_dtor_d1,
    d0: morph_char_dtor_d0,
};

/// `morph_char::~morph_char() { if (mor) delete mor; }`
unsafe fn morph_char_dtor_body(this: *mut morph_char) {
    if !(*this).mor.is_null() {
        abuse_morpher_delete_smorph_player((*this).mor as *mut c_void);
    }
}
unsafe extern "C" fn morph_char_dtor_d1(this: *mut morph_char) {
    morph_char_dtor_body(this)
}
unsafe extern "C" fn morph_char_dtor_d0(this: *mut morph_char) {
    morph_char_dtor_body(this);
    morpher_op_delete(this as *mut c_void);
}

#[export_name = "_ZN10morph_charC2EP11game_objectiPFviEii"]
pub unsafe extern "C" fn morph_char_ctor_c2(this: *mut morph_char, who: *mut game_object, to_type: i32,
                                            stat_fun: Option<unsafe extern "C" fn(i32)>, anneal: i32, frames: i32) {
    (*this).vptr = MORPH_CHAR_VT.vptr();
    abuse_morph_char_ctor(this, who, to_type, stat_fun, anneal, frames)
}
#[export_name = "_ZN10morph_charC1EP11game_objectiPFviEii"]
pub unsafe extern "C" fn morph_char_ctor_c1(this: *mut morph_char, who: *mut game_object, to_type: i32,
                                            stat_fun: Option<unsafe extern "C" fn(i32)>, anneal: i32, frames: i32) {
    morph_char_ctor_c2(this, who, to_type, stat_fun, anneal, frames)
}
#[export_name = "_ZN10morph_char4drawEP11game_objectP4view"]
pub unsafe extern "C" fn morph_char_draw_x(this: *mut morph_char, who: *mut game_object, v: *mut view) {
    abuse_morph_char_draw(this, who, v)
}
#[export_name = "_ZN10morph_charD2Ev"]
pub unsafe extern "C" fn morph_char_dtor_d2(this: *mut morph_char) {
    morph_char_dtor_body(this)
}
#[export_name = "_ZN10morph_charD1Ev"]
pub unsafe extern "C" fn morph_char_dtor_d1_x(this: *mut morph_char) {
    morph_char_dtor_body(this)
}


// ---- deletes of the morpher's objects (formerly shim/common/tramp_morpher.cc). image: virtual deleting destructor
// (slot 2); trans_image: jfree(data) then operator delete (no virtuals); super_morph and smorph_player: inline
// non-virtual destructors that jfree their members, then operator delete.
pub(crate) unsafe fn abuse_morpher_delete_image(i: *mut image) {
    if !i.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(i as *mut c_void, 2)(i as *mut c_void) }
}
pub(crate) unsafe fn abuse_morpher_delete_trans_image(t: *mut trans_image) {
    if !t.is_null() { crate::ports::fonts::abuse_delete_trans_image(t) }
}
pub(crate) unsafe fn abuse_morpher_delete_super_morph(s: *mut super_morph) {
    if s.is_null() { return; }
    if (*s).t != 0 { crate::ports::jmalloc::jfree((*s).movers as *mut c_void); }
    crate::ports::jmalloc::operator_delete(s as *mut c_void);
}
/// morph_char::~morph_char() { if (mor) delete mor; } runs smorph_player's destructor here.
pub(crate) unsafe fn abuse_morpher_delete_smorph_player(p: *mut c_void) {
    if p.is_null() { return; }
    let sp = p as *mut smorph_player;
    crate::ports::jmalloc::jfree((*sp).hole as *mut c_void);
    crate::ports::jmalloc::jfree((*sp).steps as *mut c_void);
    crate::ports::jmalloc::operator_delete(p);
}
