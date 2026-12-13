// Class definitions of imlib/port/unix/jnet.c, shared by shim/jnet.cc and the layout check (shim/common/layout_jnet.cc).
// Members are `struct` members (public), so the layout check can name them directly.
#ifndef ABUSE_SHIM_JNET_CLASSES_H
#define ABUSE_SHIM_JNET_CLASSES_H
#include <netinet/in.h>
#include "jnet.hpp"
#include "packet.hpp"

struct unix_out_socket : public out_socket
{
  int fd;
  int type;      // SOCK_DGRAM, or SOCK_STREAM
  uchar pk_buffer[2000];
  long pk_buffer_ro,pk_buffer_last;
  unix_out_socket(int FD) { fd=FD; pk_buffer_ro=pk_buffer_last=0; }
  unix_out_socket();
  void fill_buffer();
  int get_fd() { return fd; }
  virtual int try_connect(char *rhost, int port);
  virtual int ready_to_read();
  virtual int ready_to_write();
  virtual int send(packet &pk);
  virtual int get(packet &pk);
  virtual ~unix_out_socket();
} ;

struct unix_in_socket : public in_socket
{
  int fd;
  sockaddr_in host;
  int port;
  unix_in_socket(int Port);
  virtual out_socket *check_for_connect();
  virtual ~unix_in_socket();
} ;


#endif
