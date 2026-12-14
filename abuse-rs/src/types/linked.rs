//! imlib/include/linked.hpp: classes linked_node (virtual => vptr at 0) and linked_list.
#[repr(C)]
pub struct linked_node {
    pub vptr: *const core::ffi::c_void,
    pub nextp: *mut linked_node,
    pub lastp: *mut linked_node,
}
layout_check!(abuse_layout_linked_node, linked_node, [nextp, lastp]);

#[repr(C)]
pub struct linked_list {
    pub fn_: *mut linked_node,
    pub cn: *mut linked_node,
    pub nn: i32,
    pub sortby: i8,
}
layout_check!(abuse_layout_linked_list, linked_list, [fn_, cn, nn, sortby]);

/// Itanium vtable of a class derived from linked_node that does not override compare: the layout
/// is {offset-to-top, typeinfo, compare, complete dtor, deleting dtor}. An object's vptr points at
/// the compare slot (8 bytes into the table). One static per class (PLAN 4.5b).
#[repr(C)]
pub struct LinkedVt {
    pub off_to_top: isize,
    pub typeinfo: *const core::ffi::c_void,
    pub compare: unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32,
    pub d1: unsafe extern "C" fn(*mut core::ffi::c_void),
    pub d0: unsafe extern "C" fn(*mut core::ffi::c_void),
}
unsafe impl Sync for LinkedVt {}

impl LinkedVt {
    /// The vptr value stored in an object of the class: the address point of this table.
    pub fn vptr(&'static self) -> *const core::ffi::c_void {
        (self as *const LinkedVt as *const u8).wrapping_add(8) as *const core::ffi::c_void
    }
}

/// linked_node::compare default: `return 0;` (linked.hpp:52)
pub unsafe extern "C" fn linked_compare_default(
    _this: *mut core::ffi::c_void,
    _n1: *mut core::ffi::c_void,
    _field: i32,
) -> i32 {
    0
}

/// The linked_node base part of a constructor: the C++ base ctor sets both links to NULL and the vptr.
pub unsafe fn linked_base_init(n: *mut linked_node, vt: &'static LinkedVt) {
    (*n).nextp = core::ptr::null_mut();
    (*n).lastp = core::ptr::null_mut();
    (*n).vptr = vt.vptr();
}
