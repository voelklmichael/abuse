//! imlib/jrand.c -- literal port.
use core::ptr::addr_of_mut;

extern "C" {
    fn getenv(name: *const u8) -> *const u8;
    fn atoi(s: *const u8) -> i32;
}

const RAND_TABLE_SIZE: usize = 1024;

#[no_mangle]
pub static mut rtable: [u16; RAND_TABLE_SIZE] = [0; RAND_TABLE_SIZE];
#[no_mangle]
pub static mut rand_on: u16 = 0;

/// `void jrand_init()`
#[export_name = "_Z10jrand_initv"]
pub unsafe extern "C" fn jrand_init() {
    // make sure random table is always the same.
    let mut rseed: u32 = ((b'F' as u32) << 24) | ((b'U' as u32) << 16) | ((b'C' as u32) << 8) | b'K' as u32;
    let tp = addr_of_mut!(rtable) as *mut u16;
    for i in 0..RAND_TABLE_SIZE {
        rseed = rseed.wrapping_mul(0x41c64e6d).wrapping_add(12345);
        *tp.add(i) = ((rseed >> 16) & 0xffff) as u16;
    }
    // HEADLESS: deterministic, seed comes from $ABUSE_SEED (default 0).
    // (The X11 build seeds from time(NULL); the Rust port targets headless.)
    let e = getenv(b"ABUSE_SEED\0".as_ptr());
    let seed = if e.is_null() { 0 } else { atoi(e) };
    rand_on = (seed.wrapping_rem(RAND_TABLE_SIZE as i32)) as u16;
}
