// gclient.c: virtual calls that ports/gclient.rs makes on net_socket and net_address, and the deletes done by the
// game_client destructor (net_socket has a virtual destructor, so `delete s` runs it; net_address has none).
#include "sock.hpp"

extern "C" int abuse_gclient_sock_error(net_socket *s) { return s->error(); }
extern "C" int abuse_gclient_sock_ready_to_read(net_socket *s) { return s->ready_to_read(); }
extern "C" int abuse_gclient_sock_read(net_socket *s, void *buf, int size) { return s->read(buf, size); }
extern "C" int abuse_gclient_sock_write(net_socket *s, void *buf, int size, net_address *addr)
{ return s->write(buf, size, addr); }
extern "C" void abuse_gclient_sock_read_selectable(net_socket *s) { s->read_selectable(); }
extern "C" net_address *abuse_gclient_addr_copy(net_address *a) { return a->copy(); }
extern "C" void abuse_gclient_delete_socket(net_socket *s) { delete s; }
extern "C" void abuse_gclient_delete_address(net_address *a) { delete a; }
