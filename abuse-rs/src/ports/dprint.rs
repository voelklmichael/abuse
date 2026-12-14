//! imlib/dprint.c -- literal port. `dprintf` itself is a C++ shim (variadic) forwarding to `abuse_dprintf_v`.
use core::ffi::c_void;

extern "C" {
    fn __vsprintf_chk(s: *mut u8, flag: i32, slen: u32, fmt: *const u8, ap: *mut c_void) -> i32;
    fn printf(fmt: *const u8, ...) -> i32;
    fn exit(code: i32) -> !;
}

// dprint.c:8
#[no_mangle]
pub static mut dprint_fun: Option<unsafe extern "C" fn(*mut u8)> = None;
// dprint.c:9
#[no_mangle]
pub static mut dget_fun: Option<unsafe extern "C" fn(*mut u8, i32)> = None;

// dprint.c:11
#[export_name = "_Z12set_dprinterPFvPcE"]
pub unsafe extern "C" fn set_dprinter(stat_fun: Option<unsafe extern "C" fn(*mut u8)>) {
    dprint_fun = stat_fun;
}

// dprint.c:16
#[export_name = "_Z11set_dgetterPFvPciE"]
pub unsafe extern "C" fn set_dgetter(stat_fun: Option<unsafe extern "C" fn(*mut u8, i32)>) {
    dget_fun = stat_fun;
}

// dprint.c:21 (body of dprintf; va_list is a plain pointer on i386)
#[no_mangle]
pub unsafe extern "C" fn abuse_dprintf_v(format: *const u8, ap: *mut c_void) {
    if let Some(f) = dprint_fun {
        let mut st = [0u8; 1000];
        __vsprintf_chk(st.as_mut_ptr(), 1, 1000, format, ap);
        f(st.as_mut_ptr());
    }
}

// `dprintf(const char *format, ...)` (C++ linkage, _Z7dprintfPKcz). Stable Rust cannot define a C-variadic
// function, so this i386 cdecl trampoline turns the stack arguments into a va_list (on i386 a plain pointer to
// the first variadic argument, here 8(%esp) at entry) and calls abuse_dprintf_v. Replaces shim/common/tramp_dprint.c.
core::arch::global_asm!(
    ".pushsection .text,\"ax\",@progbits",
    ".globl _Z7dprintfPKcz",
    ".type _Z7dprintfPKcz,@function",
    ".p2align 4",
    "_Z7dprintfPKcz:",
    "movl 4(%esp), %eax",           // format
    "leal 8(%esp), %ecx",           // va_list: the first variadic argument
    "subl $12, %esp",               // 16-byte aligned call
    "movl %eax, 0(%esp)",
    "movl %ecx, 4(%esp)",
    "call abuse_dprintf_v",
    "addl $12, %esp",
    "ret",
    ".size _Z7dprintfPKcz, .-_Z7dprintfPKcz",
    ".popsection",
    options(att_syntax)
);

// dprint.c:35
pub unsafe extern "C" fn dgets(buf: *mut u8, size: i32) {
    if let Some(f) = dget_fun {
        f(buf, size);
    } else {
        // ERROR(0, ...) -- __FILE__ is the build-dependent absolute path in C++
        printf(
            b"Error on line %d of %s : %s\n\0".as_ptr(),
            43i32,
            b"original/imlib/dprint.c\0".as_ptr(),
            b"dgets called but no handler set up\0".as_ptr(),
        );
        exit(1);
    }
}
