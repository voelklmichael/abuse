// C++ side of cache.c (PLAN 3.2). Constructors/destructors stay in C++ and forward to Rust; the two
// globals with static initialisation (crc_man, cash) are defined here so that their constructors still run
// at static-init time, as they did in cache.o. No logic.
#include "cache.hpp"

extern "C" {
void abuse_crc_manager_init(crc_manager *c);
void abuse_cache_list_init(cache_list *c);
void abuse_crced_file_init(crced_file *f, char *name);
void abuse_crced_file_fini(crced_file *f);
}

crc_manager crc_man;
cache_list cash;

crc_manager::crc_manager() { abuse_crc_manager_init(this); }
cache_list::cache_list() { abuse_cache_list_init(this); }
cache_list::~cache_list() { }
crced_file::crced_file(char *name) { abuse_crced_file_init(this, name); }
crced_file::~crced_file() { abuse_crced_file_fini(this); }
