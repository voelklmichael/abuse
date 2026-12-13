//! items.hpp: mirror of class foretile (no vptr).
use super::boundary::boundary;
use super::image::image;
use super::timage::trans_image;

#[repr(C)]
pub struct foretile {
    pub im: *mut trans_image,
    pub next: u16,
    pub damage: u8,
    pub ylevel: u8,
    pub points: *mut boundary,
    pub micro_image: *mut image,
}

layout_check!(abuse_layout_foretile, foretile, [im, next, damage, ylevel, points, micro_image]);
