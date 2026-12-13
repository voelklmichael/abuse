//! inc/light.hpp: class light_source (all public, no virtuals; the `long`s are 32 bit on i386).
#[repr(C)]
pub struct light_source {
    pub type_: i32,
    pub x: i32,
    pub xshift: i32,
    pub y: i32,
    pub yshift: i32,
    pub outer_radius: i32,
    pub mul_div: i32,
    pub inner_radius: i32,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub known: i8,
    pub next: *mut light_source,
}
layout_check!(abuse_layout_light_source, light_source,
    [type_, x, xshift, y, yshift, outer_radius, mul_div, inner_radius, x1, y1, x2, y2, known, next]);
