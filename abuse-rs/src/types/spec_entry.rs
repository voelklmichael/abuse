//! imlib/include/specs.hpp: class spec_entry (all public, no virtuals).
#[repr(C)]
pub struct spec_entry {
    pub name: *mut i8,
    pub size: u32,
    pub offset: u32,
    pub type_: u8,
}
layout_check!(abuse_layout_spec_entry, spec_entry, [name, size, offset, type_]);
