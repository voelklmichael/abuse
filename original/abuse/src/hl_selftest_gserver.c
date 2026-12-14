#ifdef HEADLESS
// gserver (net/unix/gserver.c): game_server through its public API, with test sockets, addresses and a protocol
// only (no socket is opened). Fixtures: a base_memory_struct (static, reset per round, packet headers always valid
// and <= 40 bytes so the checksum and copy loops stay in the packet), a join_struct array and a join list built in
// the round, a net_configuration, test net_socket objects (scripted read bytes, logged writes, hashed per op) and
// test net_address objects. Globals base, game_sock, prot, main_net_cfg, registered, join_array and
// net_protocol::first are saved at entry and restored at exit.
// Constructs: ctor, total_players, isa_client, check_collection_complete, add_engine_input, add_client_input,
// check_reload_wait, process_client_command (commands 0..5, random bytes), start_reload, end_reload, kill_slackers,
// add_client (join handshake, full and failing paths), process_net with every socket not ready, quit with at most
// one player (game_server::quit deletes the node after d; with two or more nodes it is undefined behaviour, see
// PLAN.md, so the test never leaves more than one node for the destructor).
// Review-only: game_start_wait (needs a window manager), process_net with a ready socket (packet and client input
// paths, which also contain the baseline use-after-free noted in ports/gserver.rs), and stderr/stdout debug text.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <new>
#include "hl_selftest.hpp"
#include "netcfg.hpp"      // first, as in gserver.c (indian.hpp and macs.hpp both define uchar)
#include "netface.hpp"
#include "sock.hpp"
#include "ghandler.hpp"
#define class struct      // game_server and player_client have private members (read here)
#define private public
#define protected public
#include "gserver.hpp"
#undef protected
#undef private
#undef class

extern base_memory_struct *base;
extern net_socket *game_sock;
extern net_protocol *prot;
extern net_configuration *main_net_cfg;
extern int registered;
extern join_struct *join_array;

#define GS_MAXLOG 1100

static base_memory_struct gs_base;
static net_configuration gs_cfg;
static join_struct gs_join[MAX_JOINERS];
static unsigned char gs_script[2200];   // bytes the test sockets return from read()
static int gs_script_len, gs_script_pos;
static int gs_wr_ret;                   // write() return: -1 means "size"
static int gs_rd_ret;                   // read() return when the script is exhausted is 0
static int gs_wr_count, gs_rd_count, gs_rs_count, gs_rus_count, gs_sel_count, gs_err_sock;
static unsigned long gs_wr_hash;
static int gs_next_fresh;

static unsigned long gs_fnv(unsigned long h, const void *p, int n)
{
  const unsigned char *b = (const unsigned char *)p;
  for (int i = 0; i < n; i++) { h ^= b[i]; h *= 1099511628211UL; }
  return h;
}

class st_gs_addr : public net_address
{
public:
  int id, port;
  st_gs_addr(int i) { id = i; port = 0; }
  protocol protocol_type() const { return OTHER; }
  int equal(const net_address *w) const { return w && ((const st_gs_addr *)w)->id == id; }
  int set_port(int p) { port = p; return p; }
  int get_port() { return port; }
  net_address *copy() { return new st_gs_addr(id + 100); }
  void store_string(char *st, int st_length) { snprintf(st, st_length, "a%d", id); }
};

class st_gs_sock : public net_socket
{
public:
  int id, rdy_r;
  st_gs_sock(int i) { id = i; rdy_r = 0; }
  int error() { return gs_err_sock; }
  int ready_to_read() { return rdy_r; }
  int ready_to_write() { return 1; }
  int write(void *buf, int size, net_address *addr = 0)
  {
    int aid = addr ? ((st_gs_addr *)addr)->id : -1;
    gs_wr_count++;
    gs_wr_hash = gs_fnv(gs_wr_hash, &id, sizeof(id));
    gs_wr_hash = gs_fnv(gs_wr_hash, &aid, sizeof(aid));
    gs_wr_hash = gs_fnv(gs_wr_hash, &size, sizeof(size));
    if (size > 0 && size <= GS_MAXLOG) gs_wr_hash = gs_fnv(gs_wr_hash, buf, size);
    return gs_wr_ret < 0 ? size : gs_wr_ret;
  }
  int read(void *buf, int size, net_address **addr = 0)
  {
    gs_rd_count++;
    if (addr) *addr = 0;
    int n = gs_script_len - gs_script_pos;
    if (n > size) n = size;
    if (n < 0) n = 0;
    if (n > 0) memcpy(buf, gs_script + gs_script_pos, n);
    gs_script_pos += n;
    return n;
  }
  int get_fd() { return -1; }
  void read_selectable() { gs_rs_count++; }
  void read_unselectable() { gs_rus_count++; }
};

class st_gs_proto : public net_protocol
{
public:
  net_address *get_local_address() { return NULL; }
  net_address *get_node_address(char *&server_name, int def_port, int force_port) { return NULL; }
  net_socket *connect_to_server(net_address *addr, net_socket::socket_type sock_type) { return NULL; }
  net_socket *create_listen_socket(int port, net_socket::socket_type sock_type) { return NULL; }
  int installed() { return 1; }
  char *name() { return (char *)"gs"; }
  int select(int block) { gs_sel_count++; return 0; }
};

static void gs_script_set(const unsigned char *b, int n)
{
  memcpy(gs_script, b, n);
  gs_script_len = n;
  gs_script_pos = 0;
}

static void gs_begin_op(void)
{
  gs_wr_count = gs_rd_count = gs_rs_count = gs_rus_count = 0;
  gs_wr_hash = 1469598103934665603UL;
}

// base state after an operation: scalars, the valid bytes of the current packet, the last packet's tick
static void gs_report_base(void)
{
  int n = 5 + (gs_base.packet.data[0] | (gs_base.packet.data[1] << 8));
  if (n > 1024) n = 1024;
  st_bytes("gs.packet", gs_base.packet.data, n);
  st_out("gs.pkt_tick", gs_base.packet.data[4]);
  st_out("gs.last_tick", gs_base.last_packet.data[4]);
  st_out("gs.input_state", (unsigned long)(unsigned short)gs_base.input_state);
  st_out("gs.current_tick", (unsigned long)(unsigned short)gs_base.current_tick);
  st_out("gs.wait_reload", (unsigned long)(unsigned short)gs_base.wait_reload);
}

static void gs_report_sock(void)
{
  st_out("gs.wr_count", gs_wr_count);
  st_out("gs.wr_hash", gs_wr_hash);
  st_out("gs.rd_count", gs_rd_count);
  st_out("gs.rs_count", gs_rs_count);
  st_out("gs.rus_count", gs_rus_count);
}

static void gs_report_game(game_server *gs)
{
  int n = 0;
  for (game_server::player_client *c = gs->player_list; c; c = c->next, n++)
  {
    st_out("gs.node.id", (unsigned long)c->client_id);
    st_out("gs.node.flags", c->flags);
  }
  st_out("gs.nodes", n);
  st_out("gs.waiting", (unsigned long)gs->waiting_server_input);
  st_out("gs.reload_state", (unsigned long)gs->reload_state);
}

// a valid game packet of size s with tick t in dst, checksum computed by the net_packet code
static void gs_make_packet(net_packet *p, int s, int t)
{
  for (int i = 0; i < 1024; i++) p->data[i] = (unsigned char)st_rand();
  p->set_packet_size(s);
  p->set_tick_received(t);
  p->calc_checksum();
}

static void gs_round_reset(void)
{
  memset(&gs_base, 0, sizeof(gs_base));
  for (int i = 0; i < 1024; i++) { gs_base.packet.data[i] = (unsigned char)st_rand(); gs_base.last_packet.data[i] = (unsigned char)st_rand(); }
  gs_make_packet(&gs_base.packet, st_range(40), st_range(256));
  gs_make_packet(&gs_base.last_packet, st_range(40), st_range(256));
  gs_base.current_tick = st_range(256);
  gs_base.input_state = st_range(4);
  gs_base.wait_reload = st_range(2);
  gs_base.join_list = NULL;
  memset(gs_join, 0, sizeof(gs_join));
  // a random join list over the join_array slots, each entry's client_id equal to its slot index
  for (int i = 0; i < MAX_JOINERS; i++)
    if (st_range(3) == 0)
    {
      gs_join[i].client_id = i;      // join_array[k] is the entry for client k (add_client links slot f itself)
      gs_join[i].next = (join_struct *)gs_base.join_list;
      gs_base.join_list = &gs_join[i];
    }
  memset(&gs_cfg, 0, sizeof(gs_cfg));
  gs_cfg.port = 20202;
  gs_cfg.min_players = (char)(1 + st_range(3));
  gs_cfg.max_players = (char)(1 + st_range(5));
  gs_cfg.kills = (short)st_range(20);
  gs_wr_ret = st_range(4) == 0 ? 0 : -1;
  gs_err_sock = st_range(8) == 0;
  gs_script_len = gs_script_pos = 0;
  gs_sel_count = 0;
}

// a player_client for id, with random flags, added to the front of the list
static game_server::player_client *gs_make_client(game_server *gs, int id)
{
  st_gs_sock *s = new st_gs_sock(id);
  st_gs_addr *a = new st_gs_addr(id + 200);
  game_server::player_client *c = new game_server::player_client(id, s, a, gs->player_list);
  c->flags = (unsigned char)st_range(32);
  gs->player_list = c;
  return c;
}

static void gs_clear(game_server *gs)
{
  // remove nodes one by one (quit() is only safe with at most one node, see the header comment)
  game_server::player_client *c = gs->player_list;
  while (c)
  {
    game_server::player_client *d = c;
    c = c->next;
    delete d;
  }
  gs->player_list = NULL;
}

static game_server::player_client *gs_pick(game_server *gs)
{
  int n = 0;
  for (game_server::player_client *c = gs->player_list; c; c = c->next) n++;
  if (!n) return NULL;
  int k = st_range(n);
  game_server::player_client *c = gs->player_list;
  while (k-- > 0) c = c->next;
  return c;
}

// the join handshake (add_client, CLIENT_ABUSE): read script is name length, name, port; writes are logged
static void gs_script_join(void)
{
  unsigned char b[200];
  // the name is sent with its NUL terminator: add_client copies it with strcpy from an uninitialised buffer, so a
  // payload without a NUL reads stack bytes in the baseline (see PLAN.md)
  int k = st_range(20);
  int len = k + 1;
  b[0] = (unsigned char)len;
  for (int i = 0; i < k; i++) b[1 + i] = (unsigned char)('a' + st_range(26));
  b[1 + k] = 0;
  int cport = 1000 + st_range(60000);
  b[1 + len] = (unsigned char)(cport & 0xff);
  b[2 + len] = (unsigned char)((cport >> 8) & 0xff);
  gs_script_set(b, 3 + len);
}

ST_TEST(gserver)
{
  // save globals
  base_memory_struct *saved_base = base;
  net_socket *saved_game_sock = game_sock;
  net_protocol *saved_prot = prot;
  net_configuration *saved_cfg = main_net_cfg;
  int saved_registered = registered;
  join_struct *saved_join = join_array;
  net_protocol *saved_first = net_protocol::first;

  st_gs_sock *gsock = new st_gs_sock(7);
  st_gs_proto *proto = new st_gs_proto();
  proto->set_debug_printing(net_protocol::DB_OFF);
  base = &gs_base;
  game_sock = gsock;
  prot = proto;
  main_net_cfg = &gs_cfg;
  join_array = gs_join;
  registered = 0;
  gs_next_fresh = 0;

  // constructor and the fixed queries on an empty list
  {
    game_server gs;
    st_out("gs.ctor.players", gs.player_list == NULL);
    st_out("gs.ctor.waiting", (unsigned long)gs.waiting_server_input);
    st_out("gs.ctor.reload", (unsigned long)gs.reload_state);
    st_out("gs.total0", gs.total_players());
    st_out("gs.isa0", gs.isa_client(0));
    st_out("gs.isa5", gs.isa_client(5));
    st_out("gs.input_missing", gs.input_missing());
    st_out("gs.quit0", gs.quit());
  }

  // random rounds over every operation
  for (int round = 0; round < 60; round++)
  {
    gs_round_reset();
    game_server gs;
    int k = st_range(4);
    for (int i = 0; i < k; i++) gs_make_client(&gs, 1 + st_range(31));
    gs.waiting_server_input = st_range(2);
    gs.reload_state = st_range(2);
    for (int op = 0; op < 8; op++)
    {
      int which = st_range(12);
      gs_begin_op();
      st_out("gs.round", round);
      st_out("gs.op", which);
      if (which == 0)
      {
        gs.check_collection_complete();
        st_out("gs.ret.check", 0);
      }
      else if (which == 1)
      {
        gs.add_engine_input();
        st_out("gs.ret.add_engine", 0);
      }
      else if (which == 2)
      {
        game_server::player_client *c = gs_pick(&gs);
        unsigned char data[80];
        int size = st_range(60);
        for (int i = 0; i < size; i++) data[i] = (unsigned char)st_rand();
        if (c) gs.add_client_input((char *)data, size, c);
        st_out("gs.ret.add_input", 0);
      }
      else if (which == 3)
      {
        gs.check_reload_wait();
        st_out("gs.ret.reload_wait", 0);
      }
      else if (which == 4)
      {
        game_server::player_client *c = gs_pick(&gs);
        unsigned char b[4];
        b[0] = (unsigned char)st_range(6);          // command: 0..5
        b[1] = (unsigned char)st_range(256);        // resend tick (CLCMD_REQUEST_RESEND)
        gs_script_set(b, 2);
        if (c) st_out("gs.ret.cmd", gs.process_client_command(c));
        else st_out("gs.ret.cmd", -1);
      }
      else if (which == 5)
      {
        st_out("gs.ret.start_reload", gs.start_reload());
      }
      else if (which == 6)
      {
        st_out("gs.ret.end_reload", gs.end_reload(st_range(2)));
      }
      else if (which == 7)
      {
        st_out("gs.ret.kill_slackers", gs.kill_slackers());
      }
      else if (which == 8)
      {
        st_out("gs.total", gs.total_players());
        st_out("gs.isa", gs.isa_client(st_range(MAX_JOINERS)));
      }
      else if (which == 9)
      {
        // process_net with no socket ready: only the empty-queue and idle-client paths
        gsock->rdy_r = 0;
        gs_err_sock = 0;                 // error() set would reach the baseline use-after-free (see header)
        gs_base.input_state = st_range(4);
        game_server::player_client *c = gs.player_list;
        for (; c; c = c->next) ((st_gs_sock *)c->comm)->rdy_r = 0;
        st_out("gs.ret.process_net", gs.process_net());
      }
      else if (which == 10)
      {
        // add_client: the join handshake; its failing paths follow the scripted write returns
        gs_script_join();
        st_gs_addr *from = new st_gs_addr(300 + st_range(10));
        net_socket *sock = new st_gs_sock(50 + st_range(10));
        int ret = gs.add_client(CLIENT_ABUSE, sock, from);
        st_out("gs.ret.add_client", ret);
        st_out("gs.from_port", ((st_gs_addr *)from)->port);
        if (!ret) { delete sock; delete from; }
        // the list keeps its own socket and address when the join succeeded
        for (int i = 0; i < MAX_JOINERS; i++)
        {
          st_out("gs.join.slot", gs_join[i].client_id);
          st_bytes("gs.join.name", (unsigned char *)gs_join[i].name, 100);
        }
      }
      else
      {
        // add_client with an unknown type returns 0 without touching the socket
        st_gs_sock *sock = new st_gs_sock(60);
        st_gs_addr *from = new st_gs_addr(400);
        st_out("gs.ret.add_client_type", gs.add_client(CLIENT_ABUSE + 1, sock, from));
        delete sock;
        delete from;
      }
      gs_report_base();
      gs_report_sock();
      gs_report_game(&gs);
      st_out("gs.sel", gs_sel_count);
      st_out("gs.err_sock", gs_err_sock);
      gs_sel_count = 0;
    }
    // at most one node when the destructor runs (see the header comment)
    game_server::player_client *keep = gs.player_list;
    if (keep && keep->next)
    {
      keep->next->next = NULL;
    }
    gs_clear(&gs);
  }

  // quit with one node: the node after the first is NULL, so nothing else is deleted
  {
    game_server gs;
    gs_make_client(&gs, 9);
    st_out("gs.quit1", gs.quit());
    st_out("gs.quit1.players", gs.player_list == NULL);
  }

  // restore globals
  base = saved_base;
  game_sock = saved_game_sock;
  prot = saved_prot;
  main_net_cfg = saved_cfg;
  registered = saved_registered;
  join_array = saved_join;
  net_protocol::first = saved_first;
  delete proto;
  delete gsock;
}
#endif
