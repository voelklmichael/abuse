//! abuse/src/setup.c -- literal port. On Linux only the `#else` branch is compiled
//! (`#ifdef __WATCOMC__` is false): `void setup(int argc, char **argv) { ; }`.
//! The baseline setup.o is a single `ret` (objdump), so the body is empty: no argument is read,
//! no global is written, no stack is used. The Watcom branch (sndcard.cfg, setup.exe, sosEZGetConfig,
//! the sound card menu, snd_cfg.lsp) is dead code in this build and is not ported.
use core::ffi::{c_char, c_int};

/// `void setup(int argc, char **argv)`  // setup.c:(#else branch) ; (empty)
#[export_name = "_Z5setupiPPc"]
pub unsafe extern "C" fn setup(_argc: c_int, _argv: *mut *mut c_char) {}
