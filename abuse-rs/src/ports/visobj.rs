//! imlib/visobj.c -- literal port (ctors/vtables/forwarders live in shim/visobj.cc).
use crate::types::image::image;
use crate::types::string_visual::string_visual;
use core::ffi::c_void;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;
    fn strlen(s: *const u8) -> usize;
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, screen: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN6filter9put_imageEP5imageS1_ssc"]
    fn filter_put_image(this: *mut c_void, screen: *mut image, im: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN6JCFont8put_charEP5imageiici"]
    fn jcfont_put_char(this: *mut c_void, screen: *mut image, x: i32, y: i32, ch: i8, color: i32);
}

/// image_visual: vptr, im
#[repr(C)]
pub struct image_visual {
    pub vptr: *const c_void,
    pub im: *mut image,
}

// visobj.c:3
#[no_mangle]
pub unsafe extern "C" fn abuse_visobj_image_draw(
    t: *mut image_visual, screen: *mut image, x: i32, y: i32, _wm: *mut c_void, f: *mut c_void,
) {
    if !f.is_null() {
        filter_put_image(f, screen, (*t).im, x as i16, y as i16, 1);
    } else {
        image_put_image((*t).im, screen, x as i16, y as i16, 0);
    }
}

// visobj.c:13
#[no_mangle]
pub unsafe extern "C" fn abuse_visobj_string_ctor(t: *mut string_visual, string: *mut u8, color: i32) {
    let m = jmalloc(strlen(string) as i32 + 1, b"string visual\0".as_ptr()) as *mut u8;
    (*t).st = strcpy(m, string);
    (*t).color = color;
    (*t).w = -1;
}

// visobj.c:21
#[no_mangle]
pub unsafe extern "C" fn abuse_visobj_string_width(t: *mut string_visual, wm: *mut c_void) -> i32 {
    if (*t).w == -1 {
        let fw = abuse_font_width(abuse_wm_font(wm));
        let fh = abuse_font_height(abuse_wm_font(wm));
        let mut maxw: i32 = 0;
        let mut info = (*t).st;
        (*t).w = fw;
        (*t).h = fh.wrapping_add(1);
        while *info != 0 {
            if (*t).w > maxw {
                maxw = (*t).w;
            }
            if *info == b'\n' {
                (*t).h = (*t).h.wrapping_add(fh).wrapping_add(1);
                (*t).w = 1;
            } else {
                (*t).w = (*t).w.wrapping_add(fw);
            }
            info = info.add(1);
        }
        (*t).w = maxw;
    }
    (*t).w
}

// visobj.c:41
#[no_mangle]
pub unsafe extern "C" fn abuse_visobj_string_height(t: *mut string_visual, wm: *mut c_void) -> i32 {
    if (*t).w == -1 {
        abuse_visobj_string_width(t, wm);
    }
    (*t).h
}

// visobj.c:48
unsafe fn put_para(screen: *mut image, mut st: *mut u8, mut dx: i32, mut dy: i32,
                   xspace: i32, yspace: i32, font: *mut c_void, color: i32) {
    let ox = dx;
    while *st != 0 {
        if *st == b'\n' {
            dx = ox;
            dy = dy.wrapping_add(yspace);
        } else {
            jcfont_put_char(font, screen, dx, dy, *st as i8, color);
            dx = dx.wrapping_add(xspace);
        }
        st = st.add(1);
    }
}

// visobj.c:66
#[no_mangle]
pub unsafe extern "C" fn abuse_visobj_string_draw(
    t: *mut string_visual, screen: *mut image, x: i32, y: i32, wm: *mut c_void, f: *mut c_void,
) {
    // argument evaluation order is unspecified in C++; calls are side-effect free
    let xs = abuse_font_width(abuse_wm_font(wm));
    let ys = abuse_font_height(abuse_wm_font(wm));
    let font = abuse_wm_font(wm);
    let col = if !f.is_null() { abuse_filter_get_mapping(f, (*t).color) } else { (*t).color };
    put_para(screen, (*t).st, x.wrapping_add(1), y.wrapping_add(1), xs, ys, font, col);
}

// ---- accessors (were shim/common/tramp_visobj.cc, PLAN 4.5) ----
use crate::types::fonts::JCFont;
use crate::types::filter::filter;
use crate::types::window_manager::window_manager;

#[no_mangle]
pub unsafe extern "C" fn abuse_wm_font(wm: *mut c_void) -> *mut c_void { (*(wm as *mut window_manager)).fnt as *mut c_void }
#[no_mangle]
pub unsafe extern "C" fn abuse_font_width(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).tl }
#[no_mangle]
pub unsafe extern "C" fn abuse_font_height(f: *mut c_void) -> i32 { (*(f as *mut JCFont)).th }
#[no_mangle]
pub unsafe extern "C" fn abuse_filter_get_mapping(f: *mut c_void, color: i32) -> i32 {
    *(*(f as *mut filter)).fdat.add(color as usize) as i32
}

// ---- visual_object's vtables and the string_visual / image_visual entry points (were in shim/visobj.cc).
// visual_object has three pure virtuals in order: draw, width, height; no virtual destructor. ----
#[repr(C)]
pub struct VisualVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub draw: unsafe extern "C" fn(*mut c_void, *mut image, i32, i32, *mut c_void, *mut c_void),
    pub width: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32,
    pub height: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32,
}
unsafe impl Sync for VisualVt {}
impl VisualVt {
    pub fn vptr(&'static self) -> *const c_void {
        (self as *const VisualVt as *const u8).wrapping_add(8) as *const c_void
    }
}

unsafe extern "C" fn image_vis_draw(this: *mut c_void, screen: *mut image, x: i32, y: i32, wm: *mut c_void, f: *mut c_void) {
    abuse_visobj_image_draw(this as *mut image_visual, screen, x, y, wm, f)
}
/// `image_visual::width(wm) { return im->width(); }` (image24's `w`)
unsafe extern "C" fn image_vis_width(this: *mut c_void, _wm: *mut c_void) -> i32 {
    (*(*(this as *mut image_visual)).im).w as i32
}
unsafe extern "C" fn image_vis_height(this: *mut c_void, _wm: *mut c_void) -> i32 {
    (*(*(this as *mut image_visual)).im).h as i32
}
#[export_name = "_ZTV12image_visual"]
pub static IMAGE_VISUAL_VT: VisualVt = VisualVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    draw: image_vis_draw,
    width: image_vis_width,
    height: image_vis_height,
};

unsafe extern "C" fn string_vis_draw(this: *mut c_void, screen: *mut image, x: i32, y: i32, wm: *mut c_void, f: *mut c_void) {
    abuse_visobj_string_draw(this as *mut string_visual, screen, x, y, wm, f)
}
unsafe extern "C" fn string_vis_width(this: *mut c_void, wm: *mut c_void) -> i32 {
    abuse_visobj_string_width(this as *mut string_visual, wm)
}
unsafe extern "C" fn string_vis_height(this: *mut c_void, wm: *mut c_void) -> i32 {
    abuse_visobj_string_height(this as *mut string_visual, wm)
}
#[export_name = "_ZTV13string_visual"]
pub static STRING_VISUAL_VT: VisualVt = VisualVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    draw: string_vis_draw,
    width: string_vis_width,
    height: string_vis_height,
};

/// `string_visual::string_visual(char *string, int Color)`: the vptr, then the body.
#[export_name = "_ZN13string_visualC2EPci"]
pub unsafe extern "C" fn string_visual_ctor_c2(this: *mut string_visual, string: *mut u8, color: i32) {
    (*this).vptr = STRING_VISUAL_VT.vptr();
    abuse_visobj_string_ctor(this, string, color)
}
#[export_name = "_ZN13string_visualC1EPci"]
pub unsafe extern "C" fn string_visual_ctor_c1(this: *mut string_visual, string: *mut u8, color: i32) {
    string_visual_ctor_c2(this, string, color)
}
// Itanium names of the non-virtual-dispatch entry points the C++ selftest harness calls.
#[export_name = "_ZN12image_visual4drawEP5imageiiP14window_managerP6filter"]
pub unsafe extern "C" fn image_visual_draw_x(this: *mut image_visual, screen: *mut image, x: i32, y: i32, wm: *mut c_void, f: *mut c_void) {
    abuse_visobj_image_draw(this, screen, x, y, wm, f)
}
#[export_name = "_ZN13string_visual4drawEP5imageiiP14window_managerP6filter"]
pub unsafe extern "C" fn string_visual_draw_x(this: *mut string_visual, screen: *mut image, x: i32, y: i32, wm: *mut c_void, f: *mut c_void) {
    abuse_visobj_string_draw(this, screen, x, y, wm, f)
}
#[export_name = "_ZN13string_visual5widthEP14window_manager"]
pub unsafe extern "C" fn string_visual_width_x(this: *mut string_visual, wm: *mut c_void) -> i32 {
    abuse_visobj_string_width(this, wm)
}
#[export_name = "_ZN13string_visual6heightEP14window_manager"]
pub unsafe extern "C" fn string_visual_height_x(this: *mut string_visual, wm: *mut c_void) -> i32 {
    abuse_visobj_string_height(this, wm)
}

