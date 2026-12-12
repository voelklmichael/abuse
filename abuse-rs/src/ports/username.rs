//! abuse/src/username.c -- literal port of get_username (the DOS/Watcom branch is not built on Linux).
use core::ffi::c_char;

// username.c:8  struct passwd: only pw_name (first member) is read.
#[repr(C)]
pub struct passwd {
    pub pw_name: *mut c_char,
}

extern "C" {
    fn getlogin() -> *mut c_char;
    fn getpwuid(uid: u32) -> *mut passwd;
    fn getuid() -> u32;
}

/// `#ifdef HEADLESS` in username.c: the oracle build is always headless.
const HEADLESS: bool = true;

/// `char *get_username()`  // username.c:14
#[export_name = "_Z12get_usernamev"]
pub unsafe extern "C" fn get_username() -> *mut c_char {
    if HEADLESS {
        return b"headless\0".as_ptr() as *mut c_char; // username.c:20
    }
    let name = getlogin();
    if name.is_null() {
        let pw = getpwuid(getuid());
        if !pw.is_null() {
            return (*pw).pw_name;
        } else {
            return b"UNIX user\0".as_ptr() as *mut c_char;
        }
    } else {
        name
    }
}
