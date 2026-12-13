#ifdef HEADLESS
// sock (abuse/src/net/sock.c): net_protocol::connect_to_server(char *&, ...) with test protocols.
// No socket is opened: every protocol, address and socket is a test object. The test saves and restores
// net_protocol::first (each protocol constructor links itself into that list).
#include <stdio.h>
#include <string.h>
#include <limits.h>
#include "hl_selftest.hpp"
#include "sock.hpp"

static const char *st_sock_names[]={"alpha","bravo.example","","x","tcp/host:1234","\xff\x80zz"};
static int st_sock_mode;          // 0: no address, 1: address, 2: address and rewrite server_name
static int st_sock_calls_addr;    // get_node_address calls
static int st_sock_calls_conn;    // connect_to_server calls
static int st_sock_last_def, st_sock_last_force;
static int st_sock_last_type;
static int st_sock_next_sock;     // id given to the next socket
static int st_sock_sock_ok;       // 0: connect returns NULL

class st_sock_addr : public net_address
{
public:
  int id, port_;
  st_sock_addr(int i) { id=i; port_=i*7; }
  protocol protocol_type() const { return OTHER; }
  int equal(const net_address *w) const { return w==this; }
  int set_port(int p) { port_=p; return p^0x55; }
  int get_port() { return port_; }
  net_address *copy() { return new st_sock_addr(id); }
  void store_string(char *st, int st_length) { snprintf(st,st_length,"addr%d",id); }
};

class st_sock_socket : public net_socket
{
public:
  int id;
  st_sock_socket(int i) { id=i; }
  int error() { return 0; }
  int ready_to_read() { return 0; }
  int ready_to_write() { return 0; }
  int write(void *buf, int size, net_address *addr=0) { return 0; }
  int read(void *buf, int size, net_address **addr=0) { return 0; }
  int get_fd() { return -1; }
};

class st_sock_proto : public net_protocol
{
public:
  using net_protocol::connect_to_server;
  net_address *get_local_address() { return NULL; }
  net_address *get_node_address(char *&server_name, int def_port, int force_port)
  {
    st_sock_calls_addr++;
    st_sock_last_def=def_port; st_sock_last_force=force_port;
    int idx=-1;
    for (unsigned i=0;i<sizeof(st_sock_names)/sizeof(st_sock_names[0]);i++)
      if (server_name && strcmp(server_name,st_sock_names[i])==0) idx=i;
    printf("sock_node_name idx=%d mode=%d\n",idx,st_sock_mode);
    if (st_sock_mode==0) return NULL;
    if (st_sock_mode==2)
    {
      // rewrite the caller's pointer: the caller must see the new value
      server_name=(char *)st_sock_names[(unsigned)def_port % 6];
    }
    return new st_sock_addr(def_port^force_port);
  }
  net_socket *connect_to_server(net_address *addr, net_socket::socket_type sock_type=net_socket::SOCKET_SECURE)
  {
    st_sock_calls_conn++;
    st_sock_last_type=(int)sock_type;
    int port=addr->get_port();
    char buf[64]; addr->store_string(buf,sizeof(buf));
    printf("sock_conn type=%d port=%d name=%s\n",(int)sock_type,port,buf);
    if (!st_sock_sock_ok) return NULL;
    return new st_sock_socket(st_sock_next_sock++);
  }
  net_socket *create_listen_socket(int port, net_socket::socket_type sock_type) { return NULL; }
  int installed() { return 1; }
  char *name() { return (char *)"sock_test"; }
  int select(int block) { return 0; }
};

ST_TEST(sock)
{
  net_protocol *saved_first=net_protocol::first;
  printf("notify [%s] [%s]\n",notify_signature,notify_response);
  {
    st_sock_proto p;
    static const int ports[]={0,1,-1,80,65535,65536,INT_MAX,INT_MIN,7,1234,-7,999999};
    for (int round=0;round<1500;round++)
    {
      st_sock_mode = round%3;
      st_sock_calls_addr=st_sock_calls_conn=0;
      st_sock_sock_ok = st_range(4)!=0;
      st_sock_next_sock = (int)st_range(1000);
      int port = round<12 ? ports[round] : (st_range(5)==0 ? (int)st_rand() : (int)st_range(200)-20);
      int force = round%2 ? (int)st_range(3) : (int)st_rand();
      int type = (int)st_range(2);
      char *name = (char *)st_sock_names[st_range(6)];
      char *ptr = name;
      net_socket *s = p.connect_to_server(ptr, port, force, (net_socket::socket_type)type);
      int sid = s ? ((st_sock_socket *)s)->id : -1;
      if (s) delete s;
      int idx=-1;
      for (unsigned i=0;i<sizeof(st_sock_names)/sizeof(st_sock_names[0]);i++)
        if (ptr && strcmp(ptr,st_sock_names[i])==0) idx=i;
      st_out("sock_sid",(unsigned long)(unsigned)sid);
      st_out("sock_ptr_idx",(unsigned long)(unsigned)idx);
      st_out("sock_calls_addr",st_sock_calls_addr);
      st_out("sock_calls_conn",st_sock_calls_conn);
      st_out("sock_def",(unsigned long)(unsigned)st_sock_last_def);
      st_out("sock_force",(unsigned long)(unsigned)st_sock_last_force);
      st_out("sock_type",(unsigned long)(unsigned)st_sock_last_type);
    }
    // a NULL server name is passed on unchanged to the protocol
    st_sock_mode=0; st_sock_calls_addr=0;
    char *nul=NULL;
    net_socket *s0=p.connect_to_server(nul,5,0,net_socket::SOCKET_FAST);
    st_out("sock_null_sid",(unsigned long)(unsigned)(s0 ? 1 : 0));
    st_out("sock_null_calls",st_sock_calls_addr);
  }
  net_protocol::first=saved_first;
}
#endif
