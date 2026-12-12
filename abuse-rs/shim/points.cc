// Forwarders for point_list constructors defined in points.c (no logic).
#include "points.hpp"

extern "C" void abuse_point_list_ctor_data(point_list *, unsigned char, unsigned char *);
extern "C" void abuse_point_list_ctor_file(point_list *, bFILE *);

point_list::point_list(unsigned char how_many, unsigned char *Data) { abuse_point_list_ctor_data(this, how_many, Data); }
point_list::point_list(bFILE *fp) { abuse_point_list_ctor_file(this, fp); }
