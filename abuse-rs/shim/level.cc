// Forwarders: the constructors/destructor of level and area_controller stay in C++ (they produce the
// C1/C2/D1/D2 symbols); the logic is in ports/level.rs. level has no vtable.
#include "level.hpp"

extern "C" {
void abuse_level_ctor_file(level *l, spec_directory *sd, bFILE *fp, char *lev_name);
void abuse_level_ctor_size(level *l, int width, int height, char *name);
void abuse_level_dtor(level *l);
void abuse_level_area_ctor(area_controller *a, long X, long Y, long W, long H, area_controller *Next);
}

level::level(spec_directory *sd, bFILE *fp, char *lev_name) { abuse_level_ctor_file(this, sd, fp, lev_name); }
level::level(int width, int height, char *name) { abuse_level_ctor_size(this, width, height, name); }
level::~level() { abuse_level_dtor(this); }
area_controller::area_controller(long X, long Y, long W, long H, area_controller *Next)
{ abuse_level_area_ctor(this, X, Y, W, H, Next); }
