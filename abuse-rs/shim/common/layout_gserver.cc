// layout of game_server and its nested player_client (gserver.hpp) for ports/gserver.rs.
#include <stddef.h>
#include <stdio.h>
#include <netdb.h>
#include <netinet/in.h>
#include <sys/select.h>
#include <sys/socket.h>
// class members default to private: make the class keyword a struct for this header only
#define class struct
#define private public
#define protected public
#include "gserver.hpp"
#undef class
#undef private
#undef protected

extern "C" const unsigned abuse_layout_game_server[] = {
  sizeof(game_server), offsetof(game_server,player_list), offsetof(game_server,waiting_server_input),
  offsetof(game_server,reload_state)};
extern "C" const unsigned abuse_layout_game_server_player_client[] = {
  sizeof(game_server::player_client), offsetof(game_server::player_client,flags), offsetof(game_server::player_client,comm),
  offsetof(game_server::player_client,client_id), offsetof(game_server::player_client,data_address),
  offsetof(game_server::player_client,next)};
