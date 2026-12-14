//! imlib/globals.c -- literal port. The file holds only `unsigned xres,yres;` (both BSS, 4 bytes each).
//! The ports that read them declare them as `extern` (menu.rs, video.rs and others).

#[no_mangle]
pub static mut xres: u32 = 0;

#[no_mangle]
pub static mut yres: u32 = 0;
