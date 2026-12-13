// Trampolines for nfclient.c (src/ports/nfclient.rs): `new jFILE`, virtual bFILE calls and deletes, `new`/`delete`
// of crc_manager, and the virtual net_protocol::get_node_address and net_address delete. One expression each.
#include "specs.hpp"
#include "cache.hpp"
#include "sock.hpp"

extern "C" {
bFILE *abuse_nfclient_new_jfile(char *filename, char *mode) { return new jFILE(filename, mode); }
int abuse_nfclient_bfile_open_failure(bFILE *f) { return f->open_failure(); }
void abuse_nfclient_bfile_delete(bFILE *f) { delete f; }
crc_manager *abuse_nfclient_new_crc_manager() { return new crc_manager(); }
void abuse_nfclient_delete_crc_manager(crc_manager *c) { delete c; }
net_address *abuse_nfclient_get_node_address(net_protocol *p, char **name, int def_port, int force_port)
{ return p->get_node_address(*name, def_port, force_port); }
void abuse_nfclient_delete_net_address(net_address *a) { delete a; }
}
