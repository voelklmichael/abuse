//! abuse/src/version.c -- literal port (the Watcom setup() branch is not built on Linux).
use core::ffi::{c_char, c_int, c_void};

// version.c:6-7  (uchar = unsigned char)
#[no_mangle]
pub static mut major_version: u8 = 2;
#[no_mangle]
pub static mut minor_version: u8 = 0;

extern "C" {
    static mut stderr: *mut c_void;
    fn fprintf(f: *mut c_void, fmt: *const u8, ...) -> c_int;
    #[link_name = "_Z7dprintfPKcz"]
    fn dprintf(fmt: *const u8, ...);
}

/// `static void setup()`  // version.c:30
unsafe fn setup() {
    dprintf(
        b" Abuse (Version %d.%02d)\n\0".as_ptr(),
        major_version as c_int,
        minor_version as c_int,
    );
}

/// `void show_verinfo(int argc, char **argv)`  // version.c:41
#[export_name = "_Z12show_verinfoiPPc"]
pub unsafe extern "C" fn show_verinfo(_argc: c_int, _argv: *mut *mut c_char) {
    setup();
    if major_version < 1 {
        fprintf(
            stderr,
            b"*******************************************************\n\
This is the final beta before we ship.\n\
Please report any bugs to abuse-bugs@crack.com.  Include\n\
game version number and your system specifications.\n\
*** Finger abuse-bugs@crack.com or check\n\
http://www.crack.com for the latest version number\n\
before submitting any bug reports.\n\
*******************************************************\n\n\0"
                .as_ptr(),
        );
    }
}
