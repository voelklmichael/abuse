//! Startup-time layout check of Rust mirrors against the C++ compiler's view.
//! C++ side (shim/common/layout.cc) exports `const unsigned NAME[] = {sizeof(T), offsetof(T,f1), ...}`;
//! `layout_check!(NAME, T, [f1, ...])` compares it with `size_of`/`offset_of!` in an
//! .init_array constructor, so every oracle run verifies every mirrored struct.
extern "C" {
    pub fn abort() -> !;
    #[link_name = "write"]
    pub fn sys_write(fd: i32, s: *const u8, n: usize) -> isize;
}

#[macro_export]
macro_rules! layout_check {
    ($sym:ident, $ty:ty, [$($f:ident),* $(,)?]) => {
        const _: () = {
            extern "C" {
                static $sym: [u32; 1 + [$(stringify!($f)),*].len()];
            }
            extern "C" fn check() {
                let want: &[usize] = &[core::mem::size_of::<$ty>() $(, core::mem::offset_of!($ty, $f))*];
                unsafe {
                    for i in 0..want.len() {
                        if $sym[i] as usize != want[i] {
                            const MSG: &str = concat!("abuse-rs: LAYOUT MISMATCH in ", stringify!($ty), " (", stringify!($sym), ")\n");
                            $crate::layout::sys_write(2, MSG.as_ptr(), MSG.len());
                            $crate::layout::abort();
                        }
                    }
                }
            }
            #[used]
            #[link_section = ".init_array"]
            static CTOR: extern "C" fn() = check;
        };
    };
}
