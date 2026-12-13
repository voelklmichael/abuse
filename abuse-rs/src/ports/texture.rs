//! imlib/texture.c -- literal port of `vect` (texture.c:9-47), `texture_map` (texture.c:61-164)
//! and `clear_texture_map` (texture.c:166-end). No floating point (the object has no x87 code).
//! `image::get_clip` is an out-of-line C++ method and is called directly; `image::scan_line`,
//! `width` and `height` are inline in image.hpp and are reproduced below.
//! `vect::step()` is inline in texture.c (no symbol in texture.o) and is reproduced as `vect_step`.
//! C++ bug preserved: the `r`/`l` indices can run past the end of the 2-entry (texture_map) and
//! 3-entry (clear_texture_map) arrays on some geometries; the Rust reads the same stack slots through
//! raw pointers, so the port is only as good as the C++ there (the selftest avoids those inputs).
use crate::types::image::image;

extern "C" {
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    static current_background: u8;
}

// texture.c:6  #define SHB 7
const SHB: u32 = 7;

// texture.c:9-15  class vect (file-local in C++): 8 longs then a short
#[repr(C)]
pub struct vect {
    pub screenx: i32,
    pub screeny: i32,
    pub screendx: i32,
    pub screendy: i32,
    pub imagex: i32,
    pub imagey: i32,
    pub imagedx: i32,
    pub imagedy: i32,
    pub steps: i16,
}

// image.hpp: `unsigned char *scan_line(short y) { return data+y*w; }`
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i16) -> *mut u8 {
    (*im).data.wrapping_offset((y as i32).wrapping_mul((*im).w as i32) as isize)
}

// image.hpp: `short width() { return (short)w; }`, `short height() { return (short)h; }`
#[inline(always)]
unsafe fn width(im: *mut image) -> i16 {
    (*im).w
}
#[inline(always)]
unsafe fn height(im: *mut image) -> i16 {
    (*im).h
}

// texture.c:20-47  void vect::init(...)   (exported C++ symbol; the only non-inline vect method)
#[export_name = "_ZN4vect4initEssssssss"]
pub unsafe extern "C" fn vect_init(
    this: *mut vect,
    imagex1: i16,
    imagey1: i16,
    imagex2: i16,
    imagey2: i16,
    screenx1: i16,
    screeny1: i16,
    screenx2: i16,
    screeny2: i16,
) {
    let v = &mut *this;
    v.steps = (screeny1 as i32).wrapping_sub(screeny2 as i32).wrapping_abs().wrapping_add(1) as i16;
    v.screenx = (screenx1 as i32).wrapping_shl(SHB);
    v.screeny = (screeny1 as i32).wrapping_shl(SHB);
    // (long)(steps<<SHB): steps is promoted to int, the shift is int, then the cast to long
    let den: i32 = (v.steps as i32).wrapping_shl(SHB);
    if screenx2 >= screenx1 {
        v.screendx = (screenx2 as i32).wrapping_sub(screenx1 as i32).wrapping_add(1).wrapping_shl(SHB * 2) / den;
    } else {
        v.screendx = (screenx2 as i32).wrapping_sub(screenx1 as i32).wrapping_sub(1).wrapping_shl(SHB * 2) / den;
    }
    if screeny2 >= screeny1 {
        v.screendy = (screeny2 as i32).wrapping_sub(screeny1 as i32).wrapping_add(1).wrapping_shl(SHB * 2) / den;
    } else {
        v.screendy = (screeny2 as i32).wrapping_sub(screeny1 as i32).wrapping_sub(1).wrapping_shl(SHB * 2) / den;
    }
    v.imagex = (imagex1 as i32).wrapping_shl(SHB);
    v.imagey = (imagey1 as i32).wrapping_shl(SHB);
    // both branches of the C++ are identical here
    v.imagedx = (imagex2 as i32).wrapping_sub(imagex1 as i32).wrapping_shl(SHB * 2) / den;
    v.imagedy = (imagey2 as i32).wrapping_sub(imagey1 as i32).wrapping_shl(SHB * 2) / den;
}

// texture.c:11-18  inline short vect::step()
#[inline(always)]
unsafe fn vect_step(this: *mut vect) -> i16 {
    let v = &mut *this;
    loop {
        let oy: i32 = v.screeny >> SHB;
        v.screenx = v.screenx.wrapping_add(v.screendx);
        v.screeny = v.screeny.wrapping_add(v.screendy);
        v.imagex = v.imagex.wrapping_add(v.imagedx);
        v.imagey = v.imagey.wrapping_add(v.imagedy);
        v.steps = v.steps.wrapping_sub(1);
        if !(v.steps != 0 && (v.screeny >> SHB) == oy) {
            break;
        }
    }
    (v.steps >= 0) as i16
}

// texture.c:61-164  void texture_map(image *screen, image *tx, short *points)
#[export_name = "_Z11texture_mapP5imageS0_Ps"]
pub unsafe extern "C" fn texture_map(screen: *mut image, tx: *mut image, points: *mut i16) {
    let mut right: [vect; 2] = core::mem::zeroed();
    let mut left: [vect; 2] = core::mem::zeroed();
    let rp: *mut vect = right.as_mut_ptr();
    let lp: *mut vect = left.as_mut_ptr();
    let p = |i: i32| -> i32 { *points.offset(i as isize) as i32 };
    let mut l: i16 = 0;
    let mut r: i16 = 0;
    let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let mut x1: i16 = 0;
    let mut x2: i16 = 0;
    for i in 1i16..4 {
        if p(i as i32 * 2) < p(x1 as i32 * 2) {
            x1 = i;
        } else if p(i as i32 * 2) > p(x2 as i32 * 2) {
            x2 = i;
        }
    }
    let mut min: i16 = 0;
    let mut max: i16 = 0;
    for i in 1i16..4 {
        if p(i as i32 * 2 + 1) < p(min as i32 * 2 + 1) {
            min = i;
        } else if p(i as i32 * 2 + 1) > p(max as i32 * 2 + 1) {
            max = i;
        }
    }
    let _ = (x1, x2, max); // unused in C++ as well; their reads have no side effects

    let w1 = (width(tx) as i32 - 1) as i16;
    let h1 = (height(tx) as i32 - 1) as i16;
    let pt = |i: usize| -> i16 { *points.add(i) };
    let init = |v: *mut vect, a: i16, b: i16, c: i16, d: i16, e: i16, f: i16, g: i16, h: i16| {
        vect_init(v, a, b, c, d, e, f, g, h)
    };
    if min == 0 {
        init(rp.add(0), 0, 0, w1, 0, pt(0), pt(1), pt(2), pt(3));
        init(rp.add(1), w1, 0, w1, h1, pt(2), pt(3), pt(4), pt(5));
        init(lp.add(0), 0, 0, 0, h1, pt(0), pt(1), pt(6), pt(7));
        init(lp.add(1), 0, h1, w1, h1, pt(6), pt(7), pt(4), pt(5));
    } else if min == 1 {
        init(rp.add(0), w1, 0, w1, h1, pt(2), pt(3), pt(4), pt(5));
        init(rp.add(1), w1, h1, 0, h1, pt(4), pt(5), pt(6), pt(7));
        init(lp.add(0), w1, 0, 0, 0, pt(2), pt(3), pt(0), pt(1));
        init(lp.add(1), 0, 0, 0, h1, pt(0), pt(1), pt(6), pt(7));
    } else if min == 2 {
        init(rp.add(0), w1, h1, 0, h1, pt(4), pt(5), pt(6), pt(7));
        init(rp.add(1), 0, h1, 0, 0, pt(6), pt(7), pt(0), pt(1));
        init(lp.add(0), w1, h1, w1, 0, pt(4), pt(5), pt(2), pt(3));
        init(lp.add(1), w1, 0, 0, 0, pt(2), pt(3), pt(0), pt(1));
    } else {
        init(rp.add(0), 0, h1, 0, 0, pt(6), pt(7), pt(0), pt(1));
        init(rp.add(1), 0, 0, w1, 0, pt(0), pt(1), pt(2), pt(3));
        init(lp.add(0), 0, h1, w1, h1, pt(6), pt(7), pt(4), pt(5));
        init(lp.add(1), w1, h1, w1, 0, pt(4), pt(5), pt(2), pt(3));
    }

    loop {
        let mut screeny: i16 = ((*rp.add(r as usize)).screeny >> SHB) as i16;
        if screeny >= cy1 && screeny <= cy2 {
            let sl = scan_line(screen, screeny);
            let mut ix: i32 = (*lp.add(l as usize)).imagex;
            let mut iy: i32 = (*lp.add(l as usize)).imagey;
            let mut steps: i32;
            let sa: i16;
            if (*lp.add(l as usize)).screenx < (*rp.add(r as usize)).screenx {
                steps = (*rp.add(r as usize)).screenx.wrapping_sub((*lp.add(l as usize)).screenx);
            } else {
                steps = (*lp.add(l as usize)).screenx.wrapping_sub((*rp.add(r as usize)).screenx);
            }
            steps = steps.wrapping_add(1 << SHB);
            // both branches of the C++ are identical
            let idx: i32 = (*rp.add(r as usize)).imagex.wrapping_sub(ix).wrapping_shl(SHB) / steps;
            let idy: i32 = (*rp.add(r as usize)).imagey.wrapping_sub(iy).wrapping_shl(SHB) / steps;
            let mut scx: i32 = (*lp.add(l as usize)).screenx >> SHB;

            steps >>= SHB;
            if (*lp.add(l as usize)).screenx < (*rp.add(r as usize)).screenx {
                sa = 1;
            } else {
                sa = -1;
            }
            // while (steps--)
            loop {
                let go = steps != 0;
                steps = steps.wrapping_sub(1);
                if !go {
                    break;
                }
                if scx >= cx1 as i32 && scx <= cx2 as i32 {
                    *sl.offset(scx as isize) = *scan_line(tx, (iy >> SHB) as i16).offset((ix >> SHB) as isize);
                }
                ix = ix.wrapping_add(idx);
                iy = iy.wrapping_add(idy);
                scx = scx.wrapping_add(sa as i32);
            }
        }

        // do { y=right[r].screeny>>SHB; if (!right[r].step()) r++; } while (r!=2 && y==right[r].screeny>>SHB);
        loop {
            let y: i16 = ((*rp.add(r as usize)).screeny >> SHB) as i16;
            if vect_step(rp.add(r as usize)) == 0 {
                r = r.wrapping_add(1);
            }
            if !(r != 2 && (y as i32) == ((*rp.add(r as usize)).screeny >> SHB)) {
                break;
            }
        }

        loop {
            let y: i16 = ((*lp.add(l as usize)).screeny >> SHB) as i16;
            if vect_step(lp.add(l as usize)) == 0 {
                l = l.wrapping_add(1);
            }
            if !(l != 2 && (y as i32) == ((*lp.add(l as usize)).screeny >> SHB)) {
                break;
            }
        }

        if !(r != 2 && l != 2) {
            break;
        }
    }
}

// texture.c:166-end  void clear_texture_map(image *screen, image *tx, short *points)
// slower, but allows transparency textures
#[export_name = "_Z17clear_texture_mapP5imageS0_Ps"]
pub unsafe extern "C" fn clear_texture_map(screen: *mut image, tx: *mut image, points: *mut i16) {
    let mut right: [vect; 3] = core::mem::zeroed();
    let mut left: [vect; 3] = core::mem::zeroed();
    let rp: *mut vect = right.as_mut_ptr();
    let lp: *mut vect = left.as_mut_ptr();
    let p = |i: i32| -> i32 { *points.offset(i as isize) as i32 };
    let mut l: i16 = 0;
    let mut r: i16 = 0;
    let (mut cx1, mut cy1, mut cx2, mut cy2) = (0i16, 0i16, 0i16, 0i16);
    image_get_clip(screen, &mut cx1, &mut cy1, &mut cx2, &mut cy2);
    let mut x1: i16 = 0;
    let mut x2: i16 = 0;
    for i in 1i16..4 {
        if p(i as i32 * 2) < p(x1 as i32 * 2) {
            x1 = i;
        } else if p(i as i32 * 2) > p(x2 as i32 * 2) {
            x2 = i;
        }
    }
    let mut min: i16 = 0;
    let mut max: i16 = 0;
    for i in 1i16..4 {
        if p(i as i32 * 2 + 1) < p(min as i32 * 2 + 1) {
            min = i;
        } else if p(i as i32 * 2 + 1) > p(max as i32 * 2 + 1) {
            max = i;
        }
    }
    let _ = (x1, x2, max);

    let w1 = (width(tx) as i32 - 1) as i16;
    let h1 = (height(tx) as i32 - 1) as i16;
    let wh = height(tx); // C++ passes tx->height() (no -1) in one call of the min==3 case
    let pt = |i: usize| -> i16 { *points.add(i) };
    let init = |v: *mut vect, a: i16, b: i16, c: i16, d: i16, e: i16, f: i16, g: i16, h: i16| {
        vect_init(v, a, b, c, d, e, f, g, h)
    };
    if min == 0 {
        init(rp.add(0), 0, 0, w1, 0, pt(0), pt(1), pt(2), pt(3));
        init(rp.add(1), w1, 0, w1, h1, pt(2), pt(3), pt(4), pt(5));
        init(rp.add(2), w1, h1, 0, h1, pt(4), pt(5), pt(6), pt(7));

        init(lp.add(0), 0, 0, 0, h1, pt(0), pt(1), pt(6), pt(7));
        init(lp.add(1), 0, h1, w1, h1, pt(6), pt(7), pt(4), pt(5));
        init(lp.add(2), w1, h1, w1, 0, pt(4), pt(5), pt(2), pt(3));
    } else if min == 1 {
        init(rp.add(0), w1, 0, w1, h1, pt(2), pt(3), pt(4), pt(5));
        init(rp.add(1), w1, h1, 0, h1, pt(4), pt(5), pt(6), pt(7));
        init(rp.add(2), 0, h1, 0, 0, pt(6), pt(7), pt(0), pt(1));

        init(lp.add(0), w1, 0, 0, 0, pt(2), pt(3), pt(0), pt(1));
        init(lp.add(1), 0, 0, 0, h1, pt(0), pt(1), pt(6), pt(7));
        init(lp.add(2), 0, h1, w1, h1, pt(6), pt(7), pt(4), pt(5));
    } else if min == 2 {
        init(rp.add(0), w1, h1, 0, h1, pt(4), pt(5), pt(6), pt(7));
        init(rp.add(1), 0, h1, 0, 0, pt(6), pt(7), pt(0), pt(1));
        init(rp.add(2), 0, 0, w1, 0, pt(0), pt(1), pt(2), pt(3));

        init(lp.add(0), w1, h1, w1, 0, pt(4), pt(5), pt(2), pt(3));
        init(lp.add(1), w1, 0, 0, 0, pt(2), pt(3), pt(0), pt(1));
        init(lp.add(2), 0, 0, 0, h1, pt(0), pt(1), pt(6), pt(7));
    } else {
        init(rp.add(0), 0, h1, 0, 0, pt(6), pt(7), pt(0), pt(1));
        init(rp.add(1), 0, 0, w1, 0, pt(0), pt(1), pt(2), pt(3));
        init(rp.add(2), w1, 0, w1, wh, pt(2), pt(3), pt(4), pt(5));

        init(lp.add(0), 0, h1, w1, h1, pt(6), pt(7), pt(4), pt(5));
        init(lp.add(1), w1, h1, w1, 0, pt(4), pt(5), pt(2), pt(3));
        init(lp.add(2), w1, 0, 0, 0, pt(2), pt(3), pt(0), pt(1));
    }

    loop {
        let mut screeny: i16 = ((*rp.add(r as usize)).screeny >> SHB) as i16;
        if screeny >= cy1 && screeny <= cy2 {
            let sl = scan_line(screen, screeny);
            let mut ix: i32 = (*lp.add(l as usize)).imagex;
            let mut iy: i32 = (*lp.add(l as usize)).imagey;
            let mut steps: i32;
            let sa: i16;
            if (*lp.add(l as usize)).screenx < (*rp.add(r as usize)).screenx {
                steps = (*rp.add(r as usize)).screenx.wrapping_sub((*lp.add(l as usize)).screenx);
            } else {
                steps = (*lp.add(l as usize)).screenx.wrapping_sub((*rp.add(r as usize)).screenx);
            }
            steps = steps.wrapping_add(1 << SHB);
            let idx: i32 = (*rp.add(r as usize)).imagex.wrapping_sub(ix).wrapping_shl(SHB) / steps;
            let idy: i32 = (*rp.add(r as usize)).imagey.wrapping_sub(iy).wrapping_shl(SHB) / steps;
            let mut scx: i32 = (*lp.add(l as usize)).screenx >> SHB;

            steps >>= SHB;
            if (*lp.add(l as usize)).screenx < (*rp.add(r as usize)).screenx {
                sa = 1;
            } else {
                sa = -1;
            }
            loop {
                let go = steps != 0;
                steps = steps.wrapping_sub(1);
                if !go {
                    break;
                }
                if scx >= cx1 as i32 && scx <= cx2 as i32 {
                    let c: u8 = *scan_line(tx, (iy >> SHB) as i16).offset((ix >> SHB) as isize);
                    if c != current_background {
                        *sl.offset(scx as isize) = c;
                    }
                }
                ix = ix.wrapping_add(idx);
                iy = iy.wrapping_add(idy);
                scx = scx.wrapping_add(sa as i32);
            }
        }

        loop {
            let y: i16 = ((*rp.add(r as usize)).screeny >> SHB) as i16;
            if vect_step(rp.add(r as usize)) == 0 {
                r = r.wrapping_add(1);
            }
            if !(r != 2 && (y as i32) == ((*rp.add(r as usize)).screeny >> SHB)) {
                break;
            }
        }

        loop {
            let y: i16 = ((*lp.add(l as usize)).screeny >> SHB) as i16;
            if vect_step(lp.add(l as usize)) == 0 {
                l = l.wrapping_add(1);
            }
            if !(l != 2 && (y as i32) == ((*lp.add(l as usize)).screeny >> SHB)) {
                break;
            }
        }

        if !((r != 2 || l == 0) && (l != 2 || r == 0)) {
            break;
        }
    }
}
