// layout of nfclient.c's class nfs_file (mirror: src/types/nfs_file.rs). bFILE is abstract, so the layout
// struct derives from it (same offsets: the base is at 0 and the subclass fields follow its 32 bytes).
#include <stddef.h>
#include "specs.hpp"

struct nfs_file_layout : public bFILE { jFILE *local; int nfs_fd; int offset; };

extern "C" const unsigned abuse_layout_nfs_file[] = {
  sizeof(nfs_file_layout), 0 /* base */, offsetof(nfs_file_layout, local),
  offsetof(nfs_file_layout, nfs_fd), offsetof(nfs_file_layout, offset)};
