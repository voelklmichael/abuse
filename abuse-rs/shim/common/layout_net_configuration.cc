// layout of netcfg.hpp's class net_configuration (mirror: src/types/net_configuration.rs)
#include <stddef.h>
#include "netcfg.hpp"

extern "C" const unsigned abuse_layout_net_configuration[] = {
  sizeof(net_configuration), offsetof(net_configuration, state), offsetof(net_configuration, port),
  offsetof(net_configuration, server_port), offsetof(net_configuration, name), offsetof(net_configuration, server_name),
  offsetof(net_configuration, min_players), offsetof(net_configuration, max_players), offsetof(net_configuration, kills)};
