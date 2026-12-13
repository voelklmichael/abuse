//! imlib/include/packet.hpp: class packet (no virtuals; i386 layout).
#[repr(C)]
pub struct packet {
    pub buf: *mut u8,
    pub buf_size: i32,
    pub ro: i32,
    pub wo: i32,
    pub rend: i32,
    pub pre_size: i32,
}
layout_check!(abuse_layout_packet, packet, [buf, buf_size, ro, wo, rend, pre_size]);
