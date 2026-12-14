// innet.c (port innet): the entry points that run without a network protocol (the single-player path, and
// -nonet): net_init's argument handling, net_start, the NF_* file calls and their defaults, get_inputs_from_server's
// packet copy and reset, send_local_request, kill_net, become_server, request_server_entry and net_reload with no
// protocol. Socket and protocol paths need a network and are review-only.
#include <stdio.h>
#include <string.h>
#include "hl_selftest.hpp"
#include "nfserver.hpp"
#include "netface.hpp"

extern base_memory_struct *base;
int NF_set_file_server(char *name);
int kill_net();
void kill_slackers();
int get_remote_lsf(net_address *addr, char *filename);
int become_server(char *name);
void net_reload();
int client_number();
void send_local_request();
int get_inputs_from_server(unsigned char *buf);
void net_uninit();
extern int local_client_number;
extern net_protocol *prot;
extern net_socket *game_sock;

ST_TEST(innet)
{
  // net_init with -nonet: base is set, the function returns 0 before any protocol work
  char a0[]="selftest";
  char a1[]="-nonet";
  char *argv[]={a0,a1};
  st_out("innet.init.nonet",(unsigned long)net_init(2,argv));
  st_out("innet.init.base",base!=NULL);
  st_out("innet.net_start",(unsigned long)net_start());
  st_out("innet.client_number",(unsigned long)client_number());
  st_out("innet.prot.null",prot==NULL);

  // NF_* without a protocol: defaults
  char fname[]="x.spe";
  char mode[]="rb";
  st_out("innet.nf.open",(unsigned long)(long)NF_open_file(fname,mode));
  st_out("innet.nf.close",(unsigned long)NF_close(3));
  char buf[64];
  st_out("innet.nf.read",(unsigned long)NF_read(3,buf,10));
  st_out("innet.nf.filelength",(unsigned long)NF_filelength(3));
  st_out("innet.nf.seek",(unsigned long)NF_seek(3,17));
  st_out("innet.nf.tell",(unsigned long)NF_tell(3));
  st_out("innet.nf.set_server_name",(unsigned long)NF_set_file_server(fname));
  st_out("innet.get_remote_lsf",(unsigned long)get_remote_lsf(NULL,buf));

  // no-op entry points
  server_check();
  read_new_views();
  wait_min_players();
  net_reload();
  kill_slackers();
  st_out("innet.kill_net",(unsigned long)kill_net());

  // send_local_request with no protocol: the input is marked as being processed
  base->input_state=INPUT_COLLECTING;
  send_local_request();
  st_out("innet.send_local.state",(unsigned long)base->input_state);

  // get_inputs_from_server: copies the packet, resets it, returns its size (random packets)
  for (int k=0;k<40;k++)
  {
    int n=(int)st_range(PACKET_MAX_SIZE-64);
    unsigned short sz=(unsigned short)n;
    memcpy(base->packet.data,&sz,2);
    for (int i=0;i<n;i++) base->packet.data[5+i]=(unsigned char)st_rand();
    base->packet.data[5+n]=0xA5;   // sentinel just past the packet: a copy one byte too long shows it
    base->input_state=INPUT_PROCESSING;
    unsigned char out[PACKET_MAX_SIZE];
    memset(out,0,sizeof(out));
    int got=get_inputs_from_server(out);
    st_out("innet.inputs.size",(unsigned long)got);
    st_bytes("innet.inputs.data",out,(unsigned)got);
    st_bytes("innet.inputs.last",base->last_packet.data,PACKET_MAX_SIZE);
    st_out("innet.inputs.reset",(unsigned long)base->packet.data[0]+base->packet.data[1]);
    st_out("innet.inputs.mem_lock",(unsigned long)base->mem_lock);
  }

  // become_server with no protocol fails
  st_out("innet.become_server",(unsigned long)become_server((char *)"tester"));
  st_out("innet.request_server_entry",(unsigned long)request_server_entry());
  st_out("innet.sock.null",game_sock==NULL);
}
