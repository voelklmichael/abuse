// Forwarders for the constructors and figure::size() defined in items.c (no logic).
#include "items.hpp"

extern "C" void abuse_boundary_ctor_file(boundary *, char *);
extern "C" void abuse_boundary_ctor_flip(boundary *);
extern "C" void abuse_backtile_ctor_file(backtile *, bFILE *);
extern "C" void abuse_backtile_ctor_spec(backtile *, spec_entry *, bFILE *);
extern "C" void abuse_foretile_ctor_file(foretile *, bFILE *);
extern "C" int abuse_figure_size(figure *);
extern "C" void abuse_figure_ctor(figure *, bFILE *, int);
extern "C" void abuse_char_tint_ctor(char_tint *, bFILE *);

boundary::boundary(bFILE *fp, char *er_name) : point_list(fp) { abuse_boundary_ctor_file(this, er_name); }
boundary::boundary(boundary *p) : point_list(p->tot, p->data) { abuse_boundary_ctor_flip(this); }
backtile::backtile(bFILE *fp) { abuse_backtile_ctor_file(this, fp); }
backtile::backtile(spec_entry *e, bFILE *fp) { abuse_backtile_ctor_spec(this, e, fp); }
foretile::foretile(bFILE *fp) { abuse_foretile_ctor_file(this, fp); }
int figure::size() { return abuse_figure_size(this); }
figure::figure(bFILE *fp, int type) { abuse_figure_ctor(this, fp, type); }
char_tint::char_tint(bFILE *fp) { abuse_char_tint_ctor(this, fp); }
