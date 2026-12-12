//! imlib/property.hpp (abuse/inc): class property_manager (i386 layout; no virtuals, one pointer).
#[repr(C)]
pub struct property_manager {
    pub first: *mut u8, // property*
}
layout_check!(abuse_layout_property_manager, property_manager, [first]);
