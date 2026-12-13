//! imlib/include/sound.hpp: classes sound_effect and song (no virtuals; members private in C++).
use core::ffi::{c_char, c_void};

#[repr(C)]
pub struct sound_effect {
    pub size: i32,
    pub data: *mut c_void,
}
layout_check!(abuse_layout_sound_effect, sound_effect, [size, data]);

#[repr(C)]
pub struct song {
    pub name: *mut c_char,
    pub data: *mut u8,
    pub song_id: u32,
}
layout_check!(abuse_layout_song, song, [name, data, song_id]);
