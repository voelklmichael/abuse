//! particle.hpp: struct part, classes part_frame, part_sequence, part_animation (no virtuals).

#[repr(C)]
pub struct part {
    pub x: i16,
    pub y: i16,
    pub color: u8,
}

#[repr(C)]
pub struct part_frame {
    pub t: i32,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub data: *mut part,
}

#[repr(C)]
pub struct part_sequence {
    pub tframes: i32,
    pub frames: *mut i32,
}

#[repr(C)]
pub struct part_animation {
    pub next: *mut part_animation,
    pub seq: *mut part_sequence,
    pub frame: i32,
    pub dir: i32,
    pub x: i32,
    pub y: i32,
}


layout_check!(abuse_layout_part, part, [x, y, color]);
layout_check!(abuse_layout_part_frame, part_frame, [t, x1, y1, x2, y2, data]);
layout_check!(abuse_layout_part_sequence, part_sequence, [tframes, frames]);
layout_check!(abuse_layout_part_animation, part_animation, [next, seq, frame, dir, x, y]);
