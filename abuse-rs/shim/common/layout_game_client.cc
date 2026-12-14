#include <stddef.h>
#include <stdio.h>
#define class struct
#define private public
#include "gclient.hpp"

extern "C" const unsigned abuse_layout_game_client[] = {
  sizeof(game_client), offsetof(game_client,client_sock), offsetof(game_client,wait_local_input),
  offsetof(game_client,server_data_port)};
