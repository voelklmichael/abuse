//! collide.c: class collide_patch (defined in collide.c only, no vptr). Mirror for the Rust port.
#[repr(C)]
pub struct collide_patch {
    pub total: i32,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub touch: *mut *mut super::simple_object::game_object,
    pub next: *mut collide_patch,
}

layout_check!(
    abuse_layout_collide_patch,
    collide_patch,
    [total, x1, y1, x2, y2, touch, next]
);
