// jnet.c (imlib/port/unix, port jnet): the socket layer without a game. net_init / set_sock_err
// and the error text; create_in_socket with no client (check_for_connect returns NULL), a bind failure on a
// privileged port (run as an ordinary user); create_out_socket to a loopback address, and the packet framing
// (2-byte size prefix, one packet per datagram) through send / ready_to_read / get on a connected UDP pair.
// Review-only: the stream (TCP) path. The baseline try_connect tests rhost[1]=='/' where rhost[3] was meant, so a
// TCP connection is never made (the socket is always SOCK_DGRAM); the accept path is therefore reached only
// through create_out_socket's DGRAM connect, which is not a stream. get_local_address (environment dependent).
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include "hl_selftest.hpp"
#include "jnet.hpp"
#include "packet.hpp"

void set_sock_err(int x);  // jnet.c (no header declaration)

#define JN_OUT_PORT 40123
#define JN_IN_PORT  40124

static void jn_send_case(out_socket *out, int srv, const char *label, int n)
{
  unsigned char data[2000];
  for (int i = 0; i < n; i++) data[i] = (unsigned char)(i * 7 + n);
  packet p;
  p.write(data, n);
  char name[64];
  sprintf(name, "jnet.send.%s.wo", label);
  st_out(name, (unsigned long)p.wo);
  st_out(label, (unsigned long)out->send(p));

  unsigned char got[2100];
  int r = (int)recv(srv, got, sizeof(got), 0);
  sprintf(name, "jnet.wire.%s.len", label);
  st_out(name, (unsigned long)r);
  if (r >= 2) {
    sprintf(name, "jnet.wire.%s.size", label);
    st_out(name, (unsigned long)(got[0] | (got[1] << 8)));
    sprintf(name, "jnet.wire.%s.payload", label);
    st_bytes(name, got + 2, r - 2);
  }
}

static void jn_get_case(out_socket *out, int srv, struct sockaddr_in *to, const char *label, int n)
{
  unsigned char dg[2100];
  dg[0] = (unsigned char)(n & 255);
  dg[1] = (unsigned char)(n >> 8);
  for (int i = 0; i < n; i++) dg[2 + i] = (unsigned char)(i * 11 + n);
  sendto(srv, dg, n + 2, 0, (struct sockaddr *)to, sizeof(*to));
  char name[64];
  sprintf(name, "jnet.ready_before.%s", label);
  st_out(name, (unsigned long)out->ready_to_read());

  packet q;
  int ok = out->get(q);
  sprintf(name, "jnet.get.%s.ok", label);
  st_out(name, (unsigned long)ok);
  sprintf(name, "jnet.get.%s.rend", label);
  st_out(name, (unsigned long)q.rend);
  sprintf(name, "jnet.get.%s.ro", label);
  st_out(name, (unsigned long)q.ro);
  sprintf(name, "jnet.get.%s.payload", label);
  st_bytes(name, q.buf + 2, n);
}

ST_TEST(jnet)
{
  // protocol selection: only TCPIP (2) is available, and it is always there on UNIX
  st_out("jnet.net_init.none", (unsigned long)net_init(0));
  st_out("jnet.net_init.ipx", (unsigned long)net_init(1));
  st_out("jnet.net_init.tcpip", (unsigned long)net_init(2));

  // error state
  set_sock_err(-5);
  st_out("jnet.cur_err", (unsigned long)current_sock_err);
  set_sock_err(0);
  st_out("jnet.cur_err.reset", (unsigned long)current_sock_err);

  // a server socket that is never connected to: check_for_connect has nobody and returns NULL
  in_socket *in = create_in_socket(JN_IN_PORT);
  st_out("jnet.in.created", (unsigned long)(in != NULL));
  st_out("jnet.in.cur_err", (unsigned long)(unsigned long)(long)current_sock_err);
  st_out("jnet.in.check_none", (unsigned long)(in->check_for_connect() == NULL));
  st_out("jnet.in.cur_err.after", (unsigned long)(long)current_sock_err);
  delete in;

  // bind to a privileged port (not root): the error is set and the text is kept
  in_socket *priv = create_in_socket(1);
  st_out("jnet.priv.created", (unsigned long)(priv != NULL));
  st_out("jnet.priv.cur_err", (unsigned long)(long)current_sock_err);
  st_bytes("jnet.priv.last_err", last_sock_err, 200);
  delete priv;
  set_sock_err(0);
  memset(last_sock_err, 0, sizeof(last_sock_err));

  // UDP peer for the framing tests: the server socket (test side) and the out socket (connected to it)
  int srv = socket(AF_INET, SOCK_DGRAM, 0);
  struct sockaddr_in a;
  memset(&a, 0, sizeof(a));
  a.sin_family = AF_INET;
  a.sin_port = htons(JN_OUT_PORT);
  a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  if (srv < 0 || bind(srv, (struct sockaddr *)&a, sizeof(a)) != 0) {
    st_out("jnet.peer.bind", 0);
    return;
  }
  // (a fixed loopback port; a busy port shows up as jnet.peer.bind 0 in both runs)
  out_socket *out = create_out_socket((char *)"127.0.0.1", JN_OUT_PORT);
  st_out("jnet.out.created", (unsigned long)(out != NULL));
  st_out("jnet.out.cur_err", (unsigned long)(long)current_sock_err);
  if (!out) { close(srv); return; }

  st_out("jnet.out.ready_to_write", (unsigned long)out->ready_to_write());
  st_out("jnet.out.ready_to_read.empty", (unsigned long)out->ready_to_read());

  // the out socket's own descriptor is the one whose peer is the test port
  int outfd = -1;
  for (int fd = 3; fd < 64 && outfd < 0; fd++) {
    struct sockaddr_in pe;
    socklen_t l = sizeof(pe);
    if (fd != srv && getpeername(fd, (struct sockaddr *)&pe, &l) == 0 && ntohs(pe.sin_port) == JN_OUT_PORT) outfd = fd;
  }
  st_out("jnet.out.found_fd", (unsigned long)(outfd >= 0));
  struct sockaddr_in local;
  socklen_t ll = sizeof(local);
  if (outfd < 0 || getsockname(outfd, (struct sockaddr *)&local, &ll) != 0) { delete out; close(srv); return; }

  // send: the size prefix (2 bytes, little-endian) and the payload, one datagram per packet
  jn_send_case(out, srv, "empty", 0);
  jn_send_case(out, srv, "one", 1);
  jn_send_case(out, srv, "small", 7);
  jn_send_case(out, srv, "mid", 300);
  jn_send_case(out, srv, "big", 1500);

  // get: a whole packet in one datagram
  jn_get_case(out, srv, &local, "small", 9);
  jn_get_case(out, srv, &local, "mid", 300);
  jn_get_case(out, srv, &local, "big", 1500);

  delete out;
  close(srv);
}
