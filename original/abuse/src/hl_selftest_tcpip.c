// tcpip.c (port tcpip): the deterministic parts of tcpip_protocol and ip_address. Numeric server names with and
// without a port, force_port, malformed ports (the lookup returns 0), a host name that resolves on the machine
// (localhost), random dotted addresses, ip_address equality/set_port/get_port/store_string, the select(0) poll with
// no sockets, and create/start/end of listening sockets on fixed local ports. Broadcast discovery (find_address)
// needs a network and is review-only.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "net/mac/tcpip.hpp"

static unsigned long str_sum(const char *s)
{
  unsigned long h=0;
  for (; *s; s++) h=h*131+(unsigned char)*s;
  return h;
}

static void show_addr(const char *tag, net_address *a)
{
  if (!a) { st_out(tag,0); return; }
  char s[256];
  a->store_string(s,256);
  st_out(tag,str_sum(s));
  st_out(tag,(unsigned long)a->get_port());
}

ST_TEST(tcpip)
{
  char buf[256];
  char *p;

  // --- numeric server names: "a.b.c.d[:port]"
  const char *numeric[]={"10.1.2.3:4000","10.1.2.3","192.168.0.7:65535","127.0.0.1:1","0.0.0.0:0","255.255.255.255:9"};
  for (int k=0;k<6;k++)
  {
    strcpy(buf,numeric[k]);
    p=buf;
    net_address *a=tcpip.get_node_address(p,1234,0);
    show_addr("tcpip.numeric",a);
    st_out("tcpip.numeric.rest",(unsigned long)(p-buf));
    if (a) delete a;
  }
  // force_port: the port in the name is ignored
  strcpy(buf,"10.1.2.3:4000");
  p=buf;
  net_address *f=tcpip.get_node_address(p,1234,1);
  show_addr("tcpip.force",f);
  if (f) delete f;

  // --- random dotted addresses with random default and explicit ports
  for (int k=0;k<48;k++)
  {
    int o[4];
    for (int i=0;i<4;i++) o[i]=(int)st_range(256);
    int port=(int)st_range(65536);
    sprintf(buf,"%d.%d.%d.%d:%d",o[0],o[1],o[2],o[3],port);
    p=buf;
    net_address *a=tcpip.get_node_address(p,(int)st_range(65536),0);
    show_addr("tcpip.random",a);
    if (a) delete a;
  }

  // --- a malformed port makes the lookup fail (name branch)
  strcpy(buf,"localhost:xyz");
  p=buf;
  net_address *bad=tcpip.get_node_address(p,1,0);
  st_out("tcpip.badport",bad?1:0);
  st_out("tcpip.badport.rest",(unsigned long)(p-buf));
  if (bad) delete bad;

  // --- a host name that resolves on this machine, with a port and a path suffix
  strcpy(buf,"localhost:6000/abc");
  p=buf;
  net_address *h=tcpip.get_node_address(p,1,0);
  show_addr("tcpip.name",h);
  st_out("tcpip.name.rest",str_sum(p));
  if (h) delete h;

  // --- ip_address: equal, set_port, get_port
  strcpy(buf,"10.9.8.7:700");
  p=buf;
  net_address *x=tcpip.get_node_address(p,1,0);
  strcpy(buf,"10.9.8.7:800");
  p=buf;
  net_address *y=tcpip.get_node_address(p,1,0);
  strcpy(buf,"10.9.8.8:800");
  p=buf;
  net_address *z=tcpip.get_node_address(p,1,0);
  if (x && y && z)
  {
    st_out("tcpip.equal.same_ip",(unsigned long)(*x==*y));
    st_out("tcpip.equal.other_ip",(unsigned long)(*x==*z));
    st_out("tcpip.set_port.ret",(unsigned long)x->set_port(4321));
    show_addr("tcpip.set_port",x);
    net_address *c=x->copy();
    st_out("tcpip.copy.equal",(unsigned long)(*c==*x));
    show_addr("tcpip.copy",c);
    delete c;
  }
  if (x) delete x;
  if (y) delete y;
  if (z) delete z;

  // --- select(0) with nothing registered, and reset_find_list on an empty list
  st_out("tcpip.select0",(unsigned long)(tcpip.select(0)+1));
  tcpip.reset_find_list();
  st_out("tcpip.installed",(unsigned long)tcpip.installed());

  // --- listening sockets on fixed local ports; start/end notify with a payload
  net_socket *fast=tcpip.create_listen_socket(47231,net_socket::SOCKET_FAST);
  st_out("tcpip.listen.fast",fast?1:0);
  if (fast) delete fast;
  net_socket *sec=tcpip.create_listen_socket(47232,net_socket::SOCKET_SECURE);
  st_out("tcpip.listen.secure",sec?1:0);
  if (sec) delete sec;
  net_socket *n=tcpip.start_notify(47233,(void *)"payload",7);
  st_out("tcpip.notify.start",n?1:0);
  tcpip.end_notify();
  st_out("tcpip.notify.end",1);
  tcpip.cleanup();
}
