// jnet.c (imlib/port/unix): the socket classes. The class definitions, their vtables (the key functions are defined
// here), the `new` expressions of create_in_socket / create_out_socket / check_for_connect and the out_socket
// destructor stay in C++. Every other member forwards to ports/jnet.rs.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include "common/jnet_classes.h"

extern "C" {
// implemented in ports/jnet.rs
int abuse_jnet_out_ready_to_read(void *o);
int abuse_jnet_out_ready_to_write(void *o);
int abuse_jnet_out_send(void *o, packet *pk);
int abuse_jnet_out_get(void *o, packet *pk);
int abuse_jnet_out_try_connect(void *o, char *rhost, int port);
void abuse_jnet_out_fill_buffer(void *o);
void abuse_jnet_out_init(void *o, int fd);
void abuse_jnet_out_dtor(void *o);
void abuse_jnet_in_init(void *o, int port);
void abuse_jnet_in_dtor(void *o);
int abuse_jnet_in_check(void *o);
}

out_socket::~out_socket() { ; }

unix_out_socket::unix_out_socket() { abuse_jnet_out_init(this, -1); }
int unix_out_socket::ready_to_read() { return abuse_jnet_out_ready_to_read(this); }
int unix_out_socket::ready_to_write() { return abuse_jnet_out_ready_to_write(this); }
int unix_out_socket::try_connect(char *rhost, int port) { return abuse_jnet_out_try_connect(this, rhost, port); }
int unix_out_socket::send(packet &pk) { return abuse_jnet_out_send(this, &pk); }
int unix_out_socket::get(packet &pk) { return abuse_jnet_out_get(this, &pk); }
void unix_out_socket::fill_buffer() { abuse_jnet_out_fill_buffer(this); }
unix_out_socket::~unix_out_socket() { abuse_jnet_out_dtor(this); }

unix_in_socket::unix_in_socket(int Port) { abuse_jnet_in_init(this, Port); }
unix_in_socket::~unix_in_socket() { abuse_jnet_in_dtor(this); }

out_socket *unix_in_socket::check_for_connect()
{
  int new_fd = abuse_jnet_in_check(this);   // -1: nobody connected, -2: accept failed, else the new descriptor
  if (new_fd < 0) return NULL;
  return new unix_out_socket(new_fd);
}

in_socket *create_in_socket(int port)
{ return new unix_in_socket(port); }

out_socket *create_out_socket(char *name, int port)
{ unix_out_socket *s=new unix_out_socket();
  if (s->try_connect(name,port))
    return s;
  else
    delete s;
  return NULL;
}
