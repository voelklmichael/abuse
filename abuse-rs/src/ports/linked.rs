//! imlib/linked.c -- literal port.
use crate::types::linked::{linked_list, linked_node};

/// virtual linked_node::compare(void*, int) (vtable slot 0). Formerly shim/common/tramp_linked.cc.
pub(crate) unsafe fn abuse_linked_node_compare(p: *mut linked_node, n1: *mut linked_node, field: i32) -> i32 {
    crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>(p as *mut core::ffi::c_void, 0)(p as *mut core::ffi::c_void, n1 as *mut core::ffi::c_void, field)
}
/// `delete p` on a linked_node: virtual deleting destructor (slot 2); null is a no-op.
pub(crate) unsafe fn abuse_linked_node_delete(p: *mut linked_node) {
    if !p.is_null() { crate::ports::fileman::vfn::<unsafe extern "C" fn(*mut core::ffi::c_void)>(p as *mut core::ffi::c_void, 2)(p as *mut core::ffi::c_void) }
}

#[inline(always)]
unsafe fn next(p: *mut linked_node) -> *mut linked_node { (*p).nextp }
#[inline(always)]
unsafe fn last(p: *mut linked_node) -> *mut linked_node { (*p).lastp }
#[inline(always)]
unsafe fn set_next(p: *mut linked_node, q: *mut linked_node) { (*p).nextp = q; }
#[inline(always)]
unsafe fn set_last(p: *mut linked_node, q: *mut linked_node) { (*p).lastp = q; }

/// `int linked_list::unlink(linked_node *p)`  // linked.c:9
#[export_name = "_ZN11linked_list6unlinkEP11linked_node"]
pub unsafe extern "C" fn linked_list_unlink(this: *mut linked_list, p: *mut linked_node) -> i32 {
    let l = &mut *this;
    if !l.fn_.is_null() {
        if l.fn_ == p {
            set_next(last(l.fn_), next(l.fn_));
            set_last(next(l.fn_), last(l.fn_));
            if next(l.fn_) == l.fn_ {
                l.fn_ = core::ptr::null_mut();
                l.cn = core::ptr::null_mut();
            } else {
                l.fn_ = next(p);
            }
            l.nn = l.nn.wrapping_sub(1);
            return 1;
        } else {
            let mut q = next(l.fn_);
            while q != p && q != l.fn_ {
                q = next(q);
            }
            if q != l.fn_ {
                set_next(last(q), next(q));
                set_last(next(q), last(q));
                l.nn = l.nn.wrapping_sub(1);
                return 1;
            }
        }
    }
    0
}

/// `linked_list::~linked_list()` body, called from shim  // linked.c:42
#[no_mangle]
pub unsafe extern "C" fn abuse_linked_list_dtor(this: *mut linked_list) {
    let l = &mut *this;
    if !l.fn_.is_null() {
        set_next(last(l.fn_), core::ptr::null_mut());
    }
    while !l.fn_.is_null() {
        l.cn = next(l.fn_);
        abuse_linked_node_delete(l.fn_);
        l.fn_ = l.cn;
    }
    l.cn = core::ptr::null_mut();
    l.nn = 0;
}

/// `int linked_list::node_number(linked_node *p)`  // linked.c:58
#[export_name = "_ZN11linked_list11node_numberEP11linked_node"]
pub unsafe extern "C" fn linked_list_node_number(this: *mut linked_list, mut p: *mut linked_node) -> i32 {
    let mut x: i32 = 1;
    while p != (*this).fn_ {
        x = x.wrapping_add(1);
        p = last(p);
    }
    x
}

/// `linked_node *linked_list::get_node(int x)`  // linked.c:70
#[export_name = "_ZN11linked_list8get_nodeEi"]
pub unsafe extern "C" fn linked_list_get_node(this: *mut linked_list, mut x: i32) -> *mut linked_node {
    let mut p = (*this).fn_;
    loop {
        let old = x;
        x = x.wrapping_sub(1);
        if old == 1 {
            break;
        }
        p = next(p);
    }
    p
}

/// `void linked_list::add_end(linked_node *p)`  // linked.c:80
#[export_name = "_ZN11linked_list7add_endEP11linked_node"]
pub unsafe extern "C" fn linked_list_add_end(this: *mut linked_list, p: *mut linked_node) {
    let l = &mut *this;
    l.nn = l.nn.wrapping_add(1);
    if l.fn_.is_null() {
        l.fn_ = p;
        set_next(l.fn_, l.fn_);
        set_last(l.fn_, l.fn_);
    } else {
        set_last(p, last(l.fn_));
        set_next(p, l.fn_);
        set_next(last(l.fn_), p);
        set_last(l.fn_, p);
    }
}

/// `void linked_list::add_front(linked_node *p)`  // linked.c:100
#[export_name = "_ZN11linked_list9add_frontEP11linked_node"]
pub unsafe extern "C" fn linked_list_add_front(this: *mut linked_list, p: *mut linked_node) {
    linked_list_add_end(this, p);
    (*this).fn_ = p;
}

/// `void linked_list::insert(linked_node *p)`  // linked.c:108
#[export_name = "_ZN11linked_list6insertEP11linked_node"]
pub unsafe extern "C" fn linked_list_insert(this: *mut linked_list, p: *mut linked_node) {
    let l = &mut *this;
    if l.fn_.is_null() || abuse_linked_node_compare(p, l.fn_, l.sortby as i32) > 0 {
        linked_list_add_front(this, p);
    } else if abuse_linked_node_compare(p, last(l.fn_), l.sortby as i32) <= 0 {
        linked_list_add_end(this, p);
    } else {
        l.nn = l.nn.wrapping_add(1);
        let mut q = l.fn_;
        while q != last(l.fn_) {
            q = next(q);
            if abuse_linked_node_compare(p, q, l.sortby as i32) > 0 {
                set_next(p, q);
                set_last(p, last(q));
                set_next(last(q), p);
                set_last(q, p);
                q = last(l.fn_);
            }
        }
    }
}

/// `linked_list::linked_list(linked_node *first)` body, called from shim  // linked.c:134
#[no_mangle]
pub unsafe extern "C" fn abuse_linked_list_ctor(this: *mut linked_list, first: *mut linked_node) {
    let l = &mut *this;
    l.fn_ = first;
    l.cn = first;
    l.sortby = 1;
    l.nn = 0;
    if !first.is_null() {
        l.cn = first;
        let mut prev;
        loop {
            l.nn = l.nn.wrapping_add(1);
            prev = l.cn;
            l.cn = next(l.cn);
            if !(!l.cn.is_null() && l.cn != first) {
                break;
            }
        }
        if l.cn.is_null() {
            set_last(l.fn_, prev);
            set_next(prev, l.fn_);
        }
        l.cn = first;
    }
}

// ---- C++ ctor and dtor names of linked_list (was shim/linked.cc; PLAN 4.5b F2) ----
#[export_name = "_ZN11linked_listC1EP11linked_node"]
pub unsafe extern "C" fn linked_list_ctor_c1(this: *mut linked_list, first: *mut linked_node) {
    abuse_linked_list_ctor(this, first);
}
#[export_name = "_ZN11linked_listC2EP11linked_node"]
pub unsafe extern "C" fn linked_list_ctor_c2(this: *mut linked_list, first: *mut linked_node) {
    abuse_linked_list_ctor(this, first);
}
#[export_name = "_ZN11linked_listD1Ev"]
pub unsafe extern "C" fn linked_list_dtor_d1(this: *mut linked_list) {
    abuse_linked_list_dtor(this);
}
#[export_name = "_ZN11linked_listD2Ev"]
pub unsafe extern "C" fn linked_list_dtor_d2(this: *mut linked_list) {
    abuse_linked_list_dtor(this);
}
