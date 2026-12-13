// Shared state of the headless backend (virtual clock, input script, trace).
#ifndef __HEADLESS_H_
#define __HEADLESS_H_

// ---- virtual clock (microseconds) ----
extern long long hl_clock_us;
// Every get_time() advances the clock by this much, so polling loops make
// progress even when no frame is drawn.
#define HL_GETTIME_TICK_US 50
// Each update_dirty(screen) ("frame") advances the clock by this much.
extern long hl_frame_us;

// ---- frames / script / trace ----
extern long hl_frame;                 // number of frames drawn so far
void hl_parse_args(int argc, char **argv);
void hl_frame_done();                 // called once per update_dirty(screen)
int  hl_script_event_due();           // nonzero if a scripted event is due now
struct event;
int  hl_script_next_event(struct event &ev);   // fills ev, returns 1 if one was due
void hl_trace_line(const char *line);   // raw line into the trace
int hl_live_active();
void hl_live_sync(const char *status);  // -live: status out, commands in
int hl_live_warp(int *x, int *y);        // the driver asked to move the player: 1 and the spot
void hl_trace_step();                   // game side (abuse/src/hl_trace.c)
void hl_trace_sound(const char *what, const char *name, int a, int b, int c);

#endif
