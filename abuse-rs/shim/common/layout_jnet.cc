// layout of unix_out_socket and unix_in_socket (imlib/port/unix/jnet.c) for types/jnet.rs
#include <stddef.h>
#include "jnet_classes.h"

extern "C" const unsigned abuse_layout_unix_out_socket[] = {
  sizeof(unix_out_socket), offsetof(unix_out_socket,fd), offsetof(unix_out_socket,type), offsetof(unix_out_socket,pk_buffer),
  offsetof(unix_out_socket,pk_buffer_ro), offsetof(unix_out_socket,pk_buffer_last)};
extern "C" const unsigned abuse_layout_unix_in_socket[] = {
  sizeof(unix_in_socket), offsetof(unix_in_socket,fd), offsetof(unix_in_socket,host), offsetof(unix_in_socket,port)};
