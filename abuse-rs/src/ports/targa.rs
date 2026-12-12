//! imlib/targa.c -- literal port.
use crate::types::bfile::bFILE;
use crate::types::image::{image, palette};

extern "C" {
    #[link_name = "_Z9open_filePcS_"]
    fn open_file(filename: *mut i8, mode: *mut i8) -> *mut bFILE;
    #[link_name = "_ZN5bFILE10read_shortEv"]
    fn bfile_read_short(this: *mut bFILE) -> u16;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut u8, count: u32) -> i32;
    #[link_name = "_ZN5bFILE9read_byteEv"]
    fn bfile_read_byte(this: *mut bFILE) -> u8;
    #[link_name = "_ZN7palette17find_closest_non0Ehhh"]
    fn palette_find_closest_non0(this: *mut palette, r: u8, g: u8, b: u8) -> i32;
    fn abuse_bfile_open_failure(f: *mut bFILE) -> i32;
    fn abuse_bfile_delete(f: *mut bFILE);
    fn abuse_new_image(w: i16, h: i16) -> *mut image;
}

// image::scan_line(short y) is inline: data+y*w
#[inline(always)]
unsafe fn scan_line(im: *mut image, y: i32) -> *mut u8 {
    (*im).data.offset(((y as i16 as i32).wrapping_mul((*im).w as i32)) as isize)
}

/// `image *load_targa(char *filename, palette *pal)`  // targa.c:4
#[export_name = "_Z10load_targaPcP7palette"]
pub unsafe extern "C" fn load_targa(filename: *mut i8, pal: *mut palette) -> *mut image {
    let fp = open_file(filename, b"rb\0".as_ptr() as *mut i8);
    if fp.is_null() {
        return core::ptr::null_mut();
    }
    if abuse_bfile_open_failure(fp) != 0 {
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }

    let _id = bfile_read_byte(fp);
    let color_map = bfile_read_byte(fp);
    let im_type = bfile_read_byte(fp);

    if color_map != 0 {
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }
    if !(im_type == 2 || im_type == 10) {
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }

    bfile_read_short(fp);
    bfile_read_short(fp);
    bfile_read_byte(fp);

    bfile_read_short(fp);
    bfile_read_short(fp);

    let w = bfile_read_short(fp) as i32;
    let h = bfile_read_short(fp) as i32;
    let bpp = bfile_read_byte(fp);
    let _im_des = bfile_read_byte(fp);

    if bpp != 32 {
        abuse_bfile_delete(fp);
        return core::ptr::null_mut();
    }

    let im = abuse_new_image(w as i16, h as i16);

    let mut bgra = [0u8; 4];
    let mut lr: u8 = 0;
    let mut lg: u8 = 0;
    let mut lb: u8 = 0;
    let mut ll: u8 = 0;
    let mut lc: u8 = 0;

    if im_type == 10 {
        let mut y = 0i32;
        while y < h {
            let mut sl = scan_line(im, h.wrapping_sub(y).wrapping_sub(1));
            let mut x = 0i32;
            while x < w {
                let mut ctrl = bfile_read_byte(fp);
                if ctrl & 0x80 != 0 {
                    bfile_read(fp, bgra.as_mut_ptr(), 4);
                    ctrl &= !0x80;
                    ctrl = ctrl.wrapping_add(1);
                    let c: u8;
                    if bgra[3] != 0 {
                        if ll != 0 && lr == bgra[2] && lg == bgra[1] && lb == bgra[0] {
                            c = lc;
                        } else {
                            c = palette_find_closest_non0(pal, bgra[2], bgra[1], bgra[0]) as u8;
                            lr = bgra[2];
                            lg = bgra[1];
                            lb = bgra[0];
                            lc = c;
                            ll = 1;
                        }
                    } else {
                        c = 0;
                    }
                    // while (ctrl--)
                    loop {
                        let t = ctrl;
                        ctrl = ctrl.wrapping_sub(1);
                        if t == 0 {
                            break;
                        }
                        *sl = c;
                        sl = sl.add(1);
                        x = x.wrapping_add(1);
                    }
                } else {
                    ctrl = ctrl.wrapping_add(1);
                    loop {
                        let t = ctrl;
                        ctrl = ctrl.wrapping_sub(1);
                        if t == 0 {
                            break;
                        }
                        bfile_read(fp, bgra.as_mut_ptr(), 4);
                        let c: u8 = if bgra[3] != 0 {
                            palette_find_closest_non0(pal, bgra[2], bgra[1], bgra[0]) as u8
                        } else {
                            0
                        };
                        *sl = c;
                        sl = sl.add(1);
                        x = x.wrapping_add(1);
                    }
                }
            }
            y += 1;
        }
    }

    abuse_bfile_delete(fp);
    im
}
