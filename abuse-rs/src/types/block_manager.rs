//! imlib/jmalloc.c: class block_manager (defined only in jmalloc.c, so the layout table in
//! shim/common/layout_block_manager.cc copies the fields). Also the internal node structs.
use core::ffi::c_void;

pub const JM_SMALL_SIZE: usize = 128;

/// jmalloc.c struct memory_node (no MEM_CHECK): { long size; memory_node *next; }
#[repr(C)]
pub struct MemoryNode {
    pub size: i32,
    pub next: *mut MemoryNode,
}

/// jmalloc.c struct small_block: { unsigned long size; unsigned long alloc_list; small_block *next; }
#[repr(C)]
pub struct SmallBlock {
    pub size: u32,
    pub alloc_list: u32,
    pub next: *mut SmallBlock,
}

/// jmalloc.c class block_manager
#[repr(C)]
pub struct BlockManager {
    pub block_size: i32,
    pub sblocks: [*mut SmallBlock; JM_SMALL_SIZE],
    pub cblocks: [*mut SmallBlock; JM_SMALL_SIZE],
    pub addr: *mut c_void,
    pub sfirst: *mut MemoryNode,
    pub slast: *mut MemoryNode,
    pub cfirst: *mut MemoryNode,
    pub block_type: u8,
}

pub const BM_ZERO: BlockManager = BlockManager {
    block_size: 0,
    sblocks: [core::ptr::null_mut(); JM_SMALL_SIZE],
    cblocks: [core::ptr::null_mut(); JM_SMALL_SIZE],
    addr: core::ptr::null_mut(),
    sfirst: core::ptr::null_mut(),
    slast: core::ptr::null_mut(),
    cfirst: core::ptr::null_mut(),
    block_type: 0,
};

layout_check!(
    abuse_layout_block_manager,
    BlockManager,
    [block_size, sblocks, cblocks, addr, sfirst, slast, cfirst, block_type]
);
