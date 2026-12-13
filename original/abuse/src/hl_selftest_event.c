#ifdef HEADLESS
// event (headless): the event queue (push_event, add_redraw, event_waiting, get_event, FIFO order), scripted events
// read by hl_parse_args(-script) and fired by moving the virtual clock, mouse state updates from the script,
// the trace file (-trace: hl_trace_line and the per-frame line of hl_frame_done via flush_screen), get_key_flags.
// The script's events are at frames 10^12 and later, so they are never due unless this group moves the clock;
// the script's final line is a quit that is never fired. The script therefore stays open for later groups with
// nothing due (no event, no exit). Globals saved and restored: screen, hl_frame, hl_clock_us, hl_palette.
// Not tested: hl_exit paths, -live, dump_ppm, the ABUSE_HL_DEBUG line, trace_files at exit.
// event_handler objects are never deleted (its destructor deletes the mouse, see mouse.c's bug note).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#define private public            // get_key_flags is private; event_handler::events is read
#define class struct
#include "image.hpp"
#include "palette.hpp"
#include "sprite.hpp"
#include "mouse.hpp"
#include "event.hpp"
#include "video.hpp"
#include "headless.h"
#undef class
#undef private

extern unsigned char hl_palette[256*3];

namespace {
long trace_pos=0;
char trace_path[512];

void show_trace(const char *tag)
{
  FILE *f=fopen(trace_path,"rb");
  if (!f) { st_out("trace_missing",0); return; }
  fseek(f,trace_pos,SEEK_SET);
  char buf[2048];
  size_t n=fread(buf,1,sizeof(buf),f);
  fclose(f);
  trace_pos+=n;
  printf("%s [%u]\n",tag,(unsigned)n);
  fwrite(buf,1,n,stdout);
}

void zero_ev(event &e)
{
  e.type=0; e.mouse_move.x=e.mouse_move.y=0; e.mouse_button=0; e.key=0;
  e.key_special.alt=e.key_special.ctrl=e.key_special.shift=0;
  e.redraw.x1=e.redraw.y1=e.redraw.x2=e.redraw.y2=0; e.redraw.start=NULL;
  e.window=NULL; e.window_position.x=e.window_position.y=0;
  e.message.id=0; e.message.data=NULL;
}

event *mk_event()
{
  event *e=new event();
  zero_ev(*e);
  return e;
}

void show_event(const char *tag, event &ev)
{
  // only the fields meaningful for the event type are printed: the C++ side leaves
  // the others unset (heap or stack garbage that differs between runs)
  st_out(tag,(unsigned long)ev.type);
  st_out("key",(ev.type&(EV_KEY|EV_KEYRELEASE)) ? (unsigned long)ev.key : 0UL);
  int mouse_ev=(ev.type&(EV_MOUSE_MOVE|EV_MOUSE_BUTTON))!=0;
  st_out("mxy",mouse_ev ? (unsigned long)(ev.mouse_move.x+1000*ev.mouse_move.y) : 0UL);
  st_out("mbut",mouse_ev ? (unsigned long)ev.mouse_button : 0UL);
  int redraw_ev=(ev.type&EV_REDRAW)!=0;
  st_out("rect",redraw_ev ? (unsigned long)(ev.redraw.x1+1000*ev.redraw.y1)+1000000UL*(unsigned long)(ev.redraw.x2+1000*ev.redraw.y2) : 0UL);
  st_out("start",redraw_ev ? (unsigned long)(size_t)ev.redraw.start : 0UL);
}
}

ST_TEST(event)
{
  const char *tmp=getenv("ABUSE_TMP_PATH");
  char script_path[512];
  snprintf(script_path,sizeof(script_path),"%shl_event_script.txt",tmp ? tmp : "/tmp/");
  snprintf(trace_path,sizeof(trace_path),"%shl_event_trace.txt",tmp ? tmp : "/tmp/");

  image *saved_screen=screen;
  long saved_frame=hl_frame;
  long long saved_clock=hl_clock_us;
  unsigned char spal[256*3];
  memcpy(spal,hl_palette,sizeof(spal));

  // ---- the script (all events far in the future), then the arguments: -script and -trace ----
  {
    FILE *f=fopen(script_path,"w");
    if (!f) { st_out("script_open_failed",1); return; }
    fprintf(f,"# selftest script: the test moves the virtual clock to these frames\n");
    fprintf(f,"1000000000000 key down 65\n");
    fprintf(f,"1000000000001 key up JK_ESC\n");
    fprintf(f,"1000000000002 mouse 10 20 buttons=1\n");
    fprintf(f,"1000000000003 key down JK_F1\n");
    fprintf(f,"1000000000004 mouse 30 40\n");
    fprintf(f,"1000000000005 key down x\n");
    fprintf(f,"1000000000006 quit\n");
    fclose(f);
  }
  char *argv[]={(char *)"abuse",(char *)"-script",script_path,(char *)"-trace",trace_path};
  hl_clock_us=0;
  hl_parse_args(5,argv);             // reads the first script line; the trace file is new
  trace_pos=0;

  image *scr=new image(64,48,NULL,2);
  scr->clear(7);
  palette *pal=new palette(16);
  for (int i=0;i<16;i++) pal->set(i,i*16,255-i*16,(i*37)&255);
  event_handler *eh=new event_handler(scr,pal);

  // ---- queue: push_event counts as waiting ----
  st_out("waiting_empty",eh->event_waiting());
  st_out("ewaiting_empty",eh->ewaiting);
  event *e1=mk_event();
  e1->type=EV_KEY; e1->key=42;
  eh->push_event(e1);
  st_out("waiting_pushed",eh->event_waiting());
  st_out("ewaiting_pushed",eh->ewaiting);
  {
    event ev; zero_ev(ev);
    eh->get_event(ev);
    show_event("pushed",ev);
  }
  st_out("ewaiting_after",eh->ewaiting);

  // ---- add_redraw: rectangle and start pointer, one at a time ----
  for (int i=0;i<60;i++)
  {
    int x1=(int)st_range(100)-10, y1=(int)st_range(80)-10, x2=(int)st_range(120), y2=(int)st_range(90);
    eh->add_redraw(x1,y1,x2,y2,(void *)(unsigned long)(i*8+4));
    event ev; zero_ev(ev);
    st_out("redraw_waiting",eh->event_waiting());
    eh->get_event(ev);
    show_event("redraw",ev);
  }

  // ---- FIFO order of a mixed queue, pushed events of several types ----
  for (int round=0;round<40;round++)
  {
    int n=1+(int)st_range(5);
    for (int i=0;i<n;i++)
    {
      event *e=mk_event();
      int kind=(int)st_range(4);
      if (kind==0) { e->type=EV_KEY; e->key=(int)st_range(300); }
      else if (kind==1) { e->type=EV_MOUSE_MOVE; e->mouse_move.x=(int)st_range(640); e->mouse_move.y=(int)st_range(480); e->mouse_button=(int)st_range(8); }
      else if (kind==2) { e->type=EV_KEYRELEASE; e->key=(int)st_range(300); }
      else { e->type=EV_MESSAGE; e->message.id=(int)st_range(1000); e->message.data=NULL; }
      eh->push_event(e);
    }
    for (int i=0;i<n;i++)
    {
      event ev; zero_ev(ev);
      st_out("fifo_waiting",eh->event_waiting());
      eh->get_event(ev);
      show_event("fifo",ev);
    }
    st_out("fifo_left",eh->ewaiting);
  }

  // ---- scripted events: the clock moves to each frame, get_event fires the script ----
  for (int k=0;k<6;k++)
  {
    hl_clock_us=(long long)(1000000000000LL+k)*hl_frame_us;
    st_out("due",hl_script_event_due());
    event ev; zero_ev(ev);
    eh->get_event(ev);
    char tag[32];
    sprintf(tag,"script%d",k);
    show_event(tag,ev);
    st_out("mouse_x",eh->mouse->x());
    st_out("mouse_y",eh->mouse->y());
    st_out("mouse_b",eh->mouse->button());
  }
  hl_clock_us=0;
  st_out("due_after",hl_script_event_due());
  st_out("live",hl_live_active());
  hl_live_sync("status");            // not live: returns at once

  // ---- mouse state set by the program ----
  eh->set_mouse_position(77,88);
  int mx,my,mb;
  eh->mouse_status(mx,my,mb);
  st_out("mouse_status",mx+1000*my+1000000UL*mb);
  st_out("has_mouse",eh->has_mouse());
  st_out("key_flags",eh->get_key_flags());

  // ---- trace file and the per-frame hook: flush_screen runs update_dirty(screen) ----
  hl_trace_line("trace-line-one");
  show_trace("trace_line");
  image *old=screen;
  screen=scr;
  for (int i=0;i<3;i++)
  {
    long f0=hl_frame; long long c0=hl_clock_us;
    eh->flush_screen();
    st_out("frame_delta",hl_frame-f0);
    st_out("clock_delta",(unsigned long)(hl_clock_us-c0));
    show_trace("frame");
  }
  screen=old;

  // ---- random mix: pushes, redraws and polls (only when event_waiting says so) ----
  for (int i=0;i<400;i++)
  {
    int op=(int)st_range(5);
    if (op<2)
    {
      event *e=mk_event();
      e->type=(op==0) ? EV_KEY : EV_MOUSE_BUTTON;
      e->key=(int)st_range(300);
      e->mouse_move.x=(int)st_range(320); e->mouse_move.y=(int)st_range(200);
      e->mouse_button=(int)st_range(8);
      eh->push_event(e);
    }
    else if (op==2)
    {
      eh->add_redraw((int)st_range(50),(int)st_range(50),(int)st_range(50),(int)st_range(50),NULL);
    }
    else if (eh->event_waiting())
    {
      event ev; zero_ev(ev);
      eh->get_event(ev);
      st_out("mix_type",(unsigned long)ev.type);
      st_out("mix_key",(ev.type&(EV_KEY|EV_KEYRELEASE)) ? (unsigned long)ev.key : 0UL);
    }
    else st_out("mix_idle",0);
  }
  while (eh->event_waiting())
  {
    event ev; zero_ev(ev);
    eh->get_event(ev);
    st_out("drain",(unsigned long)ev.type);
  }
  st_out("drained_ewaiting",eh->ewaiting);

  // ---- restore ----
  screen=saved_screen;
  hl_frame=saved_frame;
  hl_clock_us=saved_clock;
  memcpy(hl_palette,spal,sizeof(spal));
}
#endif
