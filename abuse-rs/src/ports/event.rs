//! imlib/port/headless/event.c -- literal port. Events come from the input script (-script), the live driver
//! (-live) or from push_event / add_redraw. The per-frame hook (hl_frame_done: frame counter, virtual clock, trace
//! line, script end) and the trace file (-trace) live here too. event_waiting() also reports events pushed with
//! push_event, as the PLAN requires. The constructor and destructor of event_handler stay in C++ (shim/event.cc).
//!
//! Not reachable from the selftest (they end the process or read the environment): trace_files/trace_close
//! at exit, hl_exit (_exit), dump_ppm (ABUSE_DUMP_FRAMES), the -live driver (hl_live_sync with live set),
//! the ABUSE_HL_DEBUG trace line.
//!
//! C++ facts kept as is: event_handler's `last_key` is never initialised; `ev=*ep` copies the linked-list links
//! of the node (the vptr is not copied); the event_handler destructor deletes the mouse, whose destructor frees
//! the static cursor table (see mouse.rs), so a test never destroys an event_handler.
use core::ffi::{c_char, c_int, c_void};
use core::ptr::{addr_of, addr_of_mut, null_mut};
use crate::types::event::event;
use crate::types::event_handler::event_handler;
use crate::types::image::{image, palette};
use crate::types::linked::{linked_list, linked_node};
use crate::types::mouse::JCMouse;

const EV_MOUSE_MOVE: i32 = 1;
const EV_MOUSE_BUTTON: i32 = 2;
const EV_KEY: i32 = 4;
const EV_REDRAW: i32 = 16;
const EV_SPURIOUS: i32 = 32;
const EV_KEYRELEASE: i32 = 128;

const JK_BACKSPACE: i32 = 8;
const JK_TAB: i32 = 9;
const JK_ENTER: i32 = 13;
const JK_ESC: i32 = 27;
const JK_SPACE: i32 = 32;
const JK_UP: i32 = 256;
const JK_DOWN: i32 = 257;
const JK_LEFT: i32 = 258;
const JK_RIGHT: i32 = 259;
const JK_CTRL_L: i32 = 260;
const JK_CTRL_R: i32 = 261;
const JK_ALT_L: i32 = 262;
const JK_ALT_R: i32 = 263;
const JK_SHIFT_L: i32 = 264;
const JK_SHIFT_R: i32 = 265;
const JK_CAPS: i32 = 266;
const JK_NUM_LOCK: i32 = 267;
const JK_HOME: i32 = 268;
const JK_END: i32 = 269;
const JK_DEL: i32 = 270;
const JK_F1: i32 = 271;
const JK_F2: i32 = 272;
const JK_F3: i32 = 273;
const JK_F4: i32 = 274;
const JK_F5: i32 = 275;
const JK_F6: i32 = 276;
const JK_F7: i32 = 277;
const JK_F8: i32 = 278;
const JK_F9: i32 = 279;
const JK_F10: i32 = 280;
const JK_INSERT: i32 = 281;
const JK_PAGEUP: i32 = 282;
const JK_PAGEDOWN: i32 = 283;

/// `long hl_frame=0`  (event.c:30); `long` is 32 bit
#[no_mangle]
pub static mut hl_frame: i32 = 0;

static mut hl_max_frames: i32 = -1;
static mut trace_fp: *mut c_void = null_mut(); // FILE *
static mut script_fp: *mut c_void = null_mut(); // FILE *
static mut script_done: i32 = 1;

/// `struct sev { long frame; int kind; int a,b,c; }`  kind: 0 key down, 1 key up, 2 mouse, 3 quit
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sev {
    pub frame: i32,
    pub kind: i32,
    pub a: i32,
    pub b: i32,
    pub c: i32,
}

static mut pending: sev = sev { frame: 0, kind: 0, a: 0, b: 0, c: 0 };
static mut have_pending: i32 = 0;

/// `static struct { const char *n; int k; } keynames[]`  (event.c:39), searched in order
static KEYNAMES: &[(&[u8], i32)] = &[
    (b"JK_BACKSPACE\0", JK_BACKSPACE), (b"JK_TAB\0", JK_TAB), (b"JK_ENTER\0", JK_ENTER), (b"JK_ESC\0", JK_ESC),
    (b"JK_SPACE\0", JK_SPACE), (b"JK_UP\0", JK_UP), (b"JK_DOWN\0", JK_DOWN), (b"JK_LEFT\0", JK_LEFT),
    (b"JK_RIGHT\0", JK_RIGHT), (b"JK_CTRL_L\0", JK_CTRL_L), (b"JK_CTRL_R\0", JK_CTRL_R), (b"JK_ALT_L\0", JK_ALT_L),
    (b"JK_ALT_R\0", JK_ALT_R), (b"JK_SHIFT_L\0", JK_SHIFT_L), (b"JK_SHIFT_R\0", JK_SHIFT_R), (b"JK_CAPS\0", JK_CAPS),
    (b"JK_NUM_LOCK\0", JK_NUM_LOCK), (b"JK_HOME\0", JK_HOME), (b"JK_END\0", JK_END), (b"JK_DEL\0", JK_DEL),
    (b"JK_F1\0", JK_F1), (b"JK_F2\0", JK_F2), (b"JK_F3\0", JK_F3), (b"JK_F4\0", JK_F4), (b"JK_F5\0", JK_F5),
    (b"JK_F6\0", JK_F6), (b"JK_F7\0", JK_F7), (b"JK_F8\0", JK_F8), (b"JK_F9\0", JK_F9), (b"JK_F10\0", JK_F10),
    (b"JK_INSERT\0", JK_INSERT), (b"JK_PAGEUP\0", JK_PAGEUP), (b"JK_PAGEDOWN\0", JK_PAGEDOWN),
];

// live mode (-live): a driver on fds 3 (commands in) / 4 (status out)
static mut live: i32 = 0;
static mut live_in: *mut c_void = null_mut();
static mut live_out: *mut c_void = null_mut();
static mut lq: [sev; 4096] = [sev { frame: 0, kind: 0, a: 0, b: 0, c: 0 }; 4096];
static mut lq_head: i32 = 0;
static mut lq_n: i32 = 0;

// maybe_dump: `static const char *list=getenv("ABUSE_DUMP_FRAMES");` is initialised on the first call
static mut dump_list_init: i32 = 0;
static mut dump_list: *const c_char = null_mut();

extern "C" {
    /// headless.h / timing.rs
    static mut hl_clock_us: i64;
    static mut hl_frame_us: i32;
    /// video.rs (or the C++ video.o)
    static mut screen: *mut image;
    static mut hl_palette: [u8; 256 * 3];
    /// jrand.rs (or jrand.o)
    static mut rand_on: u16;
    /// libc
    static mut stderr: *mut c_void;
    fn fprintf(f: *mut c_void, fmt: *const c_char, ...) -> c_int;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn sscanf(s: *const c_char, fmt: *const c_char, ...) -> c_int;
    fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
    fn fgets(buf: *mut c_char, n: c_int, f: *mut c_void) -> *mut c_char;
    fn fread(buf: *mut c_void, size: usize, n: usize, f: *mut c_void) -> usize;
    fn fputc(c: c_int, f: *mut c_void) -> c_int;
    fn fflush(f: *mut c_void) -> c_int;
    fn fdopen(fd: c_int, mode: *const c_char) -> *mut c_void;
    fn setvbuf(f: *mut c_void, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
    fn atexit(f: extern "C" fn()) -> c_int;
    fn getenv(name: *const c_char) -> *mut c_char;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn strdup(s: *const c_char) -> *mut c_char;
    fn atoi(s: *const c_char) -> c_int;
    fn atol(s: *const c_char) -> i32;
    fn strtol(s: *const c_char, end: *mut *mut c_char, base: c_int) -> i32;
    fn isspace(c: c_int) -> c_int;
    fn opendir(name: *const c_char) -> *mut c_void;
    fn readdir(d: *mut c_void) -> *mut Dirent;
    fn closedir(d: *mut c_void) -> c_int;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int);
    fn free(p: *mut c_void);
    fn exit(code: c_int) -> !;
    fn _exit(code: c_int) -> !;

    /// video.rs (or video.o): update_dirty(screen) for flush_screen
    #[link_name = "_Z12update_dirtyP5imageii"]
    fn update_dirty(im: *mut image, xoff: c_int, yoff: c_int);
    /// linked.rs
    #[link_name = "_ZN11linked_list6unlinkEP11linked_node"]
    fn linked_list_unlink(this: *mut linked_list, p: *mut linked_node) -> c_int;
    #[link_name = "_ZN11linked_list7add_endEP11linked_node"]
    fn linked_list_add_end(this: *mut linked_list, p: *mut linked_node);
    /// mouse.rs (or mouse.o)
    #[link_name = "_ZN7JCMouse6updateEiii"]
    fn jcmouse_update(this: *mut JCMouse, newx: i32, newy: i32, new_but: i32);
}

/// dirent.h (glibc, i386): d_name is at offset 11
#[repr(C)]
pub struct Dirent {
    pub d_ino: u32,
    pub d_off: i32,
    pub d_reclen: u16,
    pub d_type: u8,
    pub d_name: [c_char; 256],
}

unsafe fn cstr(s: &[u8]) -> *const c_char {
    s.as_ptr() as *const c_char
}

/// `static int parse_key(const char *s)`  (event.c:50)
unsafe fn parse_key(s: *const c_char) -> i32 {
    for &(n, k) in KEYNAMES.iter() {
        if strcmp(s, cstr(n)) == 0 {
            return k;
        }
    }
    if *s != 0 && *s.add(1) == 0 {
        return *s as u8 as i32;
    }
    atoi(s)
}

/// `static sev *next_due_event()`  (event.c:66)
unsafe fn next_due_event() -> *mut sev {
    let fu = hl_frame_us as i64;
    let f: *mut sev = if have_pending != 0 && (pending.frame as i64) * fu <= hl_clock_us {
        addr_of_mut!(pending)
    } else {
        null_mut()
    };
    let l: *mut sev = if lq_n != 0 && (lq[lq_head as usize].frame as i64) * fu <= hl_clock_us {
        addr_of_mut!(lq[lq_head as usize])
    } else {
        null_mut()
    };
    if !f.is_null() && !l.is_null() {
        return if (*l).frame < (*f).frame { l } else { f }; // ties: script file first
    }
    if !f.is_null() {
        f
    } else {
        l
    }
}

/// `static void read_pending()`  (event.c:75)
unsafe fn read_pending() {
    let mut line = [0 as c_char; 256];
    have_pending = 0;
    while script_done == 0 && !fgets(line.as_mut_ptr(), 256, script_fp).is_null() {
        let mut p = line.as_mut_ptr();
        while isspace(*p as u8 as c_int) != 0 {
            p = p.add(1);
        }
        if *p == 0 || *p == b'#' as c_char {
            continue;
        }
        let mut kind = [0 as c_char; 32];
        let mut a1 = [0 as c_char; 64];
        let mut a2 = [0 as c_char; 64];
        let mut a3 = [0 as c_char; 64];
        let mut fr: i32 = 0;
        let n = sscanf(
            p,
            cstr(b"%ld %31s %63s %63s %63s\0"),
            addr_of_mut!(fr),
            kind.as_mut_ptr(),
            a1.as_mut_ptr(),
            a2.as_mut_ptr(),
            a3.as_mut_ptr(),
        );
        if n < 2 {
            fprintf(stderr, cstr(b"headless: bad script line: %s\0"), line.as_ptr());
            exit(1);
        }
        pending.frame = fr;
        pending.a = 0;
        pending.b = 0;
        pending.c = 0;
        if strcmp(kind.as_ptr(), cstr(b"key\0")) == 0 && n >= 4 {
            pending.kind = if strcmp(a1.as_ptr(), cstr(b"up\0")) == 0 { 1 } else { 0 };
            pending.a = parse_key(a2.as_ptr());
        } else if strcmp(kind.as_ptr(), cstr(b"mouse\0")) == 0 && n >= 4 {
            pending.kind = 2;
            pending.a = atoi(a1.as_ptr());
            pending.b = atoi(a2.as_ptr());
            pending.c = 0;
            if n >= 5 && strncmp(a3.as_ptr(), cstr(b"buttons=\0"), 8) == 0 {
                pending.c = atoi(a3.as_ptr().add(8));
            }
        } else if strcmp(kind.as_ptr(), cstr(b"quit\0")) == 0 {
            pending.kind = 3;
        } else {
            fprintf(stderr, cstr(b"headless: bad script line: %s\0"), line.as_ptr());
            exit(1);
        }
        have_pending = 1;
        return;
    }
    script_done = 1;
}

/// `static void hl_exit()`  (event.c:107): leave without running static destructors
unsafe fn hl_exit() -> ! {
    trace_close();
    _exit(0);
}

/// `static int cmpname(const void *a, const void *b)`  (event.c:120)
extern "C" fn cmpname(a: *const c_void, b: *const c_void) -> c_int {
    unsafe { strcmp(*(a as *const *const c_char), *(b as *const *const c_char)) }
}

/// `static unsigned fnv(unsigned h, const unsigned char *p, long n)`  (event.c:184)
unsafe fn fnv(mut h: u32, mut p: *const u8, mut n: i32) -> u32 {
    while n != 0 {
        n -= 1;
        h ^= *p as u32;
        p = p.add(1);
        h = h.wrapping_mul(16777619);
    }
    h
}

/// `static void trace_files()`  (event.c:123): the files in $ABUSE_SAVE_PATH, hashed, at the end of the run
unsafe fn trace_files() {
    let dir = getenv(cstr(b"ABUSE_SAVE_PATH\0"));
    if dir.is_null() || trace_fp.is_null() {
        return;
    }
    let d = opendir(dir);
    if d.is_null() {
        return;
    }
    let mut names: [*mut c_char; 1024] = [null_mut(); 1024];
    let mut n: i32 = 0;
    loop {
        let e = readdir(d);
        if e.is_null() {
            break;
        }
        if (*e).d_name[0] != b'.' as c_char && n < 1024 {
            names[n as usize] = strdup((*e).d_name.as_ptr());
            n += 1;
        }
    }
    closedir(d);
    qsort(names.as_mut_ptr() as *mut c_void, n as usize, core::mem::size_of::<*mut c_char>(), cmpname);
    for i in 0..n as usize {
        let mut path = [0 as c_char; 1024];
        sprintf(path.as_mut_ptr(), cstr(b"%s/%s\0"), dir, names[i]);
        let f = fopen(path.as_ptr(), cstr(b"rb\0"));
        let mut h: u32 = 2166136261;
        let mut len: i32 = 0;
        let mut buf = [0u8; 4096];
        if !f.is_null() {
            loop {
                let k = fread(buf.as_mut_ptr() as *mut c_void, 1, buf.len(), f);
                if k == 0 {
                    break;
                }
                h = fnv(h, buf.as_ptr(), k as i32);
                len = len.wrapping_add(k as i32);
            }
            fclose(f);
        }
        fprintf(trace_fp, cstr(b"file %s len=%ld fnv=%08x\n\0"), names[i], len, h);
        free(names[i] as *mut c_void);
    }
}

/// `static void trace_close()`  (event.c:145)
extern "C" fn trace_close() {
    unsafe {
        if !trace_fp.is_null() {
            trace_files();
            fclose(trace_fp);
            trace_fp = null_mut();
        }
    }
}

/// `void hl_trace_line(const char *line)`  (event.c:150)
#[export_name = "_Z13hl_trace_linePKc"]
pub unsafe extern "C" fn hl_trace_line(line: *const c_char) {
    if !trace_fp.is_null() {
        fprintf(trace_fp, cstr(b"%s\n\0"), line);
    }
}

/// `void hl_parse_args(int argc, char **argv)`  (event.c:153)
#[export_name = "_Z13hl_parse_argsiPPc"]
pub unsafe extern "C" fn hl_parse_args(argc: c_int, argv: *mut *mut c_char) {
    let mut script: *const c_char = null_mut();
    let mut trace: *const c_char = null_mut();
    let mut i: c_int = 1;
    while i < argc {
        let a = *argv.add(i as usize) as *const c_char;
        if strcmp(a, cstr(b"-script\0")) == 0 && i + 1 < argc {
            i += 1;
            script = *argv.add(i as usize);
        } else if strcmp(a, cstr(b"-trace\0")) == 0 && i + 1 < argc {
            i += 1;
            trace = *argv.add(i as usize);
        } else if strcmp(a, cstr(b"-frames\0")) == 0 && i + 1 < argc {
            i += 1;
            hl_max_frames = atol(*argv.add(i as usize));
        } else if strcmp(a, cstr(b"-sdl\0")) == 0 {
            crate::ports::video::hl_sdl_on = 1;
        } else if strcmp(a, cstr(b"-live\0")) == 0 {
            live = 1;
        }
        i += 1;
    }
    if !script.is_null() {
        script_fp = fopen(script, cstr(b"r\0"));
        if script_fp.is_null() {
            fprintf(stderr, cstr(b"headless: cannot open script %s\n\0"), script);
            exit(1);
        }
        script_done = 0;
        read_pending();
    }
    if live != 0 {
        live_in = fdopen(3, cstr(b"r\0"));
        live_out = fdopen(4, cstr(b"w\0"));
        if live_in.is_null() || live_out.is_null() {
            fprintf(stderr, cstr(b"headless: -live needs fds 3 and 4\n\0"));
            exit(1);
        }
    }
    if !trace.is_null() {
        trace_fp = fopen(trace, cstr(b"w\0"));
        if trace_fp.is_null() {
            fprintf(stderr, cstr(b"headless: cannot open trace %s\n\0"), trace);
            exit(1);
        }
        setvbuf(trace_fp, null_mut(), 1, 0); // _IOLBF
        atexit(trace_close);
    }
}

/// `void hl_trace_sound(const char *what, const char *name, int a, int b, int c)`  (event.c:187)
#[export_name = "_Z14hl_trace_soundPKcS0_iii"]
pub unsafe extern "C" fn hl_trace_sound(what: *const c_char, name: *const c_char, a: i32, b: i32, c: i32) {
    if !trace_fp.is_null() {
        fprintf(trace_fp, cstr(b"  snd %s %s %d %d %d\n\0"), what, name, a, b, c);
    }
}

/// `static void dump_ppm(long n)`  (event.c:194); debugging aid, only with ABUSE_DUMP_FRAMES
unsafe fn dump_ppm(n: i32) {
    let dir = getenv(cstr(b"ABUSE_DUMP_DIR\0"));
    let mut name = [0 as c_char; 512];
    sprintf(
        name.as_mut_ptr(),
        cstr(b"%s/frame%05ld.ppm\0"),
        if dir.is_null() { cstr(b".\0") } else { dir as *const c_char },
        n,
    );
    let f = fopen(name.as_ptr(), cstr(b"wb\0"));
    if f.is_null() {
        return;
    }
    fprintf(f, cstr(b"P6\n%d %d\n255\n\0"), (*screen).w as i32, (*screen).h as i32);
    for y in 0..(*screen).h as i32 {
        let sl = (*screen).data.add((y * (*screen).w as i32) as usize);
        for x in 0..(*screen).w as i32 {
            let c = hl_palette.as_ptr().add(*sl.add(x as usize) as usize * 3);
            fputc(*c as c_int, f);
            fputc(*c.add(1) as c_int, f);
            fputc(*c.add(2) as c_int, f);
        }
    }
    fclose(f);
}

/// `static void maybe_dump()`  (event.c:212)
unsafe fn maybe_dump() {
    if dump_list_init == 0 {
        dump_list = getenv(cstr(b"ABUSE_DUMP_FRAMES\0"));
        dump_list_init = 1;
    }
    if dump_list.is_null() {
        return;
    }
    let mut p = dump_list;
    while *p != 0 {
        let mut end: *mut c_char = null_mut();
        let v = strtol(p, addr_of_mut!(end), 10);
        if end == p as *mut c_char {
            break;
        }
        if v == hl_frame {
            dump_ppm(v);
        }
        p = if *end != 0 { end.add(1) } else { end };
    }
}

/// `int hl_live_active()`  (event.c:225)
#[export_name = "_Z14hl_live_activev"]
pub unsafe extern "C" fn hl_live_active() -> c_int {
    live
}

/// `void hl_live_sync(const char *status)`  (event.c:228): called once per game step with a status line
#[export_name = "_Z12hl_live_syncPKc"]
pub unsafe extern "C" fn hl_live_sync(status: *const c_char) {
    if live == 0 {
        return;
    }
    fprintf(live_out, cstr(b"%s unit=%lld\n\0"), status, hl_clock_us / (hl_frame_us as i64) + 1);
    fflush(live_out);
    let mut line = [0 as c_char; 256];
    loop {
        if fgets(line.as_mut_ptr(), 256, live_in).is_null() {
            hl_exit(); // driver gone: stop
        }
        if strncmp(line.as_ptr(), cstr(b"go\0"), 2) == 0 {
            return;
        }
        if strncmp(line.as_ptr(), cstr(b"quit\0"), 4) == 0 {
            hl_exit();
        }
        let mut a = [0 as c_char; 32];
        let mut b = [0 as c_char; 64];
        let mut c = [0 as c_char; 64];
        let mut d = [0 as c_char; 64];
        let n = sscanf(
            line.as_ptr(),
            cstr(b"%31s %63s %63s %63s\0"),
            a.as_mut_ptr(),
            b.as_mut_ptr(),
            c.as_mut_ptr(),
            d.as_mut_ptr(),
        );
        if lq_n >= 4096 {
            continue;
        }
        let mut e = sev { frame: 0, kind: 0, a: 0, b: 0, c: 0 };
        e.frame = (hl_clock_us / (hl_frame_us as i64) + 1) as i32;
        e.a = 0;
        e.b = 0;
        e.c = 0;
        if strcmp(a.as_ptr(), cstr(b"key\0")) == 0 && n >= 3 {
            e.kind = if strcmp(b.as_ptr(), cstr(b"up\0")) == 0 { 1 } else { 0 };
            e.a = parse_key(c.as_ptr());
        } else if strcmp(a.as_ptr(), cstr(b"mouse\0")) == 0 && n >= 3 {
            e.kind = 2;
            e.a = atoi(b.as_ptr());
            e.b = atoi(c.as_ptr());
            e.c = 0;
            if n >= 4 && strncmp(d.as_ptr(), cstr(b"buttons=\0"), 8) == 0 {
                e.c = atoi(d.as_ptr().add(8));
            }
        } else {
            continue;
        }
        lq[((lq_head + lq_n) % 4096) as usize] = e;
        lq_n += 1;
    }
}

/// `void hl_frame_done()`  (event.c:251): once per update_dirty(screen), i.e. per drawn frame
#[export_name = "_Z13hl_frame_donev"]
pub unsafe extern "C" fn hl_frame_done() {
    maybe_dump();
    if !trace_fp.is_null() {
        let mut fb: u32 = 2166136261;
        for y in 0..(*screen).h as i32 {
            fb = fnv(fb, (*screen).data.add((y * (*screen).w as i32) as usize), (*screen).w as i32);
        }
        let pal = fnv(2166136261, addr_of!(hl_palette) as *const u8, 256 * 3);
        fprintf(
            trace_fp,
            cstr(b"f=%ld t=%lld rand=%u fb=%08x pal=%08x\n\0"),
            hl_frame,
            hl_clock_us,
            rand_on as u32,
            fb,
            pal,
        );
    }
    hl_frame += 1;
    hl_clock_us += hl_frame_us as i64;
    check_end();
    if hl_max_frames < 0 && !script_fp.is_null() && script_done != 0 && have_pending == 0 && live == 0 {
        hl_exit();
    }
}

/// `static void check_end()`  (event.c:270)
unsafe fn check_end() {
    if hl_max_frames >= 0 && hl_clock_us >= (hl_max_frames as i64) * (hl_frame_us as i64) {
        hl_exit();
    }
}

/// `int hl_script_event_due()`  (event.c:276)
#[export_name = "_Z19hl_script_event_duev"]
pub unsafe extern "C" fn hl_script_event_due() -> c_int {
    check_end();
    (!next_due_event().is_null()) as c_int
}

/// `int hl_script_next_event(event &ev)`  (event.c:282)
#[export_name = "_Z20hl_script_next_eventR5event"]
pub unsafe extern "C" fn hl_script_next_event(ev: *mut event) -> c_int {
    if hl_script_event_due() == 0 {
        return 0;
    }
    let s: sev;
    if next_due_event() == addr_of_mut!(pending) {
        s = pending;
        read_pending();
    } else {
        s = lq[lq_head as usize];
        lq_head = (lq_head + 1) % 4096;
        lq_n -= 1;
    }
    match s.kind {
        0 => {
            (*ev).ty = EV_KEY;
            (*ev).key = s.a;
        }
        1 => {
            (*ev).ty = EV_KEYRELEASE;
            (*ev).key = s.a;
        }
        2 => {
            (*ev).ty = if s.c != (*ev).mouse_button { EV_MOUSE_BUTTON } else { EV_MOUSE_MOVE };
            (*ev).mouse_move_x = s.a;
            (*ev).mouse_move_y = s.b;
            (*ev).mouse_button = s.c;
        }
        3 => hl_exit(),
        _ => {}
    }
    1
}

// ---- event_handler ----

/// `void event_handler::flush_screen()`  (event.c:301)
#[export_name = "_ZN13event_handler12flush_screenEv"]
pub unsafe extern "C" fn event_handler_flush_screen(_this: *mut event_handler) {
    update_dirty(screen, 0, 0);
}

/// `int event_handler::get_key_flags()`  (event.c:303)
#[export_name = "_ZN13event_handler13get_key_flagsEv"]
pub unsafe extern "C" fn event_handler_get_key_flags(_this: *mut event_handler) -> c_int {
    0
}

/// `int event_handler::event_waiting()`  (event.c:305)
#[export_name = "_ZN13event_handler13event_waitingEv"]
pub unsafe extern "C" fn event_handler_event_waiting(this: *mut event_handler) -> c_int {
    if crate::ports::video::hl_sdl_on != 0 {
        sdl_pump(this);
    }
    if (*this).ewaiting != 0 {
        return 1;
    }
    // events pushed by the GUI (push_event) count as waiting; the X11 port only noticed them when the next
    // X event happened to arrive.
    if !(*this).events.fn_.is_null() || hl_script_event_due() != 0 {
        (*this).ewaiting = 1;
    }
    (*this).ewaiting
}

/// shim/event.cc: `event_handler::event_handler(image *screen, palette *pal)`  (event.c:314)
#[export_name = "_ZN13event_handlerC2EP5imageP7palette"]
pub unsafe extern "C" fn abuse_event_handler_ctor(this: *mut event_handler, screen_: *mut image, pal: *mut palette) {
    // implicit member constructors run before the body, in declaration order: sc (its sprites list), events
    crate::ports::linked::abuse_linked_list_ctor(&raw mut (*this).sc.sprites, core::ptr::null_mut());
    crate::ports::linked::abuse_linked_list_ctor(&raw mut (*this).events, core::ptr::null_mut());
    (*this).mouse = abuse_event_new_mouse(screen_, pal);
    (*this).mhere = 1;
    (*this).last_keystat = 0;
    (*this).ewaiting = 0;
}

/// shim/event.cc: `event_handler::~event_handler() { delete mouse; }`  (event.c:366)
#[export_name = "_ZN13event_handlerD2Ev"]
pub unsafe extern "C" fn abuse_event_handler_dtor(this: *mut event_handler) {
    abuse_event_delete_mouse((*this).mouse);
    // implicit member destructors, reverse declaration order: events, then sc.sprites
    crate::ports::linked::abuse_linked_list_dtor(&raw mut (*this).events);
    crate::ports::linked::abuse_linked_list_dtor(&raw mut (*this).sc.sprites);
}

// ---- new/delete of event and JCMouse (formerly shim/common/tramp_event.cc) ----
// event (linked_node base, no virtuals of its own): vtable slots compare (0, the base's default, returns 0),
// D1 (1), D0 (2, the deleting destructor = operator delete).
#[repr(C)]
pub struct EventVt {
    off_to_top: isize,
    typeinfo: *const c_void,
    compare: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int) -> c_int,
    d1: unsafe extern "C" fn(*mut c_void),
    d0: unsafe extern "C" fn(*mut c_void),
}
unsafe impl Sync for EventVt {}
unsafe extern "C" fn ev_compare(_this: *mut c_void, _n1: *mut c_void, _field: c_int) -> c_int { 0 }
unsafe extern "C" fn ev_d1(_this: *mut c_void) {}
unsafe extern "C" fn ev_d0(this: *mut c_void) { crate::ports::jmalloc::operator_delete(this) }
static EVENT_VT: EventVt = EventVt { off_to_top: 0, typeinfo: core::ptr::null(), compare: ev_compare, d1: ev_d1, d0: ev_d0 };

/// `new event`: linked_node() (nextp = lastp = NULL) and the vptr; the other members are not initialised, as in C++.
#[no_mangle]
pub unsafe extern "C" fn abuse_event_new() -> *mut event {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<event>() as u32) as *mut event;
    (*p).node.nextp = core::ptr::null_mut();
    (*p).node.lastp = core::ptr::null_mut();
    (*p).node.vptr = (&EVENT_VT as *const EventVt as *const u8).add(8) as *const c_void;
    p
}

/// `delete e` on an event: the virtual deleting destructor (D0 = operator delete).
#[no_mangle]
pub unsafe extern "C" fn abuse_event_delete(e: *mut event) {
    if !e.is_null() {
        crate::ports::jmalloc::operator_delete(e as *mut c_void)
    }
}

/// `new JCMouse(screen, pal)`.
#[no_mangle]
pub unsafe extern "C" fn abuse_event_new_mouse(scr: *mut image, pal: *mut palette) -> *mut JCMouse {
    let p = crate::ports::jmalloc::operator_new(core::mem::size_of::<JCMouse>() as u32) as *mut JCMouse;
    crate::ports::mouse::abuse_jcmouse_ctor(p, scr, pal);
    p
}

/// `delete m` on a JCMouse (no vtable): ~JCMouse(), then operator delete.
#[no_mangle]
pub unsafe extern "C" fn abuse_event_delete_mouse(m: *mut JCMouse) {
    if m.is_null() {
        return;
    }
    crate::ports::mouse::abuse_jcmouse_dtor(m);
    crate::ports::jmalloc::operator_delete(m as *mut c_void);
}

// ---- SDL2 input (4.9, `-sdl`): SDL events become game events on the event_handler queue ----
// SDL_Event (SDL 2 ABI, the same on i386): type u32 @0. Keyboard: sym i32 @20 (keysym.sym), state u8 @12.
// MouseMotion: state u32 @16, x @20, y @24. MouseButton: which u32 @12, button u8 @16, state u8 @17, x @20, y @24.
const SDL_QUIT: u32 = 0x100;
const SDL_KEYDOWN: u32 = 0x300;
const SDL_KEYUP: u32 = 0x301;
const SDL_MOUSEMOTION: u32 = 0x400;
const SDL_MOUSEBUTTONDOWN: u32 = 0x401;
const SDL_MOUSEBUTTONUP: u32 = 0x402;
const SDL_SCANCODE_MASK: i32 = 1 << 30;

extern "C" {
    fn SDL_PollEvent(ev: *mut u8) -> c_int;
    fn SDL_Delay(ms: u32);
}

/// JK_ key code for an SDL keysym (keys.hpp): ASCII keys keep their code, the named keys map to JK_ values.
fn sdl_key_code(sym: i32) -> Option<i32> {
    if sym & SDL_SCANCODE_MASK == 0 {
        return Some(sym);
    }
    let sc = sym & !SDL_SCANCODE_MASK;
    Some(match sc {
        58..=67 => JK_F1 + (sc - 58), // F1..F10 (F11, F12 have no JK_ code)
        73 => JK_INSERT,
        74 => JK_HOME,
        75 => JK_PAGEUP,
        76 => JK_DEL,
        77 => JK_END,
        78 => JK_PAGEDOWN,
        79 => JK_RIGHT,
        80 => JK_LEFT,
        81 => JK_DOWN,
        82 => JK_UP,
        224 => JK_CTRL_L,
        225 => JK_SHIFT_L,
        226 => JK_ALT_L,
        228 => JK_CTRL_R,
        229 => JK_SHIFT_R,
        230 => JK_ALT_R,
        57 => JK_CAPS,
        83 => JK_NUM_LOCK,
        _ => return None,
    })
}

/// Queues one event (a new `event` on the handler's list) and marks an event waiting.
unsafe fn sdl_queue(this: *mut event_handler, ty: i32, mx: i32, my: i32, but: i32, key: i32) {
    let e = abuse_event_new();
    (*e).ty = ty;
    (*e).mouse_move_x = mx;
    (*e).mouse_move_y = my;
    (*e).mouse_button = but;
    (*e).key = key;
    (*e).window = null_mut();
    linked_list_add_end(addr_of_mut!((*this).events), e as *mut linked_node);
    (*this).ewaiting = 1;
}

/// Drains the SDL event queue into the handler. Button state is kept as the game's bit mask (LEFT_BUTTON 1,
/// RIGHT_BUTTON 2). SDL_QUIT ends the process, as the headless exit does.
unsafe fn sdl_pump(this: *mut event_handler) {
    static mut BUT: i32 = 0;
    let mut buf = [0u8; 128];
    while SDL_PollEvent(buf.as_mut_ptr()) != 0 {
        let ty = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        let i32_at = |o: usize| i32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
        match ty {
            SDL_QUIT => hl_exit(),
            SDL_KEYDOWN | SDL_KEYUP => {
                if let Some(k) = sdl_key_code(i32_at(20)) {
                    let t = if ty == SDL_KEYDOWN { EV_KEY } else { EV_KEYRELEASE };
                    sdl_queue(this, t, 0, 0, 0, k);
                }
            }
            SDL_MOUSEMOTION => {
                let (x, y) = (i32_at(20), i32_at(24));
                let st = i32_at(16) as u32;
                BUT = ((st & 1) != 0) as i32 | ((((st & 4) != 0) as i32) << 1);
                jcmouse_update((*this).mouse, x, y, BUT);
                sdl_queue(this, EV_MOUSE_MOVE, x, y, BUT, 0);
            }
            SDL_MOUSEBUTTONDOWN | SDL_MOUSEBUTTONUP => {
                let (x, y) = (i32_at(20), i32_at(24));
                let bit = match buf[16] {
                    1 => 1,
                    3 => 2,
                    _ => 0,
                };
                if bit != 0 {
                    BUT = if ty == SDL_MOUSEBUTTONDOWN { BUT | bit } else { BUT & !bit };
                }
                jcmouse_update((*this).mouse, x, y, BUT);
                sdl_queue(this, EV_MOUSE_BUTTON, x, y, BUT, 0);
            }
            _ => {}
        }
    }
}

/// `void event_handler::get_event(event &ev)`  (event.c:323)
#[export_name = "_ZN13event_handler9get_eventER5event"]
pub unsafe extern "C" fn event_handler_get_event(this: *mut event_handler, ev: *mut event) {
    // The real backends spin here until something arrives. With a virtual clock that would hang forever,
    // so the clock advances while waiting.
    while (*this).ewaiting == 0 && event_handler_event_waiting(this) == 0 {
        if crate::ports::video::hl_sdl_on != 0 {
            SDL_Delay(1);
        } else {
            hl_clock_us += 1000;
        }
    }

    let ep = (*this).events.fn_ as *mut event;
    if !ep.is_null() {
        // ev=*ep: the implicit copy assignment copies everything but the vptr (bytes 0..4)
        core::ptr::copy_nonoverlapping((ep as *const u8).add(4), (ev as *mut u8).add(4), 72);
        linked_list_unlink(addr_of_mut!((*this).events), ep as *mut linked_node);
        abuse_event_delete(ep);
        (*this).ewaiting = ((!(*this).events.fn_.is_null()) || hl_script_event_due() != 0) as c_int;
    } else {
        let m = (*this).mouse;
        (*ev).mouse_move_x = if (*m).here != 0 { (*m).mx } else { 0 };
        (*ev).mouse_move_y = if (*m).here != 0 { (*m).my } else { 0 };
        (*ev).mouse_button = (*m).but;
        (*ev).ty = EV_SPURIOUS;
        (*ev).key = 0;
        (*ev).window = null_mut();
        if hl_script_next_event(ev) != 0 {
            if !getenv(cstr(b"ABUSE_HL_DEBUG\0")).is_null() {
                fprintf(
                    stderr,
                    cstr(b"hl event t=%lld type=%d key=%d xy=%d,%d btn=%d\n\0"),
                    hl_clock_us,
                    (*ev).ty,
                    (*ev).key,
                    (*ev).mouse_move_x,
                    (*ev).mouse_move_y,
                    (*ev).mouse_button,
                );
            }
            if (*ev).ty == EV_MOUSE_MOVE || (*ev).ty == EV_MOUSE_BUTTON {
                jcmouse_update(m, (*ev).mouse_move_x, (*ev).mouse_move_y, (*ev).mouse_button);
            }
        }
        (*this).ewaiting = 0;
    }
}

/// `void event_handler::add_redraw(int X1, int Y1, int X2, int Y2, void *Start)`  (event.c:357)
#[export_name = "_ZN13event_handler10add_redrawEiiiiPv"]
pub unsafe extern "C" fn event_handler_add_redraw(this: *mut event_handler, x1: c_int, y1: c_int, x2: c_int, y2: c_int, start: *mut c_void) {
    let ev = abuse_event_new();
    (*ev).ty = EV_REDRAW;
    (*ev).redraw_x1 = x1;
    (*ev).redraw_x2 = x2;
    (*ev).redraw_y1 = y1;
    (*ev).redraw_y2 = y2;
    (*ev).redraw_start = start;
    linked_list_add_end(addr_of_mut!((*this).events), ev as *mut linked_node);
}

#[export_name = "_ZN13event_handlerC1EP5imageP7palette"]
pub unsafe extern "C" fn event_handler_ctor_c1(this: *mut event_handler, screen_: *mut image, pal: *mut palette) {
    abuse_event_handler_ctor(this, screen_, pal)
}

#[export_name = "_ZN13event_handlerD1Ev"]
pub unsafe extern "C" fn event_handler_dtor_d1(this: *mut event_handler) {
    abuse_event_handler_dtor(this)
}
