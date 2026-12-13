// innet.c: the C++ operations that ports/innet.rs needs. Each is a one-line forward: `new`/`delete` expressions,
// virtual calls (game_handler, net_socket, net_protocol, net_address), inline members of engine classes
// (need_refresh, reset_keymap, tick_counter, font height), the widget constructors and the id/event constants.
#include "demo.hpp"
#include "macs.hpp"
#include "specs.hpp"
#include "level.hpp"
#include "game.hpp"
#include "timing.hpp"
#include "fileman.hpp"
#include "netface.hpp"
#include "gserver.hpp"
#include "gclient.hpp"
#include "netcfg.hpp"

extern "C" {

net_configuration *abuse_innet_new_net_configuration(void) { return new net_configuration; }

file_manager *abuse_innet_new_file_manager(int argc, char **argv, net_protocol *p) { return new file_manager(argc, argv, p); }
void abuse_innet_delete_file_manager(file_manager *f) { delete f; }
void abuse_innet_fman_process_net(file_manager *f) { f->process_net(); }
void abuse_innet_fman_set_default_fs(file_manager *f, net_address *a) { f->set_default_fs(a); }
void abuse_innet_fman_add_nfs_client(file_manager *f, net_socket *s) { f->add_nfs_client(s); }
int abuse_innet_fman_open(file_manager *f, char **filename, char *mode) { return f->rf_open_file(*filename, mode); }
long abuse_innet_fman_tell(file_manager *f, int fd) { return f->rf_tell(fd); }
long abuse_innet_fman_seek(file_manager *f, int fd, long off) { return f->rf_seek(fd, off); }
int abuse_innet_fman_read(file_manager *f, int fd, void *buf, unsigned long n) { return f->rf_read(fd, buf, n); }
long abuse_innet_fman_close(file_manager *f, int fd) { return f->rf_close(fd); }
long abuse_innet_fman_file_size(file_manager *f, int fd) { return f->rf_file_size(fd); }

game_handler *abuse_innet_new_game_handler(void) { return new game_handler; }
game_handler *abuse_innet_new_game_server(void) { return new game_server; }
game_handler *abuse_innet_new_game_client(net_socket *s, net_address *a) { return new game_client(s, a); }
void abuse_innet_delete_game_handler(game_handler *g) { delete g; }
void abuse_innet_gh_game_start_wait(game_handler *g) { g->game_start_wait(); }
int abuse_innet_gh_process_net(game_handler *g) { return g->process_net(); }
int abuse_innet_gh_add_client(game_handler *g, int type, net_socket *s, net_address *a) { return g->add_client(type, s, a); }
int abuse_innet_gh_start_reload(game_handler *g) { return g->start_reload(); }
int abuse_innet_gh_end_reload(game_handler *g, int disconnect) { return g->end_reload(disconnect); }
int abuse_innet_gh_kill_slackers(game_handler *g) { return g->kill_slackers(); }
void abuse_innet_gh_add_engine_input(game_handler *g) { g->add_engine_input(); }
int abuse_innet_gh_input_missing(game_handler *g) { return g->input_missing(); }

void abuse_innet_delete_socket(net_socket *s) { delete s; }
void abuse_innet_delete_address(net_address *a) { delete a; }
int abuse_innet_sock_read(net_socket *s, void *buf, int size, net_address **addr) { return s->read(buf, size, addr); }
int abuse_innet_sock_write(net_socket *s, void *buf, int size, net_address *addr) { return s->write(buf, size, addr); }
int abuse_innet_sock_ready_to_read(net_socket *s) { return s->ready_to_read(); }
void abuse_innet_sock_read_selectable(net_socket *s) { s->read_selectable(); }
net_socket *abuse_innet_sock_accept(net_socket *s, net_address **addr) { return s->accept(*addr); }
net_address *abuse_innet_addr_copy(net_address *a) { return a->copy(); }
void abuse_innet_addr_set_port(net_address *a, int port) { a->set_port(port); }

int abuse_innet_proto_installed(net_protocol *p) { return p->installed(); }
char *abuse_innet_proto_name(net_protocol *p) { return p->name(); }
int abuse_innet_proto_select(net_protocol *p, int block) { return p->select(block); }
void abuse_innet_proto_cleanup(net_protocol *p) { p->cleanup(); }
void abuse_innet_proto_set_debug(net_protocol *p, int level) { p->set_debug_printing((net_protocol::debug_type)level); }
net_address *abuse_innet_proto_get_node_address(net_protocol *p, char **sn, int port, int force) { return p->get_node_address(*sn, port, force); }
net_socket *abuse_innet_proto_connect(net_protocol *p, net_address *a, int type) { return p->connect_to_server(a, (net_socket::socket_type)type); }
net_socket *abuse_innet_proto_create_listen(net_protocol *p, int port, int type) { return p->create_listen_socket(port, (net_socket::socket_type)type); }
net_socket *abuse_innet_proto_start_notify(net_protocol *p, int port, void *data, int len) { return p->start_notify(port, data, len); }

level *abuse_innet_new_level(int w, int h, char *name) { return new level(w, h, name); }
level *abuse_innet_new_level_from(spec_directory *sd, bFILE *fp, char *name) { return new level(sd, fp, name); }
void abuse_innet_delete_level(level *l) { delete l; }
unsigned long abuse_innet_level_tick(level *l) { return l->tick_counter(); }
void abuse_innet_level_save(level *l, char *name, int x) { l->save(name, x); }
game_object *abuse_innet_level_random_start(level *l, int dist, view *exclude) { return l->get_random_start(dist, exclude); }
void abuse_innet_level_add_object(level *l, game_object *o) { l->add_object(o); }
void abuse_innet_level_add_object_after(level *l, game_object *o, game_object *who) { l->add_object_after(o, who); }

view *abuse_innet_new_view(game_object *o, view *prev, int client_id) { return new view(o, prev, client_id); }
void abuse_innet_set_controller(game_object *o, view *v) { o->set_controller(v); }

spec_directory *abuse_innet_new_spec_directory(bFILE *fp) { return new spec_directory(fp); }
void abuse_innet_delete_spec_directory(spec_directory *sd) { delete sd; }
spec_entry *abuse_innet_spec_find(spec_directory *sd, char *name) { return sd->find(name); }
int abuse_innet_bfile_open_failure(bFILE *fp) { return fp->open_failure(); }
void abuse_innet_delete_bfile(bFILE *fp) { delete fp; }

time_marker *abuse_innet_new_time_marker(void) { return new time_marker; }
void abuse_innet_delete_time_marker(time_marker *t) { delete t; }

void abuse_innet_show_help(char *st) { the_game->show_help(st); }
void abuse_innet_need_refresh(void) { the_game->need_refresh(); }
void abuse_innet_reset_keymap(void) { the_game->reset_keymap(); }
int abuse_innet_write_crc_file(char *name) { return crc_man.write_crc_file(name); }

jwindow *abuse_innet_new_window(int x, int y, int w, int h, ifield *f, char *title) { return eh->new_window(x, y, w, h, f, title); }
void abuse_innet_close_window(jwindow *j) { eh->close_window(j); }
void abuse_innet_flush_screen(void) { eh->flush_screen(); }
int abuse_innet_event_waiting(void) { return eh->event_waiting(); }
void abuse_innet_get_event(event *ev) { eh->get_event(*ev); }
int abuse_innet_font_height(void) { return eh->font()->height(); }
ifield *abuse_innet_new_info_field(int x, int y, int w, char *text, ifield *child) { return new info_field(x, y, w, text, child); }
ifield *abuse_innet_new_button(int x, int y, int id, char *text, ifield *child) { return new button(x, y, id, text, child); }

int abuse_innet_const_net_disconnect(void) { return ID_NET_DISCONNECT; }
int abuse_innet_const_ev_message(void) { return EV_MESSAGE; }
int abuse_innet_event_message_id(event *ev) { return ev->message.id; }

}
