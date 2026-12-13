// light.c: the light_source constructor stays in C++ (C1/C2 variants come for free); logic is in ports/light.rs.
#include "light.hpp"

extern "C" void abuse_light_source_init(light_source *s, int Type, long X, long Y, long Inner_radius,
                                        long Outer_radius, long Xshift, long Yshift, light_source *Next);

light_source::light_source(char Type, long X, long Y, long Inner_radius, long Outer_radius,
                           long Xshift, long Yshift, light_source *Next)
{ abuse_light_source_init(this, Type, X, Y, Inner_radius, Outer_radius, Xshift, Yshift, Next); }
