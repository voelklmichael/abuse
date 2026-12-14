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

/// 4.9: `-sdl` (hl_parse_args) selects the SDL2 window for the screen; 0 keeps the headless backend (default).
#[no_mangle]
pub static mut hl_sdl_on: i32 = 0;
/// SDL window and its surface (SDL_Window*, SDL_Surface*), valid while hl_sdl_on is set.
static mut sdl_window: *mut c_void = null_mut();
static mut sdl_surface: *mut u8 = null_mut();
/// Window pixels per game pixel, in each direction (`-scale N`, else chosen from the desktop size).
pub static mut sdl_scale: i32 = 1;

/// SDL2 entry points used by the frontend (libSDL2-2.0.so.0, linked by build/Makefile). The i386 struct offsets
/// used below (SDL_Surface.format/w/h/pitch/pixels, SDL_PixelFormat.BytesPerPixel) are the SDL 2 ABI.
use crate::ports::event::hl_frame_done;
use crate::ports::event::hl_parse_args;
use crate::ports::image::image_clear;
use crate::ports::image::image_descriptor_clear_dirties;
use crate::ports::jmalloc::jfree;
use crate::ports::linked::linked_list_unlink;
use crate::ports::palette::palette_copy;
use crate::ports::jmalloc::jmalloc;
extern "C" {
    fn SDL_Init(flags: u32) -> c_int;
    fn SDL_CreateWindow(title: *const c_char, x: c_int, y: c_int, w: c_int, h: c_int, flags: u32) -> *mut c_void;
    fn SDL_GetWindowSurface(win: *mut c_void) -> *mut u8;
    fn SDL_UpdateWindowSurface(win: *mut c_void) -> c_int;
    fn SDL_MapRGB(fmt: *const c_void, r: u8, g: u8, b: u8) -> u32;
    fn SDL_GetError() -> *const c_char;
    fn SDL_GetDesktopDisplayMode(display: c_int, mode: *mut SDL_DisplayMode) -> c_int;
    fn SDL_ShowCursor(toggle: c_int) -> c_int;
}

/// SDL_DisplayMode (SDL 2 ABI, i386).
#[repr(C)]
struct SDL_DisplayMode {
    format: u32,
    w: c_int,
    h: c_int,
    refresh_rate: c_int,
    driverdata: *mut c_void,
}

/// The largest whole scale at which a w x h screen fits in 90% of the desktop (1 when it is unknown).
unsafe fn sdl_fit_scale(w: c_int, h: c_int) -> c_int {
    let mut m = SDL_DisplayMode { format: 0, w: 0, h: 0, refresh_rate: 0, driverdata: null_mut() };
    if SDL_GetDesktopDisplayMode(0, &mut m) != 0 {
        return 1;
    }
    (m.w * 9 / 10 / w).min(m.h * 9 / 10 / h).max(1)
}

/// SDL_Init(SDL_INIT_VIDEO), a window of the screen size times `scale` (0: fit the desktop), and its surface.
/// The system cursor is hidden over the window: the game draws its own. Exits when SDL cannot start.
unsafe fn sdl_open(w: c_int, h: c_int, scale: c_int) {
    const SDL_INIT_VIDEO: u32 = 0x20;
    const SDL_WINDOWPOS_UNDEFINED: c_int = 0x1FFF_0000;
    const SDL_WINDOW_SHOWN: u32 = 0x4;
    if SDL_Init(SDL_INIT_VIDEO) != 0 {
        sdl_fail("SDL_Init failed");
    }
    sdl_scale = if scale > 0 { scale.min(16) } else { sdl_fit_scale(w, h) };
    sdl_window = SDL_CreateWindow(b"Abuse\0".as_ptr() as *const c_char, SDL_WINDOWPOS_UNDEFINED, SDL_WINDOWPOS_UNDEFINED, w * sdl_scale, h * sdl_scale, SDL_WINDOW_SHOWN);
    if sdl_window.is_null() {
        sdl_fail("SDL_CreateWindow failed");
    }
    sdl_surface = SDL_GetWindowSurface(sdl_window);
    // SDL_Surface: flags u32 @0, format ptr @4, w @8, h @12, pitch @16, pixels @20 (i386)
    let fmt = *(sdl_surface.add(4) as *const *const u8);
    if *fmt.add(9) != 4 {
        eprintln!("abuse: the SDL window surface is not 32 bits per pixel");
        std::process::exit(1);
    }
    SDL_ShowCursor(0);
}

/// Prints an SDL failure with SDL_GetError() to stderr and exits (the frontend cannot continue without a window).
unsafe fn sdl_fail(what: &str) -> ! {
    let err = core::ffi::CStr::from_ptr(SDL_GetError()).to_string_lossy();
    eprintln!("abuse: {what}: {err}");
    std::process::exit(1);
}

/// Copies the headless screen (8-bit, through the last palette) into the SDL surface and shows it.
unsafe fn sdl_present() {
    if sdl_surface.is_null() || screen.is_null() {
        return;
    }
    let pitch = *(sdl_surface.add(16) as *const i32) as usize;
    let pixels = *(sdl_surface.add(20) as *const *mut u8);
    let fmt = *(sdl_surface.add(4) as *const *const c_void);
    let (w, h) = (xres as usize, yres as usize);
    let stride = (*screen).w as usize;
    let s = sdl_scale as usize;
    for y in 0..h {
        let src = (*screen).data.add(y * stride);
        let row = pixels.add(y * s * pitch) as *mut u32;
        for x in 0..w {
            let c = *src.add(x) as usize;
            let p = SDL_MapRGB(fmt, hl_palette[c * 3], hl_palette[c * 3 + 1], hl_palette[c * 3 + 2]);
            for i in 0..s {
                *row.add(x * s + i) = p;
            }
        }
        for j in 1..s {
            core::ptr::copy_nonoverlapping(row, pixels.add((y * s + j) * pitch) as *mut u32, w * s);
        }
    }
    SDL_UpdateWindowSurface(sdl_window);
}

extern "C" {
    /// globals.c
    static mut xres: u32;
    static mut yres: u32;
    /// palette.c (ports/palette.rs, #[no_mangle])
    static mut lastl: *mut palette;

    fn memset(s: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;

}

/// `int get_vmode()`  (video.c:26)
pub unsafe extern "C" fn get_vmode() -> c_int {
    vmode
}

/// `void image::make_page(short width, short height, unsigned char *page_buffer)`  (video.c:29)
pub unsafe extern "C" fn image_make_page(this: *mut image, mut width: i16, height: i16, mut page_buffer: *mut u8) {
    let special = (*this).special;
    if !special.is_null() && (*special).static_mem == 0 {
        // width=(width+3)&(0xffffffff-3);  (unsigned arithmetic, then truncated to short)
        width = ((width as i32).wrapping_add(3) as u32 & 0xffff_fffc) as i16;
        if page_buffer.is_null() {
            let n = (width as i32).wrapping_mul(height as i32);
            page_buffer = jmalloc(n, (b"image::data\0".as_ptr() as *const c_char) as _) as *mut u8;
            memset(page_buffer as *mut c_void, 0, (width as i32).wrapping_mul(height as i32) as usize);
        }
        (*this).w = width;
        (*this).data = page_buffer;
    } else {
        if page_buffer.is_null() {
            (*this).data = jmalloc((width as i32).wrapping_mul(height as i32), (b"image::data\0".as_ptr() as *const c_char) as _) as *mut u8;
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
pub unsafe extern "C" fn image_delete_page(this: *mut image) {
    let special = (*this).special;
    if !special.is_null() && (*special).static_mem == 0 {
        jfree((*this).data as *mut c_void);
    } else if special.is_null() {
        jfree((*this).data as *mut c_void);
    }
}

/// `void set_mode(int mode, int argc, char **argv)`  (video.c:60)
pub unsafe extern "C" fn set_mode(_mode: c_int, argc: c_int, argv: *mut *mut c_char) {
    vmode = 256; // XWINDOWS_256
    hl_parse_args(argc, argv);
    xres = 320;
    yres = 200;
    let mut scale: c_int = 0;
    let mut i: c_int = 1;
    while i < argc {
        if strcmp(*argv.add(i as usize), b"-scale\0".as_ptr() as *const c_char) == 0 && i + 1 < argc {
            i += 1;
            sscanf(*argv.add(i as usize), b"%d\0".as_ptr() as *const c_char, core::ptr::addr_of_mut!(scale));
        } else if strcmp(*argv.add(i as usize), b"-size\0".as_ptr() as *const c_char) == 0 && i + 2 < argc {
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
    if hl_sdl_on != 0 {
        sdl_open(xres as c_int, yres as c_int, scale);
    }
}

/// `void close_graphics()`  (video.c:78)
pub unsafe extern "C" fn close_graphics() {
    if !lastl.is_null() {
        abuse_video_delete_palette(lastl);
    }
    lastl = null_mut();
    abuse_video_delete_image(screen);
}

/// `void update_dirty(image *im, int xoff, int yoff)`  (video.c:84)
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
        if hl_sdl_on != 0 {
            sdl_present();
        }
        hl_frame_done();
    }
}

/// `void palette::load()`  (video.c:105)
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
