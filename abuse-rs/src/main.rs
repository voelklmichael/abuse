//! The playable binary (PLAN.md step 4.3). `main` is here; the game is `abuse_game_main` in the library
//! (src/ports/game.rs, the port of game.c's main). Command-line arguments are passed through unchanged.
//! The C/C++ objects that the game still links against are given by build.rs (ABUSE_LINK_OBJS).
use std::ffi::CString;
use std::os::raw::c_char;

extern "C" {
    fn abuse_game_main(argc: i32, argv: *mut *mut c_char) -> i32;
}

fn main() {
    let args: Vec<CString> = std::env::args_os()
        .map(|a| CString::new(a.into_encoded_bytes()).expect("argument contains NUL"))
        .collect();
    let mut argv: Vec<*mut c_char> = args.iter().map(|a| a.as_ptr() as *mut c_char).collect();
    argv.push(std::ptr::null_mut());
    let code = unsafe { abuse_game_main(args.len() as i32, argv.as_mut_ptr()) };
    std::process::exit(code);
}
