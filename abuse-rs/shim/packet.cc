// Forwarders for packet ctor/dtor (C1/C2, D1/D2 variants come from g++); no logic.
#include "packet.hpp"

extern "C" void abuse_packet_ctor(packet *p, int prefix_size);
extern "C" void abuse_packet_dtor(packet *p);

packet::packet(int prefix_size) { abuse_packet_ctor(this, prefix_size); }
packet::~packet() { abuse_packet_dtor(this); }
