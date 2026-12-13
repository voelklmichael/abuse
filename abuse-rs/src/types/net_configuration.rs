//! abuse/inc/netcfg.hpp: class net_configuration (no virtuals; i386 layout, size 212).
#[repr(C)]
pub struct net_configuration {
    pub state: i32,
    pub port: u16,
    pub server_port: u16,
    pub name: [i8; 100],
    pub server_name: [i8; 100],
    pub min_players: i8,
    pub max_players: i8,
    pub kills: i16,
}
layout_check!(abuse_layout_net_configuration, net_configuration,
    [state, port, server_port, name, server_name, min_players, max_players, kills]);
