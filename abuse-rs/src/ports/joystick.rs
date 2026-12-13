//! imlib/port/headless/joystick.c -- literal port. The headless build has no joystick:
//! joy_init reports none, joy_status reports all zeros, joy_calibrate does nothing.
use core::ffi::c_char;

/// `int joy_init(int argc, char **argv)`  // joystick.c:35
#[export_name = "_Z8joy_initiPPc"]
pub unsafe extern "C" fn joy_init(_argc: i32, _argv: *mut *mut c_char) -> i32 {
    0
}

/// `void joy_calibrate()`  // joystick.c:38
#[export_name = "_Z13joy_calibratev"]
pub unsafe extern "C" fn joy_calibrate() {}

/// `void joy_status(int &b1, int &b2, int &b3, int &xv, int &yv)`  // joystick.c:40
#[export_name = "_Z10joy_statusRiS_S_S_S_"]
pub unsafe extern "C" fn joy_status(b1: *mut i32, b2: *mut i32, b3: *mut i32, xv: *mut i32, yv: *mut i32) {
    *b1 = 0;
    *b2 = 0;
    *b3 = 0;
    *xv = 0;
    *yv = 0;
}
