//! imlib/sprite.c -- literal port.
use crate::types::image::image;
use crate::types::linked::{linked_base_init, linked_compare_default, linked_list, linked_node, LinkedVt};
use core::ffi::c_void;
use crate::types::sprite::{sprite, sprite_controller};

extern "C" {
    static xres: u32;
    static yres: u32;
    fn printf(fmt: *const u8, ...) -> i32;
    fn exit(code: i32) -> !;
    /// shim: `new image(w,h)` (default args page=NULL, descriptor=0)
    fn abuse_image_new_wh(w: i16, h: i16) -> *mut image;
    /// shim: `delete p` (virtual destructor)
    fn abuse_linked_node_delete(p: *mut linked_node);
    #[link_name = "_ZdlPv"]
    fn op_delete(p: *mut c_void);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN5image8put_partEPS_ssssssc"]
    fn image_put_part(this: *mut image, screen: *mut image, x: i16, y: i16, x1: i16, y1: i16, x2: i16, y2: i16, transparent: i8);
    #[link_name = "_ZN11linked_list7add_endEP11linked_node"]
    fn linked_list_add_end(this: *mut linked_list, p: *mut linked_node);
    #[link_name = "_ZN11linked_list6unlinkEP11linked_node"]
    fn linked_list_unlink(this: *mut linked_list, p: *mut linked_node) -> i32;
}

#[inline(always)]
unsafe fn width(i: *mut image) -> i32 { (*i).w as i32 }
#[inline(always)]
unsafe fn height(i: *mut image) -> i32 { (*i).h as i32 }

// ERROR(x,st) macro failure path; __FILE__ is build dependent in C++ (text only differs)
unsafe fn error_fail(line: i32, st: &[u8]) -> ! {
    printf(b"Error on line %d of %s : %s\n\0".as_ptr(), line, b"original/imlib/sprite.c\0".as_ptr(), st.as_ptr());
    exit(1)
}

/// `void sprite::restore_background()`  // sprite.c:14
#[export_name = "_ZN6sprite18restore_backgroundEv"]
pub unsafe extern "C" fn sprite_restore_background(this: *mut sprite) {
    let s = &mut *this;
    if s.x.wrapping_add(width(s.save)) >= 0
        && s.y.wrapping_add(height(s.save)) >= 0
        && (s.x as u32) <= xres
        && (s.y as u32) <= yres
    {
        image_put_image(s.save, s.screen, s.x as i16, s.y as i16, 0);
    }
}

/// `void sprite::get_background()`  // sprite.c:18
#[export_name = "_ZN6sprite14get_backgroundEv"]
pub unsafe extern "C" fn sprite_get_background(this: *mut sprite) {
    let s = &mut *this;
    if s.x.wrapping_add(width(s.visual)) >= 0
        && s.y.wrapping_add(height(s.visual)) >= 0
        && (s.x as u32) <= xres
        && (s.y as u32) <= yres
    {
        image_put_part(
            s.screen,
            s.save,
            0,
            0,
            s.x as i16,
            s.y as i16,
            s.x.wrapping_add(width(s.save)).wrapping_sub(1) as i16,
            s.y.wrapping_add(height(s.save)).wrapping_sub(1) as i16,
            0,
        );
    }
}

/// `void sprite::draw()`  // sprite.c:22
#[export_name = "_ZN6sprite4drawEv"]
pub unsafe extern "C" fn sprite_draw(this: *mut sprite) {
    let s = &mut *this;
    if s.x.wrapping_add(width(s.visual)) >= 0
        && s.y.wrapping_add(height(s.visual)) >= 0
        && (s.x as u32) <= xres
        && (s.y as u32) <= yres
    {
        image_put_image(s.visual, s.screen, s.x as i16, s.y as i16, 1);
    }
}

/// `sprite::sprite(image*, image*, int, int)`  // sprite.c:27. linked_node base first, then the vptr.
#[export_name = "_ZN6spriteC2EP5imageS1_ii"]
pub unsafe extern "C" fn abuse_sprite_ctor(this: *mut sprite, Screen: *mut image, Visual: *mut image, X: i32, Y: i32) {
    linked_base_init(&raw mut (*this).node, &SPRITE_VT);
    if !(!Visual.is_null() && !Screen.is_null()) {
        error_fail(29, b"Check stop\0");
    }
    let s = &mut *this;
    s.x = X;
    s.y = Y;
    s.visual = Visual;
    s.screen = Screen;
    s.save = abuse_image_new_wh(width(s.visual) as i16, height(s.visual) as i16);
    sprite_get_background(this);
}

/// `sprite::~sprite()`  // sprite.c:36
#[export_name = "_ZN6spriteD2Ev"]
pub unsafe extern "C" fn abuse_sprite_dtor(this: *mut sprite) {
    let p = (*this).save as *mut linked_node;
    if !p.is_null() {
        abuse_linked_node_delete(p);
    }
}

/// `void sprite_controller::add_sprite(sprite*)`  // sprite.c:41
#[export_name = "_ZN17sprite_controller10add_spriteEP6sprite"]
pub unsafe extern "C" fn sprite_controller_add_sprite(this: *mut sprite_controller, sp: *mut sprite) {
    linked_list_add_end(&mut (*this).sprites, sp as *mut linked_node);
}

/// `void sprite_controller::remove_sprites()`  // sprite.c:44
#[export_name = "_ZN17sprite_controller14remove_spritesEv"]
pub unsafe extern "C" fn sprite_controller_remove_sprites(this: *mut sprite_controller) {
    let l = &mut (*this).sprites;
    let mut sp = l.fn_ as *mut sprite;
    if !l.fn_.is_null() {
        loop {
            sprite_restore_background(sp);
            sp = (*(sp as *mut linked_node)).nextp as *mut sprite;
            if sp == l.fn_ as *mut sprite { break; }
        }
    }
}

/// `void sprite_controller::put_sprites()`  // sprite.c:47
#[export_name = "_ZN17sprite_controller11put_spritesEv"]
pub unsafe extern "C" fn sprite_controller_put_sprites(this: *mut sprite_controller) {
    let l = &mut (*this).sprites;
    let mut sp = l.fn_ as *mut sprite;
    if !l.fn_.is_null() {
        loop {
            sprite_draw(sp);
            sp = (*(sp as *mut linked_node)).nextp as *mut sprite;
            if sp == l.fn_ as *mut sprite { break; }
        }
    }
}

/// `void sprite_controller::get_backgrounds()`  // sprite.c:50
#[export_name = "_ZN17sprite_controller15get_backgroundsEv"]
pub unsafe extern "C" fn sprite_controller_get_backgrounds(this: *mut sprite_controller) {
    let l = &mut (*this).sprites;
    let mut sp = l.fn_ as *mut sprite;
    if !l.fn_.is_null() {
        loop {
            sprite_get_background(sp);
            sp = (*(sp as *mut linked_node)).nextp as *mut sprite;
            if sp == l.fn_ as *mut sprite { break; }
        }
    }
}

/// `void sprite::change_visual(image*, int)`  // sprite.c:53
#[export_name = "_ZN6sprite13change_visualEP5imagei"]
pub unsafe extern "C" fn sprite_change_visual(this: *mut sprite, Visual: *mut image, delete_old: i32) {
    let s = &mut *this;
    if delete_old != 0 {
        let p = s.visual as *mut linked_node;
        if !p.is_null() {
            abuse_linked_node_delete(p);
        }
    }
    s.visual = Visual;
    if width(s.save) != width(Visual) || height(s.save) != height(Visual) {
        let p = s.save as *mut linked_node;
        if !p.is_null() {
            abuse_linked_node_delete(p);
        }
        s.save = abuse_image_new_wh(width(s.visual) as i16, height(s.visual) as i16);
    }
    sprite_get_background(this);
}

/// `void sprite_controller::bring_front(sprite*)`  // sprite.c:64
#[export_name = "_ZN17sprite_controller11bring_frontEP6sprite"]
pub unsafe extern "C" fn sprite_controller_bring_front(this: *mut sprite_controller, sp: *mut sprite) {
    if linked_list_unlink(&mut (*this).sprites, sp as *mut linked_node) == 0 {
        error_fail(66, b"unlink failure\0");
    }
    linked_list_add_end(&mut (*this).sprites, sp as *mut linked_node);
}

/// `void sprite_controller::delete_sprite(sprite*)`  // sprite.c:70
#[export_name = "_ZN17sprite_controller13delete_spriteEP6sprite"]
pub unsafe extern "C" fn sprite_controller_delete_sprite(this: *mut sprite_controller, sp: *mut sprite) {
    if linked_list_unlink(&mut (*this).sprites, sp as *mut linked_node) == 0 {
        error_fail(72, b"unlink failure\0");
    }
    if !sp.is_null() {
        abuse_linked_node_delete(sp as *mut linked_node);
    }
}

// sprite vtable (sprite derives linked_node; virtual compare and dtor, no typeinfo since -fno-rtti).
unsafe extern "C" fn sprite_d1(this: *mut c_void) { abuse_sprite_dtor(this as *mut sprite); }
unsafe extern "C" fn sprite_d0(this: *mut c_void) {
    abuse_sprite_dtor(this as *mut sprite);
    op_delete(this);
}
static SPRITE_VT: LinkedVt = LinkedVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    compare: linked_compare_default,
    d1: sprite_d1,
    d0: sprite_d0,
};

#[export_name = "_ZN6spriteC1EP5imageS1_ii"]
pub unsafe extern "C" fn sprite_ctor_c1(this: *mut sprite, Screen: *mut image, Visual: *mut image, X: i32, Y: i32) {
    abuse_sprite_ctor(this, Screen, Visual, X, Y)
}
#[export_name = "_ZN6spriteD1Ev"]
pub unsafe extern "C" fn sprite_dtor_d1(this: *mut sprite) {
    abuse_sprite_dtor(this)
}
#[export_name = "_ZN6spriteD0Ev"]
pub unsafe extern "C" fn sprite_dtor_d0(this: *mut sprite) {
    abuse_sprite_dtor(this);
    op_delete(this as *mut c_void);
}
