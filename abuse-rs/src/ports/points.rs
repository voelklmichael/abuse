//! abuse/src/points.c -- literal port (point_list ctors/save; class layout via shim forwards).
use core::ffi::c_void;
use crate::types::bfile::bFILE;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_ZN5bFILE4readEPvj"]
    fn bfile_read(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    #[link_name = "_ZN5bFILE5writeEPvj"]
    fn bfile_write(this: *mut bFILE, buf: *mut c_void, count: u32) -> i32;
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    static scale_mult: i32;
    static scale_div: i32;
}

/// point_list { unsigned char tot; unsigned char *data; }
#[repr(C)]
pub struct point_list {
    pub tot: u8,
    pub data: *mut u8,
}

// points.c:8  point_list::point_list(unsigned char how_many, unsigned char *Data)
#[no_mangle]
pub unsafe extern "C" fn abuse_point_list_ctor_data(this: *mut point_list, how_many: u8, data_in: *mut u8) {
    (*this).tot = how_many;
    if (*this).tot != 0 {
        (*this).data = jmalloc((how_many as i32).wrapping_mul(2), b"point list\0".as_ptr()) as *mut u8;
        memcpy((*this).data as *mut c_void, data_in as *const c_void, ((*this).tot as i32).wrapping_mul(2) as usize);
    } else {
        (*this).data = core::ptr::null_mut();
    }
}

// points.c:18  point_list::point_list(bFILE *fp)
#[no_mangle]
pub unsafe extern "C" fn abuse_point_list_ctor_file(this: *mut point_list, fp: *mut bFILE) {
    bfile_read(fp, core::ptr::addr_of_mut!((*this).tot) as *mut c_void, 1);
    if (*this).tot != 0 {
        (*this).data = jmalloc(((*this).tot as i32).wrapping_mul(2), b"point list : loaded\0".as_ptr()) as *mut u8;
        bfile_read(fp, (*this).data as *mut c_void, ((*this).tot as i32).wrapping_mul(2) as u32);
        let mut i: i32 = 0;
        while i < ((*this).tot as i32) * 2 {
            let p = (*this).data.add(i as usize);
            *p = ((*p as i32).wrapping_mul(scale_mult) / scale_div) as u8;
            i += 1;
        }
    } else {
        (*this).data = core::ptr::null_mut();
    }
}

// points.c:33  void point_list::save(bFILE *fp)
#[export_name = "_ZN10point_list4saveEP5bFILE"]
pub unsafe extern "C" fn point_list_save(this: *mut point_list, fp: *mut bFILE) {
    bfile_write(fp, core::ptr::addr_of_mut!((*this).tot) as *mut c_void, 1);
    if (*this).tot != 0 {
        bfile_write(fp, (*this).data as *mut c_void, ((*this).tot as i32).wrapping_mul(2) as u32);
    }
}

// ---- Itanium entry points and globals for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN10point_listC2EhPh"]
pub unsafe extern "C" fn point_list_ctor_data_c2(this: *mut point_list, how_many: u8, data: *mut u8) {
    abuse_point_list_ctor_data(this, how_many, data)
}
#[export_name = "_ZN10point_listC1EhPh"]
pub unsafe extern "C" fn point_list_ctor_data_c1(this: *mut point_list, how_many: u8, data: *mut u8) {
    abuse_point_list_ctor_data(this, how_many, data)
}
#[export_name = "_ZN10point_listC2EP5bFILE"]
pub unsafe extern "C" fn point_list_ctor_file_c2(this: *mut point_list, fp: *mut bFILE) {
    abuse_point_list_ctor_file(this, fp)
}
#[export_name = "_ZN10point_listC1EP5bFILE"]
pub unsafe extern "C" fn point_list_ctor_file_c1(this: *mut point_list, fp: *mut bFILE) {
    abuse_point_list_ctor_file(this, fp)
}
