//! imlib/port/headless/video.c -- literal port. The headless screen is an ordinary in-memory image; update_dirty
//! on the screen is the per-frame hook (hl_frame_done in event.c). Nothing here is floating point.
//! `new image`, `delete` of images, palettes and dirty rectangles go through trampolines in shim/video.cc.
//! CHECK(x) is empty in this build (-DNO_CHECK), so update_dirty has no check.
use core::ffi::{c_char, c_int, c_void};
use core::ptr::null_mut;
use crate::types::image::{dirty_rect, image, image_descriptor, palette};
use crate::types::linked::{linked_list, linked_node};

/// `unsigned char current_background`  (video.c:17)
#[no_mangle]
pub static mut current_background: u8 = 0;
/// `int vmode`  (video.c:20)
#[no_mangle]
pub static mut vmode: i32 = 0;
/// `image *screen`  (video.c:21)
#[no_mangle]
pub static mut screen: *mut image = null_mut();
/// `int pixel_scale=1`  (video.c:22)
#[no_mangle]
pub static mut pixel_scale: i32 = 1;
/// `uchar hl_palette[256*3]`  (video.c:24), last palette handed to palette::load()
#[no_mangle]
pub static mut hl_palette: [u8; 256 * 3] = [0; 256 * 3];

extern "C" {
    /// globals.c
    static mut xres: u32;
    static mut yres: u32;
    /// palette.c (ports/palette.rs, #[no_mangle])
    static mut lastl: *mut palette;

    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const c_char) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z13hl_parse_argsiPPc"]
    fn hl_parse_args(argc: c_int, argv: *mut *mut c_char);
    #[link_name = "_Z13hl_frame_donev"]
    fn hl_frame_done();
    #[link_name = "_ZN11linked_list6unlinkEP11linked_node"]
    fn linked_list_unlink(this: *mut linked_list, p: *mut linked_node) -> c_int;
    #[link_name = "_ZN16image_descriptor13clear_dirtiesEv"]
    fn image_descriptor_clear_dirties(this: *mut image_descriptor);
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN7palette4copyEv"]
    fn palette_copy(this: *mut palette) -> *mut palette;

}

/// `int get_vmode()`  (video.c:26)
#[export_name = "_Z9get_vmodev"]
pub unsafe extern "C" fn get_vmode() -> c_int {
    vmode
}

/// `void image::make_page(short width, short height, unsigned char *page_buffer)`  (video.c:29)
#[export_name = "_ZN5image9make_pageEssPh"]
pub unsafe extern "C" fn image_make_page(this: *mut image, mut width: i16, height: i16, mut page_buffer: *mut u8) {
    let special = (*this).special;
    if !special.is_null() && (*special).static_mem == 0 {
        // width=(width+3)&(0xffffffff-3);  (unsigned arithmetic, then truncated to short)
        width = ((width as i32).wrapping_add(3) as u32 & 0xffff_fffc) as i16;
        if page_buffer.is_null() {
            let n = (width as i32).wrapping_mul(height as i32);
            page_buffer = jmalloc(n, b"image::data\0".as_ptr() as *const c_char) as *mut u8;
            memset(page_buffer as *mut c_void, 0, (width as i32).wrapping_mul(height as i32) as usize);
        }
        (*this).w = width;
        (*this).data = page_buffer;
    } else {
        if page_buffer.is_null() {
            (*this).data = jmalloc((width as i32).wrapping_mul(height as i32), b"image::data\0".as_ptr() as *const c_char) as *mut u8;
        } else {
            (*this).data = page_buffer;
        }
    }
    if !special.is_null() {
        // image_descriptor::resize (image.hpp:85), inlined in video.o
        (*special).l = width;
        (*special).h = height;
        (*special).clipx1 = 0;
        (*special).clipy1 = 0;
        (*special).clipx2 = (width as i32).wrapping_sub(1) as i16;
        (*special).clipy2 = (height as i32).wrapping_sub(1) as i16;
    }
}

/// `void image::delete_page()`  (video.c:52)
#[export_name = "_ZN5image11delete_pageEv"]
pub unsafe extern "C" fn image_delete_page(this: *mut image) {
    let special = (*this).special;
    if !special.is_null() && (*special).static_mem == 0 {
        jfree((*this).data as *mut c_void);
    } else if special.is_null() {
        jfree((*this).data as *mut c_void);
    }
}

/// `void set_mode(int mode, int argc, char **argv)`  (video.c:60)
#[export_name = "_Z8set_modeiiPPc"]
pub unsafe extern "C" fn set_mode(_mode: c_int, argc: c_int, argv: *mut *mut c_char) {
    vmode = 256; // XWINDOWS_256
    hl_parse_args(argc, argv);
    xres = 320;
    yres = 200;
    let mut i: c_int = 1;
    while i < argc {
        if strcmp(*argv.add(i as usize), b"-size\0".as_ptr() as *const c_char) == 0 && i + 2 < argc {
            if sscanf(*argv.add((i + 1) as usize), b"%d\0".as_ptr() as *const c_char, core::ptr::addr_of_mut!(xres)) == 0 {
                xres = 320;
            }
            if sscanf(*argv.add((i + 2) as usize), b"%d\0".as_ptr() as *const c_char, core::ptr::addr_of_mut!(yres)) == 0 {
                yres = 200;
            }
            i += 2;
        }
        i += 1;
    }
    screen = abuse_video_new_screen(xres.wrapping_add(1), yres.wrapping_add(1)); // new image(xres+1,yres+1,NULL,2)
    image_clear(screen, -1);                                                    // screen->clear()
    if !(*screen).special.is_null() {                                           // screen->clear_dirties()
        image_descriptor_clear_dirties((*screen).special);
    }
}

/// `void close_graphics()`  (video.c:78)
#[export_name = "_Z14close_graphicsv"]
pub unsafe extern "C" fn close_graphics() {
    if !lastl.is_null() {
        abuse_video_delete_palette(lastl);
    }
    lastl = null_mut();
    abuse_video_delete_image(screen);
}

/// `void update_dirty(image *im, int xoff, int yoff)`  (video.c:84)
#[export_name = "_Z12update_dirtyP5imageii"]
pub unsafe extern "C" fn update_dirty(im: *mut image, _xoff: c_int, _yoff: c_int) {
    let special = (*im).special;
    if (*special).keep_dirt != 0 {
        // consume the dirty list exactly like the real backends
        let mut count = (*special).dirties.nn;                                     // number_nodes()
        let mut dr = (*special).dirties.fn_ as *mut dirty_rect;                    // first()
        while count > 0 {
            let q = dr;
            dr = (*dr).node.nextp as *mut dirty_rect;                              // dr->next()
            linked_list_unlink(core::ptr::addr_of_mut!((*special).dirties), q as *mut linked_node);
            abuse_video_delete_dirty(q);
            count -= 1;
        }
    }
    if im == screen {
        hl_frame_done();
    }
}

/// `void palette::load()`  (video.c:105)
#[export_name = "_ZN7palette4loadEv"]
pub unsafe extern "C" fn palette_load(this: *mut palette) {
    if !lastl.is_null() {
        abuse_video_delete_palette(lastl);
    }
    lastl = palette_copy(this);
    let mut i: i32 = 0;
    while i < (*this).ncolors as i32 && i < 256 {
        let c = *(*this).pal.add(i as usize);
        hl_palette[(i * 3) as usize] = c.red;
        hl_palette[(i * 3 + 1) as usize] = c.green;
        hl_palette[(i * 3 + 2) as usize] = c.blue;
        i += 1;
    }
    current_background = (*this).bg as u8;
}

/// `void palette::load_nice()`  (video.c:119)
#[export_name = "_ZN7palette9load_niceEv"]
pub unsafe extern "C" fn palette_load_nice(this: *mut palette) {
    current_background = (*this).bg as u8;
}

// ---- screen and buffer new/delete (formerly shim/common/tramp_video.cc). new image(w, h, NULL, 2) is operator new
// plus the image constructor; image and dirty_rect are deleted through their vtables (slot 2, the deleting
// destructor); palette_d0 is the palette's deleting destructor.
pub(crate) unsafe fn abuse_video_new_screen(w: u32, h: u32) -> *mut image {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<image>() as u32) as *mut image;
    crate::ports::image::image_ctor_wh_c1(p, w as i16, h as i16, core::ptr::null_mut(), 2);
    p
}
pub(crate) unsafe fn abuse_video_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void)>(im as *mut core::ffi::c_void, 2)(im as *mut core::ffi::c_void) }
}
pub(crate) unsafe fn abuse_video_delete_palette(p: *mut palette) {
    crate::ports::palette::palette_d0(p as *mut core::ffi::c_void)
}
pub(crate) unsafe fn abuse_video_delete_dirty(q: *mut dirty_rect) {
    if !q.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void)>(q as *mut core::ffi::c_void, 2)(q as *mut core::ffi::c_void) }
}
