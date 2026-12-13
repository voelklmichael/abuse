// tcpip.c: the virtual calls on net_address / net_socket that ports/tcpip.rs makes, the `new` of the address and
// socket classes (their constructors are inline in tcpip.hpp), and operator new/delete for the isllist nodes and
// RequestItem records (plain allocations in tcpip.c).
#include "../../../original/abuse/src/net/mac/tcpip.hpp"

extern "C" {
int abuse_tcpip_addr_protocol_type(net_address *a) { return a->protocol_type(); }
int abuse_tcpip_addr_equal(net_address *a, net_address *b) { return *a == *b; }
int abuse_tcpip_addr_set_port(net_address *a, int port) { return a->set_port(port); }
void abuse_tcpip_addr_store_string(net_address *a, char *st, int len) { a->store_string(st, len); }
net_address *abuse_tcpip_addr_copy(net_address *a) { return a->copy(); }
ip_address *abuse_tcpip_new_ip_address(sockaddr_in *a) { return new ip_address(a); }
ip_address *abuse_tcpip_new_ip_address_default() { return new ip_address(); }
net_socket *abuse_tcpip_new_tcp_socket(int fd) { return new tcp_socket(fd); }
net_socket *abuse_tcpip_new_udp_socket(int fd) { return new udp_socket(fd); }
void abuse_tcpip_sock_read_selectable(net_socket *s) { s->read_selectable(); }
void abuse_tcpip_sock_read_unselectable(net_socket *s) { s->read_unselectable(); }
void abuse_tcpip_sock_write_selectable(net_socket *s) { s->write_selectable(); }
void abuse_tcpip_sock_write_unselectable(net_socket *s) { s->write_unselectable(); }
int abuse_tcpip_sock_ready_to_read(net_socket *s) { return s->ready_to_read(); }
int abuse_tcpip_sock_error(net_socket *s) { return s->error(); }
int abuse_tcpip_sock_write(net_socket *s, void *buf, int size, net_address *addr) { return s->write(buf, size, addr); }
int abuse_tcpip_sock_read(net_socket *s, void *buf, int size, net_address **addr) { return s->read(buf, size, addr); }
int abuse_tcpip_sock_listen(net_socket *s, int port) { return s->listen(port); }
void abuse_tcpip_sock_delete(net_socket *s) { delete s; }
void *abuse_tcpip_op_new(unsigned long n) { return ::operator new(n); }
void abuse_tcpip_op_delete(void *p) { ::operator delete(p); }
}
