// Headless backend: virtual clock.  Nothing here reads the wall clock and
// nothing ever sleeps, so calc_speed()/frame_panic()/menu timers are
// deterministic functions of the call sequence.
#include <stdio.h>
#include <stdlib.h>
#include "timing.hpp"
#include "headless.h"

long long hl_clock_us=0;
long hl_frame_us=66667;      // ~15 fps, the game's nominal tick rate

void timer_init() { ; }
void timer_uninit() { ; }

double time_marker::diff_time(time_marker *other)
{
  return (double)(seconds-other->seconds)+
         (double)(micro_seconds-other->micro_seconds)/1000000;
}

void time_marker::get_time()
{
  hl_clock_us+=HL_GETTIME_TICK_US;
  seconds=(long)(hl_clock_us/1000000);
  micro_seconds=(long)(hl_clock_us%1000000);
}

time_marker::time_marker()
{ get_time(); }

void milli_wait(unsigned wait_time)
{
  hl_clock_us+=(long long)wait_time*1000;
}
