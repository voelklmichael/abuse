// palette.c: ctors/dtors (and thereby vtables) stay in C++; logic is in ports/palette.rs.
#include "palette.hpp"

extern "C" void abuse_palette_ctor_file(palette *p, bFILE *fp);
extern "C" void abuse_palette_ctor_spec(palette *p, spec_entry *e, bFILE *fp);
extern "C" void abuse_palette_ctor_int(palette *p, int n);
extern "C" void abuse_palette_dtor(palette *p);
extern "C" void abuse_quant_node_ctor(quant_node *q, int level, quant_node *dad, unsigned char r, unsigned char g, unsigned char b);
extern "C" void abuse_quant_palette_ctor(quant_palette *q, int max_colors);
extern "C" void abuse_quant_palette_dtor(quant_palette *q);

palette::palette(bFILE *fp) { abuse_palette_ctor_file(this, fp); }
palette::palette(spec_entry *e, bFILE *fp) { abuse_palette_ctor_spec(this, e, fp); }
palette::palette(int number_colors) { abuse_palette_ctor_int(this, number_colors); }
palette::~palette() { abuse_palette_dtor(this); }

quant_node::quant_node(int level, quant_node *dad, unsigned char r, unsigned char g, unsigned char b)
{ abuse_quant_node_ctor(this, level, dad, r, g, b); }
quant_node::~quant_node() { }

quant_palette::quant_palette(int max_colors) { abuse_quant_palette_ctor(this, max_colors); }
quant_palette::~quant_palette() { abuse_quant_palette_dtor(this); }
