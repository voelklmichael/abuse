//! abuse/inc/netface.hpp: struct net_packet (no virtuals). Inline members are ported in ports/gclient.rs.
#[repr(C)]
pub struct net_packet {
    pub data: [u8; 1024],
}

layout_check!(abuse_layout_net_packet, net_packet, [data]);
