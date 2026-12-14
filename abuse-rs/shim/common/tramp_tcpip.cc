// tcpip.c: the `new` of the address and socket classes (their constructors are inline in tcpip.hpp, so the C++
// `new` expression stays here). The virtual calls on net_address / net_socket and operator new/delete are called
// through the vtables and jmalloc from ports/tcpip.rs.
#include "../../../original/abuse/src/net/mac/tcpip.hpp"

extern "C" {
ip_address *abuse_tcpip_new_ip_address(sockaddr_in *a) { return new ip_address(a); }
ip_address *abuse_tcpip_new_ip_address_default() { return new ip_address(); }
net_socket *abuse_tcpip_new_tcp_socket(int fd) { return new tcp_socket(fd); }
net_socket *abuse_tcpip_new_udp_socket(int fd) { return new udp_socket(fd); }
}
