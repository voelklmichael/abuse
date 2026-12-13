//! imlib/timage.c -- literal port.
use crate::types::filter::color_filter;
use crate::types::image::{image, palette};
use crate::types::timage::trans_image;
use core::ffi::c_void;

extern "C" {
    fn printf(fmt: *const u8, ...) -> i32;
    fn memcpy(d: *mut u8, s: *const u8, n: u32) -> *mut u8;
    fn memset(d: *mut u8, c: i32, n: u32) -> *mut u8;
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    /// tramp: `new image(w,h)`
    fn abuse_new_image(w: i16, h: i16) -> *mut image;
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32);
}

// image::scan_line(short y) is inline: data+y*w
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i32) -> *mut u8 {
    (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w as i32)) as isize)
}
#[inline(always)]
unsafe fn add_dirty(im: *mut image, x1: i32, y1: i32, x2: i32, y2: i32) {
    if !(*im).special.is_null() {
        image_descriptor_add_dirty((*im).special as *mut c_void, x1, y1, x2, y2);
    }
}
#[inline(always)]
unsafe fn lookup_color(f: *mut color_filter, r: i32, g: i32, b: i32) -> u8 {
    *(*f).color_table.offset((r * 32 * 32 + g * 32 + b) as isize)
}

/// `void trans_image::make_color(int c)`  // timage.c:3
#[export_name = "_ZN11trans_image10make_colorEi"]
pub unsafe extern "C" fn trans_image_make_color(this: *mut trans_image, c: i32) {
    let t = &mut *this;
    let w = t.w as i32;
    let mut dp = t.data;
    let mut y = 0i32;
    while y < t.h as i32 {
        let mut x = 0i32;
        while x < w {
            x = x.wrapping_add(*dp as i32);
            dp = dp.add(1);
            if x < w {
                let run = *dp as i32;
                dp = dp.add(1);
                memset(dp, c, run as u32);
                x = x.wrapping_add(run);
                dp = dp.offset(run as isize);
            }
        }
        y += 1;
    }
}

/// `image *trans_image::make_image()`  // timage.c:21
#[export_name = "_ZN11trans_image10make_imageEv"]
pub unsafe extern "C" fn trans_image_make_image(this: *mut trans_image) -> *mut image {
    let t = &mut *this;
    let w = t.w as i32;
    let im = abuse_new_image(t.w, t.h);
    let mut d = scan_line(im, 0);
    let mut dp = t.data;
    let mut y = 0i32;
    while y < t.h as i32 {
        let mut x = 0i32;
        let mut dline = d;
        memset(dline, 0, w as u32);
        while x < w {
            let skip = *dp as i32;
            dp = dp.add(1);
            dline = dline.offset(skip as isize);
            x = x.wrapping_add(skip);
            if x < w {
                let run = *dp as i32;
                dp = dp.add(1);
                memcpy(dline, dp, run as u32);
                x = x.wrapping_add(run);
                dline = dline.offset(run as isize);
                dp = dp.offset(run as isize);
            }
        }
        d = d.offset((*im).w as isize); // next_line
        y += 1;
    }
    im
}

// trans_image::trans_image(image*, char*)  // timage.c:46
unsafe fn trans_image_ctor(this: *mut trans_image, im: *mut image, _name: *mut i8) {
    let t = &mut *this;
    let mut size = 0i32;
    t.w = (*im).w;
    t.h = (*im).h;
    let w = t.w as i32;
    let mut y = 0i32;
    while y < (*im).h as i32 {
        let mut sl = scan_line(im, y);
        let mut x = 0i32;
        while x < w {
            size = size.wrapping_add(1);
            while x < w && *sl == 0 {
                sl = sl.add(1);
                x += 1;
            }
            if x < w {
                size = size.wrapping_add(1);
                while x < w && *sl != 0 {
                    size = size.wrapping_add(1);
                    x += 1;
                    sl = sl.add(1);
                }
            }
        }
        y += 1;
    }
    t.data = jmalloc(size, b"\0".as_ptr()) as *mut u8;
    let ww = (*im).w as i32;
    let hh = (*im).h as i32;
    let mut datap = t.data;
    if datap.is_null() {
        printf(b"size = %d %d (%d)\n\0".as_ptr(), (*im).w as i32, (*im).h as i32, size);
    }
    y = 0;
    while y < hh {
        let mut sl = scan_line(im, y);
        let mut x = 0i32;
        while x < ww {
            *datap = 0;
            while x < (*im).w as i32 && *sl == 0 {
                sl = sl.add(1);
                x += 1;
                *datap = (*datap).wrapping_add(1);
            }
            datap = datap.add(1);
            if x < ww {
                let marker = datap;
                *marker = 0;
                datap = datap.add(1);
                while x < (*im).w as i32 && *sl != 0 {
                    *marker = (*marker).wrapping_add(1);
                    *datap = *sl;
                    datap = datap.add(1);
                    x += 1;
                    sl = sl.add(1);
                }
            }
        }
        y += 1;
    }
}
#[export_name = "_ZN11trans_imageC1EP5imagePc"]
pub unsafe extern "C" fn trans_image_c1(this: *mut trans_image, im: *mut image, name: *mut i8) {
    trans_image_ctor(this, im, name)
}
#[export_name = "_ZN11trans_imageC2EP5imagePc"]
pub unsafe extern "C" fn trans_image_c2(this: *mut trans_image, im: *mut image, name: *mut i8) {
    trans_image_ctor(this, im, name)
}

/// `void trans_image::put_scan_line(image*, int x, int y, int line)`  // timage.c:116
#[export_name = "_ZN11trans_image13put_scan_lineEP5imageiii"]
pub unsafe extern "C" fn trans_image_put_scan_line(this: *mut trans_image, screen: *mut image, x: i32, mut y: i32, mut line: i32) {
    let t = &mut *this;
    let w = t.w as i32;
    let (mut x1, mut y1, mut x2, mut y2) = (0i16, 0i16, 0i16, 0i16);
    image_get_clip(screen, &mut x1, &mut y1, &mut x2, &mut y2);
    let (x1, y1, x2, y2) = (x1 as i32, y1 as i32, x2 as i32, y2 as i32);
    if y.wrapping_add(line) < y1 || y.wrapping_add(line) > y2 || x > x2 || x.wrapping_add(w).wrapping_sub(1) < x1 {
        return;
    }
    let mut datap = t.data;
    let mut ix: i32;
    while line != 0 {
        ix = 0;
        while ix < w {
            ix = ix.wrapping_add(*datap as i32);
            datap = datap.add(1);
            if ix < w {
                let run_length = *datap as i32;
                ix = ix.wrapping_add(run_length);
                datap = datap.offset(run_length as isize + 1);
            }
        }
        line = line.wrapping_sub(1);
        y = y.wrapping_add(1);
    }
    let mut screen_line = scan_line(screen, y).offset(x as isize);
    ix = 0;
    while ix < w {
        let skip = *datap as i32;
        datap = datap.add(1);
        screen_line = screen_line.offset(skip as isize);
        ix = ix.wrapping_add(skip);
        if ix < w {
            let mut run_length = *datap as i32;
            datap = datap.add(1);
            if x.wrapping_add(ix).wrapping_add(run_length).wrapping_sub(1) < x1 {
                datap = datap.offset(run_length as isize);
                ix = ix.wrapping_add(run_length);
                screen_line = screen_line.offset(run_length as isize);
            } else {
                if x.wrapping_add(ix) < x1 {
                    let clip = x1.wrapping_sub(x.wrapping_add(ix));
                    datap = datap.offset(clip as isize);
                    run_length = run_length.wrapping_sub(clip);
                    screen_line = screen_line.offset(clip as isize);
                    ix = ix.wrapping_add(clip);
                }
                if x.wrapping_add(ix) > x2 {
                    return;
                } else if x.wrapping_add(ix).wrapping_add(run_length).wrapping_sub(1) > x2 {
                    memcpy(screen_line, datap, (x.wrapping_add(ix).wrapping_add(run_length).wrapping_sub(1)).wrapping_sub(x2) as u32);
                    return;
                } else {
                    memcpy(screen_line, datap, run_length as u32);
                    screen_line = screen_line.offset(run_length as isize);
                    datap = datap.offset(run_length as isize);
                    ix = ix.wrapping_add(run_length);
                }
            }
        }
    }
}

/// `unsigned char *trans_image::clip_y(...)` (inline)  // timage.c:178
unsafe fn clip_y(this: *mut trans_image, screen: *mut image, x1: i32, y1: i32, x2: i32, x: i32, y: &mut i32, ysteps: &mut i32, y2: i32) -> *mut u8 {
    let t = &mut *this;
    let w = t.w as i32;
    let h = t.h as i32;
    if y.wrapping_add(h) <= y1 || *y > y2 || x > x2 || x.wrapping_add(w) <= x1 {
        return core::ptr::null_mut();
    }
    let mut datap = t.data;
    *ysteps = h;
    if *y < y1 {
        let mut skips = y1.wrapping_sub(*y);
        *ysteps = ysteps.wrapping_sub(skips);
        *y = y1;
        while skips != 0 {
            skips = skips.wrapping_sub(1);
            let mut ix = 0i32;
            while ix < w {
                ix = ix.wrapping_add(*datap as i32);
                datap = datap.add(1);
                if ix < w {
                    ix = ix.wrapping_add(*datap as i32);
                    datap = datap.offset(*datap as isize + 1);
                }
            }
        }
    }
    if y.wrapping_add(*ysteps) > y2 {
        *ysteps = ysteps.wrapping_sub(y.wrapping_add(*ysteps).wrapping_sub(y2).wrapping_sub(1));
    }
    let a = if x > x1 { x } else { x1 };
    let b = if x.wrapping_add(w).wrapping_sub(1) < x2 { x.wrapping_add(w).wrapping_sub(1) } else { x2 };
    add_dirty(screen, a, *y, b, y.wrapping_add(h).wrapping_sub(1));
    datap
}

/// `void trans_image::put_image_filled(image*, int, int, uchar)`  // timage.c:220
#[export_name = "_ZN11trans_image16put_image_filledEP5imageiih"]
pub unsafe extern "C" fn trans_image_put_image_filled(this: *mut trans_image, screen: *mut image, x: i32, mut y: i32, fill_color: u8) {
    let w = (*this).w as i32;
    let (mut x1, mut y1, mut x2, mut y2) = (0i16, 0i16, 0i16, 0i16);
    let mut ysteps = 0i32;
    image_get_clip(screen, &mut x1, &mut y1, &mut x2, &mut y2);
    let mut datap = clip_y(this, screen, x1 as i32, y1 as i32, x2 as i32, x, &mut y, &mut ysteps, y2 as i32);
    if datap.is_null() {
        return;
    }
    let mut screen_line = scan_line(screen, y).offset(x as isize);
    let sw = ((*screen).w as i32).wrapping_sub(w);
    x1 = (x1 as i32).wrapping_sub(x) as i16;
    x2 = (x2 as i32).wrapping_sub(x) as i16;
    while ysteps > 0 {
        let mut ix = 0i32;
        while ix < w {
            let blank = *datap as i32;
            memset(screen_line, fill_color as i32, blank as u32);
            ix = ix.wrapping_add(blank);
            screen_line = screen_line.offset(blank as isize);
            datap = datap.add(1);
            if ix < w {
                let mut slam_length = *datap as i32;
                datap = datap.add(1);
                if ix.wrapping_add(slam_length) < x1 as i32 || ix > x2 as i32 {
                    datap = datap.offset(slam_length as isize);
                    ix = ix.wrapping_add(slam_length);
                    screen_line = screen_line.offset(slam_length as isize);
                } else {
                    if ix < x1 as i32 {
                        let chop_length = (x1 as i32).wrapping_sub(ix);
                        if chop_length >= slam_length {
                            ix = ix.wrapping_add(slam_length);
                            screen_line = screen_line.offset(slam_length as isize);
                            datap = datap.offset(slam_length as isize);
                            slam_length = 0;
                        } else {
                            slam_length = slam_length.wrapping_sub(chop_length);
                            ix = ix.wrapping_add(chop_length);
                            screen_line = screen_line.offset(chop_length as isize);
                            datap = datap.offset(chop_length as isize);
                        }
                    }
                    if slam_length != 0 {
                        if ix.wrapping_add(slam_length) > x2 as i32 {
                            memcpy(screen_line, datap, (x2 as i32).wrapping_sub(ix).wrapping_add(1) as u32);
                        } else {
                            memcpy(screen_line, datap, slam_length as u32);
                        }
                        datap = datap.offset(slam_length as isize);
                        ix = ix.wrapping_add(slam_length);
                        screen_line = screen_line.offset(slam_length as isize);
                    }
                }
            }
        }
        screen_line = screen_line.offset(sw as isize);
        ysteps -= 1;
    }
}

/// `void trans_image::put_image_offseted(image*, uchar*)`  // timage.c:303
#[export_name = "_ZN11trans_image18put_image_offsetedEP5imagePh"]
pub unsafe extern "C" fn trans_image_put_image_offseted(this: *mut trans_image, screen: *mut image, mut s_off: *mut u8) {
    let t = &mut *this;
    let w = t.w as i32;
    let mut ysteps = t.h as i32;
    let screen_skip = ((*screen).w as i32).wrapping_sub(w);
    let mut datap = t.data;
    while ysteps != 0 {
        let mut ix = 0i32;
        while ix < w {
            let mut skip = *datap;
            datap = datap.add(1);
            ix = ix.wrapping_add(skip as i32);
            s_off = s_off.offset(skip as isize);
            if (s_off as usize) < scan_line(screen, 0) as usize {
                printf(b"bad write\0".as_ptr());
            }
            if ix < w {
                skip = *datap;
                datap = datap.add(1);
                memcpy(s_off, datap, skip as u32);
                datap = datap.offset(skip as isize);
                s_off = s_off.offset(skip as isize);
                ix = ix.wrapping_add(skip as i32);
                if (s_off as usize) >= scan_line(screen, ((*screen).h as i32).wrapping_add(1)) as usize {
                    printf(b"bad write\0".as_ptr());
                }
            }
        }
        s_off = s_off.offset(screen_skip as isize);
        ysteps -= 1;
    }
}

// Shared body of put_image / put_remaped / put_double_remaped / put_predator.
// mode 0 = put_image (memcpy), 1 = remap, 2 = double remap, 3 = predator (copy from 2 lines below)
#[inline(always)]
unsafe fn put_rel(this: *mut trans_image, screen: *mut image, x: i32, mut y: i32, mode: i32, remap: *mut u8, remap2: *mut u8) {
    let w = (*this).w as i32;
    let (mut x1, mut y1, mut x2, mut y2) = (0i16, 0i16, 0i16, 0i16);
    let mut ysteps = 0i32;
    image_get_clip(screen, &mut x1, &mut y1, &mut x2, &mut y2);
    let mut datap = clip_y(this, screen, x1 as i32, y1 as i32, x2 as i32, x, &mut y, &mut ysteps, y2 as i32);
    if datap.is_null() {
        return;
    }
    if mode == 3 {
        if y.wrapping_add(ysteps) == y2 as i32 {
            ysteps = ysteps.wrapping_sub(2);
        } else if y.wrapping_add(ysteps) == (y2 as i32).wrapping_sub(1) {
            ysteps = ysteps.wrapping_sub(1);
        }
    }
    let mut screen_line = scan_line(screen, y).offset(x as isize);
    let sw = (*screen).w as i32;
    x1 = (x1 as i32).wrapping_sub(x) as i16;
    x2 = (x2 as i32).wrapping_sub(x) as i16;
    while ysteps > 0 {
        let mut ix = 0i32;
        while ix < w {
            ix = ix.wrapping_add(*datap as i32);
            datap = datap.add(1);
            if ix < w {
                let mut slam_length = *datap as i32;
                datap = datap.add(1);
                if ix.wrapping_add(slam_length) < x1 as i32 || ix > x2 as i32 {
                    datap = datap.offset(slam_length as isize);
                    ix = ix.wrapping_add(slam_length);
                } else {
                    if ix < x1 as i32 {
                        let chop_length = (x1 as i32).wrapping_sub(ix);
                        if chop_length >= slam_length {
                            ix = ix.wrapping_add(slam_length);
                            datap = datap.offset(slam_length as isize);
                            slam_length = 0;
                        } else {
                            slam_length = slam_length.wrapping_sub(chop_length);
                            ix = ix.wrapping_add(chop_length);
                            datap = datap.offset(chop_length as isize);
                        }
                    }
                    if slam_length != 0 {
                        let mut counter: i32;
                        if ix.wrapping_add(slam_length) > x2 as i32 {
                            counter = (x2 as i32).wrapping_sub(ix).wrapping_add(1);
                        } else {
                            counter = slam_length;
                        }
                        if mode == 0 {
                            memcpy(screen_line.offset(ix as isize), datap, counter as u32);
                        } else if mode == 3 {
                            let d = screen_line.offset(ix as isize);
                            memcpy(d, d.offset(sw.wrapping_add(sw) as isize), counter as u32);
                        } else {
                            let mut sl = screen_line.offset(ix as isize);
                            let mut sl2 = datap;
                            while counter != 0 {
                                counter -= 1;
                                if mode == 1 {
                                    *sl = *remap.offset(*sl2 as isize);
                                } else {
                                    *sl = *remap2.offset(*remap.offset(*sl2 as isize) as isize);
                                }
                                sl = sl.add(1);
                                sl2 = sl2.add(1);
                            }
                        }
                        datap = datap.offset(slam_length as isize);
                        ix = ix.wrapping_add(slam_length);
                    }
                }
            }
        }
        screen_line = screen_line.offset(sw as isize);
        ysteps -= 1;
    }
}

/// `void trans_image::put_image(image*, int, int)`  // timage.c:343
#[export_name = "_ZN11trans_image9put_imageEP5imageii"]
pub unsafe extern "C" fn trans_image_put_image(this: *mut trans_image, screen: *mut image, x: i32, y: i32) {
    put_rel(this, screen, x, y, 0, core::ptr::null_mut(), core::ptr::null_mut())
}

/// `void trans_image::put_remaped(image*, int, int, uchar*)`  // timage.c:410
#[export_name = "_ZN11trans_image11put_remapedEP5imageiiPh"]
pub unsafe extern "C" fn trans_image_put_remaped(this: *mut trans_image, screen: *mut image, x: i32, y: i32, remap: *mut u8) {
    put_rel(this, screen, x, y, 1, remap, core::ptr::null_mut())
}

/// `void trans_image::put_double_remaped(...)`  // timage.c:487
#[export_name = "_ZN11trans_image18put_double_remapedEP5imageiiPhS2_"]
pub unsafe extern "C" fn trans_image_put_double_remaped(this: *mut trans_image, screen: *mut image, x: i32, y: i32, remap: *mut u8, remap2: *mut u8) {
    put_rel(this, screen, x, y, 2, remap, remap2)
}

/// `void trans_image::put_predator(image*, int, int)`  // timage.c:903
#[export_name = "_ZN11trans_image12put_predatorEP5imageii"]
pub unsafe extern "C" fn trans_image_put_predator(this: *mut trans_image, screen: *mut image, x: i32, y: i32) {
    put_rel(this, screen, x, y, 3, core::ptr::null_mut(), core::ptr::null_mut())
}

// Shared body of put_fade / put_fade_tint / put_color / put_blend16 (absolute x+ix clipping).
// mode 0 = fade, 1 = fade_tint, 2 = color, 3 = blend16
#[inline(always)]
unsafe fn put_abs(this: *mut trans_image, screen: *mut image, blend: *mut image, x: i32, mut y: i32, mode: i32,
    frame_on: i32, total_frames: i32, tint: *mut u8, f: *mut color_filter, pal: *mut palette,
    color: i32, blendx: i32, blendy: i32, mut blend_amount: i32) {
    let w = (*this).w as i32;
    let (mut x1, mut y1, mut x2, mut y2) = (0i16, 0i16, 0i16, 0i16);
    let mut ysteps = 0i32;
    let paddr: *mut u8 = if mode == 2 { core::ptr::null_mut() } else { (*pal).pal as *mut u8 };
    image_get_clip(screen, &mut x1, &mut y1, &mut x2, &mut y2);
    let (x1, y1, x2, y2) = (x1 as i32, y1 as i32, x2 as i32, y2 as i32);
    let mut datap = clip_y(this, screen, x1, y1, x2, x, &mut y, &mut ysteps, y2);
    if datap.is_null() {
        return;
    }
    let mut fixmul = 0i32;
    if mode == 0 || mode == 1 {
        fixmul = frame_on.wrapping_shl(16).wrapping_div(total_frames);
    }
    if mode == 3 {
        blend_amount = 16i32.wrapping_sub(blend_amount);
    }
    while ysteps > 0 {
        let screen_line = scan_line(screen, y);
        let blend_line = if mode == 3 { scan_line(blend, y.wrapping_sub(blendy)) } else { core::ptr::null_mut() };
        let mut ix = 0i32;
        while ix < w {
            ix = ix.wrapping_add(*datap as i32);
            datap = datap.add(1);
            if ix < w {
                let mut slam_length = *datap as i32;
                datap = datap.add(1);
                if x.wrapping_add(ix).wrapping_add(slam_length) < x1 || x.wrapping_add(ix) > x2 {
                    datap = datap.offset(slam_length as isize);
                    ix = ix.wrapping_add(slam_length);
                } else {
                    if x.wrapping_add(ix) < x1 {
                        let chop_length = x1.wrapping_sub(x).wrapping_sub(ix);
                        if chop_length >= slam_length {
                            ix = ix.wrapping_add(slam_length);
                            datap = datap.offset(slam_length as isize);
                            slam_length = 0;
                        } else {
                            slam_length = slam_length.wrapping_sub(chop_length);
                            ix = ix.wrapping_add(chop_length);
                            datap = datap.offset(chop_length as isize);
                        }
                    }
                    if slam_length != 0 {
                        if mode == 2 {
                            if x.wrapping_add(ix).wrapping_add(slam_length) > x2 {
                                memset(screen_line.offset(x.wrapping_add(ix) as isize), color,
                                    x2.wrapping_sub(x).wrapping_sub(ix).wrapping_add(1) as u32);
                            } else {
                                memset(screen_line.offset(x.wrapping_add(ix) as isize), color, slam_length as u32);
                            }
                            datap = datap.offset(slam_length as isize);
                            ix = ix.wrapping_add(slam_length);
                        } else {
                            let mut chop_length: i32;
                            if x.wrapping_add(ix).wrapping_add(slam_length) > x2 {
                                chop_length = x2.wrapping_sub(x).wrapping_sub(ix);
                            } else {
                                chop_length = slam_length;
                            }
                            let mut screen_run = screen_line.offset(x.wrapping_add(ix) as isize);
                            let mut blend_run = if mode == 3 {
                                blend_line.offset(x.wrapping_add(ix).wrapping_sub(blendx) as isize)
                            } else {
                                core::ptr::null_mut()
                            };
                            slam_length = slam_length.wrapping_sub(chop_length);
                            ix = ix.wrapping_add(chop_length);
                            while chop_length != 0 {
                                chop_length = chop_length.wrapping_sub(1);
                                let mut caddr1: *mut u8;
                                let mut caddr2: *mut u8;
                                if mode == 3 {
                                    caddr1 = paddr.offset((*blend_run as i32).wrapping_mul(3) as isize);
                                    caddr2 = paddr.offset((*datap as i32).wrapping_mul(3) as isize);
                                } else {
                                    caddr1 = paddr.offset((*screen_run as i32).wrapping_mul(3) as isize);
                                    let idx = if mode == 1 { *tint.offset(*datap as isize) } else { *datap };
                                    caddr2 = paddr.offset((idx as i32).wrapping_mul(3) as isize);
                                }
                                let mut rgb = [0u8; 3];
                                let mut k = 0;
                                while k < 3 {
                                    let a = *caddr1 as i32;
                                    let b = *caddr2 as i32;
                                    rgb[k] = if mode == 3 {
                                        (a.wrapping_sub(b).wrapping_mul(blend_amount) / 16).wrapping_add(b) as u8
                                    } else {
                                        (a.wrapping_sub(b).wrapping_mul(fixmul) >> 16).wrapping_add(b) as u8
                                    };
                                    caddr1 = caddr1.add(1);
                                    caddr2 = caddr2.add(1);
                                    k += 1;
                                }
                                *screen_run = lookup_color(f, (rgb[0] >> 3) as i32, (rgb[1] >> 3) as i32, (rgb[2] >> 3) as i32);
                                screen_run = screen_run.add(1);
                                if mode == 3 {
                                    blend_run = blend_run.add(1);
                                }
                                datap = datap.add(1);
                            }
                            datap = datap.offset(slam_length as isize);
                            ix = ix.wrapping_add(slam_length);
                        }
                    }
                }
            }
        }
        ysteps -= 1;
        y = y.wrapping_add(1);
    }
}

/// `void trans_image::put_fade(...)`  // timage.c:566
#[export_name = "_ZN11trans_image8put_fadeEP5imageiiiiP12color_filterP7palette"]
pub unsafe extern "C" fn trans_image_put_fade(this: *mut trans_image, screen: *mut image, x: i32, y: i32,
    frame_on: i32, total_frames: i32, f: *mut color_filter, pal: *mut palette) {
    put_abs(this, screen, core::ptr::null_mut(), x, y, 0, frame_on, total_frames, core::ptr::null_mut(), f, pal, 0, 0, 0, 0)
}

/// `void trans_image::put_fade_tint(...)`  // timage.c:670
#[export_name = "_ZN11trans_image13put_fade_tintEP5imageiiiiPhP12color_filterP7palette"]
pub unsafe extern "C" fn trans_image_put_fade_tint(this: *mut trans_image, screen: *mut image, x: i32, y: i32,
    frame_on: i32, total_frames: i32, tint: *mut u8, f: *mut color_filter, pal: *mut palette) {
    put_abs(this, screen, core::ptr::null_mut(), x, y, 1, frame_on, total_frames, tint, f, pal, 0, 0, 0, 0)
}

/// `void trans_image::put_color(image*, int, int, int)`  // timage.c:779
#[export_name = "_ZN11trans_image9put_colorEP5imageiii"]
pub unsafe extern "C" fn trans_image_put_color(this: *mut trans_image, screen: *mut image, x: i32, y: i32, color: i32) {
    put_abs(this, screen, core::ptr::null_mut(), x, y, 2, 0, 0, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), color, 0, 0, 0)
}

/// `void trans_image::put_blend16(...)`  // timage.c:841
#[export_name = "_ZN11trans_image11put_blend16EP5imageS1_iiiiiP12color_filterP7palette"]
pub unsafe extern "C" fn trans_image_put_blend16(this: *mut trans_image, screen: *mut image, blend: *mut image, x: i32, y: i32,
    blendx: i32, blendy: i32, blend_amount: i32, f: *mut color_filter, pal: *mut palette) {
    put_abs(this, screen, blend, x, y, 3, 0, 0, core::ptr::null_mut(), f, pal, 0, blendx, blendy, blend_amount)
}

/// `int trans_image::size()`  // timage.c:991
#[export_name = "_ZN11trans_image4sizeEv"]
pub unsafe extern "C" fn trans_image_size(this: *mut trans_image) -> i32 {
    let t = &mut *this;
    let w = t.w as i32;
    let mut d = t.data;
    let mut tt = 0i32;
    let mut y = 0i32;
    while y < t.h as i32 {
        let mut x = 0i32;
        while x < w {
            x = x.wrapping_add(*d as i32);
            d = d.add(1);
            tt = tt.wrapping_add(1);
            if x < w {
                let s = *d as i32;
                d = d.add(1);
                tt = tt.wrapping_add(s).wrapping_add(1);
                d = d.offset(s as isize);
                x = x.wrapping_add(s);
            }
        }
        y += 1;
    }
    tt.wrapping_add(4).wrapping_add(4)
}
