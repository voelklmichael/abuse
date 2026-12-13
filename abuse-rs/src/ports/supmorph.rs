//! imlib/supmorph.c -- literal port (super_morph, smorph_player).
use crate::types::filter::color_filter;
use crate::types::image::{image, image_descriptor, palette};
use crate::types::supmorph::{smorph_player, stepper, super_morph, trans_image};
use core::ffi::c_void;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_ZN16image_descriptor9add_dirtyEiiii"]
    fn image_descriptor_add_dirty(this: *mut image_descriptor, x1: i32, y1: i32, x2: i32, y2: i32);
    #[link_name = "_ZN5image8get_clipERsS0_S0_S0_"]
    fn image_get_clip(this: *mut image, x1: *mut i16, y1: *mut i16, x2: *mut i16, y2: *mut i16);
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;
    static mut rtable: [u16; 1024];
}

#[inline(always)]
unsafe fn scan_line(i: *mut image, y: i16) -> *mut u8 {
    (*i).data.wrapping_offset(((y as i32).wrapping_mul((*i).w as i32)) as isize)
}

#[inline(always)]
unsafe fn p_dist(x1: u8, y1: u8, x2: u8, y2: u8) -> i32 {
    let dx = (x1 as i32).wrapping_sub(x2 as i32);
    let dy = (y1 as i32).wrapping_sub(y2 as i32);
    dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))
}

// walk the RLE data of a trans_image, counting hints per colour
unsafe fn count_hints(hint: *mut trans_image, hints: &mut [u16; 256]) {
    let w1 = (*hint).w as i32;
    let h1 = (*hint).h as i32;
    let mut dp = (*hint).data;
    let mut y = 0;
    while y < h1 {
        let mut x = 0i32;
        while x < w1 {
            x = x.wrapping_add(*dp as i32);
            dp = dp.add(1);
            if x < w1 {
                let mut rl = *dp as i32;
                dp = dp.add(1);
                while rl != 0 {
                    rl -= 1;
                    let c = *dp as usize;
                    dp = dp.add(1);
                    hints[c] = hints[c].wrapping_add(1);
                    x = x.wrapping_add(1);
                }
            }
        }
        y += 1;
    }
}

// the two "scan the images again" passes; `off` is 0 for image 1, 2 for image 2
unsafe fn place_hints(hint: *mut trans_image, start: &mut [u16; 256], movers: *mut u8, off: i32) {
    let w1 = (*hint).w as i32;
    let h1 = (*hint).h as i32;
    let mut dp = (*hint).data;
    let mut y = 0;
    while y < h1 {
        let mut x = 0i32;
        while x < w1 {
            x = x.wrapping_add(*dp as i32);
            dp = dp.add(1);
            if x < w1 {
                let mut rl = *dp as i32;
                dp = dp.add(1);
                while rl != 0 {
                    rl -= 1;
                    let c = *dp as usize;
                    dp = dp.add(1);
                    let v = start[c];
                    start[c] = v.wrapping_add(1);
                    let mut maddr = (v as i32).wrapping_mul(4).wrapping_add(off);
                    *movers.wrapping_offset(maddr as isize) = x as u8;
                    maddr = maddr.wrapping_add(1);
                    *movers.wrapping_offset(maddr as isize) = y as u8;
                    x = x.wrapping_add(1);
                }
            }
        }
        y += 1;
    }
}

/// `super_morph::super_morph(trans_image*, trans_image*, int, void(*)(int))`  // supmorph.c:15
unsafe fn super_morph_ctor(this: *mut super_morph, hint1: *mut trans_image, hint2: *mut trans_image,
                           aneal_steps: i32, stat_fun: Option<unsafe extern "C" fn(i32)>) {
    let w1 = (*hint1).w as i32;
    let h1 = (*hint1).h as i32;
    let w2 = (*hint2).w as i32;
    let h2 = (*hint2).h as i32;
    if w1 > w2 { (*this).w = w1 } else { (*this).w = w2 }
    if h1 > h2 { (*this).h = h1 } else { (*this).h = h2 }

    let mut hints1 = [0u16; 256];
    let mut hints2 = [0u16; 256];
    count_hints(hint1, &mut hints1);
    count_hints(hint2, &mut hints2);

    let mut start1 = [0u16; 256];
    let mut start2 = [0u16; 256];
    let mut totals = [0u16; 256];
    let mut start: u16 = 0;
    let mut hint_color = [0u8; 256];
    let mut total_hints: u8 = 0;

    let mut y = 0usize;
    while y < 256 {
        if hints1[y] != 0 {
            if hints2[y] == 0 {
                (*this).t = 0;
                return;
            }
            start1[y] = start;
            start2[y] = start;
            if hints1[y] > hints2[y] { totals[y] = hints1[y] } else { totals[y] = hints2[y] }
            start = start.wrapping_add(totals[y]);
            hint_color[total_hints as usize] = y as u8;
            total_hints = total_hints.wrapping_add(1);
        }
        y += 1;
    }

    (*this).t = start as i32;
    (*this).movers = jmalloc(((*this).t).wrapping_mul(4), b"morph movers\0".as_ptr()) as *mut u8;
    let movers = (*this).movers;

    place_hints(hint1, &mut start1, movers, 0);
    place_hints(hint2, &mut start2, movers, 2);

    // duplicate the smaller hint set
    let mut x = 0i32;
    while x < total_hints as i32 {
        let yc = hint_color[x as usize] as usize;
        let mut dp = movers.wrapping_offset(((start1[yc] as i32).wrapping_mul(4)) as isize);
        let mut dups = (totals[yc] as i32).wrapping_sub(hints1[yc] as i32);
        while dups != 0 {
            *dp = *dp.wrapping_sub(4);
            dp = dp.wrapping_add(1);
            *dp = *dp.wrapping_sub(4);
            dp = dp.wrapping_add(1);
            dp = dp.wrapping_add(2);
            dups -= 1;
        }
        start1[yc] = (start1[yc] as i32)
            .wrapping_sub((2i32.wrapping_mul(totals[yc] as i32)).wrapping_sub(hints1[yc] as i32)) as u16;
        x += 1;
    }

    x = 0;
    while x < total_hints as i32 {
        let yc = hint_color[x as usize] as usize;
        let mut dp = movers.wrapping_offset(((start2[yc] as i32).wrapping_mul(4).wrapping_add(2)) as isize);
        let mut dups = (totals[yc] as i32).wrapping_sub(hints2[yc] as i32);
        while dups != 0 {
            *dp = *dp.wrapping_sub(4);
            dp = dp.wrapping_add(1);
            *dp = *dp.wrapping_sub(4);
            dp = dp.wrapping_add(1);
            dp = dp.wrapping_add(2);
            dups -= 1;
        }
        start2[yc] = (start2[yc] as i32).wrapping_sub(hints2[yc] as i32) as u16;
        x += 1;
    }

    // simulated annealing
    let mut rand_on: i32 = 0;
    y = 0;
    while (y as i32) < aneal_steps {
        if let Some(f) = stat_fun {
            f(y as i32);
        }
        let mut dp = movers;
        x = 0;
        while x < total_hints as i32 {
            let hc = hint_color[x as usize] as usize;
            let z = totals[hc] as i32;
            let range_start = dp;
            let mut a = 0;
            while a < z {
                let r = core::ptr::addr_of!(rtable).cast::<u16>().add((rand_on & 1023) as usize).read_volatile() as i32;
                rand_on = rand_on.wrapping_add(1);
                let swap = range_start.wrapping_offset(((r % z).wrapping_mul(4)) as isize);
                let d_old = p_dist(*dp, *dp.add(1), *dp.add(2), *dp.add(3))
                    .wrapping_add(p_dist(*swap, *swap.add(1), *swap.add(2), *swap.add(3)));
                let d_new = p_dist(*dp, *dp.add(1), *swap.add(2), *swap.add(3))
                    .wrapping_add(p_dist(*swap, *swap.add(1), *dp.add(2), *dp.add(3)));
                if d_new < d_old {
                    let mut s = *swap.add(2);
                    *swap.add(2) = *dp.add(2);
                    *dp.add(2) = s;
                    s = *swap.add(3);
                    *swap.add(3) = *dp.add(3);
                    *dp.add(3) = s;
                }
                a += 1;
                dp = dp.add(4);
            }
            x += 1;
        }
        y += 1;
    }
}

#[export_name = "_ZN11super_morphC1EP11trans_imageS1_iPFviE"]
pub unsafe extern "C" fn super_morph_c1(this: *mut super_morph, hint1: *mut trans_image, hint2: *mut trans_image,
                                        aneal_steps: i32, stat_fun: Option<unsafe extern "C" fn(i32)>) {
    super_morph_ctor(this, hint1, hint2, aneal_steps, stat_fun)
}
#[export_name = "_ZN11super_morphC2EP11trans_imageS1_iPFviE"]
pub unsafe extern "C" fn super_morph_c2(this: *mut super_morph, hint1: *mut trans_image, hint2: *mut trans_image,
                                        aneal_steps: i32, stat_fun: Option<unsafe extern "C" fn(i32)>) {
    super_morph_ctor(this, hint1, hint2, aneal_steps, stat_fun)
}

/// `smorph_player::smorph_player(super_morph*, palette*, image*, image*, int, int)`  // supmorph.c:182
unsafe fn smorph_player_ctor(this: *mut smorph_player, m: *mut super_morph, pal: *mut palette,
                             i1: *mut image, i2: *mut image, frames: i32, dir: i32) {
    let mut d = (*m).movers;
    let paddr = (*pal).pal as *mut u8;
    let mut p: *mut stepper;
    (*this).steps = jmalloc((core::mem::size_of::<stepper>() as i32).wrapping_mul((*m).t), b"smorph steps\0".as_ptr()) as *mut stepper;
    p = (*this).steps;
    (*this).f_left = frames;
    let frames = frames.wrapping_sub(1);
    (*this).t = (*m).t;
    (*this).w = (*m).w;
    (*this).h = (*m).h;
    let w = (*this).w;
    let h = (*this).h;

    let mut i = 0;
    while i < (*this).t {
        let mut x1 = *d as i32; d = d.add(1);
        let y1 = *d as i32; d = d.add(1);
        let mut x2 = *d as i32; d = d.add(1);
        let y2 = *d as i32; d = d.add(1);

        let mut pa = paddr.wrapping_offset(((*scan_line(i1, y1 as i16).wrapping_offset(x1 as isize)) as i32).wrapping_mul(3) as isize);
        let r1 = *pa; pa = pa.add(1);
        let g1 = *pa; pa = pa.add(1);
        let b1 = *pa;

        pa = paddr.wrapping_offset(((*scan_line(i2, y2 as i16).wrapping_offset(x2 as isize)) as i32).wrapping_mul(3) as isize);
        let r2 = *pa; pa = pa.add(1);
        let g2 = *pa; pa = pa.add(1);
        let b2 = *pa;

        (*p).r = (r1 as i32).wrapping_shl(16);
        (*p).g = (g1 as i32).wrapping_shl(16);
        (*p).b = (b1 as i32).wrapping_shl(16);

        (*p).dr = ((r2 as i32 - r1 as i32).wrapping_shl(16)) / frames;
        (*p).dg = ((g2 as i32 - g1 as i32).wrapping_shl(16)) / frames;
        (*p).db = ((b2 as i32 - b1 as i32).wrapping_shl(16)) / frames;

        if dir < 0 {
            x1 = w.wrapping_sub(x1).wrapping_sub(1);
            x2 = w.wrapping_sub(x2).wrapping_sub(1);
        }
        (*p).dx = (x2.wrapping_sub(x1).wrapping_shl(16)) / frames;
        (*p).dy = (y2.wrapping_sub(y1).wrapping_shl(16)) / frames;
        (*p).x = x1.wrapping_shl(16);
        (*p).y = y1.wrapping_shl(16);
        i += 1;
        p = p.add(1);
    }

    (*this).hole = jmalloc(w.wrapping_mul(h), b"hole image\0".as_ptr()) as *mut u8;
}

#[export_name = "_ZN13smorph_playerC1EP11super_morphP7paletteP5imageS5_ii"]
pub unsafe extern "C" fn smorph_player_c1(this: *mut smorph_player, m: *mut super_morph, pal: *mut palette,
                                          i1: *mut image, i2: *mut image, frames: i32, dir: i32) {
    smorph_player_ctor(this, m, pal, i1, i2, frames, dir)
}
#[export_name = "_ZN13smorph_playerC2EP11super_morphP7paletteP5imageS5_ii"]
pub unsafe extern "C" fn smorph_player_c2(this: *mut smorph_player, m: *mut super_morph, pal: *mut palette,
                                          i1: *mut image, i2: *mut image, frames: i32, dir: i32) {
    smorph_player_ctor(this, m, pal, i1, i2, frames, dir)
}

#[inline(always)]
unsafe fn lookup_color(f: *mut color_filter, r: i32, g: i32, b: i32) -> u8 {
    *(*f).color_table.wrapping_offset(r.wrapping_mul(32 * 32).wrapping_add(g.wrapping_mul(32)).wrapping_add(b) as isize)
}

/// `int smorph_player::show(image*, int, int, color_filter*, palette*, int)`  // supmorph.c:243
#[export_name = "_ZN13smorph_player4showEP5imageiiP12color_filterP7palettei"]
pub unsafe extern "C" fn smorph_player_show(this: *mut smorph_player, screen: *mut image, x: i32, y: i32,
                                            fil: *mut color_filter, pal: *mut palette, blur_threshold: i32) -> i32 {
    let s = &mut *this;
    if s.f_left != 0 {
        let (mut x1, mut y1, mut x2, mut y2) = (0i16, 0i16, 0i16, 0i16);
        image_get_clip(screen, &mut x1, &mut y1, &mut x2, &mut y2);
        if !(*screen).special.is_null() {
            image_descriptor_add_dirty((*screen).special, x, y, x.wrapping_add(s.w).wrapping_sub(1), y.wrapping_add(s.h).wrapping_sub(1));
        }
        memset(s.hole as *mut c_void, 0, s.w.wrapping_mul(s.h) as usize);
        let paddr = (*pal).pal as *mut u8;
        let mut ss = s.steps;
        let mut i = 0;
        while i < s.t {
            let ix = (*ss).x >> 16;
            let iy = (*ss).y >> 16;
            let px = ix.wrapping_add(x);
            let py = iy.wrapping_add(y);
            if px >= x1 as i32 && px <= x2 as i32 && py >= y1 as i32 && py <= y2 as i32 {
                let c = lookup_color(fil, (*ss).r >> 19, (*ss).g >> 19, (*ss).b >> 19);
                *scan_line(screen, py as i16).wrapping_offset(px as isize) = c;
                *s.hole.wrapping_offset(ix.wrapping_add(iy.wrapping_mul(s.w)) as isize) = c;
            }
            (*ss).x = (*ss).x.wrapping_add((*ss).dx);
            (*ss).y = (*ss).y.wrapping_add((*ss).dy);
            (*ss).r = (*ss).r.wrapping_add((*ss).dr);
            (*ss).g = (*ss).g.wrapping_add((*ss).dg);
            (*ss).b = (*ss).b.wrapping_add((*ss).db);
            i += 1;
            ss = ss.add(1);
        }
        s.f_left -= 1;
        if s.f_left == 0 {
            return 1;
        }

        let w = s.w;
        let mut ll = s.hole.wrapping_add(1);
        let mut tl = s.hole.wrapping_offset((w + 1) as isize);
        let mut nl = s.hole.wrapping_offset((w * 2 + 1) as isize);
        let mut iy = 1;
        while iy < s.h - 1 {
            let mut ix = 1;
            while ix < w - 1 {
                if x.wrapping_add(ix) >= x1 as i32 && x.wrapping_add(ix) <= x2 as i32
                    && y.wrapping_add(iy) >= y1 as i32 && y.wrapping_add(iy) <= y2 as i32 {
                    let mut t = 0i32;
                    let (mut r, mut g, mut b) = (0i32, 0i32, 0i32);
                    let mut add = |c: u8, t: &mut i32| {
                        *t += 1;
                        let pa = paddr.wrapping_offset((c as i32 * 3) as isize);
                        r += *pa as i32;
                        g += *pa.add(1) as i32;
                        b += *pa.add(2) as i32;
                    };
                    if *tl.wrapping_sub(1) != 0 { add(*tl.wrapping_sub(1), &mut t); }
                    if *tl.wrapping_add(1) != 0 { add(*tl.wrapping_add(1), &mut t); }
                    if *ll != 0 { add(*ll, &mut t); }
                    if *nl != 0 { add(*nl, &mut t); }

                    let dst = |yy: i32, xx: i32| -> *mut u8 {
                        scan_line(screen, yy as i16).wrapping_offset(xx as isize)
                    };
                    if *tl != 0 {
                        if t != 0 {
                            let mut pa = paddr.wrapping_offset((*tl as i32 * 3) as isize);
                            r /= t; g /= t; b /= t;
                            let mut dist = (*pa as i32 - r).wrapping_mul(*pa as i32 - r); pa = pa.add(1);
                            dist = dist.wrapping_add((*pa as i32 - g).wrapping_mul(*pa as i32 - g)); pa = pa.add(1);
                            dist = dist.wrapping_add((*pa as i32 - b).wrapping_mul(*pa as i32 - b));
                            if dist > blur_threshold {
                                let c = lookup_color(fil, r >> 3, g >> 3, b >> 3);
                                *dst(y.wrapping_add(iy), x.wrapping_add(ix)) = c;
                                *tl = c;
                            }
                        } else {
                            *dst(y.wrapping_add(iy), x.wrapping_add(ix)) = 0;
                            *tl = 0;
                        }
                    } else if t >= 3 {
                        let c = lookup_color(fil, (r / t) >> 3, (g / t) >> 3, (b / t) >> 3);
                        *dst(y.wrapping_add(iy), x.wrapping_add(ix)) = c;
                        *tl = c;
                    }
                }
                ix += 1;
                ll = ll.wrapping_add(1);
                tl = tl.wrapping_add(1);
                nl = nl.wrapping_add(1);
            }
            ll = ll.wrapping_add(2);
            tl = tl.wrapping_add(2);
            nl = nl.wrapping_add(2);
            iy += 1;
        }
        1
    } else {
        0
    }
}
