//! abuse/src/endgame.c -- literal port. make_mask_lines, scan_map, show_end2, share_end and show_end are
//! Rust (exported under their C++ mangled names); the C++ they call is reached through the mangled names of
//! the original objects, or through shim/common/tramp_endgame.cc for inline/event-handler accessors.
//! The ex_char class and the mask_line struct are file-local: ex_char is allocated with operator new and
//! freed with operator delete, as `new`/`delete` of a class without a destructor. The time_marker, image,
//! event and p_ref objects of endgame.c are kept as stack objects with their C++ ctor/dtor calls.
//! Review-only: show_end2/share_end/show_end spin on wall-clock time (time_marker::diff_time > 0.1s) and
//! on the event queue, so no selftest drives them; the selftest covers make_mask_lines and scan_map.
//! Floating point: the C++ is i386 x87 (extended intermediates). make_mask_lines' sqrt expression is
//! reproduced with x87 asm (mask_remap_scale), since f64 rounding changes the truncated remap (e.g. size 49,
//! x 18, map_width 14: C++ 2, f64 3).
use core::arch::asm;
use crate::types::event::event;
use crate::types::figure::figure;
use crate::types::filter::color_filter;
use crate::types::image::{image, image_descriptor, palette};
use crate::types::time_marker::time_marker;
use crate::types::timage::trans_image;
use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of_mut, null_mut};

const SPEC_IMAGE: i32 = 4;     // specs.hpp
const SPEC_CHARACTER: i32 = 7; // specs.hpp
const SFX_INITIALIZED: i32 = 1; // sound.hpp
const MENU_STATE: i32 = 6;     // game.hpp
const EV_KEY: i32 = 4;         // event.hpp
const EV_MOUSE_BUTTON: i32 = 2; // event.hpp
const EV_SPURIOUS: i32 = 32;   // event.hpp

// endgame.c:24 struct mask_line { int x,size; ushort *remap; uchar *light; }  (16 bytes)
#[repr(C)]
pub struct mask_line {
    pub x: i32,
    pub size: i32,
    pub remap: *mut u16,
    pub light: *mut u8,
}

// endgame.c:126 class ex_char (inline ctor, no destructor): frame and char_num are uchar
#[repr(C)]
pub struct ex_char {
    pub frame: u8,
    pub char_num: u8,
    pub x: i32,
    pub y: i32,
    pub next: *mut ex_char,
}

extern "C" {
    #[link_name = "_ZN13event_handler13event_waitingEv"] fn ev_waiting(this: *mut c_void) -> i32;
    #[link_name = "_ZN13event_handler9get_eventER5event"] fn ev_get_event(this: *mut c_void, ev: *mut c_void);
    #[link_name = "_ZN13event_handler12flush_screenEv"] fn ev_flush(this: *mut c_void);
    static mut cash: u8; // cache_list cash: only its address is used
    static mut c_normal: i32;
    static mut color_table: *mut color_filter;
    static mut console_font: *mut c_void; // JCFont*
    static mut current_level: *mut c_void; // level*
    static mut old_pal: *mut palette;
    static mut pal: *mut palette;
    static mut rand_on: u16;
    static mut rtable: [u16; 1024];
    static mut screen: *mut image;
    static mut sound_avail: i32;
    static mut the_game: *mut c_void; // game*
    static mut white_light: *mut u8;
    static mut xres: u32;
    static mut yres: u32;

    #[link_name = "_Z12symbol_valuePv"]
    fn symbol_value(sym: *mut c_void) -> *mut c_void;
    #[link_name = "_Z13lnumber_valuePv"]
    fn lnumber_value(sym: *mut c_void) -> i32;
    #[link_name = "_Z13lstring_valuePv"]
    fn lstring_value(sym: *mut c_void) -> *mut u8;
    #[link_name = "_Z16make_find_symbolPc"]
    fn make_find_symbol(name: *mut u8) -> *mut c_void;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, name: *mut u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Znwj"]
    fn operator_new(size: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);

    #[link_name = "_ZN10cache_list3regEPcS0_ii"]
    fn cache_reg(this: *mut c_void, filename: *mut u8, name: *mut u8, typ: i32, rm_dups: i32) -> i32;
    #[link_name = "_ZN10cache_list3imgEi"]
    fn cache_img(this: *mut c_void, id: i32) -> *mut image;
    #[link_name = "_ZN10cache_list3figEi"]
    fn cache_fig(this: *mut c_void, id: i32) -> *mut figure;
    #[link_name = "_ZN10cache_list3sfxEi"]
    fn cache_sfx(this: *mut c_void, id: i32) -> *mut c_void; // sound_effect*
    #[link_name = "_ZN12sound_effect4playEiii"]
    fn sound_play(this: *mut c_void, volume: i32, pitch: i32, panpot: i32);

    #[link_name = "_ZN5imageC1EssPhs"]
    fn image_ctor(this: *mut image, w: i16, h: i16, page: *mut u8, create_descriptor: i16);
    #[link_name = "_ZN5imageD1Ev"]
    fn image_dtor(this: *mut image);
    #[link_name = "_ZN5image4copyEv"]
    fn image_copy(this: *mut image) -> *mut image;
    #[link_name = "_ZN5image5clearEs"]
    fn image_clear(this: *mut image, color: i16);
    #[link_name = "_ZN5image8putpixelEssc"]
    fn image_putpixel(this: *mut image, x: i16, y: i16, color: i8);
    #[link_name = "_ZN5image9put_imageEPS_ssc"]
    fn image_put_image(this: *mut image, scr: *mut image, x: i16, y: i16, transparent: i8);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN11trans_image9put_imageEP5imageii"]
    fn trans_put_image(this: *mut trans_image, scr: *mut image, x: i32, y: i32);
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> u8;
    #[link_name = "_ZN6JCFont10put_stringEP5imageiiPci"]
    fn font_put_string(this: *mut c_void, scr: *mut image, x: i32, y: i32, st: *mut u8, color: i32);

    #[link_name = "_ZN11time_markerC1Ev"]
    fn time_marker_ctor(this: *mut time_marker);
    #[link_name = "_ZN11time_marker8get_timeEv"]
    fn time_marker_get_time(this: *mut time_marker);
    #[link_name = "_ZN11time_marker9diff_timeEPS_"]
    fn time_marker_diff_time(this: *mut time_marker, other: *mut time_marker) -> f64;

    #[link_name = "_ZN4game9set_stateEi"]
    fn game_set_state(this: *mut c_void, state: i32);
    #[link_name = "_ZN5levelD1Ev"]
    fn level_dtor(this: *mut c_void);

    #[link_name = "_Z7fade_inP5imagei"]
    fn fade_in(im: *mut image, steps: i32);
    #[link_name = "_Z8fade_outi"]
    fn fade_out(steps: i32);
    #[link_name = "_Z9show_selli"]
    fn show_sell(abortable: i32);
    #[link_name = "_Z15scale_put_transP5imageS0_iiss"]
    fn scale_put_trans(im: *mut image, scr: *mut image, x: i32, y: i32, w: i16, h: i16);
    #[link_name = "_Z9text_drawiiiiiPcP6JCFontPhc"]
    fn text_draw(y: i32, x1: i32, y1: i32, x2: i32, y2: i32, buf: *mut u8, font: *mut c_void, cmap: *mut u8, color: i8) -> i32;


    fn sprintf(s: *mut u8, fmt: *const u8, ...) -> i32;
}

#[inline]
unsafe fn cash_ptr() -> *mut c_void {
    addr_of_mut!(cash) as *mut c_void
}

// cash.img(id)
#[inline]
unsafe fn img(id: i32) -> *mut image {
    cache_img(cash_ptr(), id)
}

// cash.fig(id)
#[inline]
unsafe fn fig(id: i32) -> *mut figure {
    cache_fig(cash_ptr(), id)
}

// cash.sfx(id)->play(volume)  (sound.hpp: play(int volume=127, int pitch=128, int panpot=128))
#[inline]
unsafe fn play(id: i32, volume: i32) {
    sound_play(cache_sfx(cash_ptr(), id), volume, 128, 128);
}

// cash.reg(file, name, typ, 1); name is a NUL-terminated literal or a sprintf buffer
#[inline]
unsafe fn reg(file: &[u8], name: *mut u8, typ: i32) -> i32 {
    cache_reg(cash_ptr(), file.as_ptr() as *mut u8, name, typ, 1)
}

// image::width()/height() are short; the expressions in endgame.c widen them to int
#[inline]
unsafe fn width(im: *mut image) -> i32 {
    (*im).w as i32
}
#[inline]
unsafe fn height(im: *mut image) -> i32 {
    (*im).h as i32
}

// image::scan_line(short y) { return data+y*w; }
#[inline]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

// jrand() (jrand.hpp, inline): rtable[(rand_on++)&(RAND_TABLE_SIZE-1)]
#[inline]
unsafe fn jrand() -> u16 {
    let v = rtable[(rand_on as usize) & 1023];
    rand_on = rand_on.wrapping_add(1);
    v
}

// palette::red/green/blue(x) (palette.hpp, inline): pal[x].red
#[inline]
unsafe fn pal_rgb(p: *mut palette, x: i32) -> (u32, u32, u32) {
    let c = *(*p).pal.offset(x as isize);
    (c.red as u32, c.green as u32, c.blue as u32)
}

// `pal->find_closest(i*256/32, ...)` for the 32-entry gray map
#[inline]
unsafe fn gray_cmap(cmap: &mut [u8; 32]) {
    for i in 0..32 {
        let v = (i * 256 / 32) as u8; // int argument converted to uchar
        cmap[i] = palette_find_closest(pal, v, v, v);
    }
}

// the C++ `time_marker now; while (now.diff_time(&start)<0.18) now.get_time(); start.get_time();`
#[inline]
unsafe fn frame_wait(start: *mut time_marker) {
    let mut now = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(now.as_mut_ptr());
    while time_marker_diff_time(now.as_mut_ptr(), start) < 0.18 {
        time_marker_get_time(now.as_mut_ptr());
    }
    time_marker_get_time(start);
}

// the C++ `if (new_time.diff_time(&old_time)>0.1)` test, with `time_marker new_time;` declared in the loop
#[inline]
unsafe fn tick(old: *mut time_marker) -> bool {
    let mut new_time = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(new_time.as_mut_ptr());
    time_marker_diff_time(new_time.as_mut_ptr(), old) > 0.1
}

/// `(int)(sqrt(num/(double)(size*2.0))*map_width/2.0)`  // endgame.c:53 and :58
/// Compiled into endgame.o as x87 code: the quotient, the inline fsqrt and the product stay in extended
/// precision (no rounding to double in between), and the int store truncates (fisttp = fistp with chop).
/// num is never negative here (num >= 0 and size >= num), so the C++ libm fallback is not taken.
#[inline(always)]
unsafe fn mask_remap_scale(num: i32, size: i32, map_width: i32) -> i32 {
    let half: f32 = 0.5; // `/2.0` compiles to fmuls of 0.5f
    let mut out: i32 = 0;
    asm!(
        "fild dword ptr [{n}]",       // st0 = num
        "fild dword ptr [{s}]",       // st0 = size, st1 = num
        "fadd st(0), st(0)",          // st0 = size*2.0 (exact)
        "fdivp st(1), st(0)",         // st0 = num/(size*2.0), extended
        "fsqrt",
        "fild dword ptr [{m}]",       // st0 = map_width
        "fmulp st(1), st(0)",         // st0 = sqrt(...)*map_width
        "fmul dword ptr [{h}]",       // st0 *= 0.5
        "fisttp dword ptr [{o}]",
        n = in(reg) &num as *const i32,
        s = in(reg) &size as *const i32,
        m = in(reg) &map_width as *const i32,
        h = in(reg) &half as *const f32,
        o = in(reg) &mut out as *mut i32,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
    );
    out
}

// endgame.c:33
#[export_name = "_Z15make_mask_linesP5imagei"]
pub unsafe extern "C" fn make_mask_lines(mask: *mut image, map_width: i32) -> *mut mask_line {
    let p = jmalloc(
        ((*mask).h as u32).wrapping_mul(size_of::<mask_line>() as u32) as i32,
        b"mask_line\0".as_ptr() as *mut u8,
    ) as *mut mask_line;
    for y in 0..height(mask) {
        // find the start of the run..
        let mut sl = scan_line(mask, y as i16);
        let mut x: i32 = 0;
        while *sl == 0 {
            sl = sl.add(1);
            x += 1;
        }
        (*p.add(y as usize)).x = x;

        // find the length of the run
        let mut size: i32 = 0;
        let mut sl_start = sl;
        while *sl != 0 && x < width(mask) {
            sl = sl.add(1);
            x += 1;
            size += 1;
        }
        (*p.add(y as usize)).size = size;

        // now calculate remap for line
        (*p.add(y as usize)).remap = jmalloc(size.wrapping_mul(2), b"mask remap\0".as_ptr() as *mut u8) as *mut u16;
        (*p.add(y as usize)).light = jmalloc(size, b"mask light\0".as_ptr() as *mut u8) as *mut u8;
        let mut rem = (*p.add(y as usize)).remap;
        let mut lrem = (*p.add(y as usize)).light;
        x = 0;
        while x < size {
            *lrem = *sl_start;
            lrem = lrem.add(1);
            sl_start = sl_start.add(1);
            if x <= size / 2 {
                *rem = mask_remap_scale(x, size, map_width) as u16;
            } else {
                *rem = (map_width / 2 - mask_remap_scale(size - x, size, map_width)) as u16;
            }
            x += 1;
            rem = rem.add(1);
        }
    }
    p
}

// endgame.c:70
#[export_name = "_Z8scan_mapP5imageiiS0_S0_iPlP9mask_lineiii"]
pub unsafe extern "C" fn scan_map(
    scr: *mut image,
    sx: i32,
    sy: i32,
    im1: *mut image,
    im2: *mut image,
    fade256: i32,
    paddr: *mut i32,
    p: *mut mask_line,
    mask_height: i32,
    xoff: i32,
    coff: i32,
) {
    let _ = coff; // unused in the C++ body
    let mut x1: i32 = 10000;
    let mut x2: i32 = 0;
    let iw = width(im1);
    let mut y: i32 = 0;

    while y < mask_height {
        let n = p.add(y as usize);
        let mut sl = scan_line(scr, (y + sy) as i16).offset((sx + (*n).x) as isize);
        let sl2 = scan_line(im1, y as i16);
        let sl3 = scan_line(im2, y as i16);
        let mut l = (*n).light;
        let mut rem = (*n).remap;
        if sx + (*n).x < x1 {
            x1 = sx + (*n).x;
        }
        let mut x: i32 = 0;
        while x < (*n).size {
            let r = *rem;

            let mut off = (r as i32 + xoff) as u16;
            if off as i32 >= iw {
                off = (off as i32 - iw) as u16;
            }

            let p1 = *paddr.add(*sl2.add(off as usize) as usize);
            let p2 = *paddr.add(*sl3.add(off as usize) as usize);

            let r1 = p1 >> 16;
            let g1 = (p1 >> 8) & 0xff;
            let b1 = p1 & 0xff;
            let r2 = p2 >> 16;
            let g2 = (p2 >> 8) & 0xff;
            let b2 = p2 & 0xff;
            let r3 = r1 + (r2 - r1) * fade256 / 256;
            let g3 = g1 + (g2 - g1) * fade256 / 256;
            let b3 = b1 + (b2 - b1) * fade256 / 256;

            // color_table->lookup_color(r,g,b) (filter.hpp, inline): color_table[r*32*32+g*32+b]
            let c = *(*color_table).color_table.offset(((r3 >> 3) * 32 * 32 + (g3 >> 3) * 32 + (b3 >> 3)) as isize);

            // *sl=*(white_light+((*l)/2+28+jrand()%4)*256+c);  (reads past the 16 KiB light table for *l > ~70: C++ bug, preserved)
            let idx = ((*l as i32) / 2 + 28 + (jrand() as i32) % 4) * 256 + c as i32;
            *sl = *white_light.offset(idx as isize);

            sl = sl.add(1);
            rem = rem.add(1);
            l = l.add(1);
            x += 1;
        }
        if sx + (*n).x + x > x2 {
            x2 = sx + (*n).x + x;
        }
        y += 1;
    }
    // screen->add_dirty(x1,sy,x2,sy+mask_height-1)  (image::add_dirty, inline: if (special) special->add_dirty)
    if !(*scr).special.is_null() {
        image_descriptor_add_dirty((*scr).special, x1, sy, x2, sy + mask_height - 1);
    }
}

// endgame.c:146
#[export_name = "_Z9show_end2v"]
pub unsafe extern "C" fn show_end2() {
    let mut i: i32;
    let planet = reg(b"art/endgame.spe\0", b"planet\0".as_ptr() as *mut u8, SPEC_IMAGE);
    let planet2 = reg(b"art/endgame.spe\0", b"dead_planet\0".as_ptr() as *mut u8, SPEC_IMAGE);
    let mask = reg(b"art/endgame.spe\0", b"mask\0".as_ptr() as *mut u8, SPEC_IMAGE);
    let ship = reg(b"art/endgame.spe\0", b"ship\0".as_ptr() as *mut u8, SPEC_IMAGE);

    let explo_snd = lnumber_value(symbol_value(make_find_symbol(b"P_EXPLODE_SND\0".as_ptr() as *mut u8)));
    let space_snd = lnumber_value(symbol_value(make_find_symbol(b"SPACE_SND\0".as_ptr() as *mut u8)));
    let zip_snd = lnumber_value(symbol_value(make_find_symbol(b"SHIP_ZIP_SND\0".as_ptr() as *mut u8)));

    let p = make_mask_lines(img(mask), width(img(planet)));

    let mut explo_frames1 = [0i32; 8];
    let mut explo_frames2 = [0i32; 7];

    for i in 0..8 {
        let mut nm = [0u8; 100];
        sprintf(nm.as_mut_ptr(), b"small_wite%04d.pcx\0".as_ptr(), i as i32 + 1);
        explo_frames1[i] = reg(b"art/exp1.spe\0", nm.as_mut_ptr(), SPEC_CHARACTER);
    }

    for i in 0..7 {
        let mut nm = [0u8; 100];
        sprintf(nm.as_mut_ptr(), b"small_fire%04d.pcx\0".as_ptr(), i as i32 + 1);
        explo_frames2[i] = reg(b"art/exp1.spe\0", nm.as_mut_ptr(), SPEC_CHARACTER);
    }

    let mut eoff: i32 = 0;
    let mut coff: i32 = 0;

    let ex = (xres / 2).wrapping_sub((width(img(mask)) / 2) as u32) as i32;
    let ey = (yres / 2).wrapping_sub((height(img(mask)) / 2) as u32) as i32;
    fade_out(16);

    // image blank(2,2); blank.clear();
    let mut blank = MaybeUninit::<image>::uninit();
    image_ctor(blank.as_mut_ptr(), 2, 2, null_mut(), 0);
    image_clear(blank.as_mut_ptr(), -1);
    abuse_endgame_eh_set_mouse_shape(image_copy(blank.as_mut_ptr()), 0, 0); // don't show mouse

    image_clear(screen, -1);
    let c: [u8; 4] = [
        palette_find_closest(pal, 222, 222, 22),
        palette_find_closest(pal, 200, 200, 200),
        palette_find_closest(pal, 100, 100, 100),
        palette_find_closest(pal, 64, 64, 64),
    ];
    let mut sinfo = [0u16; 800 * 3];
    let mut si: usize = 0;

    i = 0;
    while i < 800 {
        sinfo[si] = ((jrand() as i32) % 320) as u16;
        si += 1;
        sinfo[si] = ((jrand() as i32) % 200) as u16;
        si += 1;
        sinfo[si] = c[((jrand() as i32) % 4) as usize] as u16;
        si += 1;
        image_putpixel(screen, sinfo[si - 3] as i16, sinfo[si - 2] as i16, sinfo[si - 1] as i8);
        i += 1;
    }
    let mut paddr = [0i32; 256];
    if !old_pal.is_null() {
        for i in 0..256 {
            let (r, g, b) = pal_rgb(old_pal, i);
            paddr[i as usize] = ((r << 16) | (g << 8) | b) as i32;
        }
    } else {
        for i in 0..256 {
            let (r, g, b) = pal_rgb(pal, i);
            paddr[i as usize] = ((r << 16) | (g << 8) | b) as i32;
        }
    }

    let dx = ((xres + 1) / 2).wrapping_sub(320 / 2) as i32;
    let dy = ((yres + 1) / 2).wrapping_sub(200 / 2) as i32;

    scan_map(screen, ex, ey, img(planet), img(planet2), 0, paddr.as_mut_ptr(), p, height(img(mask)), eoff, coff);
    let tcopy = image_copy(img(planet));
    fade_in(null_mut(), 32);

    let mut old_time = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(old_time.as_mut_ptr());
    let old = old_time.as_mut_ptr();

    i = 0;
    while i < 80 {
        if tick(old) {
            if (i % 10) == 0 && (sound_avail & SFX_INITIALIZED) != 0 {
                play(space_snd, 64);
            }

            time_marker_get_time(old);
            image_clear(screen, -1);
            si = 0;
            for _j in 0..800 {
                image_putpixel(screen, (dx + sinfo[si] as i32) as i16, (dy + sinfo[si + 1] as i32) as i16, sinfo[si + 2] as i8);
                si += 3;
            }
            if i >= 30 && i <= 37 {
                image_put_image(img(planet), tcopy, 0, 0, 0);
                trans_put_image((*fig(explo_frames1[(i - 30) as usize])).forward, tcopy, 100, 50);
                scan_map(screen, ex, ey, tcopy, img(planet2), 0, paddr.as_mut_ptr(), p, height(img(mask)), eoff, coff);
            } else {
                scan_map(screen, ex, ey, img(planet), img(planet2), 0, paddr.as_mut_ptr(), p, height(img(mask)), eoff, coff);
            }
            if i > 38 {
                let t = i - 38;
                let s = img(ship);
                let nw = width(s) * (t + 2) / 16;
                let nh = height(s) * (t + 2) / 16;

                scale_put_trans(s, screen, ex - (i - 38) * 5, ey + height(img(mask)) / 2 + t * 4, nw as i16, nh as i16);
                if i == 77 && (sound_avail & SFX_INITIALIZED) != 0 {
                    play(zip_snd, 127);
                }
            }

            eoff += 2;
            if eoff >= 320 {
                eoff -= 320;
            }
            coff += 1;
            if coff >= 320 {
                coff -= 320;
            }
            abuse_endgame_eh_flush_screen();
            i += 1;
        }
    }
    image_dtor(tcopy);
    operator_delete(tcopy as *mut c_void);

    let mut clist: *mut ex_char = null_mut();
    i = 0;
    while i < 200 {
        if tick(old) {
            if (i % 10) == 0 && (sound_avail & SFX_INITIALIZED) != 0 {
                play(space_snd, 64);
            }

            time_marker_get_time(old);
            image_clear(screen, -1);
            si = 0;
            for _j in 0..800 {
                image_putpixel(screen, (dx + sinfo[si] as i32) as i16, (dy + sinfo[si + 1] as i32) as i16, sinfo[si + 2] as i8);
                si += 3;
            }

            scan_map(screen, ex, ey, img(planet), img(planet2), i * 256 / 200, paddr.as_mut_ptr(), p, height(img(mask)), eoff, coff);

            eoff += 2;
            if eoff >= 320 {
                eoff -= 320;
            }
            coff += 1;
            if coff >= 320 {
                coff -= 320;
            }

            i += 1;
            if i < 150 || (i < 170 && ((i - 149) % 2) == 0) || (i < 180 && ((i - 149) % 4) == 0) || (i < 190 && ((i - 149) % 8) == 0) {
                // g++ -m32 evaluates the call arguments right to left (verified in endgame.o show_end2):
                // the FIRST jrand() feeds y (mod height), the second feeds x (mod width).
                let y = ey + (jrand() as i32) % (height(img(mask)) - height(img(mask)) / 3);
                let x = ex + (jrand() as i32) % (width(img(mask)) - width(img(mask)) / 3);
                let e = operator_new(size_of::<ex_char>() as u32) as *mut ex_char;
                (*e).frame = 0;
                (*e).char_num = 1;
                (*e).x = x;
                (*e).y = y;
                (*e).next = clist;
                clist = e;
                if (sound_avail & SFX_INITIALIZED) != 0 {
                    play(explo_snd, 127);
                }
            }

            let mut c = clist;
            let mut last: *mut ex_char = null_mut();
            while !c.is_null() {
                (*c).frame = (*c).frame.wrapping_add(1);
                if (*c).frame > 6 {
                    let d = c;
                    if !last.is_null() {
                        (*last).next = (*c).next;
                    } else {
                        clist = (*c).next;
                    }
                    c = (*c).next;
                    operator_delete(d as *mut c_void);
                } else {
                    last = c;
                    if (*c).char_num != 0 {
                        trans_put_image((*fig(explo_frames2[(*c).frame as usize])).forward, screen, (*c).x, (*c).y);
                    }
                    (*c).x -= 3;
                    c = (*c).next;
                }
            }

            abuse_endgame_eh_flush_screen();
        }
    }
    while !clist.is_null() {
        let pp = clist;
        clist = (*clist).next;
        operator_delete(pp as *mut c_void);
    }

    image_clear(screen, -1);
    si = 0;
    for _j in 0..800 {
        image_putpixel(screen, sinfo[si] as i16, sinfo[si + 1] as i16, sinfo[si + 2] as i8);
        si += 3;
    }

    let mut ev = core::mem::zeroed::<event>();
    ev.ty = EV_SPURIOUS;
    i = 0;
    loop {
        if tick(old) {
            if (i % 10) == 0 && (sound_avail & SFX_INITIALIZED) != 0 {
                play(space_snd, 64);
            }

            time_marker_get_time(old);
            scan_map(screen, ex, ey, img(planet), img(planet2), 256, paddr.as_mut_ptr(), p, height(img(mask)), eoff, coff);
            eoff += 2;
            if eoff >= 320 {
                eoff -= 320;
            }
            coff += 1;
            if coff >= 320 {
                coff -= 320;
            }
            abuse_endgame_eh_flush_screen();
            i += 1;
        }

        if abuse_endgame_eh_event_waiting() != 0 {
            abuse_endgame_eh_get_event(&mut ev);
        }
        if !(ev.ty != EV_KEY && ev.ty != EV_MOUSE_BUTTON) {
            break;
        }
    }

    let mut cmap = [0u8; 32];
    gray_cmap(&mut cmap);

    let end_plot = symbol_value(make_find_symbol(b"plot_end\0".as_ptr() as *mut u8));

    let mut start = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(start.as_mut_ptr());

    ev.ty = EV_SPURIOUS;
    i = 0;
    while i < 320 && ev.ty != EV_KEY {
        image_clear(screen, -1);
        si = 0;
        for _j in 0..800 {
            image_putpixel(screen, (dx + sinfo[si] as i32) as i16, (dy + sinfo[si + 1] as i32) as i16, sinfo[si + 2] as i8);
            si += 3;
        }

        scan_map(screen, ex, ey, img(planet), img(planet2), 256, paddr.as_mut_ptr(), p, height(img(mask)), eoff, coff);
        text_draw(
            205 - i,
            dx + 10,
            dy,
            dx + 319 - 10,
            dy + 199,
            lstring_value(end_plot),
            abuse_endgame_eh_font(),
            cmap.as_mut_ptr(),
            abuse_endgame_eh_bright_color() as i8,
        );
        abuse_endgame_eh_flush_screen();
        frame_wait(start.as_mut_ptr());

        while abuse_endgame_eh_event_waiting() != 0 && ev.ty != EV_KEY {
            abuse_endgame_eh_get_event(&mut ev);
        }
        i += 1;
    }

    for i in 0..height(img(mask)) {
        jfree((*p.add(i as usize)).remap as *mut c_void);
        jfree((*p.add(i as usize)).light as *mut c_void);
    }

    jfree(p as *mut c_void);

    // delete current_level; current_level=NULL;
    if !current_level.is_null() {
        level_dtor(current_level);
        operator_delete(current_level);
    }
    current_level = null_mut();

    fade_out(16);
    image_clear(screen, -1);

    abuse_endgame_eh_set_mouse_shape(image_copy(img(c_normal)), 1, 1);
    game_set_state(the_game, MENU_STATE);

    image_dtor(blank.as_mut_ptr());
}

// endgame.c:317
#[export_name = "_Z9share_endv"]
pub unsafe extern "C" fn share_end() {
    fade_out(16);
    let mut blank = MaybeUninit::<image>::uninit();
    image_ctor(blank.as_mut_ptr(), 2, 2, null_mut(), 0);
    image_clear(blank.as_mut_ptr(), -1);
    abuse_endgame_eh_set_mouse_shape(image_copy(blank.as_mut_ptr()), 0, 0); // don't show mouse
    image_clear(screen, -1);

    let im = img(reg(b"art/endgame.spe\0", b"tbc\0".as_ptr() as *mut u8, SPEC_IMAGE));

    let mut to_be = symbol_value(make_find_symbol(b"to_be_continued\0".as_ptr() as *mut u8));
    abuse_endgame_pref_push(addr_of_mut!(to_be)); // p_ref r1(to_be);

    let mut mid_plot = symbol_value(make_find_symbol(b"plot_middle\0".as_ptr() as *mut u8));
    abuse_endgame_pref_push(addr_of_mut!(mid_plot)); // p_ref r2(mid_plot);

    let dx = ((xres + 1) / 2).wrapping_sub((width(im) / 2) as u32) as i32;
    let dy = ((yres + 1) / 2).wrapping_sub((height(im) / 2) as u32) as i32;
    image_put_image(im, screen, dx as i16, dy as i16, 0);
    font_put_string(
        console_font,
        screen,
        (xres / 2).wrapping_add(35) as i32,
        (yres / 2).wrapping_add(100).wrapping_sub(abuse_endgame_font_height(console_font) as u32).wrapping_sub(2) as i32,
        lstring_value(to_be),
        -1,
    );
    fade_in(null_mut(), 32);

    let mut cmap = [0u8; 32];
    gray_cmap(&mut cmap);

    let mut ev = core::mem::zeroed::<event>();
    ev.ty = EV_SPURIOUS;
    let mut start = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(start.as_mut_ptr());
    let mut i: i32 = 0;
    while i < 320 && ev.ty != EV_KEY {
        image_put_image(im, screen, dx as i16, dy as i16, 0);
        font_put_string(
            console_font,
            screen,
            (xres / 2).wrapping_add(35) as i32,
            (yres / 2).wrapping_add(100).wrapping_sub(abuse_endgame_font_height(console_font) as u32).wrapping_sub(2) as i32,
            lstring_value(to_be),
            -1,
        );

        text_draw(
            205 - i,
            dx + 10,
            dy,
            dx + 319 - 10,
            dy + 199,
            lstring_value(mid_plot),
            abuse_endgame_eh_font(),
            cmap.as_mut_ptr(),
            abuse_endgame_eh_bright_color() as i8,
        );
        abuse_endgame_eh_flush_screen();
        frame_wait(start.as_mut_ptr());
        while abuse_endgame_eh_event_waiting() != 0 && ev.ty != EV_KEY {
            abuse_endgame_eh_get_event(&mut ev);
        }
        i += 1;
    }

    if ev.ty != EV_KEY {
        loop {
            abuse_endgame_eh_flush_screen();
            abuse_endgame_eh_get_event(&mut ev);
            if !(ev.ty != EV_KEY && ev.ty != EV_MOUSE_BUTTON) {
                break;
            }
        }
    }

    fade_out(16);
    abuse_endgame_eh_set_mouse_shape(image_copy(blank.as_mut_ptr()), 0, 0); // don't show mouse
    show_sell(1);
    crate::ports::game::abuse_game_push_new_event(crate::ports::game::eh, 3315, core::ptr::null_mut()); // eh->push_event(new event(ID_SHOW_SELL,NULL)); ID_SHOW_SELL

    // end of scope: ~p_ref() for r2, then r1; ~image() for blank
    abuse_endgame_pref_pop();
    abuse_endgame_pref_pop();
    image_dtor(blank.as_mut_ptr());
}

// endgame.c:386
#[export_name = "_Z8show_endv"]
pub unsafe extern "C" fn show_end() {
    fade_out(16);
    let mut blank = MaybeUninit::<image>::uninit();
    image_ctor(blank.as_mut_ptr(), 2, 2, null_mut(), 0);
    image_clear(blank.as_mut_ptr(), -1);
    abuse_endgame_eh_set_mouse_shape(image_copy(blank.as_mut_ptr()), 0, 0); // don't show mouse
    image_clear(screen, -1);

    let im = img(reg(b"art/endgame.spe\0", b"end.pcx\0".as_ptr() as *mut u8, SPEC_IMAGE));

    let dx = ((xres + 1) / 2).wrapping_sub(320 / 2) as i32;
    let dy = ((yres + 1) / 2).wrapping_sub(200 / 2) as i32;

    let mut end_plot = symbol_value(make_find_symbol(b"plot_end\0".as_ptr() as *mut u8));
    abuse_endgame_pref_push(addr_of_mut!(end_plot)); // p_ref r2(end_plot);

    fade_in(im, 32);

    let mut cmap = [0u8; 32];
    gray_cmap(&mut cmap);

    let mut ev = core::mem::zeroed::<event>();
    ev.ty = EV_SPURIOUS;
    let mut start = MaybeUninit::<time_marker>::uninit();
    time_marker_ctor(start.as_mut_ptr());
    let mut i: i32 = 0;
    while i < 320 && ev.ty != EV_KEY {
        image_put_image(im, screen, dx as i16, dy as i16, 0);

        text_draw(
            205 - i,
            dx + 10,
            dy,
            dx + 319 - 10,
            dy + 199,
            lstring_value(end_plot),
            abuse_endgame_eh_font(),
            cmap.as_mut_ptr(),
            abuse_endgame_eh_bright_color() as i8,
        );
        abuse_endgame_eh_flush_screen();
        frame_wait(start.as_mut_ptr());
        while abuse_endgame_eh_event_waiting() != 0 && ev.ty != EV_KEY {
            abuse_endgame_eh_get_event(&mut ev);
        }
        i += 1;
    }

    if ev.ty != EV_KEY {
        loop {
            abuse_endgame_eh_flush_screen();
            abuse_endgame_eh_get_event(&mut ev);
            if !(ev.ty != EV_KEY && ev.ty != EV_MOUSE_BUTTON) {
                break;
            }
        }
    }

    // delete current_level; current_level=NULL;
    if !current_level.is_null() {
        level_dtor(current_level);
        operator_delete(current_level);
    }
    current_level = null_mut();

    fade_out(16);
    image_clear(screen, -1);

    show_sell(1);

    abuse_endgame_eh_set_mouse_shape(image_copy(img(c_normal)), 1, 1);
    game_set_state(the_game, MENU_STATE);

    abuse_endgame_pref_pop(); // ~p_ref() for r2
    image_dtor(blank.as_mut_ptr());
}

// ---- accessors (endgame.cc: eh accessors and ptr stack moved from shim/common/tramp_endgame.cc (PLAN 4.5)) ----
#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_eh_bright_color() -> i32 { (*crate::ports::game::eh).hi }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_eh_event_waiting() -> i32 { ev_waiting((*crate::ports::game::eh).eh) }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_eh_flush_screen() { ev_flush((*crate::ports::game::eh).eh) }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_eh_font() -> *mut c_void { (*crate::ports::game::eh).fnt as *mut c_void }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_eh_get_event(ev: *mut event) { ev_get_event((*crate::ports::game::eh).eh, ev as *mut c_void) }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_eh_set_mouse_shape(im: *mut image, centerx: i32, centery: i32) { let ev = (*crate::ports::game::eh).eh as *mut crate::types::event_handler::event_handler; crate::ports::mouse::jcmouse_set_shape((*ev).mouse, im, -centerx, -centery) }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_font_height(f: *mut c_void) -> i32 { (*(f as *mut crate::types::fonts::JCFont)).th }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_pref_pop() { crate::ports::lisp_gc::ptr_pop1() }

#[no_mangle]
pub unsafe extern "C" fn abuse_endgame_pref_push(ref_: *mut *mut c_void) { crate::ports::lisp_gc::ptr_push(ref_) }
