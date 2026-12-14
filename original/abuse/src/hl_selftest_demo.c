#ifdef HEADLESS
// demo.c: demo_manager (record and play back input packets through a bFILE), get_event, event_waiting.
//   events     : get_event on queued events in NORMAL and RECORDING (EV_KEY with JK_ENTER ends a recording and shows
//                the help line; mouse fields and idle_ticks), event_waiting before and after
//   packets    : save_packet in NORMAL/PLAYING (no write) and RECORDING (random sizes 0..1024, the file hashed);
//                get_packet on that file for exactly the recorded packets
//   inputs     : do_inputs RECORDING with no players, then with two non-local players (the local_player loop);
//                do_inputs PLAYING on the recorded packets with a fake view (game_to_mouse, set_mouse_position)
//   transitions: set_state between NORMAL and RECORDING and into PLAYING, where every start fails before the
//                game is touched: no level, a file that cannot be opened, a wrong signature, a short header, an
//                empty name, a level that is not on disk (with and without backslashes), and the unknown state 7.
//                A failed start from RECORDING leaves the state RECORDING with a deleted record_file (as in C++).
// Not driven here, and why: every successful start (start_recording, start_playing: they end in reset_game, which
// calls the_game->set_state(RUN_STATE)), reset_game itself, and every transition out of PLAYING (set_state(NORMAL)
// runs game::set_state(MENU_STATE)). game::set_state needs the image cache and the palette of a running game,
// which a selftest does not have; the oracle's d200-demo covers the real playback, its start and its end.
// Review-only: the save_packet write-failure branch (bFILE buffers the writes), the get_packet failure branches
// (EOF, short size word, short payload: each one ends in the PLAYING cleanup), toggle_edit_mode (dev EDIT_MODE),
// the difficulty byte and the level name written by start_recording (after load_level, before reset_game).
// Fakes: game and base are zeroed (calloc); the window manager is a real one on a 320x200 screen; the views are
// new view(NULL,NULL,n); all files are in ABUSE_TMP_PATH (tools/selftest.sh gives a private dir) and unlinked.
// Levels are never deleted here: level::~level calls load_fail, which needs the whole game.
// Every Lisp use goes through lisp_init(); the dgets hook exits(3) with a marker if lbreak is ever reached.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#define class struct   // demo_manager, view, game, level: members private by default
#include "hl_selftest.hpp"
#include "lisp.hpp"
#include "clisp.hpp"
#include "demo.hpp"
#include "game.hpp"
#include "level.hpp"
#include "view.hpp"
#include "netface.hpp"
#include "nfserver.hpp"
#include "event.hpp"
#include "jwindow.hpp"
#include "keys.hpp"
#include "id.hpp"
#include "jrand.hpp"
#include "specs.hpp"
#include "image.hpp"
#include "fonts.hpp"
#include "palette.hpp"
#include "objects.hpp"

void lisp_init(long, long);
void lisp_uninit();
void set_dprinter(void (*stat_fun)(char *));
void set_dgetter(void (*stat_fun)(char *, int));
extern int idle_ticks;                   // game.c
extern image *small_render;              // dev.c
extern int dev;                          // game.hpp
extern char **object_names;              // objects.hpp: level ctor walks object_names[0..total_objects)
extern int total_objects;

static void dm_print(char *s) { printf("%s", s); }
static void dm_dget(char *buf, int size)
{
  (void)buf; (void)size;
  printf("LISP BREAK REACHED: a demo test program is malformed\n");
  fflush(stdout);
  exit(3);
}

static void dm_path(char *out, const char *name)
{
  const char *t = getenv("ABUSE_TMP_PATH");
  sprintf(out, "%s%s", t ? t : "", name);
}

static unsigned char dm_file[1 << 18];   // file contents for hashing (demo files stay well under 256 KB)
static unsigned char dm_buf[1600];       // packet buffer for get_packet and do_inputs
static unsigned char dm_pk[1100];

static unsigned dm_readfile(const char *fn)
{
  FILE *f = fopen(fn, "rb");
  if (!f) return 0xffffffffu;
  unsigned n = (unsigned)fread(dm_file, 1, sizeof(dm_file), f);
  fclose(f);
  return n;
}

static void dm_writefile(const char *fn, const unsigned char *p, unsigned n)
{
  FILE *f = fopen(fn, "wb");
  if (!f) return;
  if (n) fwrite(p, 1, n, f);
  fclose(f);
}

// a demo header: "DEMO,VERSION:2", name size, name (with its NUL), difficulty byte
static void dm_header(const char *fn, const char *sig, const char *name, int nlen, int diff)
{
  unsigned char b[600];
  unsigned n = 14;
  memcpy(b, sig, 14);
  b[n++] = (unsigned char)nlen;
  if (nlen > 0) { memcpy(b + n, name, (unsigned)nlen); n += (unsigned)nlen; }
  b[n++] = (unsigned char)diff;
  dm_writefile(fn, b, n);
}

static void dm_drain_events(void)
{
  event ev;
  for (int i = 0; i < 64 && event_waiting(eh); i++) get_event(ev, eh);
}

// the level is never deleted (see the header)
static level *dm_level(const char *name)
{
  return new level(10, 8, (char *)name);
}

// close a demo that was opened by hand: no game code runs (the state is set, not transitioned)
static void dm_close_by_hand(void)
{
  if (demo_man.record_file) delete demo_man.record_file;
  demo_man.record_file = NULL;
  demo_man.state = demo_manager::NORMAL;
}

// events: get_event in NORMAL and RECORDING on queued events; event_waiting before and after
static void dm_events(void)
{
  event ev;
  dm_drain_events();
  for (int round = 0; round < 200; round++)
  {
    demo_man.state = st_range(2) ? demo_manager::RECORDING : demo_manager::NORMAL;
    demo_man.record_file = NULL;
    int n = 1 + st_range(3);
    for (int k = 0; k < n; k++)
    {
      event *e = new event();
      int t = st_range(4);
      e->type = t == 0 ? EV_MOUSE_MOVE : t == 1 ? EV_MOUSE_BUTTON : t == 2 ? EV_KEY_SPECIAL : EV_KEY;
      int kc = st_range(4);
      e->key = kc == 0 ? JK_ENTER : kc == 1 ? 'a' : (int)st_range(256);
      e->mouse_move.x = (int)st_range(1000) - 500;
      e->mouse_move.y = (int)st_range(1000) - 500;
      e->mouse_button = (int)st_range(8);
      eh->eh->push_event(e);
    }
    st_out("dm.ev.waiting", (unsigned long)(event_waiting(eh) != 0));
    for (int k = 0; k < n + 2 && event_waiting(eh); k++)
    {
      get_event(ev, eh);
      st_out("dm.ev.state", (unsigned long)demo_man.state);
      st_out("dm.ev.mx", (unsigned long)last_demo_mx);
      st_out("dm.ev.my", (unsigned long)last_demo_my);
      st_out("dm.ev.mbut", (unsigned long)last_demo_mbut);
      st_out("dm.ev.idle", (unsigned long)idle_ticks);
    }
    st_out("dm.ev.waiting_after", (unsigned long)(event_waiting(eh) != 0));
    // a RECORDING that ended on JK_ENTER is NORMAL now; a RECORDING that did not end is closed by hand
    if (demo_man.state == demo_manager::RECORDING) demo_man.state = demo_manager::NORMAL;
  }
  demo_man.state = demo_manager::NORMAL;
  idle_ticks = 0;
}

// packets: save_packet in NORMAL/PLAYING and RECORDING; get_packet on the recorded file, packet by packet
static void dm_packets(const char *fn)
{
  demo_man.state = demo_manager::NORMAL;
  st_out("dm.save.normal", (unsigned long)demo_man.save_packet(dm_pk, 5));
  demo_man.state = demo_manager::PLAYING;
  st_out("dm.save.playing", (unsigned long)demo_man.save_packet(dm_pk, 5));
  demo_man.state = demo_manager::NORMAL;

  demo_man.record_file = open_file((char *)fn, (char *)"wb");
  demo_man.state = demo_manager::RECORDING;
  int recorded = 0;
  for (int i = 0; i < 40; i++)
  {
    int sz = st_range(6) == 0 ? 0 : (int)st_range(1025);
    for (int j = 0; j < sz; j++) dm_pk[j] = (unsigned char)st_rand();
    st_out("dm.save.size", (unsigned long)sz);
    int r = demo_man.save_packet(dm_pk, sz);
    st_out("dm.save.ret", (unsigned long)r);
    recorded += r;
  }
  dm_close_by_hand();
  unsigned n = dm_readfile(fn);
  st_out("dm.file.len", n);
  st_bytes("dm.file", dm_file, n);

  demo_man.record_file = open_file((char *)fn, (char *)"rb");
  demo_man.state = demo_manager::PLAYING;
  for (int i = 0; i < recorded; i++)
  {
    int size = -1;
    int r = demo_man.get_packet(dm_buf, size);
    st_out("dm.get.ret", (unsigned long)r);
    st_out("dm.get.size", (unsigned long)size);
    st_bytes("dm.get.bytes", dm_buf, (unsigned)size);
  }
  dm_close_by_hand();
  st_out("dm.get.recorded", (unsigned long)recorded);
}

// inputs: do_inputs in RECORDING and PLAYING. A SYNC packet is checked against make_sync() during playback
// (view.c), so the recording and the playback use the same player list (one non-local view: the local_player
// loop runs and get_input is not called). A different list makes the game reload, so it is never played back.
static void dm_inputs(const char *fn)
{
  char nl[400];
  dm_path(nl, "dm_in_nl.dem");
  current_level = dm_level("dm_in");
  demo_man.record_file = open_file(nl, (char *)"wb");
  demo_man.state = demo_manager::RECORDING;
  player_list = NULL;
  for (int i = 0; i < 3; i++)
  {
    demo_man.do_inputs();
    unsigned n = base->packet.packet_size();
    st_out("dm.in.size", (unsigned long)n);
    st_bytes("dm.in.packet", base->packet.packet_data(), n);
  }
  view *v2 = new view(NULL, NULL, 1);
  view *v1 = new view(NULL, v2, 0);
  v1->player_number = client_number() + 1;
  v2->player_number = client_number() + 2;
  player_list = v1;
  for (int i = 0; i < 2; i++)
  {
    demo_man.do_inputs();
    unsigned n = base->packet.packet_size();
    st_out("dm.in.nonlocal.size", (unsigned long)n);
    st_bytes("dm.in.nonlocal.packet", base->packet.packet_data(), n);
  }
  player_list = NULL;
  dm_close_by_hand();
  unlink(nl);

  // RECORDING then PLAYING with the same single non-local view: 8 SYNC packets
  view *pv = new view(NULL, NULL, 0);
  pv->player_number = client_number() + 1;
  pv->pointer_x = 137;
  pv->pointer_y = 91;
  player_list = pv;
  demo_man.record_file = open_file((char *)fn, (char *)"wb");
  demo_man.state = demo_manager::RECORDING;
  for (int i = 0; i < 8; i++)
  {
    demo_man.do_inputs();
    unsigned n = base->packet.packet_size();
    st_out("dm.in.rec.size", (unsigned long)n);
    st_bytes("dm.in.rec.packet", base->packet.packet_data(), n);
  }
  dm_close_by_hand();

  // PLAYING: each do_inputs reads one of the 8 recorded packets, feeds it to the command processor and moves
  // the mouse (the last read would be the EOF read, which ends in the PLAYING cleanup: exactly 8 calls)
  demo_man.record_file = open_file((char *)fn, (char *)"rb");
  demo_man.state = demo_manager::PLAYING;
  for (int i = 0; i < 8; i++)
  {
    small_render = (i & 1) ? (image *)(void *)dm_buf : NULL;   // demo.c only compares it with NULL
    demo_man.do_inputs();
    int mx = -1, my = -1, mb = -1;
    eh->eh->mouse_status(mx, my, mb);
    st_out("dm.in.play.state", (unsigned long)demo_man.state);
    st_out("dm.in.play.mx", (unsigned long)mx);
    st_out("dm.in.play.my", (unsigned long)my);
  }
  player_list = NULL;
  delete pv;
  dm_close_by_hand();
  dm_drain_events();
}

// transitions that stop before the game is touched (see the header)
static void dm_transitions(const char *missing_level, const char *rec)
{
  char bad[400], back[400], sl[400];
  dm_path(bad, "dm_bad.dem");
  void *saved = symbol_value(l_difficulty);

  // NORMAL -> NORMAL and RECORDING -> RECORDING change nothing; the unknown state 7 matches no case
  demo_man.state = demo_manager::NORMAL;
  st_out("dm.set.same_normal", (unsigned long)demo_man.set_state(demo_manager::NORMAL, NULL));
  demo_man.state = demo_manager::RECORDING;
  demo_man.record_file = NULL;
  st_out("dm.set.same_rec", (unsigned long)demo_man.set_state(demo_manager::RECORDING, rec));
  st_out("dm.set.same_rec.state", (unsigned long)demo_man.state);
  demo_man.state = demo_manager::NORMAL;
  st_out("dm.set.unknown", (unsigned long)demo_man.set_state((demo_manager::demo_state)7, NULL));
  st_out("dm.set.unknown.state", (unsigned long)demo_man.state);

  // start_recording: no level, and a file that cannot be created
  current_level = NULL;
  st_out("dm.rec.nolevel", (unsigned long)demo_man.set_state(demo_manager::RECORDING, rec));
  st_out("dm.rec.nolevel.state", (unsigned long)demo_man.state);
  current_level = dm_level(missing_level);
  st_out("dm.rec.nofile", (unsigned long)demo_man.set_state(demo_manager::RECORDING, (char *)"/no_such_dir_dm/x.dem"));
  st_out("dm.rec.nofile.state", (unsigned long)demo_man.state);
  st_out("dm.rec.nofile.record", (unsigned long)(demo_man.record_file == NULL));

  // RECORDING -> PLAYING: the recording closes first, then the failed start leaves the state RECORDING
  demo_man.state = demo_manager::RECORDING;
  demo_man.record_file = open_file(rec, (char *)"wb");
  st_out("dm.rec_to_play.ret", (unsigned long)demo_man.set_state(demo_manager::PLAYING, (char *)"/no_such_dir_dm/y.dem"));
  st_out("dm.rec_to_play.state", (unsigned long)demo_man.state);
  demo_man.state = demo_manager::NORMAL;
  demo_man.record_file = NULL;

  // start_playing: a file that cannot be opened, wrong signatures, a short header, an empty name, a level that
  // is not on disk (the probe fails), and the same with backslashes
  st_out("dm.play.nofile", (unsigned long)demo_man.set_state(demo_manager::PLAYING, (char *)"/no_such_dir_dm/z.dem"));
  st_out("dm.play.nofile.state", (unsigned long)demo_man.state);
  dm_header(bad, "DEMO,VERSION:1", missing_level, (int)strlen(missing_level) + 1, 0);
  st_out("dm.play.badsig", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  st_out("dm.play.badsig.state", (unsigned long)demo_man.state);
  dm_writefile(bad, (const unsigned char *)"DEMO,VERSION:2", 14);   // cut before the name size
  st_out("dm.play.short", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  dm_writefile(bad, (const unsigned char *)"DEMO,VERSION:2\x05", 15);   // name cut
  st_out("dm.play.short_name", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  dm_header(bad, "DEMO,VERSION:2", missing_level, 0, 0);
  st_out("dm.play.emptyname", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  dm_header(bad, "DEMO,VERSION:2", missing_level, (int)strlen(missing_level) + 1, 0);
  st_out("dm.play.missing", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  st_out("dm.play.missing.state", (unsigned long)demo_man.state);
  strcpy(sl, missing_level);
  for (char *c = sl; *c; c++) if (*c == '/') *c = '\\';
  dm_header(bad, "DEMO,VERSION:2", sl, (int)strlen(sl) + 1, 2);
  st_out("dm.play.backslash", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  // a name with a backslash and a missing directory: the probe fails and the header is closed by hand
  strcpy(back, "C:\\no_such_dir_dm\\lvl.spe");
  dm_header(bad, "DEMO,VERSION:2", back, (int)strlen(back) + 1, 3);
  st_out("dm.play.backslash2", (unsigned long)demo_man.set_state(demo_manager::PLAYING, bad));
  st_out("dm.play.backslash2.state", (unsigned long)demo_man.state);

  // the saved difficulty is restored by nothing here: no start succeeded
  st_out("dm.play.difficulty_same", (unsigned long)(symbol_value(l_difficulty) == saved));
  demo_man.state = demo_manager::NORMAL;
  demo_man.record_file = NULL;
  unlink(bad);
}

ST_TEST(demo)
{
  setvbuf(stdout, NULL, _IOLBF, 0);      // a crash must not lose the lines before it
  // earlier groups leave globals behind (the level constructor walks object_names[0..total_objects)): save
  // every global this group touches, and restore them at the end
  char **saved_names = object_names;
  int saved_total_objects = total_objects;
  game *saved_game = the_game;
  base_memory_struct *saved_base = base;
  level *saved_level = current_level;
  view *saved_players = player_list;
  demo_manager saved_dm = demo_man;
  int saved_dev = dev, saved_idle = idle_ticks;
  image *saved_small = small_render;
  unsigned short saved_rand = rand_on;
  int saved_mx = last_demo_mx, saved_my = last_demo_my, saved_mbut = last_demo_mbut;
  lisp_init(0x40000, 0x40000);
  void *saved_difficulty = symbol_value(l_difficulty);   // after lisp_init: the symbols exist
  total_objects = 0;                     // no object names: the test levels have no objects
  set_dprinter(dm_print);
  set_dgetter(dm_dget);
  st_seed(0x6d65);

  // a real window manager (the event queue lives in eh->eh); get_event never runs on an empty queue
  image *old_screen = screen;
  image *scr = new image((short)320, (short)200, NULL, (short)1);
  screen = scr;
  image *lt = new image(8 * 32 - 1, 13 * 8 - 1);
  for (int y = 0; y < lt->height(); y++)
    for (int x = 0; x < lt->width(); x++) lt->putpixel(x, y, 1 + st_range(255));
  JCFont *font = new JCFont(lt);
  delete lt;
  palette *pal = new palette(256);
  window_manager *old_eh = eh;
  eh = new window_manager(scr, pal, 200, 100, 50, font);

  char rec[400], missing[400];
  dm_path(rec, "dm_rec.dem");
  dm_path(missing, "dm_no_such_level.spe");
  unlink(missing);

  base = (base_memory_struct *)calloc(1, sizeof(base_memory_struct));
  the_game = (game *)calloc(1, sizeof(game));
  player_list = NULL;
  current_level = NULL;
  dev = 0;
  idle_ticks = 0;
  demo_man.state = demo_manager::NORMAL;
  demo_man.record_file = NULL;
  demo_man.initial_difficulty = NULL;
  demo_man.skip_next = 0;

  dm_events();
  dm_packets(rec);
  dm_inputs(rec);
  dm_transitions(missing, rec);

  unlink(rec);
  st_out("dm.done", 1);
  // restore what the other groups left behind
  demo_man = saved_dm;
  object_names = saved_names;
  total_objects = saved_total_objects;
  the_game = saved_game;
  base = saved_base;
  current_level = saved_level;
  player_list = saved_players;
  dev = saved_dev;
  idle_ticks = saved_idle;
  small_render = saved_small;
  rand_on = saved_rand;
  last_demo_mx = saved_mx;
  last_demo_my = saved_my;
  last_demo_mbut = saved_mbut;
  set_symbol_value(l_difficulty, saved_difficulty);
  eh = old_eh;
  screen = old_screen;
  lisp_uninit();
}
#endif
