//! imlib/port/headless/mouse.c -- literal port. The mouse state is whatever the input script says (event.c).
//! The constructor and destructor stay in C++ (shim/mouse.cc), which call abuse_jcmouse_ctor / abuse_jcmouse_dtor.
//!
//! The constructor's call order follows mouse.o: filter ctor, brightest(1), darkest(1,1), set(1), set(2),
//! new image, apply, new sprite, then width/height. The `new` expressions are trampolines in shim/mouse.cc.
//! The destructor deletes the visual image through its virtual destructor and then the sprite, as mouse.o does.
//!
//! C++ bug preserved: `image(8,10,def_mouse)` uses the static table as the image data, so ~JCMouse calls
//! jfree on a static address (delete_page), and the table is changed in place by filter::apply. The selftest
//! therefore never deletes a JCMouse.
use core::mem::MaybeUninit;
use core::ptr::null_mut;
use crate::types::filter::filter;
use crate::types::image::{image, palette};
use crate::types::mouse::JCMouse;
use crate::types::sprite::sprite;

#[allow(non_upper_case_globals)]
#[no_mangle]
pub static mut def_mouse: [u8; 80] = [
    0, 2, 0, 0, 0, 0, 0, 0,
    2, 1, 2, 0, 0, 0, 0, 0,
    2, 1, 1, 2, 0, 0, 0, 0,
    2, 1, 1, 1, 2, 0, 0, 0,
    2, 1, 1, 1, 1, 2, 0, 0,
    2, 1, 1, 1, 1, 1, 2, 0,
    0, 2, 1, 1, 2, 2, 0, 0,
    0, 0, 2, 1, 1, 2, 0, 0,
    0, 0, 2, 1, 1, 2, 0, 0,
    0, 0, 0, 2, 2, 0, 0, 0,
];

extern "C" {
    #[link_name = "_ZN6filterC1Ei"]
    fn filter_ctor(this: *mut filter, colors: i32);
    #[link_name = "_ZN6filter3setEic"]
    fn filter_set(this: *mut filter, color_num: i32, change_to: i8);
    #[link_name = "_ZN6filter5applyEP5image"]
    fn filter_apply(this: *mut filter, im: *mut image);
    #[link_name = "_ZN7palette9brightestEi"]
    fn palette_brightest(this: *mut palette, all: i32) -> u8;
    #[link_name = "_ZN7palette7darkestEii"]
    fn palette_darkest(this: *mut palette, all: i32, noblack: i32) -> u8;
    #[link_name = "_ZN6sprite13change_visualEP5imagei"]
    fn sprite_change_visual(this: *mut sprite, visual: *mut image, delete_old: i32);

}

/// `void JCMouse::set_shape(image *im, int centerx, int centery)`  // mouse.c:61
#[export_name = "_ZN7JCMouse9set_shapeEP5imageii"]
pub unsafe extern "C" fn jcmouse_set_shape(this: *mut JCMouse, im: *mut image, centerx: i32, centery: i32) {
    sprite_change_visual((*this).sp, im, 1);
    (*this).cx = centerx.wrapping_neg();
    (*this).cy = centery.wrapping_neg();
}

/// shim/mouse.cc: `JCMouse::JCMouse(image *Screen, palette *pal)`  // mouse.c:68
#[export_name = "_ZN7JCMouseC2EP5imageP7palette"]
pub unsafe extern "C" fn abuse_jcmouse_ctor(this: *mut JCMouse, screen: *mut image, pal: *mut palette) {
    let mut f = MaybeUninit::<filter>::uninit();
    let f = f.as_mut_ptr();
    filter_ctor(f, 256);                               // filter f;
    (*this).but = 0;
    (*this).cx = 0;
    (*this).cy = 0;
    (*this).here = 1;
    (*this).sp = null_mut();
    (*this).lx = 0;
    (*this).ly = 0;
    (*this).lbut = 0;
    (*this).screen = screen;
    let br = palette_brightest(pal, 1) as i32;        // br=pal->brightest(1)
    let dr = palette_darkest(pal, 1, 1) as i32;       // dr=pal->darkest(1)
    filter_set(f, 1, br as i8);                        // f.set(1,br)
    filter_set(f, 2, dr as i8);                        // f.set(2,dr)
    let im = abuse_mouse_new_image(core::ptr::addr_of_mut!(def_mouse) as *mut u8); // im=new image(8,10,def_mouse)
    filter_apply(f, im);                               // f.apply(im)
    (*this).sp = abuse_mouse_new_sprite(screen, im);   // sp=new sprite(Screen,im,100,100)
    (*this).mx = (*screen).w as i32 / 2;               // mx=Screen->width()/2
    (*this).my = (*screen).h as i32 / 2;               // my=Screen->height()/2
}

/// `void JCMouse::update(int newx, int newy, int new_but)`  // mouse.c:90
#[export_name = "_ZN7JCMouse6updateEiii"]
pub unsafe extern "C" fn jcmouse_update(this: *mut JCMouse, newx: i32, newy: i32, new_but: i32) {
    let m = &mut *this;
    if newx < 0 {
        m.lx = m.mx;
        m.ly = m.my;
        m.lbut = m.but;
    } else {
        m.mx = newx;
        m.my = newy;
        m.but = new_but;
    }
}

/// `void JCMouse::set_position(int new_mx, int new_my)`  // mouse.c:96
#[export_name = "_ZN7JCMouse12set_positionEii"]
pub unsafe extern "C" fn jcmouse_set_position(this: *mut JCMouse, new_mx: i32, new_my: i32) {
    (*this).mx = new_mx;
    (*this).my = new_my;
}

/// shim/mouse.cc: `JCMouse::~JCMouse()`  // mouse.c:102
#[export_name = "_ZN7JCMouseD2Ev"]
pub unsafe extern "C" fn abuse_jcmouse_dtor(this: *mut JCMouse) {
    if !(*this).sp.is_null() {
        let vis = (*(*this).sp).visual;
        if !vis.is_null() {
            abuse_mouse_delete_image(vis);             // delete sp->visual
        }
        if !(*this).sp.is_null() {
            abuse_mouse_delete_sprite((*this).sp);     // delete sp
        }
    }
}

#[export_name = "_ZN7JCMouseC1EP5imageP7palette"]
pub unsafe extern "C" fn jcmouse_ctor_c1(this: *mut JCMouse, screen: *mut image, pal: *mut palette) {
    abuse_jcmouse_ctor(this, screen, pal)
}

#[export_name = "_ZN7JCMouseD1Ev"]
pub unsafe extern "C" fn jcmouse_dtor_d1(this: *mut JCMouse) {
    abuse_jcmouse_dtor(this)
}

extern "C" {
    /// sprite(Screen, Visual, X, Y) and the sprite deleting destructor (both Rust-exported in ports/sprite.rs).
    #[link_name = "_ZN6spriteC1EP5imageS1_ii"]
    fn sprite_ctor_c1_link(this: *mut core::ffi::c_void, screen: *mut image, im: *mut image, x: i32, y: i32);
    #[link_name = "_ZN6spriteD0Ev"]
    fn sprite_d0_link(this: *mut core::ffi::c_void);
}

/// `new image(8, 10, data)` (formerly shim/common/tramp_mouse.cc).
unsafe fn abuse_mouse_new_image(data: *mut u8) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32) as *mut image;
    crate::ports::image::image_ctor_wh_c1(p, 8, 10, data, 0);
    p
}
/// `new sprite(screen, im, 100, 100)`.
unsafe fn abuse_mouse_new_sprite(screen: *mut image, im: *mut image) -> *mut sprite {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<sprite>() as u32);
    sprite_ctor_c1_link(p, screen, im, 100, 100);
    p as *mut sprite
}
/// `delete im` on an image: the image's deleting destructor (vtable slot 2).
unsafe fn abuse_mouse_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void)>(im as *mut core::ffi::c_void, 2)(im as *mut core::ffi::c_void) }
}
/// `delete sp` on a sprite: its deleting destructor.
unsafe fn abuse_mouse_delete_sprite(sp: *mut sprite) {
    if !sp.is_null() { sprite_d0_link(sp as *mut core::ffi::c_void) }
}
