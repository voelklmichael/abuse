//! imlib/port/headless/timing.c -- literal port. Headless time is a virtual clock: nothing reads the wall
//! clock and nothing sleeps. `time_marker::time_marker()` (C1/C2) stays in C++ (shim/timing.cc) and calls
//! `abuse_time_marker_ctor`.
//!
//! x87: `time_marker::diff_time` computes its result in x87 extended precision and returns it in st(0)
//! without rounding to double (disassembly of timing.o: fildl, flds, fdivrp, fildl, faddp). The port keeps
//! that in `global_asm!` below, so callers that multiply the result (director.c) see the same value.
//! The C++ `flds` of the constant 1000000.0f is replaced by `movl $1000000` + `fildl`: both load the
//! same exact value, so the x87 operations are identical.
use crate::types::time_marker::time_marker;

/// headless.h: `#define HL_GETTIME_TICK_US 50`
const HL_GETTIME_TICK_US: i64 = 50;

/// `long long hl_clock_us`  (timing.c:9)
#[no_mangle]
pub static mut hl_clock_us: i64 = 0;
/// `long hl_frame_us = 66667`  (timing.c:10); `long` is 32 bit
#[no_mangle]
pub static mut hl_frame_us: i32 = 66667;

core::arch::global_asm!(
    ".pushsection .text,\"ax\",@progbits",
    ".globl _ZN11time_marker9diff_timeEPS_",
    ".type _ZN11time_marker9diff_timeEPS_,@function",
    ".p2align 4",
    "_ZN11time_marker9diff_timeEPS_:",
    // timing.c:15  return (double)(seconds-other->seconds)+(double)(micro_seconds-other->micro_seconds)/1000000;
    "subl $8, %esp",
    "movl 12(%esp), %ecx",          // this
    "movl 16(%esp), %edx",          // other
    "movl 4(%ecx), %eax",           // micro_seconds
    "subl 4(%edx), %eax",
    "movl %eax, 4(%esp)",
    "fildl 4(%esp)",                // st0 = micro diff
    "movl $1000000, (%esp)",
    "fildl (%esp)",                 // st0 = 1000000, st1 = micro diff
    "movl (%ecx), %eax",            // seconds
    "subl (%edx), %eax",
    "movl %eax, 4(%esp)",
    "fdivrp %st, %st(1)",           // st0 = micro diff / 1000000
    "fildl 4(%esp)",                // st0 = seconds diff
    "addl $8, %esp",
    "faddp %st, %st(1)",            // st0 = seconds diff + fraction, not rounded to double
    "ret",
    ".size _ZN11time_marker9diff_timeEPS_, .-_ZN11time_marker9diff_timeEPS_",
    ".popsection",
    options(att_syntax)
);

/// `void timer_init()`  (timing.c:12)
pub unsafe extern "C" fn timer_init() {}

/// `void timer_uninit()`  (timing.c:13)
pub unsafe extern "C" fn timer_uninit() {}

/// `void time_marker::get_time()`  (timing.c:21)
#[export_name = "_ZN11time_marker8get_timeEv"]
pub unsafe extern "C" fn time_marker_get_time(this: *mut time_marker) {
    if crate::ports::video::hl_sdl_on != 0 {
        // -sdl: the clock is real time (microseconds since the first reading), not the virtual clock.
        hl_clock_us = real_now_us();
    } else {
        hl_clock_us = hl_clock_us.wrapping_add(HL_GETTIME_TICK_US);
    }
    (*this).seconds = (hl_clock_us / 1000000) as i32;
    (*this).micro_seconds = (hl_clock_us % 1000000) as i32;
}

extern "C" {
    fn clock_gettime(clk: i32, ts: *mut [i32; 2]) -> i32;
    fn nanosleep(req: *const [i32; 2], rem: *mut [i32; 2]) -> i32;
}

static mut REAL_BASE_US: i64 = -1;

/// -sdl frame pacing: sleeps until real time reaches `target_us` (since the first reading), then resyncs
/// `hl_clock_us` to real time. A frame that overruns its slot is not compensated for.
pub unsafe fn sync_real_frame(target_us: i64) {
    let now = real_now_us();
    if target_us > now {
        let d = target_us - now;
        let req = [(d / 1_000_000) as i32, ((d % 1_000_000) * 1000) as i32];
        nanosleep(&req, core::ptr::null_mut());
    }
    hl_clock_us = real_now_us();
}

/// Microseconds of CLOCK_MONOTONIC since the first call (-sdl only).
pub unsafe fn real_now_us() -> i64 {
    let mut ts = [0i32; 2];
    clock_gettime(1, &mut ts); // CLOCK_MONOTONIC
    let now = ts[0] as i64 * 1_000_000 + ts[1] as i64 / 1000;
    if REAL_BASE_US < 0 {
        REAL_BASE_US = now;
    }
    now - REAL_BASE_US
}

/// shim/timing.cc: `time_marker::time_marker() { abuse_time_marker_ctor(this); }`  (timing.c:28, `get_time()`)
#[no_mangle]
pub unsafe extern "C" fn abuse_time_marker_ctor(this: *mut time_marker) {
    time_marker_get_time(this);
}

/// `void milli_wait(unsigned wait_time)`  (timing.c:31)
pub unsafe extern "C" fn milli_wait(wait_time: u32) {
    if crate::ports::video::hl_sdl_on != 0 {
        // -sdl: really wait (an interrupted nanosleep just ends the wait early), then resync the clock.
        let req = [(wait_time / 1000) as i32, ((wait_time % 1000) as i32) * 1_000_000];
        nanosleep(&req, core::ptr::null_mut());
        hl_clock_us = real_now_us();
        return;
    }
    hl_clock_us = hl_clock_us.wrapping_add((wait_time as i64).wrapping_mul(1000));
}

// ---- Itanium entry points for the C++ callers (the shim that defined these was removed) ----
pub unsafe extern "C" fn time_marker_ctor_c2(this: *mut time_marker) {
    abuse_time_marker_ctor(this)
}
#[export_name = "_ZN11time_markerC1Ev"]
pub unsafe extern "C" fn time_marker_ctor_c1(this: *mut time_marker) {
    abuse_time_marker_ctor(this)
}
