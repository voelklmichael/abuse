// sock.c: the virtual calls that ports/sock.rs makes on net_protocol and the delete of a net_address
// (net_address has no virtual destructor, so `delete a` is operator delete, as in sock.c).
#include "sock.hpp"

extern "C" net_address *abuse_sock_get_node_address(net_protocol *p, char **server_name, int port, int force_port)
{ return p->get_node_address(*server_name, port, force_port); }

extern "C" net_socket *abuse_sock_connect_virtual(net_protocol *p, net_address *a, int sock_type)
{ return p->connect_to_server(a, (net_socket::socket_type)sock_type); }

extern "C" void abuse_sock_delete_address(net_address *a) { delete a; }
