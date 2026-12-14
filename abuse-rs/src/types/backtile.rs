//! items.hpp: mirror of class backtile (no vptr).
use super::image::image;

#[repr(C)]
pub struct backtile {
    pub next: u16,
    pub im: *mut image,
}

layout_check!(abuse_layout_backtile, backtile, [next, im]);
