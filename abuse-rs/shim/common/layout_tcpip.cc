// layout of tcpip.hpp classes for ports/tcpip.rs (types/tcpip.rs).
#include <stddef.h>
#include <stdio.h>
#include <netdb.h>
#include <netinet/in.h>
#include <sys/select.h>
#include <sys/socket.h>
#define private public
#define protected public
#include "../../../original/abuse/src/net/mac/tcpip.hpp"

extern "C" const unsigned abuse_layout_ip_address[] = {
  sizeof(ip_address), offsetof(ip_address,addr)};
extern "C" const unsigned abuse_layout_unix_fd[] = {
  sizeof(unix_fd), offsetof(unix_fd,fd)};
extern "C" const unsigned abuse_layout_tcpip_protocol[] = {
  sizeof(tcpip_protocol), offsetof(tcpip_protocol,servers), offsetof(tcpip_protocol,returned),
  offsetof(tcpip_protocol,responder), offsetof(tcpip_protocol,bcast), offsetof(tcpip_protocol,notifier),
  offsetof(tcpip_protocol,notify_data), offsetof(tcpip_protocol,notify_len), offsetof(tcpip_protocol,master_set),
  offsetof(tcpip_protocol,master_write_set), offsetof(tcpip_protocol,read_set),
  offsetof(tcpip_protocol,exception_set), offsetof(tcpip_protocol,write_set)};
