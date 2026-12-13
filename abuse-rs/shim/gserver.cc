// gserver.c: game_server keeps its C++ identity here: the vtable (game_start_wait is the key function), the
// constructor/destructor, every member's C++ entry point, and the C++ operations the port calls (`new`/`delete` of
// player_client, virtual calls on net_socket / net_address / net_protocol, the wait window and its events).
// Every other member forwards to ports/gserver.rs. game_server::quit() stays literal C++ (see PLAN.md).
#include "system.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <sys/select.h>
#include "macs.hpp"
// layout access for the private nested player_client (no effect on the layout)
#define class struct
#define private public
#define protected public
#include "gserver.hpp"
#undef class
#include "netface.hpp"
#include "timing.hpp"
#include "netcfg.hpp"
#include "id.hpp"
#include "jwindow.hpp"
#include "input.hpp"
#undef private
#undef protected

extern window_manager *eh;
extern char *symbol_str(char *name);

extern "C" {
// implemented in ports/gserver.rs
void abuse_gserver_ctor(game_server *o);
int abuse_gserver_total_players(game_server *o);
void abuse_gserver_game_start_wait(game_server *o);
void abuse_gserver_check_collection_complete(game_server *o);
void abuse_gserver_add_engine_input(game_server *o);
void abuse_gserver_add_client_input(game_server *o, char *buf, int size, void *c);
void abuse_gserver_check_reload_wait(game_server *o);
int abuse_gserver_process_client_command(game_server *o, void *c);
int abuse_gserver_process_net(game_server *o);
int abuse_gserver_end_reload(game_server *o, int disconnect);
int abuse_gserver_start_reload(game_server *o);
int abuse_gserver_isa_client(game_server *o, int client_id);
int abuse_gserver_add_client(game_server *o, int type, net_socket *sock, net_address *from);
int abuse_gserver_kill_slackers(game_server *o);
}

game_server::game_server() { abuse_gserver_ctor(this); }

game_server::~game_server() { quit(); }

int game_server::total_players() { return abuse_gserver_total_players(this); }
void game_server::game_start_wait() { abuse_gserver_game_start_wait(this); }
void game_server::check_collection_complete() { abuse_gserver_check_collection_complete(this); }
void game_server::add_engine_input() { abuse_gserver_add_engine_input(this); }
void game_server::add_client_input(char *buf, int size, player_client *c) { abuse_gserver_add_client_input(this, buf, size, c); }
void game_server::check_reload_wait() { abuse_gserver_check_reload_wait(this); }
int game_server::process_client_command(player_client *c) { return abuse_gserver_process_client_command(this, c); }
int game_server::process_net() { return abuse_gserver_process_net(this); }
int game_server::input_missing() { return 1; }
int game_server::end_reload(int disconnect) { return abuse_gserver_end_reload(this, disconnect); }
int game_server::start_reload() { return abuse_gserver_start_reload(this); }
int game_server::isa_client(int client_id) { return abuse_gserver_isa_client(this, client_id); }
int game_server::add_client(int type, net_socket *sock, net_address *from) { return abuse_gserver_add_client(this, type, sock, from); }
int game_server::kill_slackers() { return abuse_gserver_kill_slackers(this); }

// kept literal from gserver.c: `delete c` deletes the node after d (baseline bug, see PLAN.md)
int game_server::quit()
{
  player_client *c=player_list;
  while (c)
  {
    player_client *d=c;
    c=c->next;
    delete c;
    (void)d;
  }
  player_list=NULL;
  return 1;
}

game_server::player_client::~player_client()
{
  delete comm;
  delete data_address;
}

// ---- helpers called by ports/gserver.rs ----
extern "C" {

void *abuse_gserver_new_player_client(int id, net_socket *s, net_address *a, void *next)
{ return new game_server::player_client(id, s, a, (game_server::player_client *)next); }
void abuse_gserver_delete_player_client(void *c) { delete (game_server::player_client *)c; }

int abuse_gserver_sock_error(net_socket *s) { return s->error(); }
int abuse_gserver_sock_ready_to_read(net_socket *s) { return s->ready_to_read(); }
int abuse_gserver_sock_read(net_socket *s, void *buf, int size) { return s->read(buf, size); }
int abuse_gserver_sock_read_from(net_socket *s, void *buf, int size, net_address **from) { return s->read(buf, size, from); }
int abuse_gserver_sock_write(net_socket *s, void *buf, int size, net_address *addr) { return s->write(buf, size, addr); }
void abuse_gserver_sock_read_selectable(net_socket *s) { s->read_selectable(); }
void abuse_gserver_sock_read_unselectable(net_socket *s) { s->read_unselectable(); }
int abuse_gserver_addr_equal(net_address *a, net_address *b) { return a->equal(b); }
void abuse_gserver_addr_print(net_address *a) { a->print(); }
void abuse_gserver_addr_set_port(net_address *a, int port) { a->set_port(port); }
void abuse_gserver_delete_address(net_address *a) { delete a; }
int abuse_gserver_prot_select(net_protocol *p, int block) { return p->select(block); }
int abuse_gserver_prot_debug_level(net_protocol *p, int level) { return p->debug_level((net_protocol::debug_type)level); }

void *abuse_gserver_open_wait_window(int missing)
{
  char msg[100];
  sprintf(msg, symbol_str("min_wait"), missing);
  return eh->new_window(100,50,-1,-1,new info_field(WINDOW_FRAME_LEFT,WINDOW_FRAME_TOP,ID_NULL,msg,
                   new button(WINDOW_FRAME_LEFT,WINDOW_FRAME_TOP+eh->font()->height()*2,
                              ID_CANCEL,symbol_str("cancel_button"),NULL)));
}
void abuse_gserver_close_window(void *w) { eh->close_window((jwindow *)w); }
void abuse_gserver_flush_screen() { eh->flush_screen(); }

// the event block of game_start_wait; returns 1 when the user pressed cancel
int abuse_gserver_poll_wait_events()
{
  int abort=0;
  if (eh->event_waiting())
  {
    event ev;
    do { eh->get_event(ev); } while (ev.type==EV_MOUSE_MOVE && eh->event_waiting());
    eh->flush_screen();
    if (ev.type==EV_MESSAGE && ev.message.id==ID_CANCEL)
      abort=1;
  }
  return abort;
}

}
