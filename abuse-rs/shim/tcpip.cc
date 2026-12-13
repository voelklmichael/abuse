// tcpip.c: the C++ side of tcpip_protocol and unix_fd. The classes (tcpip.hpp), their vtables (the key functions
// are defined here) and the global `tcpip` stay in C++; each out-of-line member forwards to ports/tcpip.rs.
#include "../../original/abuse/src/net/mac/tcpip.hpp"

extern "C" {
void abuse_tcpip_ctor(tcpip_protocol *);
net_address *abuse_tcpip_get_local_address(tcpip_protocol *);
net_address *abuse_tcpip_get_node_address(tcpip_protocol *, char **, int, int);
net_socket *abuse_tcpip_connect_to_server(tcpip_protocol *, net_address *, int);
net_socket *abuse_tcpip_create_listen_socket(tcpip_protocol *, int, int);
net_socket *abuse_tcpip_start_notify(tcpip_protocol *, int, void *, int);
void abuse_tcpip_end_notify(tcpip_protocol *);
int abuse_tcpip_handle_notification(tcpip_protocol *);
net_address *abuse_tcpip_find_address(tcpip_protocol *, int, char *);
void abuse_tcpip_reset_find_list(tcpip_protocol *);
int abuse_tcpip_handle_responder(tcpip_protocol *);
int abuse_tcpip_select(tcpip_protocol *, int);
void abuse_tcpip_cleanup(tcpip_protocol *);
int abuse_tcpip_unix_read(unix_fd *, void *, int, net_address **);
int abuse_tcpip_unix_write(unix_fd *, void *, int, net_address *);
void abuse_tcpip_unix_broadcastable(unix_fd *);
}

tcpip_protocol tcpip;

tcpip_protocol::tcpip_protocol() : notifier(0), notify_len(0), responder(0) { abuse_tcpip_ctor(this); }

net_address *tcpip_protocol::get_local_address() { return abuse_tcpip_get_local_address(this); }
net_address *tcpip_protocol::get_node_address(char *&server_name, int def_port, int force_port)
{ return abuse_tcpip_get_node_address(this, &server_name, def_port, force_port); }
net_socket *tcpip_protocol::connect_to_server(net_address *addr, net_socket::socket_type sock_type)
{ return abuse_tcpip_connect_to_server(this, addr, (int)sock_type); }
net_socket *tcpip_protocol::create_listen_socket(int port, net_socket::socket_type sock_type)
{ return abuse_tcpip_create_listen_socket(this, port, (int)sock_type); }
net_socket *tcpip_protocol::start_notify(int port, void *data, int len)
{ return abuse_tcpip_start_notify(this, port, data, len); }
void tcpip_protocol::end_notify() { abuse_tcpip_end_notify(this); }
int tcpip_protocol::handle_notification() { return abuse_tcpip_handle_notification(this); }
net_address *tcpip_protocol::find_address(int port, char *name) { return abuse_tcpip_find_address(this, port, name); }
void tcpip_protocol::reset_find_list() { abuse_tcpip_reset_find_list(this); }
int tcpip_protocol::handle_responder() { return abuse_tcpip_handle_responder(this); }
int tcpip_protocol::select(int block) { return abuse_tcpip_select(this, block); }
void tcpip_protocol::cleanup() { abuse_tcpip_cleanup(this); }

int unix_fd::read(void *buf, int size, net_address **addr) { return abuse_tcpip_unix_read(this, buf, size, addr); }
int unix_fd::write(void *buf, int size, net_address *addr) { return abuse_tcpip_unix_write(this, buf, size, addr); }
void unix_fd::broadcastable() { abuse_tcpip_unix_broadcastable(this); }
