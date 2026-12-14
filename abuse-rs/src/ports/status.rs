//! imlib/status.c -- literal port (ctor/vtable/forwarders live in shim/status.cc).
use crate::types::text_status_manager::text_status_manager;
use core::ffi::c_void;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(format: *const u8, ...);
    #[link_name = "_Znwj"]
    fn operator_new(n: u32) -> *mut c_void;
    #[link_name = "_ZdlPv"]
    fn operator_delete(p: *mut c_void);
    fn strcpy(d: *mut u8, s: *const u8) -> *mut u8;
    fn strlen(s: *const u8) -> usize;
    fn sprintf(s: *mut u8, fmt: *const u8, ...) -> i32;
}

/// `status_manager *stat_man=NULL;`  (status.c:5)
#[no_mangle]
pub static mut stat_man: *mut c_void = core::ptr::null_mut();

/// class text_status_node (status.c:7)
#[repr(C)]
pub struct text_status_node {
    pub name: *mut u8,
    pub next: *mut text_status_node,
    pub show: *mut c_void, // visual_object*, no virtual dtor: delete == operator delete
    pub last_update: i32,
}

// status.c:15 ctor
unsafe fn node_new(name: *mut u8, show: *mut c_void, next: *mut text_status_node) -> *mut text_status_node {
    let n = operator_new(core::mem::size_of::<text_status_node>() as u32) as *mut text_status_node;
    let m = jmalloc(strlen(name) as i32 + 1, b"status name\0".as_ptr()) as *mut u8;
    (*n).name = strcpy(m, name);
    (*n).show = show;
    (*n).next = next;
    (*n).last_update = 0;
    n
}

// status.c:20 dtor + delete
unsafe fn node_delete(p: *mut text_status_node) {
    jfree((*p).name as *mut c_void);
    if !(*p).show.is_null() {
        operator_delete((*p).show);
    }
    operator_delete(p as *mut c_void);
}

// status.c:25  text_status_manager::text_status_manager(): vptr first, then the body
#[export_name = "_ZN19text_status_managerC2Ev"]
pub unsafe extern "C" fn abuse_status_ctor(t: *mut text_status_manager) {
    (*t).vptr = STATUS_VT.vptr();
    (*t).first = core::ptr::null_mut();
    (*t).level = 0;
}

// status.c:31
#[export_name = "_ZN19text_status_manager4pushEPcP11visual_object"]
pub unsafe extern "C" fn abuse_status_push(t: *mut text_status_manager, name: *mut u8, show: *mut c_void) {
    (*t).level = (*t).level.wrapping_add(1);
    (*t).first = node_new(name, show, (*t).first as *mut text_status_node) as *mut u8;
}

// status.c:37
#[export_name = "_ZN19text_status_manager6updateEi"]
pub unsafe extern "C" fn abuse_status_update(t: *mut text_status_manager, percentage: i32) {
    let first = (*t).first as *mut text_status_node;
    if (*t).level == 1 && percentage.wrapping_sub((*first).last_update) > 4 {
        let mut s = [0u8; 256];
        let sp = s.as_mut_ptr();
        (*first).last_update = percentage;
        sprintf(sp, b"\r%s [\0".as_ptr(), (*first).name);
        let len: i8 = strlen(sp) as i8;
        let t = percentage.wrapping_mul(40) / 100;
        let mut i: i32 = 0;
        while i < t {
            *sp.offset((len as i32).wrapping_add(i) as isize) = b'.';
            i = i.wrapping_add(1);
        }
        while i < 40 {
            *sp.offset((len as i32).wrapping_add(i) as isize) = b' ';
            i = i.wrapping_add(1);
        }
        *sp.offset((len as i32).wrapping_add(i) as isize) = b']';
        i = i.wrapping_add(1);
        *sp.offset((len as i32).wrapping_add(i) as isize) = 0;
        dprintf(b"%s\0".as_ptr(), sp);
    }
}

// status.c:55
#[export_name = "_ZN19text_status_manager3popEv"]
pub unsafe extern "C" fn abuse_status_pop(t: *mut text_status_manager) {
    if (*t).level == 1 {
        dprintf(b"\n\0".as_ptr());
    }
    (*t).level = (*t).level.wrapping_sub(1);
    let p = (*t).first as *mut text_status_node;
    (*t).first = (*p).next as *mut u8;
    node_delete(p);
}

// ---- vtable of text_status_manager (status.hpp): status_manager has no virtual dtor, so the slots are
// push, update, pop, force_display (the inline `{ ; }` default). No typeinfo (-fno-rtti).
#[repr(C)]
pub struct StatusVt {
    pub off_to_top: isize,
    pub typeinfo: *const c_void,
    pub push: unsafe extern "C" fn(*mut c_void, *mut u8, *mut c_void),
    pub update: unsafe extern "C" fn(*mut c_void, i32),
    pub pop: unsafe extern "C" fn(*mut c_void),
    pub force_display: unsafe extern "C" fn(*mut c_void),
}
unsafe impl Sync for StatusVt {}
impl StatusVt {
    pub fn vptr(&'static self) -> *const c_void {
        (self as *const StatusVt as *const u8).wrapping_add(8) as *const c_void
    }
}

unsafe extern "C" fn status_push_slot(this: *mut c_void, name: *mut u8, show: *mut c_void) {
    abuse_status_push(this as *mut text_status_manager, name, show);
}
unsafe extern "C" fn status_update_slot(this: *mut c_void, percentage: i32) {
    abuse_status_update(this as *mut text_status_manager, percentage);
}
unsafe extern "C" fn status_pop_slot(this: *mut c_void) {
    abuse_status_pop(this as *mut text_status_manager);
}
unsafe extern "C" fn status_force_display_slot(_this: *mut c_void) {}

static STATUS_VT: StatusVt = StatusVt {
    off_to_top: 0,
    typeinfo: core::ptr::null(),
    push: status_push_slot,
    update: status_update_slot,
    pop: status_pop_slot,
    force_display: status_force_display_slot,
};

#[export_name = "_ZN19text_status_managerC1Ev"]
pub unsafe extern "C" fn abuse_status_ctor_c1(t: *mut text_status_manager) {
    abuse_status_ctor(t)
}
