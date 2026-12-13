//! inc/light.hpp: class light_patch (all public, no virtuals; inline ctor/dtor live in light.rs).
use super::light_source::light_source;

#[repr(C)]
pub struct light_patch {
    pub total: i32,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub lights: *mut *mut light_source,
    pub next: *mut light_patch,
}
layout_check!(abuse_layout_light_patch, light_patch, [total, x1, y1, x2, y2, lights, next]);
