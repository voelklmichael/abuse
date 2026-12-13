// gclient.c: the constructor, the destructor and the virtual methods of game_client stay in C++ (the vtable is
// emitted here, its key function is defined here); each is a one-line forward to ports/gclient.rs.
// process_server_command is non-virtual and is exported from Rust under its C++ name.
#include "gclient.hpp"

extern "C" {
void abuse_gclient_ctor(game_client *o, net_address *server_addr);
void abuse_gclient_dtor(game_client *o);
int abuse_gclient_process_net(game_client *o);
int abuse_gclient_input_missing(game_client *o);
void abuse_gclient_add_engine_input(game_client *o);
int abuse_gclient_start_reload(game_client *o);
int abuse_gclient_end_reload(game_client *o, int disconnect);
int abuse_gclient_kill_slackers(game_client *o);
int abuse_gclient_quit(game_client *o);
}

game_client::game_client(net_socket *s, net_address *server_addr) : client_sock(s)
{ abuse_gclient_ctor(this, server_addr); }

game_client::~game_client() { abuse_gclient_dtor(this); }

int game_client::process_net() { return abuse_gclient_process_net(this); }
int game_client::input_missing() { return abuse_gclient_input_missing(this); }
void game_client::add_engine_input() { abuse_gclient_add_engine_input(this); }
int game_client::start_reload() { return abuse_gclient_start_reload(this); }
int game_client::end_reload(int disconnect) { return abuse_gclient_end_reload(this, disconnect); }
int game_client::kill_slackers() { return abuse_gclient_kill_slackers(this); }
int game_client::quit() { return abuse_gclient_quit(this); }
