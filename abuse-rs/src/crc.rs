//! abuse/src/crc.c -- literal port.
use core::ffi::c_void;

#[repr(C)]
pub struct bFILE {
    _opaque: [u8; 0],
}

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE4seekEli"]
    fn bfile_seek(this: *mut bFILE, offset: i32, whence: i32) -> i32;
    #[link_name = "_ZN5bFILE4tellEv"]
    fn bfile_tell(this: *mut bFILE) -> i32;
    /// shim: virtual bFILE::file_size()
    fn abuse_bfile_file_size(this: *mut bFILE) -> i32;
}

/// `unsigned short calc_crc(unsigned char *buf, long len)`
#[export_name = "_Z8calc_crcPhl"]
pub unsafe extern "C" fn calc_crc(mut buf: *const u8, mut len: i32) -> u16 {
    let (mut c1, mut c2) = (0u8, 0u8);
    while len != 0 {
        len = len.wrapping_sub(1);
        c1 = c1.wrapping_add(*buf);
        c2 = c2.wrapping_add(c1);
        buf = buf.add(1);
    }
    ((c2 as u16) << 8) | c1 as u16
}

/// `ulong crc_file(bFILE *fp)`
#[export_name = "_Z8crc_fileP5bFILE"]
pub unsafe extern "C" fn crc_file(fp: *mut bFILE) -> u32 {
    let (mut crc1, mut crc2, mut crc3, mut crc4) = (0u8, 0u8, 0u8, 0u8);
    let size: i32 = 0x1000;
    let buffer = jmalloc(size, b"crc_buffer\0".as_ptr()) as *mut u8;
    let mut l = abuse_bfile_file_size(fp);
    let cur_pos = bfile_tell(fp);
    bfile_seek(fp, 0, 0);
    while l != 0 {
        let mut nr = bfile_read(fp, buffer as *mut c_void, size as u32);
        if nr == 0 {
            l = 0;
        } else {
            l = l.wrapping_sub(nr);
            let mut c = buffer;
            while nr != 0 {
                crc1 = crc1.wrapping_add(*c);
                crc2 = crc2.wrapping_add(crc1);
                crc3 = crc3.wrapping_add(crc2);
                crc4 = crc4.wrapping_add(crc3);
                nr -= 1;
                c = c.add(1);
            }
        }
    }
    bfile_seek(fp, cur_pos, 0);
    jfree(buffer as *mut c_void);
    (crc1 as u32) | ((crc2 as u32) << 8) | ((crc3 as u32) << 16) | ((crc4 as u32) << 24)
}
