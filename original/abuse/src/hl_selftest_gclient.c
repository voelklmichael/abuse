#ifdef HEADLESS
// gclient (net/unix/gclient.c): game_client, through its public API, with test sockets and addresses only (no
// socket is opened, nothing blocks except the 3 s busy wait of the resend path, which runs once per run).
// Fixtures: a base_memory_struct (static, zeroed per round, packet header always a valid size <= 1019, so the
// checksum/copy loops stay inside the packet buffer), a net_protocol test object (debug level random), test
// net_socket objects (scripted read bytes and return values, logged writes) and test net_address objects.
// The globals game_sock, base, prot, main_net_cfg, lsf, start_running, game_face, join_array, comm_sock,
// net_server, fman and net_protocol::first are saved at entry and restored at exit; kill_slackers runs with
// every global kill_net() deletes set to NULL except prot (a test object, deleted by the test).
// Observed per operation: return value, base state (input_state, current_tick, packet and last_packet header
// and tick, FNV hash of the valid packet bytes), wait_local_input, the sock logs (calls, sizes, addresses by
// id, written bytes hashed), net configuration state, start_running, lsf (strlen-bounded), prot after kill.
// Not observed: stderr messages (fprintf debug text), uninitialised bytes (tmp packet tail, unused read bytes).
// Read scripts always return >= 2 bytes when the packet header is read (see st_gc_read), so no test reads
// uninitialised packet bytes.
// Constructs: game_client ctor (member init + body), dtor (deletes both sockets/addresses), process_net,
// process_server_command (all command bytes), input_missing, add_engine_input, start_reload, end_reload, quit,
// kill_slackers.  Review-only: the debug-print branches (stderr), the "resend" 3 s branch (once, at the end).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "hl_selftest.hpp"
#include "netcfg.hpp"      // first, as in gclient.c (indian.hpp and macs.hpp both define uchar)
#include "netface.hpp"
#include "sock.hpp"
#include "ghandler.hpp"
#include "fileman.hpp"
#define class struct      // game_client has private members (read here); see pmenu selftest
#define private public
#include "gclient.hpp"
#undef private
#undef class

// innet.c / gclient.c globals and kill_net (innet.c:152)
extern net_socket *comm_sock, *game_sock;
extern net_protocol *prot;
extern game_handler *game_face;
extern join_struct *join_array;
extern net_address *net_server;
extern char lsf[256];
extern int start_running;
int kill_net();

#define GC_MAXLOG 1100

static base_memory_struct gc_base;
static unsigned char gc_script[2200];   // bytes the test socket returns from read()
static int gc_script_len, gc_script_pos;
static int gc_read_val;                 // read() return value when rd_mode==1
static int gc_rd_mode;                  // 0: copy script, 1: return gc_read_val without copying
static int gc_wr_ret;                   // write() return: -1 means "size"
static int gc_wr_count, gc_wr_last_size, gc_wr_last_addr;
static int gc_rd_count, gc_rd_last_size;
static int gc_rs_count;                 // read_selectable calls
static unsigned char gc_wr_bytes[GC_MAXLOG];
static int gc_next_id;

class st_gc_addr : public net_address
{
public:
  int id;
  st_gc_addr(int i) { id = i; }
  protocol protocol_type() const { return OTHER; }
  int equal(const net_address *w) const { return w == this; }
  int set_port(int p) { return p; }
  int get_port() { return id; }
  net_address *copy() { printf("gc_addr_copy %d\n", id); return new st_gc_addr(id + 100); }
  void store_string(char *st, int st_length) { snprintf(st, st_length, "a%d", id); }
};

class st_gc_sock : public net_socket
{
public:
  int id, err, rdy_r, rdy_w;
  st_gc_sock(int i) { id = i; err = 0; rdy_r = 1; rdy_w = 1; }
  ~st_gc_sock() { printf("gc_sock_dtor %d\n", id); }
  int error() { return err; }
  int ready_to_read() { return rdy_r; }
  int ready_to_write() { return rdy_w; }
  int write(void *buf, int size, net_address *addr = 0)
  {
    gc_wr_count++;
    gc_wr_last_size = size;
    gc_wr_last_addr = addr ? ((st_gc_addr *)addr)->id : -1;
    if (size > 0 && size <= GC_MAXLOG) memcpy(gc_wr_bytes, buf, size);
    return gc_wr_ret < 0 ? size : gc_wr_ret;
  }
  int read(void *buf, int size, net_address **addr = 0)
  {
    gc_rd_count++;
    gc_rd_last_size = size;
    if (addr) *addr = 0;
    if (gc_rd_mode == 1) return gc_read_val;
    int n = gc_script_len - gc_script_pos;
    if (n > size) n = size;
    if (n < 0) n = 0;
    if (n > 0) memcpy(buf, gc_script + gc_script_pos, n);
    gc_script_pos += n;
    return n;
  }
  int get_fd() { return -1; }
  void read_selectable() { gc_rs_count++; }
};

class st_gc_proto : public net_protocol
{
public:
  net_address *get_local_address() { return NULL; }
  net_address *get_node_address(char *&server_name, int def_port, int force_port) { return NULL; }
  net_socket *connect_to_server(net_address *addr, net_socket::socket_type sock_type) { return NULL; }
  net_socket *create_listen_socket(int port, net_socket::socket_type sock_type) { return NULL; }
  int installed() { return 1; }
  char *name() { return (char *)"gc"; }
  int select(int block) { return 0; }
};

static void gc_hash_base(void)
{
  // hash of the valid bytes of the current packet, and the scalar state
  int n = 5 + (gc_base.packet.data[0] | (gc_base.packet.data[1] << 8));
  if (n > 1024) n = 1024;
  st_bytes("gc_packet", gc_base.packet.data, n);
  st_out("gc_pkt_tick", gc_base.packet.data[4]);
  st_out("gc_pkt_size", gc_base.packet.data[0] | (gc_base.packet.data[1] << 8));
  st_out("gc_pkt_crc", gc_base.packet.data[2] | (gc_base.packet.data[3] << 8));
  st_out("gc_last_tick", gc_base.last_packet.data[4]);
  st_out("gc_state_in", (unsigned long)(unsigned short)gc_base.input_state);
  st_out("gc_state_tick", (unsigned long)(unsigned short)gc_base.current_tick);
}

static void gc_report_sock(void)
{
  st_out("gc_wr_count", gc_wr_count);
  st_out("gc_wr_size", gc_wr_last_size);
  st_out("gc_wr_addr", (unsigned long)gc_wr_last_addr);
  if (gc_wr_last_size > 0 && gc_wr_last_size <= GC_MAXLOG) st_bytes("gc_wr_bytes", gc_wr_bytes, gc_wr_last_size);
  st_out("gc_rd_count", gc_rd_count);
  st_out("gc_rd_size", gc_rd_last_size);
  st_out("gc_rs_count", gc_rs_count);
}

// builds a valid game packet of size s (1..1019) in dst with tick t; checksum computed by the net_packet code
static void gc_make_packet(net_packet *p, int s, int t)
{
  for (int i = 0; i < 1024; i++) p->data[i] = (unsigned char)st_rand();
  p->set_packet_size(s);
  p->set_tick_received(t);
  p->calc_checksum();
}

// one random game packet, possibly damaged, with a read() result scripted into gc_script
static void gc_script_game_packet(void)
{
  net_packet p;
  int s = st_range(1020);
  if (s > 1019) s = 1019;
  int mode = st_range(8);
  int tick = (int)(gc_base.current_tick & 0xff);
  if (mode == 3) tick = (tick + 1) & 0xff;                      // stale tick (checksum is valid)
  gc_make_packet(&p, s, tick);
  int total = s + 5;
  int n = total;
  if (mode == 0) p.data[2 + st_range(2)] ^= 0x40;              // bad checksum
  if (mode == 1) n = total - 1 - (int)st_range(total - 4);      // short read (>= 4 bytes incl. header)
  if (mode == 2) { int extra = st_range(3); n = total + 1 + extra; } // more than the header says
  if (n > 1024) n = 1024;
  if (n < 4) n = 4;
  memcpy(gc_script, p.data, n);
  gc_script_len = n;
  gc_script_pos = 0;
}

static void gc_round_reset(void)
{
  memset(&gc_base, 0, sizeof(gc_base));
  for (int i = 0; i < 1024; i++) { gc_base.packet.data[i] = (unsigned char)st_rand(); gc_base.last_packet.data[i] = (unsigned char)st_rand(); }
  gc_make_packet(&gc_base.packet, 1 + st_range(40), st_range(256));
  gc_make_packet(&gc_base.last_packet, 1 + st_range(40), st_range(256));
  gc_base.current_tick = st_range(256);
  gc_base.input_state = st_range(4);
  gc_base.wait_reload = st_range(2);
  gc_wr_count = gc_wr_last_size = gc_wr_last_addr = 0;
  gc_rd_count = gc_rd_last_size = gc_rs_count = 0;
  gc_script_len = gc_script_pos = 0;
  gc_rd_mode = 0;
  gc_read_val = 0;
  gc_wr_ret = -1;
  gc_wr_last_addr = -1;
  memset(gc_wr_bytes, 0, sizeof(gc_wr_bytes));
}

ST_TEST(gclient)
{
  // save globals
  base_memory_struct *saved_base = base;
  net_socket *saved_game_sock = game_sock, *saved_comm_sock = comm_sock;
  net_protocol *saved_prot = prot;
  game_handler *saved_game_face = game_face;
  join_struct *saved_join = join_array;
  net_address *saved_net_server = net_server;
  file_manager *saved_fman = fman;
  net_configuration *saved_cfg = main_net_cfg;
  net_protocol *saved_first = net_protocol::first;
  int saved_start = start_running;
  char saved_lsf[256];
  memcpy(saved_lsf, lsf, 256);

  static unsigned char cfg_mem[sizeof(net_configuration) + 16];
  memset(cfg_mem, 0, sizeof(cfg_mem));
  net_configuration *cfg = (net_configuration *)cfg_mem;
  main_net_cfg = cfg;
  base = &gc_base;
  game_face = NULL; join_array = NULL; net_server = NULL; comm_sock = NULL; fman = NULL;
  st_seed(0x6c1e);
  lsf[0] = 0;
  start_running = 1;

  st_gc_proto *proto = new st_gc_proto();
  prot = proto;

  for (int round = 0; round < 40; round++)
  {
    gc_round_reset();
    prot = proto;
    proto->set_debug_printing((net_protocol::debug_type)st_range(4));
    cfg->state = st_range(6);
    st_gc_sock *gs = new st_gc_sock(1000 + round);
    st_gc_sock *cs = new st_gc_sock(2000 + round);
    st_gc_addr *ad = new st_gc_addr(round);
    game_sock = gs;
    gs->rdy_r = st_range(2);
    cs->rdy_r = st_range(2);
    cs->err = (st_range(8) == 0);
    game_client *gc = new game_client(cs, ad);
    st_out("gc_ctor_wait", (unsigned long)gc_rs_count);
    st_out("gc_ctor_wait_local", (unsigned long)(unsigned)gc->wait_local_input);
    st_out("gc_ctor_addr_id", (unsigned long)(unsigned)((st_gc_addr *)gc->server_data_port)->id);
    st_out("gc_ctor_rs", (unsigned long)gc_rs_count);

    int op = st_range(12);
    int r = 0;
    switch (op)
    {
      case 0: // process_net with a game packet and an idle or ready client socket
        gc_script_game_packet();
        gc_rd_mode = 0;
        r = gc->process_net();
        break;
      case 1: // process_net: client socket has a command: resend request for the current tick
        gc_script_len = 0;
        gc_script[0] = 4; gc_script[1] = (unsigned char)st_range(256);
        gc_script_len = 2; gc_script_pos = 0;
        cs->rdy_r = 1;
        gs->rdy_r = 0;
        gc->wait_local_input = (round == 0);   // the resend branch busy-waits 3 s when it is taken
        gc_base.packet.data[4] = gc_script[1];
        r = gc->process_net();
        break;
      case 2: // process_net: unknown command byte -> restart as single player
        gc_script[0] = (unsigned char)(6 + st_range(250)); gc_script_len = 1; gc_script_pos = 0;
        cs->rdy_r = 1; gs->rdy_r = st_range(2);
        r = gc->process_net();
        break;
      case 3: // process_net: client socket read fails (no command byte)
        gc_script_len = 0; gc_script_pos = 0;
        cs->rdy_r = 1; gs->rdy_r = 0;
        r = gc->process_net();
        break;
      case 4: // process_net with a socket error
        cs->err = 1; gs->rdy_r = 1;
        r = gc->process_net();
        break;
      case 5: // add_engine_input
        gc->wait_local_input = 1;
        gc_wr_ret = st_range(3) == 0 ? 0 : -1;
        gc->add_engine_input();
        r = gc_wr_count;
        break;
      case 6: // input_missing (debug line on stderr)
        r = gc->input_missing();
        break;
      case 7: // start_reload: write 2, read the reply
        gc_script[0] = (unsigned char)st_range(256); gc_script_len = 1; gc_script_pos = 0;
        gc_rd_mode = st_range(2);
        gc_read_val = (int)st_range(3) - 1;
        gc_wr_ret = st_range(4) == 0 ? 0 : -1;
        r = gc->start_reload();
        break;
      case 8: // end_reload
        gc_wr_ret = st_range(4) == 0 ? 0 : -1;
        r = gc->end_reload(st_range(2));
        break;
      case 9: // quit: write 5, read the reply
        gc_script[0] = (unsigned char)st_range(256); gc_script_len = 1; gc_script_pos = 0;
        gc_rd_mode = st_range(2);
        gc_read_val = (int)st_range(3) - 1;
        gc_wr_ret = st_range(4) == 0 ? 0 : -1;
        r = gc->quit();
        break;
      case 10: // kill_slackers: every global kill_net deletes is NULL except prot (test object)
        game_sock = NULL;
        r = gc->kill_slackers();
        st_out("gc_kill_prot_null", prot == NULL);
        prot = proto;
        game_sock = gs;
        break;
      default: // virtual dispatch through game_handler*
      {
        game_handler *h = gc;
        gc_script_game_packet();
        gc_wr_ret = -1;
        r = h->process_net();
        st_out("gc_virt_add", (unsigned long)(h->add_client(0, cs, ad)));
        h->add_engine_input();
        st_out("gc_virt_wait", (unsigned long)(unsigned)gc->wait_local_input);
        break;
      }
    }
    st_out("gc_op", (unsigned long)op);
    st_out("gc_ret", (unsigned long)(unsigned)r);
    st_out("gc_wait", (unsigned long)(unsigned)gc->wait_local_input);
    st_out("gc_cfg_state", (unsigned long)(unsigned)cfg->state);
    st_out("gc_start_running", (unsigned long)(unsigned)start_running);
    st_out("gc_lsf_len", (unsigned long)strlen(lsf));
    st_bytes("gc_lsf", lsf, (unsigned)strlen(lsf) + 1);
    gc_hash_base();
    gc_report_sock();
    if (op == 10) st_out("gc_cs_alive", 0);
    // the test owns these objects: kill_net may have cleared prot, and it never deletes them
    prot = proto;
    game_sock = NULL;
    delete gc;     // deletes cs (sock dtor line) and the copied address
    delete ad;
    delete gs;
    gc_wr_count = 0;
  }

  // a few resets of the lsf name and the two-step lifecycle without any operation
  for (int i = 0; i < 4; i++)
  {
    st_gc_sock *cs = new st_gc_sock(3000 + i);
    st_gc_addr *ad = new st_gc_addr(500 + i);
    game_sock = NULL;
    game_client *gc = new game_client(cs, ad);
    st_out("gc_life_addr", (unsigned long)(unsigned)((st_gc_addr *)gc->server_data_port)->id);
    delete gc;
    delete ad;
  }

  // restore everything
  base = saved_base;
  game_sock = saved_game_sock; comm_sock = saved_comm_sock;
  prot = saved_prot;
  game_face = saved_game_face; join_array = saved_join; net_server = saved_net_server; fman = saved_fman;
  main_net_cfg = saved_cfg;
  net_protocol::first = saved_first;
  start_running = saved_start;
  memcpy(lsf, saved_lsf, 256);
  delete proto;
}
#endif
