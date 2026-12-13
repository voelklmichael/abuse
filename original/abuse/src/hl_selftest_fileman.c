#ifdef HEADLESS
// fileman (net/unix/fileman.c): file_manager through its public API, with test sockets, addresses and a protocol
// (no socket is opened). Files are created in the working directory (the selftest driver runs in a temporary
// directory) and removed at the end; add_nfs_client appends to open.log there, as in C++.
// Covered: the constructor (-bastard), secure_filename through rf_open_file (local files: existing, missing,
// absolute, ".." escapes, allowed ".." inside a path, the no-security mode), the passive "//" reference (no
// address, connect failure, connect and the remote handshake), the default file server (remote_file constructor,
// tell, seek, read with a short packet, file size, close, a bad fd, and rf_close's head-of-list behaviour),
// add_nfs_client (its failure branches and a successful open), process_net with NFCMD_READ (ready and not-ready
// socket), SEEK, TELL, a bad command, and the close.
// Review-only: the split read in unbuffered_read (a short read then the rest), a socket error in process_net,
// stderr text, and the open file descriptor left open by add_nfs_client when the reply write fails (baseline leak,
// see PLAN.md).
// Inputs: names are NUL-terminated as the protocol sends them, and no name contains "..?." (the secure_filename
// loop does not end on that pattern, see PLAN.md).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/stat.h>
#include "hl_selftest.hpp"
#include "netface.hpp"
#include "sock.hpp"
#include "ghandler.hpp"
#define class struct      // file_manager and its nested classes have private members (read here)
#define private public
#define protected public
#include "fileman.hpp"
#undef protected
#undef private
#undef class

extern file_manager *fman;
extern net_protocol *prot;
char *get_filename_prefix();
void set_filename_prefix(char *p);

#define FM_MAXLOG 4096

static unsigned char fm_script[4096];   // bytes the test sockets return from read()
static int fm_script_len, fm_script_pos;
static int fm_wr_ret;                   // write() return: -1 means "size"
static int fm_wr_count, fm_rd_count, fm_rs_count, fm_rus_count, fm_wsel_count, fm_wus_count;
static unsigned long fm_wr_hash;
static int fm_connects;
static int fm_node_ok;                  // get_node_address returns an address
static net_socket *fm_next_connect;     // the socket connect_to_server returns (NULL: failure)

static unsigned long fm_fnv(unsigned long h, const void *p, int n)
{
  const unsigned char *b = (const unsigned char *)p;
  for (int i = 0; i < n; i++) { h ^= b[i]; h *= 1099511628211UL; }
  return h;
}

static void fm_script_set(const unsigned char *b, int n)
{
  if (n > 0) memcpy(fm_script, b, n);
  fm_script_len = n;
  fm_script_pos = 0;
}

static void fm_put32(unsigned char *b, long v)
{
  b[0] = (unsigned char)(v & 0xff);
  b[1] = (unsigned char)((v >> 8) & 0xff);
  b[2] = (unsigned char)((v >> 16) & 0xff);
  b[3] = (unsigned char)((v >> 24) & 0xff);
}

// the open request of the NFS protocol: name length, mode length (both incl. NUL), name, mode; returns its size
static int fm_build_open(unsigned char *b, const char *name, const char *mode)
{
  int nl = (int)strlen(name) + 1, ml = (int)strlen(mode) + 1;
  b[0] = (unsigned char)nl;
  b[1] = (unsigned char)ml;
  memcpy(b + 2, name, nl);
  memcpy(b + 2 + nl, mode, ml);
  return 2 + nl + ml;
}

static void fm_begin_op(void)
{
  fm_wr_count = fm_rd_count = fm_rs_count = fm_rus_count = fm_wsel_count = fm_wus_count = 0;
  fm_wr_hash = 1469598103934665603UL;
}

class st_fm_addr : public net_address
{
public:
  int id;
  st_fm_addr(int i) { id = i; }
  protocol protocol_type() const { return OTHER; }
  int equal(const net_address *w) const { return w && ((const st_fm_addr *)w)->id == id; }
  int set_port(int p) { return p; }
  int get_port() { return id; }
  net_address *copy() { return new st_fm_addr(id + 100); }
  void store_string(char *st, int st_length) { snprintf(st, st_length, "f%d", id); }
};

class st_fm_sock : public net_socket
{
public:
  int id, fd, err, rdy_r, rdy_w;
  st_fm_sock(int i, int f) { id = i; fd = f; err = 0; rdy_r = 1; rdy_w = 1; }
  int error() { return err; }
  int ready_to_read() { return rdy_r; }
  int ready_to_write() { return rdy_w; }
  int write(void *buf, int size, net_address *addr = 0)
  {
    int aid = addr ? ((st_fm_addr *)addr)->id : -1;
    fm_wr_count++;
    fm_wr_hash = fm_fnv(fm_wr_hash, &id, sizeof(id));
    fm_wr_hash = fm_fnv(fm_wr_hash, &aid, sizeof(aid));
    fm_wr_hash = fm_fnv(fm_wr_hash, &size, sizeof(size));
    if (size > 0 && size <= FM_MAXLOG) fm_wr_hash = fm_fnv(fm_wr_hash, buf, size);
    return fm_wr_ret < 0 ? size : fm_wr_ret;
  }
  int read(void *buf, int size, net_address **addr = 0)
  {
    fm_rd_count++;
    if (addr) *addr = 0;
    int n = fm_script_len - fm_script_pos;
    if (n > size) n = size;
    if (n < 0) n = 0;
    if (n > 0) memcpy(buf, fm_script + fm_script_pos, n);
    fm_script_pos += n;
    return n;
  }
  int get_fd() { return fd; }
  void read_selectable() { fm_rs_count++; }
  void read_unselectable() { fm_rus_count++; }
  void write_selectable() { fm_wsel_count++; }
  void write_unselectable() { fm_wus_count++; }
};

class st_fm_proto : public net_protocol
{
public:
  net_address *get_local_address() { return NULL; }
  net_address *get_node_address(char *&server_name, int def_port, int force_port)
  { return fm_node_ok ? new st_fm_addr(900) : NULL; }
  net_socket *connect_to_server(net_address *addr, net_socket::socket_type sock_type)
  {
    fm_connects++;
    net_socket *s = fm_next_connect;
    fm_next_connect = NULL;
    return s;
  }
  net_socket *create_listen_socket(int port, net_socket::socket_type sock_type) { return NULL; }
  int installed() { return 1; }
  char *name() { return (char *)"fm"; }
  int select(int block) { return 0; }
};

static void fm_report_sock(void)
{
  st_out("fm.script_pos", fm_script_pos);
  st_out("fm.wr_count", fm_wr_count);
  st_out("fm.wr_hash", fm_wr_hash);
  st_out("fm.rd_count", fm_rd_count);
  st_out("fm.rs_count", fm_rs_count);
  st_out("fm.rus_count", fm_rus_count);
  st_out("fm.wsel_count", fm_wsel_count);
  st_out("fm.wus_count", fm_wus_count);
}

ST_TEST(fileman)
{
  // save globals
  net_protocol *saved_prot = prot;
  file_manager *saved_fman = fman;
  net_protocol *saved_first = net_protocol::first;
  char *saved_prefix = get_filename_prefix();
  set_filename_prefix(NULL);

  st_fm_proto *proto = new st_fm_proto();
  proto->set_debug_printing(net_protocol::DB_OFF);
  prot = proto;
  fm_wr_ret = -1;
  fm_node_ok = 1;
  fm_next_connect = NULL;
  fm_script_len = fm_script_pos = 0;
  fm_connects = 0;

  // data files in the working directory
  unsigned char data[5000];
  for (int i = 0; i < 5000; i++) data[i] = (unsigned char)st_rand();
  FILE *f = fopen("fm_st_data.dat", "wb");
  fwrite(data, 1, 5000, f);
  fclose(f);
  f = fopen("fm_st_a.dat", "wb");
  fwrite("abcdefghij", 1, 10, f);
  fclose(f);

  mkdir("fm_st_sub", 0777);   // the allowed ".." case needs a directory to go through
  char a0[] = "selftest";
  char *argv1[] = {a0};
  file_manager *fm = new file_manager(1, argv1, proto);
  fm->remote_list = NULL;   // the constructor leaves remote_list uninitialised (baseline bug, see PLAN.md)
  st_out("fm.ctor.default_fs", fm->default_fs == NULL);
  st_out("fm.ctor.no_security", fm->no_security);
  st_out("fm.ctor.nfs", fm->nfs_list == NULL);

  // local open: secure_filename and the file opener
  const char *names[] = {"fm_st_a.dat", "missing.dat", "/fm_st_a.dat", "../fm_st_a.dat", "fm_st_sub/../fm_st_a.dat",
                         "fm_st_sub/..x/../fm_st_a.dat", "fm_st_data.dat", "../up.dat"};
  for (int i = 0; i < 8; i++)
  {
    char name[200];
    strcpy(name, names[i]);
    char mode[] = "rb";
    char *p = name;
    fm_begin_op();
    int ret = fm->rf_open_file(p, mode);
    st_out("fm.local.ret", ret);
    st_bytes("fm.local.name", (unsigned char *)name, (int)strlen(name) + 1);
    fm_report_sock();
  }

  // the same names with security bypassed (-bastard): only the file system decides
  {
    char a1[] = "selftest";
    char a2[] = "-bastard";
    char *argv2[] = {a1, a2};
    file_manager *fb = new file_manager(2, argv2, proto);
    fb->remote_list = NULL;
    st_out("fm.bastard.no_security", fb->no_security);
    const char *bn[] = {"../fm_st_a.dat", "fm_st_a.dat"};
    for (int i = 0; i < 2; i++)
    {
      char name[200];
      strcpy(name, bn[i]);
      char mode[] = "r";
      char *p = name;
      st_out("fm.bastard.ret", fb->rf_open_file(p, mode));
    }
    delete fb;
  }

  // passive "//" reference: no address; then an address with no connection; then a connection and handshake
  {
    char name[200];
    char mode[] = "r";
    strcpy(name, "//fm_host/file.spe");
    char *p = name;
    fm_node_ok = 0;
    st_out("fm.passive.noaddr", fm->rf_open_file(p, mode));
    st_out("fm.passive.noaddr.advance", (unsigned long)(p - name));

    strcpy(name, "//fm_host/file.spe");
    p = name;
    fm_node_ok = 1;
    fm_next_connect = NULL;
    st_out("fm.passive.noconn", fm->rf_open_file(p, mode));
    st_out("fm.passive.noconn.connects", fm_connects);

    unsigned char b[8];
    fm_put32(b, 8);
    fm_put32(b + 4, 99);
    fm_script_set(b, 8);
    fm_next_connect = new st_fm_sock(44, 8);
    strcpy(name, "//fm_host/file.spe");
    p = name;
    fm_begin_op();
    st_out("fm.passive.open", fm->rf_open_file(p, mode));
    st_out("fm.passive.connects", fm_connects);
    fm_report_sock();
    st_out("fm.passive.size", fm->rf_file_size(8));
    st_out("fm.passive.close", fm->rf_close(8));
    fm_node_ok = 1;
  }

  // default file server: remote_file over a scripted socket
  {
    st_fm_addr *def = new st_fm_addr(77);
    fm->set_default_fs(def);
    delete def;
    unsigned char b[8];
    fm_put32(b, 5);         // remote fd
    fm_put32(b + 4, 1234);  // file size
    fm_script_set(b, 8);
    st_fm_sock *rs = new st_fm_sock(41, 5);
    fm_next_connect = rs;
    char name[200];
    char mode[] = "rb";
    strcpy(name, "remote.spe");
    char *p = name;
    fm_begin_op();
    int fd = fm->rf_open_file(p, mode);
    st_out("fm.remote.open", fd);
    st_out("fm.remote.connects", fm_connects);
    fm_report_sock();
    st_out("fm.remote.size", fm->rf_file_size(5));
    st_out("fm.remote.list", fm->remote_list != NULL);

    // tell, seek
    unsigned char t[4];
    fm_put32(t, 321);
    fm_script_set(t, 4);
    fm_begin_op();
    st_out("fm.remote.tell", fm->rf_tell(5));
    fm_report_sock();
    fm_put32(t, 777);
    fm_script_set(t, 4);
    fm_begin_op();
    st_out("fm.remote.seek", fm->rf_seek(5, 100));
    fm_report_sock();

    // read: one packet of 200 bytes (shorter than a full packet, so the read ends)
    unsigned char pk[2 + 200];
    pk[0] = 200; pk[1] = 0;
    for (int i = 0; i < 200; i++) pk[2 + i] = (unsigned char)st_rand();
    fm_script_set(pk, 202);
    unsigned char got[400];
    memset(got, 0, sizeof(got));
    fm_begin_op();
    st_out("fm.remote.read", fm->rf_read(5, got, 300));
    st_bytes("fm.remote.read.data", got, 200);
    fm_report_sock();

    // a bad fd
    st_out("fm.remote.badfd.read", fm->rf_read(99, got, 10));
    st_out("fm.remote.badfd.tell", fm->rf_tell(99));
    st_out("fm.remote.badfd.size", fm->rf_file_size(99));

    // a second remote file: rf_close of the first (not at the head) drops the head (kept, see PLAN.md)
    unsigned char c2[8];
    fm_put32(c2, 6);
    fm_put32(c2 + 4, 55);
    fm_script_set(c2, 8);
    st_fm_sock *rs2 = new st_fm_sock(42, 6);
    fm_next_connect = rs2;
    char name2[200];
    char mode2[] = "r";
    strcpy(name2, "second.spe");
    char *p2 = name2;
    st_out("fm.remote.open2", fm->rf_open_file(p2, mode2));
    st_out("fm.remote.close5", fm->rf_close(5));
    st_out("fm.remote.tell6", fm->rf_tell(6));
    st_out("fm.remote.close6", fm->rf_close(6));
    st_out("fm.remote.close6.again", fm->rf_close(6));
  }

  // remote open that fails in the handshake: the socket is closed and nothing is added
  {
    unsigned char z[2] = {0, 0};   // a short fd read
    fm_script_set(z, 2);
    st_fm_sock *bad = new st_fm_sock(43, 7);
    fm_next_connect = bad;
    char name[200];
    char mode[] = "r";
    strcpy(name, "fail.spe");
    char *p = name;
    st_out("fm.remote.fail", fm->rf_open_file(p, mode));
    st_out("fm.remote.fail.list", fm->remote_list == NULL);
    st_out("fm.remote.fail.connects", fm_connects);
  }

  // NFS server side: add_nfs_client with failing and successful handshakes
  {
    // 1: no request bytes
    fm_script_set(NULL, 0);
    st_fm_sock *s1 = new st_fm_sock(50, -1);
    fm->add_nfs_client(s1);
    st_out("fm.nfs.empty.list", fm->nfs_list == NULL);

    // 2: denied name ("../x": level below zero)
    unsigned char d[32];
    fm_script_set(d, fm_build_open(d, "..", "r"));
    st_fm_sock *s2 = new st_fm_sock(51, -1);
    fm_begin_op();
    fm->add_nfs_client(s2);
    st_out("fm.nfs.denied.list", fm->nfs_list == NULL);
    fm_report_sock();

    // 3: missing file: the reply is -1 and the socket is closed
    unsigned char m[32];
    fm_script_set(m, fm_build_open(m, "nope.dat", "r"));
    st_fm_sock *s3 = new st_fm_sock(52, -1);
    fm_begin_op();
    fm->add_nfs_client(s3);
    st_out("fm.nfs.missing.list", fm->nfs_list == NULL);
    fm_report_sock();

    // 4: the reply write fails (the open descriptor stays open, as in C++)
    unsigned char w[32];
    fm_script_set(w, fm_build_open(w, "fm_st_data.dat", "r"));
    fm_wr_ret = 0;
    st_fm_sock *s4 = new st_fm_sock(53, -1);
    fm->add_nfs_client(s4);
    fm_wr_ret = -1;
    st_out("fm.nfs.wrfail.list", fm->nfs_list == NULL);
  }

  // successful session: READ 3000 (ready), SEEK 2600, TELL, a bad command (removes the client)
  {
    unsigned char all[128];
    int n = fm_build_open(all, "fm_st_data.dat", "r");
    all[n++] = 2; fm_put32(all + n, 3000); n += 4;
    all[n++] = 4; fm_put32(all + n, 2600); n += 4;
    all[n++] = 6;
    all[n++] = 99;
    fm_script_set(all, n);
    st_fm_sock *s5 = new st_fm_sock(60, -1);
    fm_begin_op();
    fm->add_nfs_client(s5);
    st_out("fm.nfs.open.list", fm->nfs_list != NULL);
    st_out("fm.nfs.open.size", fm->nfs_list ? (unsigned long)fm->nfs_list->size : 0UL);
    st_out("fm.nfs.open.fdset", fm->nfs_list ? (fm->nfs_list->file_fd >= 0) : -1);
    fm_report_sock();

    // process_net: the first call reads the READ command and sends 3000 bytes in packets of 1022
    fm_begin_op();
    fm->process_net();
    st_out("fm.nfs.read.list", fm->nfs_list != NULL);
    fm_report_sock();
    st_out("fm.nfs.read.size_to_read", fm->nfs_list ? (unsigned long)fm->nfs_list->size_to_read : 0UL);
    // the rest of the session, one command per call
    for (int round = 0; round < 6 && fm->nfs_list; round++)
    {
      fm_begin_op();
      fm->process_net();
      st_out("fm.nfs.round", round);
      fm_report_sock();
      st_out("fm.nfs.list", fm->nfs_list != NULL);
    }
    st_out("fm.nfs.done", fm->nfs_list == NULL);
  }

  // a READ on a socket that is not ready to write: the transfer waits, then finishes
  {
    unsigned char all[64];
    int n = fm_build_open(all, "fm_st_data.dat", "r");
    all[n++] = 2; fm_put32(all + n, 100); n += 4;
    all[n++] = 99;
    fm_script_set(all, n);
    st_fm_sock *s6 = new st_fm_sock(61, -1);
    fm->add_nfs_client(s6);
    st_out("fm.nfs.wait.list", fm->nfs_list != NULL);
    s6->rdy_w = 0;
    fm_begin_op();
    fm->process_net();   // reads READ 100, cannot write: size_to_read stays set
    st_out("fm.nfs.wait.pending", fm->nfs_list ? (unsigned long)fm->nfs_list->size_to_read : 0UL);
    fm_report_sock();
    s6->rdy_w = 1;
    s6->rdy_r = 0;
    fm_begin_op();
    fm->process_net();   // writes the rest
    st_out("fm.nfs.wait.done", fm->nfs_list ? (unsigned long)fm->nfs_list->size_to_read : 0UL);
    fm_report_sock();
    s6->rdy_r = 1;
    for (int round = 0; round < 3 && fm->nfs_list; round++) fm->process_net();
    st_out("fm.nfs.wait.end", fm->nfs_list == NULL);
  }

  // cleanup: the default file server address is owned by the manager and freed in its destructor
  delete fm;
  delete proto;
  remove("fm_st_data.dat");
  remove("fm_st_a.dat");
  rmdir("fm_st_sub");
  set_filename_prefix(saved_prefix);
  prot = saved_prot;
  fman = saved_fman;
  net_protocol::first = saved_first;
}
#endif
