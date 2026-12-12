//! imlib/keys.c -- literal port.

extern "C" {
    fn strcpy(dst: *mut u8, src: *const u8) -> *mut u8;
    fn isprint(c: i32) -> i32;
}

const JK_BACKSPACE: i32 = 8;
const JK_TAB: i32 = 9;
const JK_ENTER: i32 = 13;
const JK_ESC: i32 = 27;
const JK_SPACE: i32 = 32;
const JK_MAX_KEY: i32 = 284;

// keys.c:6
#[no_mangle]
pub static mut jk_key_names: [*const u8; 29] = [
    b"Up Arrow\0".as_ptr(),
    b"Down Arrow\0".as_ptr(),
    b"Left Arrow\0".as_ptr(),
    b"Right Arrow\0".as_ptr(),
    b"Left Ctrl\0".as_ptr(),
    b"Right Ctrl\0".as_ptr(),
    b"Left Alt\0".as_ptr(),
    b"Right Alt\0".as_ptr(),
    b"Left Shift\0".as_ptr(),
    b"Right Shift\0".as_ptr(),
    b"Caps Lock\0".as_ptr(),
    b"Num Lock\0".as_ptr(),
    b"Home\0".as_ptr(),
    b"End\0".as_ptr(),
    b"Del\0".as_ptr(),
    b"F1\0".as_ptr(),
    b"F2\0".as_ptr(),
    b"F3\0".as_ptr(),
    b"F4\0".as_ptr(),
    b"F5\0".as_ptr(),
    b"F6\0".as_ptr(),
    b"F7\0".as_ptr(),
    b"F8\0".as_ptr(),
    b"F9\0".as_ptr(),
    b"F10\0".as_ptr(),
    b"Insert\0".as_ptr(),
    b"PageUp\0".as_ptr(),
    b"PageDown\0".as_ptr(),
    b"Command\0".as_ptr(),
];

/// `void key_name(int key, char *buffer)`  // keys.c:13
#[export_name = "_Z8key_nameiPc"]
pub unsafe extern "C" fn key_name(key: i32, buffer: *mut u8) {
    if key > 255 && key <= JK_MAX_KEY {
        strcpy(buffer, jk_key_names[(key - 256) as usize]);
    } else if key == JK_BACKSPACE {
        strcpy(buffer, b"Backspace\0".as_ptr());
    } else if key == JK_TAB {
        strcpy(buffer, b"Tab\0".as_ptr());
    } else if key == JK_ENTER {
        strcpy(buffer, b"Enter\0".as_ptr());
    } else if key == JK_ESC {
        strcpy(buffer, b"Esc\0".as_ptr());
    } else if key == JK_SPACE {
        strcpy(buffer, b"Space\0".as_ptr());
    } else if isprint(key) != 0 {
        *buffer = key as u8;
        *buffer.add(1) = 0;
    } else {
        *buffer = 0;
    }
}
