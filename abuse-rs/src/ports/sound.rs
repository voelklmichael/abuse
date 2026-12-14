//! imlib/port/headless/sound.c -- literal port. Headless sound is a stub, but every call is written to the
//! trace (hl_trace_sound, event.c) because sound triggers are observable game behaviour.
//! The constructors and destructors of sound_effect and song stay in C++ (shim/sound.cc) and call the
//! abuse_sound_effect_ctor / abuse_song_ctor functions below.
use core::ffi::{c_char, c_void};
use crate::types::sound::{song, sound_effect};

extern "C" {
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    #[link_name = "_Z14hl_trace_soundPKcS0_iii"]
    fn hl_trace_sound(what: *const c_char, name: *const c_char, a: i32, b: i32, c: i32);
}

/// `sound_effect::sound_effect(char *filename)`  // sound.c:118
#[no_mangle]
pub unsafe extern "C" fn abuse_sound_effect_ctor(this: *mut sound_effect, filename: *mut c_char) {
    (*this).data = strcpy(malloc(strlen(filename) + 1) as *mut c_char, filename) as *mut c_void;
}

/// `sound_effect::~sound_effect()`  // sound.c:121
#[no_mangle]
pub unsafe extern "C" fn abuse_sound_effect_dtor(this: *mut sound_effect) {
    free((*this).data);
}

/// `void sound_effect::play(int volume, int pitch, int panpot)`  // sound.c:124
#[export_name = "_ZN12sound_effect4playEiii"]
pub unsafe extern "C" fn sound_effect_play(this: *mut sound_effect, volume: i32, pitch: i32, panpot: i32) {
    hl_trace_sound(b"sfx\0".as_ptr() as *const c_char, (*this).data as *const c_char, volume, pitch, panpot);
}

/// `int sound_init(int argc, char **argv)`  // sound.c:127
#[export_name = "_Z10sound_initiPPc"]
pub unsafe extern "C" fn sound_init(_argc: i32, _argv: *mut *mut c_char) -> i32 {
    0
}

/// `void sound_uninit()`  // sound.c:128
#[export_name = "_Z12sound_uninitv"]
pub unsafe extern "C" fn sound_uninit() {}

/// `void print_sound_options()`  // sound.c:129
#[export_name = "_Z19print_sound_optionsv"]
pub unsafe extern "C" fn print_sound_options() {}

/// `void song::set_volume(int vol)`  // sound.c:131
#[export_name = "_ZN4song10set_volumeEi"]
pub unsafe extern "C" fn song_set_volume(_this: *mut song, vol: i32) {
    hl_trace_sound(b"songvol\0".as_ptr() as *const c_char, b"\0".as_ptr() as *const c_char, vol, 0, 0);
}

/// `song::song(char *filename)`  // sound.c:133
#[no_mangle]
pub unsafe extern "C" fn abuse_song_ctor(this: *mut song, filename: *mut c_char) {
    (*this).data = core::ptr::null_mut();
    (*this).name = strcpy(malloc(strlen(filename) + 1) as *mut c_char, filename);
    (*this).song_id = 0;
}

/// `song::~song()`  // sound.c:140
#[no_mangle]
pub unsafe extern "C" fn abuse_song_dtor(this: *mut song) {
    if song_playing(this) != 0 {
        song_stop(this, 0);
    }
    if !(*this).data.is_null() {
        free((*this).data as *mut c_void);
    }
    free((*this).name as *mut c_void);
}

/// `void song::play(unsigned char volume)`  // sound.c:147
#[export_name = "_ZN4song4playEh"]
pub unsafe extern "C" fn song_play(this: *mut song, volume: u8) {
    hl_trace_sound(b"song\0".as_ptr() as *const c_char, (*this).name, volume as i32, 0, 0);
    (*this).song_id = 1;
}

/// `void song::stop(long fadeout_time)`  // sound.c:150
#[export_name = "_ZN4song4stopEl"]
pub unsafe extern "C" fn song_stop(this: *mut song, fadeout_time: i32) {
    hl_trace_sound(b"songstop\0".as_ptr() as *const c_char, (*this).name, fadeout_time, 0, 0);
    (*this).song_id = 0;
}

/// `int song::playing()`  // sound.c:153
#[export_name = "_ZN4song7playingEv"]
pub unsafe extern "C" fn song_playing(this: *mut song) -> i32 {
    (*this).song_id as i32
}

/// `void set_music_volume(int volume)`  // sound.c:155
#[export_name = "_Z16set_music_volumei"]
pub unsafe extern "C" fn set_music_volume(volume: i32) {
    hl_trace_sound(b"musvol\0".as_ptr() as *const c_char, b"\0".as_ptr() as *const c_char, volume, 0, 0);
}

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
#[export_name = "_ZN12sound_effectC2EPc"]
pub unsafe extern "C" fn sound_effect_ctor_c2(this: *mut sound_effect, filename: *mut c_char) {
    abuse_sound_effect_ctor(this, filename)
}
#[export_name = "_ZN12sound_effectC1EPc"]
pub unsafe extern "C" fn sound_effect_ctor_c1(this: *mut sound_effect, filename: *mut c_char) {
    abuse_sound_effect_ctor(this, filename)
}
#[export_name = "_ZN12sound_effectD2Ev"]
pub unsafe extern "C" fn sound_effect_dtor_d2(this: *mut sound_effect) {
    abuse_sound_effect_dtor(this)
}
#[export_name = "_ZN12sound_effectD1Ev"]
pub unsafe extern "C" fn sound_effect_dtor_d1(this: *mut sound_effect) {
    abuse_sound_effect_dtor(this)
}
#[export_name = "_ZN4songC2EPc"]
pub unsafe extern "C" fn song_ctor_c2(this: *mut song, filename: *mut c_char) {
    abuse_song_ctor(this, filename)
}
#[export_name = "_ZN4songC1EPc"]
pub unsafe extern "C" fn song_ctor_c1(this: *mut song, filename: *mut c_char) {
    abuse_song_ctor(this, filename)
}
#[export_name = "_ZN4songD2Ev"]
pub unsafe extern "C" fn song_dtor_d2(this: *mut song) {
    abuse_song_dtor(this)
}
#[export_name = "_ZN4songD1Ev"]
pub unsafe extern "C" fn song_dtor_d1(this: *mut song) {
    abuse_song_dtor(this)
}
