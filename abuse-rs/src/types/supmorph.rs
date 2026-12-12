//! imlib/include/timage.hpp + supmorph.hpp: mirrors of trans_image, super_morph, stepper, smorph_player.
#[repr(C)]
pub struct trans_image {
    pub data: *mut u8,
    pub w: i16,
    pub h: i16,
}

#[repr(C)]
pub struct super_morph {
    pub t: i32,
    pub movers: *mut u8,
    pub w: i32,
    pub h: i32,
}

#[repr(C)]
pub struct stepper {
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub dx: i32,
    pub dy: i32,
    pub dr: i32,
    pub dg: i32,
    pub db: i32,
}

#[repr(C)]
pub struct smorph_player {
    pub steps: *mut stepper,
    pub hole: *mut u8,
    pub w: i32,
    pub h: i32,
    pub f_left: i32,
    pub t: i32,
}

layout_check!(abuse_layout_trans_image, trans_image, [data, w, h]);
layout_check!(abuse_layout_super_morph, super_morph, [t, movers, w, h]);
layout_check!(abuse_layout_stepper, stepper, [x, y, r, g, b, dx, dy, dr, dg, db]);
layout_check!(abuse_layout_smorph_player, smorph_player, [steps, hole, w, h, f_left, t]);
