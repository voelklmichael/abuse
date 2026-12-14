//! imlib/fonts.c -- literal port.
use crate::types::fonts::{trans_image, JCFont, texture_font};
use crate::types::image::image;
use core::mem::MaybeUninit;

extern "C" {
    #[link_name = "_ZN5imageC1EssPhs"]
    fn image_ctor(this: *mut image, w: i16, h: i16, d: *mut u8, a: i16);
    #[link_name = "_ZN5imageD1Ev"]
    fn image_dtor(this: *mut image);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN5image8put_partEPS_ssssssc"]
    fn image_put_part(this: *mut image, screen: *mut image, x: i16, y: i16, x1: i16, y1: i16, x2: i16, y2: i16, t: i8);
    #[link_name = "_ZN5image15put_part_maskedEPS_S0_ssssssss"]
    fn image_put_part_masked(this: *mut image, screen: *mut image, mask: *mut image, x: i16, y: i16,
        mx: i16, my: i16, x1: i16, y1: i16, x2: i16, y2: i16);
    #[link_name = "_ZN11trans_image9put_colorEP5imageiii"]
    fn trans_put_color(this: *mut trans_image, screen: *mut image, x: i32, y: i32, color: i32);
    #[link_name = "_ZN11trans_image9put_imageEP5imageii"]
    fn trans_put_image(this: *mut trans_image, screen: *mut image, x: i32, y: i32);
}

/// `texture_font::texture_font(image*, image*)` body  // fonts.c:4
#[export_name = "_ZN12texture_fontC2EP5imageS1_"]
pub unsafe extern "C" fn abuse_texture_font_ctor(this: *mut texture_font, letters: *mut image, font_pattern: *mut image) {
    let t = &mut *this;
    t.fntpat = font_pattern;
    t.let_ = letters;
    t.tl = ((*t.let_).w as i32 + 1) / 32;
    t.th = ((*t.let_).h as i32 + 1) / 8;
}

/// `void texture_font::put_char(image*, int, int, char)`  // fonts.c:11
#[export_name = "_ZN12texture_font8put_charEP5imageiic"]
pub unsafe extern "C" fn texture_font_put_char(this: *mut texture_font, screen: *mut image, x: i32, y: i32, ch: i8) {
    let t = &mut *this;
    let c = ch as i32;
    let tl = t.tl;
    let th = t.th;
    if !t.fntpat.is_null() {
        image_put_part_masked(t.fntpat, screen, t.let_, x as i16, y as i16,
            ((c % 32).wrapping_mul(tl)) as i16, ((c / 32).wrapping_mul(th)) as i16, 0, 0,
            tl.wrapping_sub(1) as i16, th.wrapping_sub(1) as i16);
    } else {
        image_put_part(t.let_, screen, x as i16, y as i16,
            ((c % 32).wrapping_mul(tl)) as i16, ((c / 32).wrapping_mul(th)) as i16,
            ((c % 32).wrapping_mul(tl).wrapping_add(tl).wrapping_sub(1)) as i16,
            ((c / 32).wrapping_mul(th).wrapping_add(th).wrapping_sub(1)) as i16, 1);
    }
}

/// `void texture_font::put_string(image*, int, int, char*)`  // fonts.c:20
#[export_name = "_ZN12texture_font10put_stringEP5imageiiPc"]
pub unsafe extern "C" fn texture_font_put_string(this: *mut texture_font, screen: *mut image, mut x: i32, y: i32, mut st: *mut i8) {
    while *st != 0 {
        texture_font_put_char(this, screen, x, y, *st);
        st = st.add(1);
        x = x.wrapping_add((*this).tl);
    }
}

/// `void JCFont::put_string(image*, int, int, char*, int)`  // fonts.c:30
#[export_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
pub unsafe extern "C" fn jcfont_put_string(this: *mut JCFont, screen: *mut image, mut x: i32, y: i32, mut st: *mut i8, color: i32) {
    while *st != 0 {
        jcfont_put_char(this, screen, x, y, *st, color);
        st = st.add(1);
        x = x.wrapping_add((*this).tl);
    }
}

/// `void JCFont::put_char(image*, int, int, char, int)`  // fonts.c:38
#[export_name = "_ZN6JCFont8put_charEP5imageiici"]
pub unsafe extern "C" fn jcfont_put_char(this: *mut JCFont, screen: *mut image, x: i32, y: i32, ch: i8, color: i32) {
    let l = *(*this).let_.as_ptr().offset(ch as isize);
    if !l.is_null() {
        if color >= 0 {
            trans_put_color(l, screen, x, y, color);
        } else {
            trans_put_image(l, screen, x, y);
        }
    }
}

/// `JCFont::JCFont(image*)` body  // fonts.c:47
#[export_name = "_ZN6JCFontC2EP5image"]
pub unsafe extern "C" fn abuse_JCFont_ctor(this: *mut JCFont, letters: *mut image) {
    let f = &mut *this;
    f.tl = ((*letters).w as i32 + 1) / 32;
    f.th = ((*letters).h as i32 + 1) / 8;
    let tl = f.tl;
    let th = f.th;

    let mut buf: MaybeUninit<image> = MaybeUninit::uninit();
    let tmp = buf.as_mut_ptr();
    image_ctor(tmp, tl as i16, th as i16, core::ptr::null_mut(), 0);

    let mut ch: i32 = 0;
    while ch < 256 {
        image_clear(tmp, -1);
        image_put_part(letters, tmp, 0, 0,
            ((ch % 32).wrapping_mul(tl)) as i16, ((ch / 32).wrapping_mul(th)) as i16,
            ((ch % 32).wrapping_mul(tl).wrapping_add(tl).wrapping_sub(1)) as i16,
            ((ch / 32).wrapping_mul(th).wrapping_add(th).wrapping_sub(1)) as i16, 1);
        f.let_[ch as usize] = abuse_new_trans_image(tmp, b"JCfont\0".as_ptr()) as *mut trans_image;
        ch += 1;
    }
    image_dtor(tmp);
}

/// `JCFont::~JCFont()` body  // fonts.c:66
#[export_name = "_ZN6JCFontD2Ev"]
pub unsafe extern "C" fn abuse_JCFont_dtor(this: *mut JCFont) {
    let mut ch = 0usize;
    while ch < 256 {
        let p = (*this).let_[ch];
        if !p.is_null() {
            abuse_delete_trans_image(p as *mut crate::types::timage::trans_image);
        }
        ch += 1;
    }
}

// C1 (complete-object) aliases: no virtual bases, so C1 and C2 bodies are the same (PLAN 4.5b F4).
#[export_name = "_ZN12texture_fontC1EP5imageS1_"]
pub unsafe extern "C" fn texture_font_ctor_c1(this: *mut texture_font, letters: *mut image, font_pattern: *mut image) {
    abuse_texture_font_ctor(this, letters, font_pattern)
}
#[export_name = "_ZN6JCFontC1EP5image"]
pub unsafe extern "C" fn JCFont_ctor_c1(this: *mut JCFont, letters: *mut image) {
    abuse_JCFont_ctor(this, letters)
}
#[export_name = "_ZN6JCFontD1Ev"]
pub unsafe extern "C" fn JCFont_dtor_c1(this: *mut JCFont) {
    abuse_JCFont_dtor(this)
}

// ---- trans_image (formerly shim/common/tramp_fonts.cc). `new trans_image(im, name)` is operator new plus the exported
// constructor; ~trans_image() is jfree(data) (its first member), then operator delete.
extern "C" {
    #[link_name = "_ZN11trans_imageC1EP5imagePc"] fn trans_image_ctor_c1(this: *mut core::ffi::c_void, im: *mut image, name: *const u8);
}
pub(crate) unsafe fn abuse_new_trans_image(im: *mut image, name: *const u8) -> *mut crate::types::timage::trans_image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<crate::types::timage::trans_image>() as u32);
    trans_image_ctor_c1(p, im, name);
    p as *mut crate::types::timage::trans_image
}
pub(crate) unsafe fn abuse_delete_trans_image(t: *mut crate::types::timage::trans_image) {
    if t.is_null() { return }
    crate::ports::jmalloc::jfree(*(t as *mut *mut core::ffi::c_void));
    crate::ports::jmalloc::operator_delete(t as *mut core::ffi::c_void)
}
