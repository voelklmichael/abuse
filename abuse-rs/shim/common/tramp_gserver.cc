// gserver.c: C++ operations the port (ports/gserver.rs) calls. The game_server class, its vtable, its constructor and
// destructor, quit() and the player_client new/delete are in Rust now. What stays here is what needs C++ itself:
// virtual calls on net_socket / net_address / net_protocol (their vtables are not mirrored), `delete` of those
// objects, and the wait window (new info_field / new button) with its event loop.
#include "system.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <sys/select.h>
#include "macs.hpp"
#include "sock.hpp"
#include "netface.hpp"
#include "timing.hpp"
#include "netcfg.hpp"
#include "id.hpp"
#include "jwindow.hpp"
#include "input.hpp"

extern window_manager *eh;
extern char *symbol_str(char *name);

extern "C" {

int abuse_gserver_sock_error(net_socket *s) { return s->error(); }
int abuse_gserver_sock_ready_to_read(net_socket *s) { return s->ready_to_read(); }
int abuse_gserver_sock_read(net_socket *s, void *buf, int size) { return s->read(buf, size); }
int abuse_gserver_sock_read_from(net_socket *s, void *buf, int size, net_address **from) { return s->read(buf, size, from); }
int abuse_gserver_sock_write(net_socket *s, void *buf, int size, net_address *addr) { return s->write(buf, size, addr); }
void abuse_gserver_sock_read_selectable(net_socket *s) { s->read_selectable(); }
void abuse_gserver_sock_read_unselectable(net_socket *s) { s->read_unselectable(); }
void abuse_gserver_delete_socket(net_socket *s) { delete s; }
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
