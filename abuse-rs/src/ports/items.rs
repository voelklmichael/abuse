//! abuse/src/items.c -- literal port (boundary, backtile, foretile, figure, char_tint bodies).
//! The constructors and figure::size() are C++ forwarders in shim/items.cc; `new`/`delete` of classes
//! that stay in C++ go through shim/common/tramp_items.cc (or the existing abuse_new_image /
//! abuse_new_trans_image / abuse_delete_trans_image trampolines). Member fields are written directly.
//! Not written by the C++ and therefore not written here: foretile::ylevel (uninitialised in items.c).
use crate::types::bfile::bFILE;
use crate::ports::fonts::abuse_new_trans_image;
use crate::ports::image::abuse_new_image;
use crate::types::backtile::backtile;
use crate::types::boundary::boundary;
use crate::types::char_tint::char_tint;
use crate::types::figure::figure;
use crate::types::filter::color_filter;
use crate::types::foretile::foretile;
use crate::types::image::{image, palette, color};
use crate::types::points::point_list;
use crate::types::spec_entry::spec_entry;
use crate::types::timage::trans_image;
use core::ffi::c_void;
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of_mut, null_mut};

const AUTOTILE_WIDTH: i32 = 6; // items.hpp
const AUTOTILE_HEIGHT: i32 = 3; // items.hpp
const SPEC_CHARACTER: i32 = 7; // specs.hpp

#[allow(clashing_extern_declarations)] // same ABI as the declarations in other ports
extern "C" {
    fn printf(fmt: *const u8, ...) -> i32;
    fn exit(code: i32) -> !;
    fn lbreak(msg: *const u8);
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z10load_imageP5bFILE"]
    fn load_image(fp: *mut bFILE) -> *mut image;
    #[link_name = "_Z10load_imageP10spec_entryP5bFILE"]
    fn load_image_spec(e: *mut spec_entry, fp: *mut bFILE) -> *mut image;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bfile_read_byte(this: *mut bFILE) -> u8;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5image6flip_xEv"]
    fn image_flip_x(this: *mut image);
    #[link_name = "_ZN5image8putpixelEssc"]
    fn image_putpixel(this: *mut image, x: i16, y: i16, color: i8);
    #[link_name = "_ZN11trans_image4sizeEv"]
    fn trans_image_size(this: *mut trans_image) -> i32;
    #[link_name = "_ZN7palette12find_closestEhhh"]
    fn palette_find_closest(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    #[link_name = "_ZN10point_listC1EP5bFILE"]
    fn point_list_ctor_file(this: *mut point_list, fp: *mut bFILE);
    #[link_name = "_ZN10point_listC1EhPh"]
    fn point_list_ctor_data(this: *mut point_list, how_many: u8, data: *mut u8);
    static mut pal: *mut palette; // loader2.c
    static mut color_table: *mut color_filter; // loader2.c
    static scale_mult: i32; // dev.c
    static scale_div: i32; // dev.c
}

/// point_list::size() (points.hpp, inline): 1+2*tot
#[inline(always)]
unsafe fn point_list_size(p: *const point_list) -> i32 {
    1 + 2 * ((*p).tot as i32)
}

/// boundary body shared by both constructors (items.c:6 and items.c:~95). `flip` selects the
/// copy constructor, whose vertical segments are tested with check_right instead of check_left.
#[allow(unused_assignments)] // skip_next = 0 at the top of the outer block is literal items.c
unsafe fn boundary_fill_inside(this: *mut boundary, flip: bool) {
    let tot = (*this).base.tot as i32;
    let data = (*this).base.data;
    let inside = (*this).inside;
    let mut i: i32 = 0;
    let mut point_on: *mut u8 = data;
    while i < tot - 1 {
        let x1 = *point_on as i32;
        point_on = point_on.add(1);
        let y1 = *point_on as i32;
        point_on = point_on.add(1);
        let x2 = *point_on as i32;
        let y2 = *point_on.add(1) as i32;

        let checkx = (x1 + x2) / 2;
        let checky = (y1 + y2) / 2;

        let mut segs_left: u8 = 0;
        let mut segs_right: u8 = 0;
        let mut segs_down: u8 = 0;
        let mut skip_next: i32 = 0;
        let mut check_left: i32 = 0;
        let mut check_right: i32 = 0;
        let mut check_down: i32 = 0;

        if y1 == y2 {
            check_down = 1;
        } else if x1 == x2 {
            if flip {
                check_right = 1;
            } else {
                check_left = 1;
            }
        } else {
            check_down = 1;
            if x1 < x2 {
                if y1 < y2 {
                    check_left = 1;
                } else {
                    check_right = 1;
                }
            } else if y1 < y2 {
                check_right = 1;
            } else {
                check_left = 1;
            }
        }

        // maxy of items.c is computed but never used
        let maxx = if x1 > x2 { x1 } else { x2 };
        let minx = if x1 < x2 { x1 } else { x2 };
        let miny = if y1 < y2 { y1 } else { y2 };

        if skip_next != 0 {
            skip_next = 0;
        } else {
            let mut j: i32 = 0;
            let mut point2: *mut u8 = data;
            while j < tot - 1 {
                if skip_next != 0 {
                    skip_next = 0;
                } else if j != i {
                    // make sure we are not looking at ourself
                    let xp1 = *point2 as i32;
                    let yp1 = *point2.add(1) as i32;
                    let xp2 = *point2.add(2) as i32;
                    let yp2 = *point2.add(3) as i32;

                    if (checkx >= xp1 && checkx <= xp2) || (checkx >= xp2 && checkx <= xp1) {
                        if check_down != 0 && (yp1 > miny && yp2 > miny) {
                            segs_down = segs_down.wrapping_add(1);
                        }
                        if checkx == xp2 {
                            skip_next = 1;
                        }
                    } else if (checky >= yp1 && checky <= yp2) || (checky >= yp2 && checky <= yp1) {
                        if check_left != 0 && xp1 < maxx && xp2 < maxx {
                            segs_left = segs_left.wrapping_add(1);
                        }
                        if check_right != 0 && xp1 > minx && xp2 > minx {
                            segs_right = segs_right.wrapping_add(1);
                        }
                        if checky == yp2 {
                            skip_next = 1;
                        }
                    }
                }
                j += 1;
                point2 = point2.add(2);
            }
        }
        if check_down == 0 {
            segs_down = 1;
        }
        if check_right == 0 {
            segs_right = 1;
        }
        if check_left == 0 {
            segs_left = 1;
        }

        *inside.add(i as usize) = (!((segs_left & 1) != 0 && (segs_right & 1) != 0 && (segs_down & 1) != 0)) as u8;
        i += 1;
    }
}

/// `boundary::boundary(bFILE *fp, char *er_name) : point_list(fp)` body  // items.c:6
#[export_name = "_ZN8boundaryC2EP5bFILEPc"]
pub unsafe extern "C" fn abuse_boundary_ctor_file(this: *mut boundary, fp: *mut bFILE, er_name: *const u8) {
    point_list_ctor_file(this as *mut point_list, fp); // base: point_list(fp)
    let tot = (*this).base.tot as i32;
    let data = (*this).base.data;
    if tot != 0 {
        if !(*data.add(0) == *data.add(((tot - 1) * 2) as usize) && *data.add(1) == *data.add((tot * 2 - 1) as usize)) {
            printf(b"%s : Endpoints of foretile do not match start points\n\0".as_ptr(), er_name);
            exit(0);
        }
        (*this).inside = jmalloc(tot, b"Boundary point list\0".as_ptr()) as *mut u8;
    }
    boundary_fill_inside(this, false);
}

/// `boundary::boundary(boundary *p) : point_list(p->tot,p->data)` body  // items.c:~95
#[export_name = "_ZN8boundaryC2EPS_"]
pub unsafe extern "C" fn abuse_boundary_ctor_flip(this: *mut boundary, p: *mut boundary) {
    point_list_ctor_data(this as *mut point_list, (*p).base.tot, (*p).base.data); // base: point_list(p->tot, p->data)
    let tot = (*this).base.tot as i32;
    if tot != 0 {
        (*this).inside = jmalloc(tot, b"Boundary point list\0".as_ptr()) as *mut u8;
    } else {
        (*this).inside = null_mut();
    }
    boundary_fill_inside(this, true);
}

/// `backtile::backtile(bFILE *fp)`  // items.c:~150
#[export_name = "_ZN8backtileC2EP5bFILE"]
pub unsafe extern "C" fn abuse_backtile_ctor_file(this: *mut backtile, fp: *mut bFILE) {
    (*this).im = load_image(fp);
    (*this).next = bfile_read_short(fp);
}

/// `backtile::backtile(spec_entry *e, bFILE *fp)`  // items.c:~155
#[export_name = "_ZN8backtileC2EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn abuse_backtile_ctor_spec(this: *mut backtile, e: *mut spec_entry, fp: *mut bFILE) {
    (*this).im = load_image_spec(e, fp);
    (*this).next = bfile_read_short(fp);
}

/// `foretile::foretile(bFILE *fp)`  // items.c:~160
#[export_name = "_ZN8foretileC2EP5bFILE"]
pub unsafe extern "C" fn abuse_foretile_ctor_file(this: *mut foretile, fp: *mut bFILE) {
    let img = load_image(fp);

    // the micro image of the fore tile: average the colour values of each 2 x 2-ish cell
    let w = (*img).w as i32;
    let h = (*img).h as i32;
    let mut r = [0i32; (AUTOTILE_WIDTH * AUTOTILE_HEIGHT) as usize];
    let mut g = [0i32; (AUTOTILE_WIDTH * AUTOTILE_HEIGHT) as usize];
    let mut b = [0i32; (AUTOTILE_WIDTH * AUTOTILE_HEIGHT) as usize];
    let mut t = [0i32; (AUTOTILE_WIDTH * AUTOTILE_HEIGHT) as usize];

    if pal.is_null() {
        lbreak(b"Palette has no been defined\nuse load_palette before load_tiles\0".as_ptr());
        exit(0);
    }

    if color_table.is_null() {
        lbreak(b"color filter has no been defined\nuse load_color_filter before load_tiles\0".as_ptr());
        exit(0);
    }

    let mut y: i32 = 0;
    while y < h {
        let mut sl: *mut u8 = (*img).data.offset((y.wrapping_mul(w)) as isize);
        let mut x: i32 = 0;
        while x < w {
            let l = (y * AUTOTILE_HEIGHT / h) * AUTOTILE_WIDTH + x * AUTOTILE_WIDTH / w;
            let c: color = *(*pal).pal.add(*sl as usize);
            r[l as usize] += c.red as i32;
            g[l as usize] += c.green as i32;
            b[l as usize] += c.blue as i32;
            t[l as usize] += 1;
            x += 1;
            sl = sl.add(1);
        }
        y += 1;
    }

    (*this).micro_image = abuse_new_image(AUTOTILE_WIDTH as i16, AUTOTILE_HEIGHT as i16);

    let mut l: i32 = 0;
    while l < AUTOTILE_WIDTH * AUTOTILE_HEIGHT {
        let li = l as usize;
        let cr = (r[li] / (t[li] * 4 / 5)) >> 3;
        let cg = (g[li] / (t[li] * 4 / 5)) >> 3;
        let cb = (b[li] / (t[li] * 4 / 5)) >> 3;
        // color_filter::lookup_color (filter.hpp, inline)
        let ct = (*color_table).color_table;
        let color = *ct.offset((cr * 32 * 32 + cg * 32 + cb) as isize);
        image_putpixel((*this).micro_image, (l % AUTOTILE_WIDTH) as i16, (l / AUTOTILE_WIDTH) as i16, color as i8);
        l += 1;
    }

    (*this).im = abuse_new_trans_image(img, b"foretile\0".as_ptr());
    abuse_items_delete_image(img);

    (*this).next = bfile_read_short(fp);
    bfile_read(fp, addr_of_mut!((*this).damage) as *mut c_void, 1);

    (*this).points = abuse_items_new_boundary(fp, b"foretile boundry\0".as_ptr());
}

/// `int figure::size()`  // items.c:~250
#[export_name = "_ZN6figure4sizeEv"]
pub unsafe extern "C" fn abuse_figure_size(this: *mut figure) -> i32 {
    let f = &*this;
    let s = (trans_image_size(f.forward) as u32)
        .wrapping_add(trans_image_size(f.backward) as u32)
        .wrapping_add(point_list_size(f.hit as *const point_list) as u32)
        .wrapping_add(point_list_size(f.f_damage as *const point_list) as u32)
        .wrapping_add(point_list_size(f.b_damage as *const point_list) as u32)
        .wrapping_add(size_of::<figure>() as u32);
    s as i32
}

/// `figure::figure(bFILE *fp, int type)`  // items.c:~262
#[export_name = "_ZN6figureC2EP5bFILEi"]
pub unsafe extern "C" fn abuse_figure_ctor(this: *mut figure, fp: *mut bFILE, type_: i32) {
    let im = load_image(fp);
    (*this).forward = abuse_new_trans_image(im, b"figure data\0".as_ptr()) as *mut trans_image;
    image_flip_x(im);
    (*this).backward = abuse_new_trans_image(im, b"figure backward data\0".as_ptr());
    abuse_items_delete_image(im);

    bfile_read(fp, addr_of_mut!((*this).hit_damage) as *mut c_void, 1);

    bfile_read(fp, addr_of_mut!((*this).xcfg) as *mut c_void, 1);
    (*this).xcfg = (((*this).xcfg as i32).wrapping_mul(scale_mult) / scale_div) as u8;

    if type_ == SPEC_CHARACTER {
        // point_list p(fp); advance=0;  -- ~point_list() runs at the end of the block
        let mut p = MaybeUninit::<point_list>::uninit();
        point_list_ctor_file(p.as_mut_ptr(), fp);
        (*this).advance = 0;
        if (*p.as_ptr()).tot != 0 {
            jfree((*p.as_ptr()).data as *mut c_void);
        }
    } else {
        (*this).advance = bfile_read_byte(fp) as i8;
    }

    (*this).f_damage = abuse_items_new_boundary(fp, b"fig bound\0".as_ptr()) as *mut c_void;
    (*this).b_damage = abuse_items_new_boundary_copy((*this).f_damage as *mut boundary) as *mut c_void;
    (*this).hit = abuse_items_new_point_list(fp) as *mut c_void;
}

/// `char_tint::char_tint(bFILE *fp)`  // items.c:~300
#[export_name = "_ZN9char_tintC2EP5bFILE"]
pub unsafe extern "C" fn abuse_char_tint_ctor(this: *mut char_tint, fp: *mut bFILE) {
    let p = abuse_items_new_palette(fp);
    let mut t: *mut u8 = (*this).data.as_mut_ptr();
    let mut p_addr: *mut u8 = (*p).pal as *mut u8;
    for _i in 0..256 {
        *t = palette_find_closest(pal, *p_addr, *p_addr.add(1), *p_addr.add(2)) as u8;
        t = t.add(1);
        p_addr = p_addr.add(3);
    }
    abuse_items_delete_palette(p);
}

#[export_name = "_ZN8boundaryC1EP5bFILEPc"]
pub unsafe extern "C" fn boundary_ctor_file_c1(this: *mut boundary, fp: *mut bFILE, er_name: *const u8) {
    abuse_boundary_ctor_file(this, fp, er_name)
}

#[export_name = "_ZN8boundaryC1EPS_"]
pub unsafe extern "C" fn boundary_ctor_flip_c1(this: *mut boundary, p: *mut boundary) {
    abuse_boundary_ctor_flip(this, p)
}

#[export_name = "_ZN8backtileC1EP5bFILE"]
pub unsafe extern "C" fn backtile_ctor_file_c1(this: *mut backtile, fp: *mut bFILE) {
    abuse_backtile_ctor_file(this, fp)
}

#[export_name = "_ZN8backtileC1EP10spec_entryP5bFILE"]
pub unsafe extern "C" fn backtile_ctor_spec_c1(this: *mut backtile, e: *mut spec_entry, fp: *mut bFILE) {
    abuse_backtile_ctor_spec(this, e, fp)
}

#[export_name = "_ZN8foretileC1EP5bFILE"]
pub unsafe extern "C" fn foretile_ctor_file_c1(this: *mut foretile, fp: *mut bFILE) {
    abuse_foretile_ctor_file(this, fp)
}

#[export_name = "_ZN6figureC1EP5bFILEi"]
pub unsafe extern "C" fn figure_ctor_c1(this: *mut figure, fp: *mut bFILE, type_: i32) {
    abuse_figure_ctor(this, fp, type_)
}

#[export_name = "_ZN9char_tintC1EP5bFILE"]
pub unsafe extern "C" fn char_tint_ctor_c1(this: *mut char_tint, fp: *mut bFILE) {
    abuse_char_tint_ctor(this, fp)
}

extern "C" {
    #[link_name = "_ZN8boundaryC1EP5bFILEPc"]
    fn boundary_ctor_c1_file(this: *mut c_void, fp: *mut bFILE, er_name: *mut u8);
    #[link_name = "_ZN8boundaryC1EPS_"]
    fn boundary_ctor_c1_copy(this: *mut c_void, p: *mut boundary);
    #[link_name = "_ZN7paletteC1EP5bFILE"]
    fn palette_ctor_c1_file(this: *mut c_void, fp: *mut bFILE);
}

/// `new point_list(fp)` (formerly shim/common/tramp_items.cc).
unsafe fn abuse_items_new_point_list(fp: *mut bFILE) -> *mut point_list {
    let p = crate::ports::jmalloc::operator_new(size_of::<point_list>() as u32) as *mut point_list;
    point_list_ctor_file(p, fp);
    p
}
/// `new boundary(fp, er_name)`.
unsafe fn abuse_items_new_boundary(fp: *mut bFILE, er_name: *const u8) -> *mut boundary {
    let p = crate::ports::jmalloc::operator_new(size_of::<boundary>() as u32);
    boundary_ctor_c1_file(p, fp, er_name as *mut u8);
    p as *mut boundary
}
/// `new boundary(p)` (copy).
unsafe fn abuse_items_new_boundary_copy(src: *mut boundary) -> *mut boundary {
    let p = crate::ports::jmalloc::operator_new(size_of::<boundary>() as u32);
    boundary_ctor_c1_copy(p, src);
    p as *mut boundary
}
/// `new palette(fp)`.
unsafe fn abuse_items_new_palette(fp: *mut bFILE) -> *mut palette {
    let p = crate::ports::jmalloc::operator_new(size_of::<palette>() as u32);
    palette_ctor_c1_file(p, fp);
    p as *mut palette
}
/// `delete im` on an image: its deleting destructor (vtable slot 2).
unsafe fn abuse_items_delete_image(im: *mut image) {
    if !im.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im as *mut c_void, 2)(im as *mut c_void) }
}
/// `delete p` on a palette: its deleting destructor.
unsafe fn abuse_items_delete_palette(p: *mut palette) {
    if !p.is_null() { crate::ports::palette::palette_d0(p as *mut c_void) }
}

// ---- deletes of items.hpp's classes (formerly shim/common/tramp_cache.cc: `delete f` on figure and foretile).
// Each is the C++ inline destructor body in member order, then operator delete. A NULL member is a no-op for
// `delete`, as in C++. trans_image is not virtual (fonts.rs); image is, and goes through its deleting destructor.

/// `delete p` on a point_list: ~point_list() { if (tot) jfree(data); }
unsafe fn point_list_delete(p: *mut point_list) {
    if p.is_null() {
        return;
    }
    if (*p).tot != 0 {
        jfree((*p).data as *mut c_void);
    }
    crate::ports::jmalloc::operator_delete(p as *mut c_void);
}

/// `delete b` on a boundary: ~boundary() { if (tot) jfree(inside); }, then ~point_list() frees data, then operator delete.
unsafe fn boundary_delete(b: *mut boundary) {
    if b.is_null() {
        return;
    }
    if (*b).base.tot != 0 {
        jfree((*b).inside as *mut c_void);
        jfree((*b).base.data as *mut c_void);
    }
    crate::ports::jmalloc::operator_delete(b as *mut c_void);
}

/// `delete im` for an image (virtual: its deleting destructor, vtable slot 2).
unsafe fn image_delete(im: *mut c_void) {
    if !im.is_null() {
        crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut c_void)>(im, 2)(im)
    }
}

/// `delete f` on a figure: ~figure() deletes forward, backward, hit, f_damage, b_damage; then operator delete.
#[no_mangle]
pub unsafe extern "C" fn abuse_cache_delete_figure(f: *mut figure) {
    if f.is_null() {
        return;
    }
    crate::ports::fonts::abuse_delete_trans_image((*f).forward as *mut crate::types::timage::trans_image);
    crate::ports::fonts::abuse_delete_trans_image((*f).backward as *mut crate::types::timage::trans_image);
    point_list_delete((*f).hit as *mut point_list);
    boundary_delete((*f).f_damage as *mut boundary);
    boundary_delete((*f).b_damage as *mut boundary);
    crate::ports::jmalloc::operator_delete(f as *mut c_void);
}

/// `delete f` on a foretile: ~foretile() deletes im, points, micro_image; then operator delete.
#[no_mangle]
pub unsafe extern "C" fn abuse_cache_delete_foretile(f: *mut foretile) {
    if f.is_null() {
        return;
    }
    crate::ports::fonts::abuse_delete_trans_image((*f).im as *mut crate::types::timage::trans_image);
    boundary_delete((*f).points as *mut boundary);
    image_delete((*f).micro_image as *mut c_void);
    crate::ports::jmalloc::operator_delete(f as *mut c_void);
}
