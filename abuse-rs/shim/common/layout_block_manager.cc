// Layout table for the Rust mirror src/types/block_manager.rs (checked at startup, see src/layout.rs).
// class block_manager is defined in imlib/jmalloc.c only (no header), so its fields are copied here.
#include <stddef.h>
struct memory_node;
struct small_block;
struct block_manager
{
  long block_size;
  small_block *sblocks[128];
  small_block *cblocks[128];
  void *addr;
  memory_node *sfirst,*slast,*cfirst;
  unsigned char block_type;
};

extern "C" const unsigned abuse_layout_block_manager[] = {
  sizeof(block_manager), offsetof(block_manager,block_size), offsetof(block_manager,sblocks), offsetof(block_manager,cblocks),
  offsetof(block_manager,addr), offsetof(block_manager,sfirst), offsetof(block_manager,slast), offsetof(block_manager,cfirst),
  offsetof(block_manager,block_type)};
