// fileman.c: file_manager, its nested nfs_client and remote_file. The constructor and destructor of nfs_client are
// kept here (they only delete a socket and close a descriptor). Every other member is a one-line forward to
// ports/fileman.rs. The helpers at the end are the C++ operations the port needs: new/delete of the nested classes,
// virtual calls on net_socket / net_address / net_protocol, and the global get_filename_prefix().
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include "sock.hpp"
#include "netface.hpp"
#include "ghandler.hpp"
#define class struct
#define private public
#define protected public
#include "fileman.hpp"
#undef class
#undef private
#undef protected

char *get_filename_prefix();

extern "C" {
// implemented in ports/fileman.rs
void abuse_fman_ctor(file_manager *o, int argc, char **argv);
void abuse_fman_process_net(file_manager *o);
int abuse_fman_process_nfs_command(file_manager *o, file_manager::nfs_client *c);
int abuse_fman_send_read(file_manager::nfs_client *c);
void abuse_fman_secure_filename(file_manager *o, char *filename, char *mode);
void abuse_fman_add_nfs_client(file_manager *o, net_socket *sock);
file_manager::remote_file *abuse_fman_find_rf(file_manager *o, int fd);
long abuse_fman_rf_tell(file_manager *o, int fd);
long abuse_fman_rf_seek(file_manager *o, int fd, long offset);
int abuse_fman_rf_read(file_manager *o, int fd, void *buffer, size_t count);
int abuse_fman_rf_close(file_manager *o, int fd);
long abuse_fman_rf_file_size(file_manager *o, int fd);
int abuse_fman_rf_open_file(file_manager *o, char **filename, char *mode);
void abuse_fman_rf_ctor(file_manager::remote_file *o, char *filename, char *mode, file_manager::remote_file *next);
void abuse_fman_rf_r_close(file_manager::remote_file *o, char *reason);
int abuse_fman_rf_unbuffered_read(file_manager::remote_file *o, void *buffer, size_t count);
long abuse_fman_rf_unbuffered_tell(file_manager::remote_file *o);
long abuse_fman_rf_unbuffered_seek(file_manager::remote_file *o, long offset);
}

file_manager::file_manager(int argc, char **argv, net_protocol *p) : proto(p) { abuse_fman_ctor(this, argc, argv); }
void file_manager::process_net() { abuse_fman_process_net(this); }
int file_manager::process_nfs_command(nfs_client *c) { return abuse_fman_process_nfs_command(this, c); }
void file_manager::secure_filename(char *filename, char *mode) { abuse_fman_secure_filename(this, filename, mode); }
void file_manager::add_nfs_client(net_socket *sock) { abuse_fman_add_nfs_client(this, sock); }
file_manager::remote_file *file_manager::find_rf(int fd) { return abuse_fman_find_rf(this, fd); }
long file_manager::rf_tell(int fd) { return abuse_fman_rf_tell(this, fd); }
long file_manager::rf_seek(int fd, long offset) { return abuse_fman_rf_seek(this, fd, offset); }
int file_manager::rf_read(int fd, void *buffer, size_t count) { return abuse_fman_rf_read(this, fd, buffer, count); }
int file_manager::rf_close(int fd) { return abuse_fman_rf_close(this, fd); }
long file_manager::rf_file_size(int fd) { return abuse_fman_rf_file_size(this, fd); }
int file_manager::rf_open_file(char *&filename, char *mode) { return abuse_fman_rf_open_file(this, &filename, mode); }

file_manager::nfs_client::nfs_client(net_socket *s, int fd, nfs_client *n) : sock(s), file_fd(fd), next(n), size_to_read(0)
{ sock->read_selectable(); }
file_manager::nfs_client::~nfs_client()
{
  delete sock;
  if (file_fd>=0)
    close(file_fd);
}
int file_manager::nfs_client::send_read() { return abuse_fman_send_read(this); }

file_manager::remote_file::remote_file(net_socket *s, char *filename, char *mode, remote_file *Next) : sock(s)
{ abuse_fman_rf_ctor(this, filename, mode, Next); }
file_manager::remote_file::~remote_file() { r_close(NULL); }
void file_manager::remote_file::r_close(char *reason) { abuse_fman_rf_r_close(this, reason); }
int file_manager::remote_file::unbuffered_read(void *buffer, size_t count)
{ return abuse_fman_rf_unbuffered_read(this, buffer, count); }
long file_manager::remote_file::unbuffered_tell() { return abuse_fman_rf_unbuffered_tell(this); }
long file_manager::remote_file::unbuffered_seek(long offset) { return abuse_fman_rf_unbuffered_seek(this, offset); }

// ---- helpers used by ports/fileman.rs ----
extern "C" {
void *abuse_fman_new_nfs_client(net_socket *s, int fd, void *next)
{ return new file_manager::nfs_client(s, fd, (file_manager::nfs_client *)next); }
void abuse_fman_delete_nfs_client(void *c) { delete (file_manager::nfs_client *)c; }
void *abuse_fman_new_remote_file(net_socket *s, char *filename, char *mode, void *next)
{ return new file_manager::remote_file(s, filename, mode, (file_manager::remote_file *)next); }
void abuse_fman_delete_remote_file(void *r) { delete (file_manager::remote_file *)r; }

int abuse_fman_sock_error(net_socket *s) { return s->error(); }
int abuse_fman_sock_ready_to_read(net_socket *s) { return s->ready_to_read(); }
int abuse_fman_sock_ready_to_write(net_socket *s) { return s->ready_to_write(); }
int abuse_fman_sock_read(net_socket *s, void *buf, int size) { return s->read(buf, size); }
int abuse_fman_sock_read_addr(net_socket *s, void *buf, int size, net_address **from) { return s->read(buf, size, from); }
int abuse_fman_sock_write(net_socket *s, void *buf, int size) { return s->write(buf, size); }
int abuse_fman_sock_get_fd(net_socket *s) { return s->get_fd(); }
void abuse_fman_sock_read_selectable(net_socket *s) { s->read_selectable(); }
void abuse_fman_sock_read_unselectable(net_socket *s) { s->read_unselectable(); }
void abuse_fman_sock_write_selectable(net_socket *s) { s->write_selectable(); }
void abuse_fman_sock_write_unselectable(net_socket *s) { s->write_unselectable(); }
void abuse_fman_delete_socket(net_socket *s) { delete s; }
net_address *abuse_fman_addr_copy(net_address *a) { return a->copy(); }
void abuse_fman_delete_address(net_address *a) { delete a; }
net_address *abuse_fman_node_address(net_protocol *p, char **name, int port, int force)
{ char *&r = *name; return p->get_node_address(r, port, force); }
net_socket *abuse_fman_connect(net_protocol *p, net_address *addr)
{ return p->connect_to_server(addr, net_socket::SOCKET_SECURE); }
char *abuse_fman_filename_prefix() { return get_filename_prefix(); }
}
