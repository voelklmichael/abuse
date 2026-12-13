#ifdef HEADLESS
// timing (headless virtual clock): time_marker ctor/get_time/diff_time, milli_wait, timer_init/uninit.
// Pins hl_clock_us for the group and restores it afterwards. diff_time is observed both rounded (double bytes)
// and unrounded (multiplied in x87 by the caller, as director.c does).
#include <stdio.h>
#include <limits.h>
#include "hl_selftest.hpp"
#include "timing.hpp"
#include "headless.h"

namespace {
long rnd_long(int kind)
{
  switch (kind)
  {
    case 0: return (long)st_rand();
    case 1: return (long)st_range(2000000) - 1000000;      // micro-sized values, both signs
    case 2: return LONG_MAX - (long)st_range(4);
    case 3: return LONG_MIN + (long)st_range(4);
    case 4: return (long)(st_range(3) ? 0 : 999999 + st_range(3));
    default: return (long)st_range(200000) - 100000;
  }
}
}

ST_TEST(timing)
{
  long long saved_clock=hl_clock_us;
  long saved_frame_us=hl_frame_us;
  st_out("frame_us",(unsigned long)hl_frame_us);
  // ---- get_time and the ctor (the ctor is get_time) ----
  hl_clock_us=0;
  for (int i=0;i<3000;i++)
  {
    time_marker t;
    st_out("ctor_s",(unsigned long)t.seconds);
    st_out("ctor_us",(unsigned long)t.micro_seconds);
    if (i%7==0) hl_clock_us=((long long)st_rand()<<32)|st_rand();   // 64-bit clock, including negative values
    if (i%11==0) hl_clock_us=(long long)st_rand()*1000-(long long)st_rand()*100000;
    time_marker u;
    u.get_time();
    st_out("get_s",(unsigned long)u.seconds);
    st_out("get_us",(unsigned long)u.micro_seconds);
    st_out("clock_lo",(unsigned long)(hl_clock_us&0xffffffffULL));
    st_out("clock_hi",(unsigned long)((hl_clock_us>>32)&0xffffffffULL));
  }
  // ---- milli_wait ----
  unsigned waits[]={0,1,999,1000,65535,0x7fffffffu,0x80000000u,0xffffffffu};
  for (int i=0;i<2000;i++)
  {
    unsigned w=i<8 ? waits[i] : st_rand();
    if (i%5==0) w&=0xfff;
    hl_clock_us=(long long)st_rand()*4096-(long long)st_rand()*64;
    milli_wait(w);
    st_out("wait_lo",(unsigned long)(hl_clock_us&0xffffffffULL));
    st_out("wait_hi",(unsigned long)((hl_clock_us>>32)&0xffffffffULL));
  }
  // ---- diff_time: rounded and unrounded (x87 st0) results ----
  for (int i=0;i<6000;i++)
  {
    time_marker a, b;
    a.seconds=rnd_long(i%6); a.micro_seconds=rnd_long((i/6)%6);
    b.seconds=rnd_long((i/36)%6); b.micro_seconds=rnd_long((i/216)%6);
    if (i%4==0) { a.seconds=b.seconds+(long)st_range(5)-2; a.micro_seconds=(long)st_range(1000000); }
    double d=a.diff_time(&b);
    st_bytes("diff_bytes",&d,sizeof d);
    st_out("diff_x1000",(unsigned long)(int)(a.diff_time(&b)*1000));
    st_out("diff_x1000b",(unsigned long)(int)(b.diff_time(&a)*1000));
    st_out("diff_sign",(unsigned long)(a.diff_time(&b)<0.0));
  }
  // exact boundaries
  {
    time_marker a, b;
    a.seconds=5; a.micro_seconds=0; b.seconds=4; b.micro_seconds=999999;
    st_out("edge1_x1000",(unsigned long)(int)(a.diff_time(&b)*1000));
    a.micro_seconds=1; b.micro_seconds=0; b.seconds=5;
    st_out("edge2_x1000",(unsigned long)(int)(a.diff_time(&b)*1000));
    double e=a.diff_time(&b); st_bytes("edge2_bytes",&e,sizeof e);
  }
  // timer_init / timer_uninit do nothing
  timer_init();
  timer_uninit();
  st_out("after_init_clock",(unsigned long)(hl_clock_us&0xffffffffULL));
  hl_clock_us=saved_clock;
  hl_frame_us=saved_frame_us;
}
#endif
