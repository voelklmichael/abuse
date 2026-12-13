//! imlib/include/timing.hpp: class time_marker (no virtuals). Ctor and diff_time stay in C++ (headless/timing.c).
#[repr(C)]
pub struct time_marker {
    pub seconds: i32,
    pub micro_seconds: i32,
}

layout_check!(abuse_layout_time_marker, time_marker, [seconds, micro_seconds]);
