//! imlib/palette.c -- literal port (ctors/dtors forwarded from shim/palette.cc).
use core::arch::asm;
use core::ffi::c_void;
use crate::types::bfile::bFILE;
use crate::types::image::{color, palette};
use crate::types::linked::{linked_base_init, linked_compare_default, linked_list, linked_node, LinkedVt};
use crate::types::quant::{quant_node, quant_palette};
use crate::types::spec_entry::spec_entry;
use crate::ports::linked::abuse_linked_node_delete;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(this: *mut bFILE, offset: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE11write_shortEt"]
    fn bfile_write_short(this: *mut bFILE, x: u16);
    #[link_name = "_ZN11linked_list6unlinkEP11linked_node"]
    fn linked_list_unlink(this: *mut linked_list, p: *mut linked_node) -> i32;
    #[link_name = "_ZN11linked_list7add_endEP11linked_node"]
    fn linked_list_add_end(this: *mut linked_list, p: *mut linked_node);
    fn printf(fmt: *const u8, ...) -> i32;
    fn sqrt(x: f64) -> f64;
}

// palette.c:9
#[no_mangle]
pub static mut lastl: *mut palette = core::ptr::null_mut();

#[inline(always)]
unsafe fn pal_at(this: *mut palette, i: i32) -> *mut color { (*this).pal.offset(i as isize) }

// palette.c:11  palette::palette(bFILE *fp)
#[no_mangle]
pub unsafe extern "C" fn abuse_palette_ctor_file(this: *mut palette, fp: *mut bFILE) {
    (*this).ncolors = bfile_read_short(fp) as i16;
    let n = (*this).ncolors as i32;
    (*this).pal = jmalloc(3i32.wrapping_mul(n), b"palette\0".as_ptr()) as *mut color;
    (*this).usd = jmalloc(n / 8 + 1, b"palette used array\0".as_ptr()) as *mut u8;
    set_all_unused(this);
    bfile_read(fp, (*this).pal as *mut c_void, 3u32.wrapping_mul(n as u32));
    (*this).bg = 0;
}

// palette.c:21  palette::palette(spec_entry *e, bFILE *fp)
#[no_mangle]
pub unsafe extern "C" fn abuse_palette_ctor_spec(this: *mut palette, e: *mut spec_entry, fp: *mut bFILE) {
    bfile_seek(fp, (*e).offset as i32, 0);
    (*this).ncolors = bfile_read_short(fp) as i16;
    let n = (*this).ncolors as i32;
    (*this).pal = jmalloc(3i32.wrapping_mul(n), b"palette\0".as_ptr()) as *mut color;
    (*this).usd = jmalloc(n / 8 + 1, b"palette used array\0".as_ptr()) as *mut u8;
    set_all_unused(this);
    bfile_read(fp, (*this).pal as *mut c_void, 3u32.wrapping_mul(n as u32));
    (*this).bg = 0;
}

// palette.c:32
#[export_name = "_ZN7palette4sizeEv"]
pub unsafe extern "C" fn palette_size(this: *mut palette) -> i32 {
    ((*this).ncolors as i32).wrapping_mul(3).wrapping_add(2)
}

// palette.c:37
#[export_name = "_ZN7palette5writeEP5bFILE"]
pub unsafe extern "C" fn palette_write(this: *mut palette, fp: *mut bFILE) -> i32 {
    bfile_write_short(fp, (*this).ncolors as u16);
    let n = (*this).ncolors as i32;
    (bfile_write(fp, (*this).pal as *mut c_void, 3u32.wrapping_mul(n as u32)) == n) as i32
}

// palette.c:43
#[export_name = "_ZN7palette12find_closestEhhh"]
pub unsafe extern "C" fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32 {
    let mut cl = (*this).pal as *const u8;
    let mut c = 0i32;
    let mut d = 0x100000i32;
    let mut i = 0i32;
    while i < 256 {
        let mut nd = (r as i32 - *cl as i32).wrapping_mul(r as i32 - *cl as i32);
        cl = cl.add(1);
        nd = nd.wrapping_add((g as i32 - *cl as i32).wrapping_mul(g as i32 - *cl as i32));
        cl = cl.add(1);
        nd = nd.wrapping_add((b as i32 - *cl as i32).wrapping_mul(b as i32 - *cl as i32));
        cl = cl.add(1);
        if nd < d {
            c = i;
            d = nd;
        }
        i += 1;
    }
    c
}

// palette.c:59
#[export_name = "_ZN7palette17find_closest_non0Ehhh"]
pub unsafe extern "C" fn palette_find_closest_non0(this: *mut palette, r: u8, g: u8, b: u8) -> i32 {
    let mut cl = ((*this).pal as *const u8).add(3);
    let mut c = 1i32;
    let mut d = 0x7fffffffi32;
    let mut i = 1i32;
    while i < 256 {
        let mut nd = (r as i32 - *cl as i32).wrapping_mul(r as i32 - *cl as i32);
        cl = cl.add(1);
        nd = nd.wrapping_add((g as i32 - *cl as i32).wrapping_mul(g as i32 - *cl as i32));
        cl = cl.add(1);
        nd = nd.wrapping_add((b as i32 - *cl as i32).wrapping_mul(b as i32 - *cl as i32));
        cl = cl.add(1);
        if nd < d {
            c = i;
            d = nd;
        }
        i += 1;
    }
    c
}

// palette.c:76
#[export_name = "_ZN7palette10find_colorEhhh"]
pub unsafe extern "C" fn palette_find_color(this: *mut palette, r: u8, g: u8, b: u8) -> i32 {
    let mut i = 0i32;
    let mut ub = 0i32;
    let mut mask = 128i32;
    let mut find = -1i32;
    while i < (*this).ncolors as i32 && find < 0 {
        if (*(*this).usd.offset(ub as isize) as i32) & mask != 0 {
            let p = pal_at(this, i);
            if r == (*p).red && b == (*p).blue && g == (*p).green {
                find = i;
            }
        }
        mask >>= 1;
        if mask == 0 {
            mask = 128;
            ub += 1;
        }
        i += 1;
    }
    find
}

// palette.c:90
#[export_name = "_ZN7palette7getquadEi"]
pub unsafe extern "C" fn palette_getquad(this: *mut palette, x: i32) -> i32 {
    let mut entry = [0u8; 4];
    entry[3] = 0;
    entry[2] = (*pal_at(this, x)).red;
    entry[1] = (*pal_at(this, x)).green;
    entry[0] = (*pal_at(this, x)).blue;
    i32::from_le_bytes(entry)
}

/// x87 evaluation of `(unsigned char)((double)r*0.30+(double)g*0.59+(double)b*0.11)` exactly as
/// compiled by g++ -m32 -O2 (80-bit intermediates, truncating conversion).
unsafe fn gray_x87(r: u8, g: u8, b: u8) -> u8 {
    let inp: [i16; 3] = [r as i16, g as i16, b as i16];
    let cst: [f64; 3] = [0.30, 0.59, 0.11];
    let mut out: i16 = 0;
    asm!(
        "fild word ptr [{i}]",
        "fmul qword ptr [{c}]",
        "fild word ptr [{i}+2]",
        "fmul qword ptr [{c}+8]",
        "faddp st(1), st",
        "fild word ptr [{i}+4]",
        "fmul qword ptr [{c}+16]",
        "faddp st(1), st",
        "fisttp word ptr [{o}]",
        i = in(reg) inp.as_ptr(),
        c = in(reg) cst.as_ptr(),
        o = in(reg) &mut out as *mut i16,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
    );
    out as u8
}

/// x87 evaluation of `(int)((double)i/(double)ncolors*(double)255)`.
unsafe fn bw_level_x87(i: i32, ncolors: i16) -> i32 {
    let ii: i32 = i;
    let nc: i16 = ncolors;
    let f255: f32 = 255.0;
    let mut out: i32 = 0;
    asm!(
        "fild dword ptr [{i}]",
        "fidiv word ptr [{n}]",
        "fmul dword ptr [{f}]",
        "fisttp dword ptr [{o}]",
        i = in(reg) &ii as *const i32,
        n = in(reg) &nc as *const i16,
        f = in(reg) &f255 as *const f32,
        o = in(reg) &mut out as *mut i32,
        out("st(0)") _, out("st(1)") _, out("st(2)") _, out("st(3)") _,
        out("st(4)") _, out("st(5)") _, out("st(6)") _, out("st(7)") _,
    );
    out
}

// palette.c:109
#[export_name = "_ZN7palette11black_whiteEv"]
pub unsafe extern "C" fn palette_black_white(this: *mut palette) {
    let mut i = 0i32;
    while i < 256 {
        let p = pal_at(this, i);
        let (r, g, b) = ((*p).red, (*p).green, (*p).blue);
        let gr = gray_x87(r, g, b);
        palette_set(this, i, gr, gr, gr);
        i += 1;
    }
}

// palette.c:121
#[export_name = "_ZN7palette16make_black_whiteEv"]
pub unsafe extern "C" fn palette_make_black_white(this: *mut palette) {
    palette_set(this, 0, 0, 0, 0);
    let mut i = 1i32;
    while i < (*this).ncolors as i32 {
        let c = bw_level_x87(i, (*this).ncolors);
        palette_set(this, i, c as u8, c as u8, c as u8);
        i += 1;
    }
}

// palette.c:130
#[export_name = "_ZN7palette8set_rgbsEv"]
pub unsafe extern "C" fn palette_set_rgbs(this: *mut palette) {
    let mut i = 0i32;
    while i < 64 {
        let mut v: i32;
        if i == 0 {
            v = 0;
        } else {
            v = (i as f64 + sqrt((63 - i) as f64)) as i32;
            v = v.wrapping_shl(2);
        }
        palette_set(this, i, i as u8, 0, 0);
        palette_set(this, i + 64, 0, i as u8, 0);
        palette_set(this, i + 128, 0, 0, i as u8);
        palette_set(this, i + 128 + 64, v as u8, v as u8, v as u8);
        i += 1;
    }
    palette_set_all_used(this);
}

// palette.c:150
#[export_name = "_ZN7palette12set_all_usedEv"]
pub unsafe extern "C" fn palette_set_all_used(this: *mut palette) {
    let mut i = 0i32;
    while i < (*this).ncolors as i32 {
        palette_set_used(this, i);
        i += 1;
    }
}

// palette.c:156
#[export_name = "_ZN7palette14set_all_unusedEv"]
pub unsafe extern "C" fn palette_set_all_unused(this: *mut palette) { set_all_unused(this) }

unsafe fn set_all_unused(this: *mut palette) {
    let mut i = 0i32;
    while i < (*this).ncolors as i32 {
        palette_set_unused(this, i);
        i += 1;
    }
}

// palette.c:163
#[export_name = "_ZN7palette4copyEv"]
pub unsafe extern "C" fn palette_copy(this: *mut palette) -> *mut palette {
    let p = abuse_palette_new((*this).ncolors as i32);
    let mut i = 0i32;
    while i < (*this).ncolors as i32 {
        if palette_used(this, i) != 0 {
            palette_set_used(p, i);
        } else {
            palette_set_unused(p, i);
        }
        let c = pal_at(this, i);
        palette_set(p, i, (*c).red, (*c).green, (*c).blue);
        i += 1;
    }
    p
}

// palette.c:177
#[export_name = "_ZN7palette8set_usedEi"]
pub unsafe extern "C" fn palette_set_used(this: *mut palette, color_num: i32) {
    let x = color_num / 8;
    let b = color_num % 8;
    let p = (*this).usd.offset(x as isize);
    *p = (*p as i32 | (128i32 >> b)) as u8;
}

// palette.c:186
#[export_name = "_ZN7palette10set_unusedEi"]
pub unsafe extern "C" fn palette_set_unused(this: *mut palette, color_num: i32) {
    let x = color_num / 8;
    let b = color_num % 8;
    let p = (*this).usd.offset(x as isize);
    *p = (*p as i32 & (0xff ^ (128i32 >> b))) as u8;
}

// palette.c:195
#[export_name = "_ZN7palette4usedEi"]
pub unsafe extern "C" fn palette_used(this: *mut palette, color_num: i32) -> i32 {
    let x = color_num / 8;
    let b = color_num % 8;
    *(*this).usd.offset(x as isize) as i32 & (128i32 >> b)
}

// palette.c:204
#[export_name = "_ZN7palette9add_colorEjjji"]
pub unsafe extern "C" fn palette_add_color(this: *mut palette, r: u32, g: u32, b: u32, closest_only: i32) -> i32 {
    let mut f: i32;
    let mut u: i32;
    if closest_only == 0 {
        let mut i = (*this).ncolors as i32 - 1;
        f = -1;
        u = -1;
        while i >= 0 && f < 0 {
            if palette_used(this, i) != 0 {
                let p = pal_at(this, i);
                if (*p).red as u32 == r && (*p).green as u32 == g && (*p).blue as u32 == b {
                    f = i;
                }
            } else {
                u = i;
            }
            i -= 1;
        }
    } else {
        f = -1;
        u = -1;
    }
    if f < 0 {
        if u >= 0 {
            let p = pal_at(this, u);
            (*p).red = r as u8;
            (*p).green = g as u8;
            (*p).blue = b as u8;
            palette_set_used(this, u);
            f = u;
        } else {
            let mut i = 0i32;
            f = 0;
            u = 10000;
            while i < (*this).ncolors as i32 {
                let p = pal_at(this, i);
                let dr = ((*p).red as u32).wrapping_sub(r);
                let dg = ((*p).green as u32).wrapping_sub(g);
                let db = ((*p).blue as u32).wrapping_sub(b);
                let c = dr.wrapping_mul(dr).wrapping_add(dg.wrapping_mul(dg)).wrapping_add(db.wrapping_mul(db)) as i32;
                if c < u {
                    f = i;
                    u = c;
                }
                i += 1;
            }
        }
    }
    f
}

// palette.c:240
#[export_name = "_ZN7palette8defaultsEv"]
pub unsafe extern "C" fn palette_defaults(this: *mut palette) {
    palette_set(this, 0, 0, 0, 0);
    palette_set_used(this, 0);
    let mut i = 1i32;
    while i < (*this).ncolors as i32 {
        palette_set_unused(this, i);
        i += 1;
    }
    let n = (*this).ncolors as i32;
    if n == 256 {
        i = 0;
        while i < n {
            let r = ((((i & (7 << 5)) >> 5) * 255 / 7) as u8);
            let g = ((((i & (7 << 2)) >> 2) * 255 / 7) as u8);
            let b = (((i & 3) * 255 / 3) as u8);
            palette_set(this, i, r, g, b);
            i += 1;
        }
    } else if n == 16 {
        i = 0;
        while i < n {
            palette_set(this, i, ((255 - i) & 3) as u8, ((255 - (i & 4)) >> 2) as u8, ((255 - (i & 8)) >> 3) as u8);
            i += 1;
        }
    } else {
        i = 0;
        while i < n {
            palette_set(this, i, (255 - i % 3) as u8, (255 - (i + 1) % 3) as u8, (255 - (i + 2) % 3) as u8);
            i += 1;
        }
    }
}

// palette.c:257
#[export_name = "_ZN7palette5shiftEi"]
pub unsafe extern "C" fn palette_shift(this: *mut palette, amount: i32) {
    if amount < 0 {
        let m = amount.wrapping_neg() as u8 as u32;
        let mut i = 0i32;
        while i < ((*this).ncolors as i32).wrapping_mul(3) {
            let p = ((*this).pal as *mut u8).offset(i as isize);
            *p = ((*p as i32).wrapping_shr(m)) as u8;
            i += 1;
        }
    } else if amount > 0 {
        let m = amount as u8 as u32;
        let mut i = 0i32;
        while i < ((*this).ncolors as i32).wrapping_mul(3) {
            let p = ((*this).pal as *mut u8).offset(i as isize);
            *p = ((*p as i32).wrapping_shl(m)) as u8;
            i += 1;
        }
    }
}

// palette.c:278
#[export_name = "_ZN7palette3setEihhh"]
pub unsafe extern "C" fn palette_set(this: *mut palette, x: i32, red: u8, green: u8, blue: u8) {
    let p = pal_at(this, x);
    (*p).red = red;
    (*p).green = green;
    (*p).blue = blue;
}

// palette.c:286
#[export_name = "_ZN7palette3getEiRhS0_S0_"]
pub unsafe extern "C" fn palette_get(this: *mut palette, x: i32, red: *mut u8, green: *mut u8, blue: *mut u8) {
    let p = pal_at(this, x);
    *red = (*p).red;
    *green = (*p).green;
    *blue = (*p).blue;
}

// palette.c:291  palette::~palette()
#[no_mangle]
pub unsafe extern "C" fn abuse_palette_dtor(this: *mut palette) {
    if !(*this).pal.is_null() {
        jfree((*this).pal as *mut c_void);
    }
    if !(*this).usd.is_null() {
        jfree((*this).usd as *mut c_void);
    }
}

// palette.c:296  palette::palette(int number_colors)
#[no_mangle]
pub unsafe extern "C" fn abuse_palette_ctor_int(this: *mut palette, number_colors: i32) {
    (*this).ncolors = number_colors as i16;
    (*this).bg = 0;
    let n = (*this).ncolors as i32;
    (*this).pal = jmalloc(n.wrapping_mul(3), b"palette\0".as_ptr()) as *mut color;
    (*this).usd = jmalloc(n / 8 + 1, b"palette used array\0".as_ptr()) as *mut u8;
    palette_defaults(this);
}

// palette.c:337  quant_node::total
#[export_name = "_ZN10quant_node5totalERiS0_S0_S0_"]
pub unsafe extern "C" fn quant_node_total(this: *mut quant_node, tnodes: *mut i32, tr: *mut i32, tg: *mut i32, tb: *mut i32) {
    if (*this).children[0] == this {
        let tot = (*this).tot;
        *tnodes = (*tnodes as u32).wrapping_add(tot) as i32;
        *tr = (*tr as u32).wrapping_add((*this).red as u32 * tot) as i32;
        *tg = (*tg as u32).wrapping_add((*this).green as u32 * tot) as i32;
        *tb = (*tb as u32).wrapping_add((*this).blue as u32 * tot) as i32;
    } else {
        let mut i = 0;
        while i < 8 {
            let ch = (*this).children[i];
            if !ch.is_null() {
                quant_node_total(ch, tnodes, tr, tg, tb);
            }
            i += 1;
        }
    }
}

// palette.c:355  quant_node::quant_node(int level, quant_node *dad, r, g, b)
#[no_mangle]
pub unsafe extern "C" fn abuse_quant_node_ctor(this: *mut quant_node, level: i32, dad: *mut quant_node, r: u8, g: u8, b: u8) {
    if level == 8 {
        (*this).children[0] = this;
    } else {
        let mut i = 0;
        while i < 8 {
            (*this).children[i] = core::ptr::null_mut();
            i += 1;
        }
    }
    (*this).padre = dad;
    (*this).red = r;
    (*this).green = g;
    (*this).blue = b;
    (*this).tot = 0;
}

// palette.c:370  quant_palette::quant_palette(int max_colors)
#[no_mangle]
pub unsafe extern "C" fn abuse_quant_palette_ctor(this: *mut quant_palette, max_colors: i32) {
    (*this).root = core::ptr::null_mut();
    (*this).nc = 0;
    (*this).mx = max_colors;
}

// palette.c:373  quant_palette::re_delete
#[export_name = "_ZN13quant_palette9re_deleteEP10quant_nodei"]
pub unsafe extern "C" fn quant_palette_re_delete(this: *mut quant_palette, who: *mut quant_node, lev: i32) {
    if !who.is_null() {
        if (*who).children[0] != who {
            let mut x = 0;
            while x < 8 {
                let ch = (*who).children[x];
                if !ch.is_null() {
                    quant_palette_re_delete(this, ch, lev.wrapping_add(1));
                    let l = ((*this).level.as_mut_ptr()).offset(lev as isize);
                    linked_list_unlink(l, ch as *mut linked_node);
                    abuse_linked_node_delete(ch as *mut linked_node);
                }
                x += 1;
            }
        }
    }
}

// palette.c:385
#[export_name = "_ZN13quant_palette5pruneEv"]
pub unsafe extern "C" fn quant_palette_prune(this: *mut quant_palette) {
    let mut pruned = 0i32;
    let mut lev = 8i32;
    let mut f: *mut quant_node = core::ptr::null_mut();
    while lev > 1 && pruned == 0 {
        let lst = ((*this).level.as_mut_ptr()).offset((lev - 1) as isize);
        let mut p = (*lst).fn_ as *mut quant_node;
        if !p.is_null() {
            loop {
                f = (*p).padre;
                let mut x = 0;
                while x < 8 && pruned == 0 {
                    let ch = (*f).children[x];
                    if !ch.is_null() {
                        if (*(ch as *mut linked_node)).nextp != (*(p as *mut linked_node)).nextp {
                            pruned = 1;
                        }
                    }
                    x += 1;
                }
                p = (*(p as *mut linked_node)).nextp as *mut quant_node;
                if !(p as *mut linked_node != (*lst).fn_ && pruned == 0) {
                    break;
                }
            }
        }
        lev -= 1;
    }
    let mut t = 0i32;
    let mut r = 0i32;
    let mut g = 0i32;
    let mut b = 0i32;
    quant_node_total(f, &mut t, &mut r, &mut g, &mut b);
    if t <= 1 {
        t = 0;
        r = 0;
        g = 0;
        b = 0;
        quant_node_total(f, &mut t, &mut r, &mut g, &mut b);
    }
    printf(b"%d Pruned at level %d, r=%d, g=%d, b=%d, total nodes off = %d\n\0".as_ptr(),
        (*this).nc, lev, r / t, g / t, b / t, t);
    (*f).red = (r / t) as u8;
    (*f).green = (g / t) as u8;
    (*f).blue = (b / t) as u8;
    (*this).nc = (*this).nc.wrapping_sub(t);
    (*this).nc = (*this).nc.wrapping_add(1);
    quant_palette_re_delete(this, f, lev);
    (*f).children[0] = f;
}

// palette.c:425
#[export_name = "_ZN13quant_palette9add_colorEhhh"]
pub unsafe extern "C" fn quant_palette_add_color(this: *mut quant_palette, r: u8, g: u8, b: u8) {
    let mut p: *mut *mut quant_node = &mut (*this).root;
    let mut lev = 0i32;
    let mut stop = 0i32;
    let mut fat: *mut quant_node = core::ptr::null_mut();
    if (*this).nc >= (*this).mx.wrapping_sub(1) {
        quant_palette_prune(this);
    }
    while stop == 0 {
        lev += 1;
        if (*p).is_null() {
            if lev > 2 && fat.is_null() {
                printf(b"h\0".as_ptr());
            }
            *p = abuse_quant_node_new(lev, fat);
            linked_list_add_end(((*this).level.as_mut_ptr()).offset((lev - 1) as isize), *p as *mut linked_node);
        }
        if (**p).children[0] != *p {
            let mut cn = (((r as i32 & (256 >> lev)) != 0) as i32) << 2;
            cn += (((g as i32 & (256 >> lev)) != 0) as i32) << 1;
            cn += ((b as i32 & (256 >> lev)) != 0) as i32;
            fat = *p;
            p = &mut (**p).children[cn as usize];
        } else {
            stop = 1;
        }
    }
    (**p).red = r;
    (**p).green = g;
    (**p).blue = b;
    if (**p).tot == 0 {
        (*this).nc = (*this).nc.wrapping_add(1);
    }
    (**p).tot = (**p).tot.wrapping_add(1);
}

// palette.c:455  quant_palette::create_pal
// The C++ loop `for (x=0,i=7;i>=0;i++) for (pn=first; pn!=first; ...)` has an empty body and
// is an infinite loop (UB); g++ -O2 drops it, so the compiled code is just `new palette(mx)`.
#[export_name = "_ZN13quant_palette10create_palEv"]
pub unsafe extern "C" fn quant_palette_create_pal(this: *mut quant_palette) -> *mut palette {
    abuse_palette_new((*this).mx)
}

// palette.c:467  quant_palette::~quant_palette()
#[no_mangle]
pub unsafe extern "C" fn abuse_quant_palette_dtor(this: *mut quant_palette) {
    if !(*this).root.is_null() {
        quant_palette_re_delete(this, (*this).root, 1);
        abuse_linked_node_delete((*this).root as *mut linked_node);
    }
}

// palette.c:476
#[export_name = "_ZN7palette9brightestEi"]
pub unsafe extern "C" fn palette_brightest(this: *mut palette, all: i32) -> u8 {
    let mut brv = 0i32;
    let mut bri = 0u8;
    let mut i = 0u32;
    while i < (*this).ncolors as i32 as u32 {
        if all != 0 || palette_used(this, i as i32) != 0 {
            let p = pal_at(this, i as i32);
            let (r, g, b) = ((*p).red as i32, (*p).green as i32, (*p).blue as i32);
            if r.wrapping_mul(g).wrapping_mul(b) > brv {
                brv = r.wrapping_mul(g).wrapping_mul(b);
                bri = i as u8;
            }
        }
        i += 1;
    }
    bri
}

// palette.c:495
#[export_name = "_ZN7palette7darkestEii"]
pub unsafe extern "C" fn palette_darkest(this: *mut palette, all: i32, noblack: i32) -> u8 {
    let mut brv = 258i32 * 258 * 258;
    let mut bri = 0u8;
    let mut i = 0u32;
    while i < (*this).ncolors as i32 as u32 {
        if all != 0 || palette_used(this, i as i32) != 0 {
            let p = pal_at(this, i as i32);
            let (r, g, b) = ((*p).red as i32, (*p).green as i32, (*p).blue as i32);
            let x = r.wrapping_mul(g).wrapping_mul(b);
            if x < brv && (x != 0 || noblack == 0) {
                brv = r.wrapping_mul(g).wrapping_mul(b);
                bri = i as u8;
            }
        }
        i += 1;
    }
    bri
}

// palette.c:517
#[export_name = "_Z11last_loadedv"]
pub unsafe extern "C" fn last_loaded() -> *mut palette { lastl }

// palette.c:520
#[export_name = "_ZN7palette7fade_toEiiiii"]
pub unsafe extern "C" fn palette_fade_to(this: *mut palette, total_fades: i32, fade_on: i32, dest_r: i32, dest_g: i32, dest_b: i32) {
    let mut sl = (*this).pal as *mut u8;
    let mut i = 0i32;
    while i < (*this).ncolors as i32 {
        let v = *sl as i32;
        *sl = ((dest_r.wrapping_sub(v)).wrapping_mul(fade_on) / total_fades).wrapping_add(v) as u8;
        sl = sl.add(1);
        let v = *sl as i32;
        *sl = ((dest_g.wrapping_sub(v)).wrapping_mul(fade_on) / total_fades).wrapping_add(v) as u8;
        sl = sl.add(1);
        let v = *sl as i32;
        *sl = ((dest_b.wrapping_sub(v)).wrapping_mul(fade_on) / total_fades).wrapping_add(v) as u8;
        sl = sl.add(1);
        i += 1;
    }
}

// ---- C++ ABI surface: constructors, destructors and vtables (was shim/palette.cc; PLAN 4.5b) ----
// palette and quant_node derive from linked_node (virtual dtor, compare): each has its own vtable.
// quant_palette is not polymorphic.

extern "C" {
    #[link_name = "_ZdlPv"]
    fn op_delete(p: *mut c_void);
}

unsafe extern "C" fn palette_d1(this: *mut c_void) { abuse_palette_dtor(this as *mut palette); }
pub(crate) unsafe extern "C" fn palette_d0(this: *mut c_void) {
    abuse_palette_dtor(this as *mut palette);
    op_delete(this);
}
static PALETTE_VT: LinkedVt = LinkedVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    compare: linked_compare_default,
    d1: palette_d1,
    d0: palette_d0,
};

#[export_name = "_ZN7paletteC1Ei"]
pub unsafe extern "C" fn palette_ctor_c1_int(this: *mut palette, n: i32) {
    linked_base_init(&raw mut (*this).node, &PALETTE_VT);
    abuse_palette_ctor_int(this, n);
}
#[export_name = "_ZN7paletteC2Ei"]
pub unsafe extern "C" fn palette_ctor_c2_int(this: *mut palette, n: i32) {
    linked_base_init(&raw mut (*this).node, &PALETTE_VT);
    abuse_palette_ctor_int(this, n);
}
#[export_name = "_ZN7paletteC1EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn palette_ctor_c1_spec(this: *mut palette, e: *mut spec_entry, fp: *mut bFILE) {
    linked_base_init(&raw mut (*this).node, &PALETTE_VT);
    abuse_palette_ctor_spec(this, e, fp);
}
#[export_name = "_ZN7paletteC2EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn palette_ctor_c2_spec(this: *mut palette, e: *mut spec_entry, fp: *mut bFILE) {
    linked_base_init(&raw mut (*this).node, &PALETTE_VT);
    abuse_palette_ctor_spec(this, e, fp);
}
#[export_name = "_ZN7paletteC1EP5bFILE"]
pub unsafe extern "C" fn palette_ctor_c1_file(this: *mut palette, fp: *mut bFILE) {
    linked_base_init(&raw mut (*this).node, &PALETTE_VT);
    abuse_palette_ctor_file(this, fp);
}
#[export_name = "_ZN7paletteC2EP5bFILE"]
pub unsafe extern "C" fn palette_ctor_c2_file(this: *mut palette, fp: *mut bFILE) {
    linked_base_init(&raw mut (*this).node, &PALETTE_VT);
    abuse_palette_ctor_file(this, fp);
}
#[export_name = "_ZN7paletteD1Ev"]
pub unsafe extern "C" fn palette_dtor_d1(this: *mut palette) { abuse_palette_dtor(this); }
#[export_name = "_ZN7paletteD2Ev"]
pub unsafe extern "C" fn palette_dtor_d2(this: *mut palette) { abuse_palette_dtor(this); }
#[export_name = "_ZN7paletteD0Ev"]
pub unsafe extern "C" fn palette_dtor_d0(this: *mut palette) { abuse_palette_dtor(this); op_delete(this as *mut c_void); }

// quant_node: linked_node-derived, its dtor body is empty (palette.c, shim/palette.cc)
unsafe extern "C" fn quant_node_d1(_this: *mut c_void) {}
unsafe extern "C" fn quant_node_d0(this: *mut c_void) { op_delete(this); }
static QUANT_NODE_VT: LinkedVt = LinkedVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    compare: linked_compare_default,
    d1: quant_node_d1,
    d0: quant_node_d0,
};

#[export_name = "_ZN10quant_nodeC1EiPS_hhh"]
pub unsafe extern "C" fn quant_node_ctor_c1(this: *mut quant_node, level: i32, dad: *mut quant_node, r: u8, g: u8, b: u8) {
    linked_base_init(this as *mut linked_node, &QUANT_NODE_VT);
    abuse_quant_node_ctor(this, level, dad, r, g, b);
}
#[export_name = "_ZN10quant_nodeC2EiPS_hhh"]
pub unsafe extern "C" fn quant_node_ctor_c2(this: *mut quant_node, level: i32, dad: *mut quant_node, r: u8, g: u8, b: u8) {
    linked_base_init(this as *mut linked_node, &QUANT_NODE_VT);
    abuse_quant_node_ctor(this, level, dad, r, g, b);
}
#[export_name = "_ZN10quant_nodeD1Ev"]
pub unsafe extern "C" fn quant_node_dtor_d1(_this: *mut quant_node) {}
#[export_name = "_ZN10quant_nodeD2Ev"]
pub unsafe extern "C" fn quant_node_dtor_d2(_this: *mut quant_node) {}
#[export_name = "_ZN10quant_nodeD0Ev"]
pub unsafe extern "C" fn quant_node_dtor_d0(this: *mut quant_node) { op_delete(this as *mut c_void); }

/// The C++ ctor first runs the member constructors (`linked_list level[8]`), then the body.
unsafe fn quant_palette_members_init(this: *mut quant_palette) {
    let mut i = 0;
    while i < 8 {
        crate::ports::linked::abuse_linked_list_ctor(&raw mut (*this).level[i], core::ptr::null_mut());
        i += 1;
    }
}
/// The C++ dtor runs the body, then the member destructors in reverse order.
unsafe fn quant_palette_members_fini(this: *mut quant_palette) {
    let mut i = 8;
    while i > 0 {
        i -= 1;
        crate::ports::linked::abuse_linked_list_dtor(&raw mut (*this).level[i]);
    }
}

#[export_name = "_ZN13quant_paletteC1Ei"]
pub unsafe extern "C" fn quant_palette_ctor_c1(this: *mut quant_palette, max_colors: i32) {
    quant_palette_members_init(this);
    abuse_quant_palette_ctor(this, max_colors);
}
#[export_name = "_ZN13quant_paletteC2Ei"]
pub unsafe extern "C" fn quant_palette_ctor_c2(this: *mut quant_palette, max_colors: i32) {
    quant_palette_members_init(this);
    abuse_quant_palette_ctor(this, max_colors);
}
#[export_name = "_ZN13quant_paletteD1Ev"]
pub unsafe extern "C" fn quant_palette_dtor_d1(this: *mut quant_palette) {
    abuse_quant_palette_dtor(this);
    quant_palette_members_fini(this);
}
#[export_name = "_ZN13quant_paletteD2Ev"]
pub unsafe extern "C" fn quant_palette_dtor_d2(this: *mut quant_palette) {
    abuse_quant_palette_dtor(this);
    quant_palette_members_fini(this);
}

extern "C" {
    #[link_name = "_ZN7paletteC1Ei"]
    fn palette_ctor_c1(this: *mut core::ffi::c_void, n: i32);
}
/// `new palette(n)` (formerly shim/common/tramp_palette.cc).
pub(crate) unsafe fn abuse_palette_new(n: i32) -> *mut palette {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<palette>() as u32);
    palette_ctor_c1(p as *mut core::ffi::c_void, n);
    p as *mut palette
}
/// `new quant_node(level, dad)` with the default colour (0, 0, 0).
pub(crate) unsafe fn abuse_quant_node_new(level: i32, dad: *mut quant_node) -> *mut quant_node {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<quant_node>() as u32);
    quant_node_ctor_c1(p as *mut quant_node, level, dad, 0, 0, 0);
    p as *mut quant_node
}
