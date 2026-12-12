#include "palette.hpp"

extern "C" palette *abuse_palette_new(int n) { return new palette(n); }
extern "C" quant_node *abuse_quant_node_new(int level, quant_node *dad) { return new quant_node(level, dad); }
