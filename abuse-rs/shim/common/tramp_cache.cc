// C++ side of the Rust boundary for cache.c (PLAN 4.5): only the two deletes whose C++ destructors inline the
// destructors of trans_image, point_list and boundary (figure, foretile). The other cache new/delete forwards moved
// to ports/cache.rs.
#include "cache.hpp"
#include "items.hpp"

extern "C" {
void abuse_cache_delete_figure(figure *f) { delete f; }
void abuse_cache_delete_foretile(foretile *f) { delete f; }
}
