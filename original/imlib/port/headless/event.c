// Headless backend: events come from an input script, and the per-frame
// trace/virtual-clock hook lives here too.
//
// Script format (one event per line, '#' starts a comment):
//   <frame> key   down|up <key>      key = JK_NAME | single char | number
//   <frame> mouse <x> <y> [buttons=<mask>]
//   <frame> quit
// "frame" is virtual time in units of one frame (66.667 ms of virtual clock),
// not a count of drawn frames: idle loops (menus) poll without drawing, and
// the clock must still be able to reach the next scripted event.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <dirent.h>
#include <unistd.h>
#include <fcntl.h>
#include <signal.h>
#include <sys/stat.h>
#include "system.h"
#include "image.hpp"
#include "palette.hpp"
#include "video.hpp"
#include "macs.hpp"
#include "mouse.hpp"
#include "event.hpp"
#include "sprite.hpp"
#include "headless.h"

extern uchar hl_palette[256*3];
extern unsigned short rand_on;

long hl_frame=0;
static long hl_max_frames=-1;
static FILE *trace_fp=NULL;
static FILE *script_fp=NULL;
static int script_done=1;

struct sev { long frame; int kind; int a,b,c; };   // kind: 0 key down,1 key up,2 mouse,3 quit
static sev pending; static int have_pending=0;

static struct { const char *n; int k; } keynames[]=
{ {"JK_BACKSPACE",JK_BACKSPACE},{"JK_TAB",JK_TAB},{"JK_ENTER",JK_ENTER},{"JK_ESC",JK_ESC},
  {"JK_SPACE",JK_SPACE},{"JK_UP",JK_UP},{"JK_DOWN",JK_DOWN},{"JK_LEFT",JK_LEFT},
  {"JK_RIGHT",JK_RIGHT},{"JK_CTRL_L",JK_CTRL_L},{"JK_CTRL_R",JK_CTRL_R},{"JK_ALT_L",JK_ALT_L},
  {"JK_ALT_R",JK_ALT_R},{"JK_SHIFT_L",JK_SHIFT_L},{"JK_SHIFT_R",JK_SHIFT_R},{"JK_CAPS",JK_CAPS},
  {"JK_NUM_LOCK",JK_NUM_LOCK},{"JK_HOME",JK_HOME},{"JK_END",JK_END},{"JK_DEL",JK_DEL},
  {"JK_F1",JK_F1},{"JK_F2",JK_F2},{"JK_F3",JK_F3},{"JK_F4",JK_F4},{"JK_F5",JK_F5},
  {"JK_F6",JK_F6},{"JK_F7",JK_F7},{"JK_F8",JK_F8},{"JK_F9",JK_F9},{"JK_F10",JK_F10},
  {"JK_INSERT",JK_INSERT},{"JK_PAGEUP",JK_PAGEUP},{"JK_PAGEDOWN",JK_PAGEDOWN},
  {NULL,0} };

static int parse_key(const char *s)
{
  for (int i=0;keynames[i].n;i++)
    if (!strcmp(s,keynames[i].n)) return keynames[i].k;
  if (s[0] && !s[1]) return (unsigned char)s[0];
  return atoi(s);
}

// ---- live mode (-live): a driver on fds 3 (commands in) / 4 (status out) ----
// At every game step the game sends one status line and then reads commands
// until "go".  Commands become ordinary scripted events scheduled at the next
// unit boundary, so a recorded session replays open-loop exactly.
static int live=0;
static FILE *live_in=NULL,*live_out=NULL;
static sev lq[4096]; static int lq_head=0,lq_n=0;

static sev *next_due_event()
{
  long long fu=hl_frame_us;
  sev *f=(have_pending && (long long)pending.frame*fu<=hl_clock_us) ? &pending : NULL;
  sev *l=(lq_n && (long long)lq[lq_head].frame*fu<=hl_clock_us) ? &lq[lq_head] : NULL;
  if (f && l) return (l->frame<f->frame) ? l : f;   // ties: script file first
  return f?f:l;
}

static void read_pending()
{
  char line[256];
  have_pending=0;
  while (!script_done && fgets(line,sizeof(line),script_fp))
  {
    char *p=line;
    while (isspace((unsigned char)*p)) p++;
    if (!*p || *p=='#') continue;
    char kind[32]="",a1[64]="",a2[64]="",a3[64]="";
    long fr;
    int n=sscanf(p,"%ld %31s %63s %63s %63s",&fr,kind,a1,a2,a3);
    if (n<2) { fprintf(stderr,"headless: bad script line: %s",line); exit(1); }
    pending.frame=fr; pending.a=pending.b=pending.c=0;
    if (!strcmp(kind,"key") && n>=4)
    { pending.kind=!strcmp(a1,"up")?1:0; pending.a=parse_key(a2); }
    else if (!strcmp(kind,"mouse") && n>=4)
    { pending.kind=2; pending.a=atoi(a1); pending.b=atoi(a2);
      pending.c=0; if (n>=5 && !strncmp(a3,"buttons=",8)) pending.c=atoi(a3+8); }
    else if (!strcmp(kind,"quit")) pending.kind=3;
    else { fprintf(stderr,"headless: bad script line: %s",line); exit(1); }
    have_pending=1;
    return;
  }
  script_done=1;
}

#ifdef HL_COVERAGE
extern "C" void __gcov_dump(void);
#endif
// Leave without running static destructors (image_list would delete stack images).
static void trace_close();
static void hl_exit()
{
  trace_close();
#ifdef HL_COVERAGE
  __gcov_dump();
#endif
  _exit(0);
}
static void check_end();
static unsigned fnv(unsigned h, const unsigned char *p, long n);

// End of run: hash every file the game wrote into $ABUSE_SAVE_PATH
// (save games, config...), in name order, so file output is part of the oracle.
static int cmpname(const void *a, const void *b)
{ return strcmp(*(char *const *)a,*(char *const *)b); }

static void trace_files()
{
  const char *dir=getenv("ABUSE_SAVE_PATH");
  if (!dir || !trace_fp) return;
  DIR *d=opendir(dir);
  if (!d) return;
  char *names[1024]; int n=0;
  while (struct dirent *e=readdir(d))
    if (e->d_name[0]!='.' && n<1024) names[n++]=strdup(e->d_name);
  closedir(d);
  qsort(names,n,sizeof(char *),cmpname);
  for (int i=0;i<n;i++)
  {
    char path[1024]; sprintf(path,"%s/%s",dir,names[i]);
    FILE *f=fopen(path,"rb");
    unsigned h=2166136261u; long len=0; unsigned char buf[4096]; size_t k;
    if (f) { while ((k=fread(buf,1,sizeof(buf),f))>0) { h=fnv(h,buf,k); len+=k; } fclose(f); }
    fprintf(trace_fp,"file %s len=%ld fnv=%08x\n",names[i],len,h);
    free(names[i]);
  }
}

static void trace_close()
{
  if (trace_fp) { trace_files(); fclose(trace_fp); trace_fp=NULL; }
}

void hl_trace_line(const char *line)
{ if (trace_fp) fprintf(trace_fp,"%s\n",line); }

void hl_parse_args(int argc, char **argv)
{
  const char *script=NULL,*trace=NULL;
  for (int i=1;i<argc;i++)
  {
    if (!strcmp(argv[i],"-script") && i+1<argc) script=argv[++i];
    else if (!strcmp(argv[i],"-trace") && i+1<argc) trace=argv[++i];
    else if (!strcmp(argv[i],"-frames") && i+1<argc) hl_max_frames=atol(argv[++i]);
    else if (!strcmp(argv[i],"-live")) live=1;
  }
  if (script)
  {
    script_fp=fopen(script,"r");
    if (!script_fp) { fprintf(stderr,"headless: cannot open script %s\n",script); exit(1); }
    script_done=0;
    read_pending();
  }
  if (live)
  {
    live_in=fdopen(3,"r"); live_out=fdopen(4,"w");
    if (!live_in || !live_out) { fprintf(stderr,"headless: -live needs fds 3 and 4\n"); exit(1); }
  }
  if (trace)
  {
    trace_fp=fopen(trace,"w");
    if (!trace_fp) { fprintf(stderr,"headless: cannot open trace %s\n",trace); exit(1); }
    setvbuf(trace_fp,NULL,_IOLBF,0);
    atexit(trace_close);
  }
}

static unsigned fnv(unsigned h, const unsigned char *p, long n)
{ while (n--) { h^=*p++; h*=16777619u; } return h; }

void hl_trace_sound(const char *what, const char *name, int a, int b, int c)
{
  if (trace_fp)
    fprintf(trace_fp,"  snd %s %s %d %d %d\n",what,name,a,b,c);
}

// debugging aid: ABUSE_DUMP_FRAMES="10,50,100" writes $ABUSE_DUMP_DIR/frameNNNN.ppm
static void dump_ppm(long n)
{
  const char *dir=getenv("ABUSE_DUMP_DIR");
  char name[512];
  sprintf(name,"%s/frame%05ld.ppm",dir?dir:".",n);
  FILE *f=fopen(name,"wb");
  if (!f) return;
  fprintf(f,"P6\n%d %d\n255\n",screen->width(),screen->height());
  for (int y=0;y<screen->height();y++)
  {
    unsigned char *sl=screen->scan_line(y);
    for (int x=0;x<screen->width();x++)
    { unsigned char *c=hl_palette+sl[x]*3;
      fputc(c[0],f); fputc(c[1],f); fputc(c[2],f); }
  }
  fclose(f);
}

static void maybe_dump()
{
  static const char *list=getenv("ABUSE_DUMP_FRAMES");
  if (!list) return;
  for (const char *p=list;*p;)
  {
    char *end; long v=strtol(p,&end,10);
    if (end==p) break;
    if (v==hl_frame) dump_ppm(v);
    p=*end?end+1:end;
  }
}

int hl_live_active() { return live; }

// "fork CMD STATUS": the game copies itself, so a driver can try several inputs from one state
// without replaying up to it (tools/runplan.py).  The copy talks over the two named pipes.
// A forked process shares its parent's file offsets, so every open file is replaced first:
// read-only files are opened again, read/write ones copied, write-only ones (trace) dropped.
static void own_files()
{
  int fds[256],n=0;
  DIR *d=opendir("/proc/self/fd");
  if (!d) _exit(1);
  while (struct dirent *e=readdir(d))
    if (e->d_name[0]!='.' && atoi(e->d_name)!=dirfd(d) && n<256) fds[n++]=atoi(e->d_name);
  closedir(d);
  for (int i=0;i<n;i++)
  {
    struct stat sb;
    int fd=fds[i];
    if (fstat(fd,&sb) || !S_ISREG(sb.st_mode)) continue;
    int mode=fcntl(fd,F_GETFL)&O_ACCMODE;
    long pos=lseek(fd,0,SEEK_CUR);
    int own;
    if (mode==O_WRONLY) own=open("/dev/null",O_WRONLY);
    else if (mode==O_RDONLY)
    { char name[64]; sprintf(name,"/proc/self/fd/%d",fd); own=open(name,O_RDONLY); }
    else
    {
      FILE *t=tmpfile();
      own=t ? dup(fileno(t)) : -1;
      char buf[65536]; long at=0,k;
      while (own>=0 && (k=pread(fd,buf,sizeof(buf),at))>0)
      { if (write(own,buf,k)!=k) _exit(1); at+=k; }
      if (t) fclose(t);
    }
    if (own<0) _exit(1);
    if (mode!=O_WRONLY) lseek(own,pos,SEEK_SET);
    dup2(own,fd); close(own);
  }
}

static void fork_live(const char *cmd, const char *status)
{
  fflush(NULL);
  signal(SIGCHLD,SIG_IGN);              // copies are reaped by the kernel
  if (fork()) return;
  trace_fp=NULL;
  close(fileno(live_in)); close(fileno(live_out));
  own_files();
  live_in=fopen(cmd,"r"); live_out=fopen(status,"w");
  if (!live_in || !live_out) _exit(1);
}

static int warp_x,warp_y,warp_set=0;
int hl_live_warp(int *x, int *y)
{
  if (!warp_set) return 0;
  *x=warp_x; *y=warp_y; warp_set=0;
  return 1;
}

// Called once per game step with a status line; returns when the driver says "go".
void hl_live_sync(const char *status)
{
  if (!live) return;
  fprintf(live_out,"%s unit=%lld\n",status,hl_clock_us/hl_frame_us+1);
  fflush(live_out);
  char line[256];
  for (;;)
  {
    if (!fgets(line,sizeof(line),live_in)) hl_exit();      // driver gone: stop
    if (!strncmp(line,"go",2)) return;
    if (!strncmp(line,"quit",4)) hl_exit();
    char a[32]="",b[64]="",c[64]="",d[64]="";
    int n=sscanf(line,"%31s %63s %63s %63s",a,b,c,d);
    if (!strcmp(a,"fork") && n>=3) { fork_live(b,c); continue; }
    if (!strcmp(a,"warp") && n>=3) { warp_x=atoi(b); warp_y=atoi(c); warp_set=1; continue; }   // test aid
    if (lq_n>=4096) continue;
    sev e; e.frame=hl_clock_us/hl_frame_us+1; e.a=e.b=e.c=0;
    if (!strcmp(a,"key") && n>=3) { e.kind=!strcmp(b,"up")?1:0; e.a=parse_key(c); if (n>=4) e.frame+=atoi(d); }
    else if (!strcmp(a,"mouse") && n>=3)
    { e.kind=2; e.a=atoi(b); e.b=atoi(c); e.c=0; if (n>=4 && !strncmp(d,"buttons=",8)) e.c=atoi(d+8); }
    else continue;
    lq[(lq_head+lq_n)%4096]=e; lq_n++;
  }
}

void hl_frame_done()
{
  maybe_dump();
  if (trace_fp)
  {
    unsigned fb=2166136261u;
    for (int y=0;y<screen->height();y++)
      fb=fnv(fb,screen->scan_line(y),screen->width());
    unsigned pal=fnv(2166136261u,hl_palette,sizeof(hl_palette));
    fprintf(trace_fp,"f=%ld t=%lld rand=%u fb=%08x pal=%08x\n",
            hl_frame,hl_clock_us,(unsigned)rand_on,fb,pal);
  }
  hl_frame++;
  hl_clock_us+=hl_frame_us;
  check_end();
  if (hl_max_frames<0 && script_fp && script_done && !have_pending && !live)
  { hl_exit(); }
}

static void check_end()
{
  if (hl_max_frames>=0 && hl_clock_us>=(long long)hl_max_frames*hl_frame_us)
  { hl_exit(); }
}

int hl_script_event_due()
{
  check_end();
  return next_due_event()!=NULL;
}

int hl_script_next_event(event &ev)
{
  if (!hl_script_event_due()) return 0;
  sev s;
  if (next_due_event()==&pending) { s=pending; read_pending(); }
  else { s=lq[lq_head]; lq_head=(lq_head+1)%4096; lq_n--; }
  switch (s.kind)
  {
    case 0: ev.type=EV_KEY; ev.key=s.a; break;
    case 1: ev.type=EV_KEYRELEASE; ev.key=s.a; break;
    case 2: ev.type=(s.c!=ev.mouse_button)?EV_MOUSE_BUTTON:EV_MOUSE_MOVE;
            ev.mouse_move.x=s.a; ev.mouse_move.y=s.b; ev.mouse_button=s.c; break;
    case 3: hl_exit();
  }
  return 1;
}

// ---- event_handler ----

void event_handler::flush_screen() { update_dirty(screen); }

int event_handler::get_key_flags() { return 0; }

int event_handler::event_waiting()
{
  if (ewaiting) return 1;
  // events pushed by the GUI (push_event) count as waiting; the X11 port only
  // noticed them when the next X event happened to arrive.
  if (events.first() || hl_script_event_due()) ewaiting=1;
  return ewaiting;
}

event_handler::event_handler(image *screen, palette *pal)
{
  CHECK(screen && pal);
  mouse=new JCMouse(screen,pal);
  mhere=1;
  last_keystat=0;
  ewaiting=0;
}

void event_handler::get_event(event &ev)
{
  // The real backends spin here until something arrives.  With a virtual
  // clock that would hang forever, so the clock advances while waiting.
  while (!ewaiting && !event_waiting())
    hl_clock_us+=1000;

  event *ep=(event *)events.first();
  if (ep)
  {
    ev=*ep;
    events.unlink((linked_node *)ep);
    delete ep;
    ewaiting=events.first()!=NULL || hl_script_event_due();
  }
  else
  {
    ev.mouse_move.x=mouse->x();
    ev.mouse_move.y=mouse->y();
    ev.mouse_button=mouse->button();
    ev.type=EV_SPURIOUS;
    ev.key=0;
    ev.window=NULL;
    if (hl_script_next_event(ev))
    {
      if (getenv("ABUSE_HL_DEBUG"))
        fprintf(stderr,"hl event t=%lld type=%d key=%d xy=%d,%d btn=%d\n",hl_clock_us,ev.type,ev.key,ev.mouse_move.x,ev.mouse_move.y,ev.mouse_button);
      if (ev.type==EV_MOUSE_MOVE || ev.type==EV_MOUSE_BUTTON)
        mouse->update(ev.mouse_move.x,ev.mouse_move.y,ev.mouse_button);
    }
    ewaiting=0;
  }
}

void event_handler::add_redraw(int X1, int Y1, int X2, int Y2, void *Start)
{
  event *ev=new event;
  ev->type=EV_REDRAW;
  ev->redraw.x1=X1; ev->redraw.x2=X2;
  ev->redraw.y1=Y1; ev->redraw.y2=Y2; ev->redraw.start=Start;
  events.add_end((linked_node *)ev);
}

event_handler::~event_handler() { delete mouse; }
