// timing.c: the time_marker constructor stays in C++ (C1/C2 variants); the body is in ports/timing.rs.
#include "timing.hpp"

extern "C" void abuse_time_marker_ctor(time_marker *self);

time_marker::time_marker() { abuse_time_marker_ctor(this); }
