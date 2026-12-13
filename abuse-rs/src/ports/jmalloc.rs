//! imlib/jmalloc.c -- literal port (MANAGE_MEM build, i686 headless; NO_CHECK, MEM_CHECK and MEM_CLEAR undefined).
//! `long` is i32, pointers are 32 bit. Unsigned comparisons where the C++ compares `unsigned long`
//! (small_block::size) or `size_t` (sizeof); wrapping arithmetic everywhere C++ could wrap.
//! C++ bugs preserved (see comments marked BUG): jrealloc leaves alloc_space set to CACHE after a cache
//! realloc; pointer_size/cache_free/static_free dereference the list `next` word; inspect() reads an uninitialised
//! `bit` in the first small block; jmalloc_init exits on too little memory.
use core::ffi::c_void;
use core::ptr::{addr_of_mut, null_mut};
use crate::types::block_manager::{BlockManager, MemoryNode, SmallBlock, BM_ZERO, JM_SMALL_SIZE};

extern "C" {
    fn malloc(n: usize) -> *mut c_void;
    fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn memset(p: *mut c_void, c: i32, n: usize) -> *mut c_void;
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
    fn exit(code: i32) -> !;
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(f: *mut c_void) -> i32;
    fn fprintf(f: *mut c_void, fmt: *const u8, ...) -> i32;
    static mut stderr: *mut c_void;
    #[link_name = "_Z14free_up_memoryv"]
    fn free_up_memory();
}

const JM_SMALL_SIZE_I: i32 = JM_SMALL_SIZE as i32;
const SIZEOF_MEMORY_NODE: u32 = 8; // long + pointer
const SIZEOF_SMALL_BLOCK: u32 = 12; // unsigned long + unsigned long + pointer
const ALLOC_SPACE_STATIC: i32 = 0;
const ALLOC_SPACE_CACHE: i32 = 1;
const HI_BLOCK: u8 = 0;

static NOT_ENOUGH_TOTAL: &[u8] = b"Memory manager : Sorry you do not have enough memory available to\n                 run this program.\n    DOS users  : Remove any TSR's and device drivers you can.\n    UNIX users : Do you have a swapfile/partition setup?\n\0";
static NOT_ENOUGH_LOW: &[u8] = b"Memory Manager : Not enough low memory available (%d : need %d)\n  Suggestions...\n    - make a boot disk\n    - remove TSR's  & drivers not needed by ABUSE\n    - add memory to your system\n\0";

#[no_mangle]
pub static mut alloc_space: i32 = ALLOC_SPACE_STATIC;
#[no_mangle]
pub static mut bmanage: [BlockManager; 5] = [BM_ZERO; 5];
#[no_mangle]
pub static mut bmanage_total: i32 = 0;
#[no_mangle]
pub static mut jmalloc_max_size: i32 = 16 * 1024 * 1024;
#[no_mangle]
pub static mut jmalloc_min_low_size: i32 = 0x1000;
#[no_mangle]
pub static mut not_enough_total_memory_message: *const u8 = NOT_ENOUGH_TOTAL.as_ptr();
#[no_mangle]
pub static mut not_enough_low_memory_message: *const u8 = NOT_ENOUGH_LOW.as_ptr();

#[inline(always)]
unsafe fn bm_at(i: i32) -> *mut BlockManager {
    (addr_of_mut!(bmanage) as *mut BlockManager).offset(i as isize)
}

/// `*(((long *)ptr)-1)`: the word just before ptr
#[inline(always)]
unsafe fn word_before(ptr: *mut c_void) -> usize {
    *((ptr as *mut usize).sub(1))
}

/// `((char *)ptr)-sizeof(memory_node)`
#[inline(always)]
unsafe fn node_of(ptr: *mut c_void) -> *mut MemoryNode {
    (ptr as *mut u8).wrapping_sub(8) as *mut MemoryNode
}

/// `((char *)ptr-(char *)s-sizeof(small_block))/(s->size+4)` with C++ unsigned arithmetic
#[inline(always)]
unsafe fn small_field(ptr: *mut c_void, s: *mut SmallBlock) -> i32 {
    let num = (ptr as usize as u32).wrapping_sub(s as usize as u32).wrapping_sub(SIZEOF_SMALL_BLOCK);
    (num / (*s).size.wrapping_add(4)) as i32
}

/// `mem_report`/`inspect` helper: `bit` is `1<<j` for the j-th element
#[inline(always)]
fn shl(v: u32, n: i32) -> u32 {
    v.wrapping_shl(n as u32)
}

// ---------------------------------------------------------------- block_manager

// jmalloc.c:89 valid_static_ptr
#[export_name = "_ZN13block_manager16valid_static_ptrEPv"]
pub unsafe extern "C" fn bm_valid_static_ptr(this: *mut BlockManager, ptr: *mut c_void) -> i32 {
    let next = word_before(ptr);
    if next != 0 && (*(next as *mut SmallBlock)).size < JM_SMALL_SIZE as u32 {
        let s = next as *mut SmallBlock;
        if (*s).size == 0 {
            return 0;
        }
        let mut c = (*this).sblocks[(*s).size as usize];
        while !c.is_null() && c != s {
            c = (*c).next;
        }
        if c.is_null() {
            return 0;
        }
    }
    let o = node_of(ptr);
    let mut f = (*this).sfirst;
    while !f.is_null() && f != o {
        f = (*f).next;
    }
    if !f.is_null() {
        1
    } else {
        0
    }
}

// jmalloc.c:110 valid_cache_ptr
#[export_name = "_ZN13block_manager15valid_cache_ptrEPv"]
pub unsafe extern "C" fn bm_valid_cache_ptr(this: *mut BlockManager, ptr: *mut c_void) -> i32 {
    let next = word_before(ptr);
    if next != 0 && (*(next as *mut SmallBlock)).size < JM_SMALL_SIZE as u32 {
        let s = next as *mut SmallBlock;
        if (*s).size == 0 {
            return 0;
        }
        let mut c = (*this).cblocks[(*s).size as usize];
        while !c.is_null() && c != s {
            c = (*c).next;
        }
        if c.is_null() {
            return 0;
        }
    }
    let o = node_of(ptr);
    let mut f = (*this).cfirst;
    while !f.is_null() && f != o {
        f = (*f).next;
    }
    if !f.is_null() {
        1
    } else {
        0
    }
}

// jmalloc.c:167 block_manager::inspect
/// BUG (preserved in shape): `bit` is never initialised in the C++ (`int i,bit;`); the first small block's
/// slots are tested against whatever the caller left in edx. Here it starts at 0 (no check on that block).
#[export_name = "_ZN13block_manager7inspectEv"]
pub unsafe extern "C" fn bm_inspect(this: *mut BlockManager) {
    let mut f = (*this).sfirst;
    while !f.is_null() {
        f = (*f).next;
    }
    let mut bit: u32 = 0;
    for i in 0..JM_SMALL_SIZE {
        let mut s = (*this).sblocks[i];
        while !s.is_null() {
            let mut addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize);
            for _j in 0..32 {
                if (*s).alloc_list & bit != 0 {
                    let next = *(addr as *mut usize);
                    if next != s as usize {
                        fprintf(stderr, b"inspect : bad pointer\n\0".as_ptr());
                        return;
                    }
                }
                bit = bit.wrapping_shl(1);
                addr = addr.wrapping_add(((*s).size.wrapping_add(4)) as usize);
            }
            s = (*s).next;
        }
    }
}

// jmalloc.c:197 block_manager::report
#[export_name = "_ZN13block_manager6reportEP8_IO_FILE"]
pub unsafe extern "C" fn bm_report(this: *mut BlockManager, fp: *mut c_void) {
    fprintf(fp, b"************** Block size = %d ***************\n\0".as_ptr(), (*this).block_size);
    fprintf(fp, b"************** STATIC SPACE ******************\n\0".as_ptr());
    let mut i: i32 = 0;
    let mut f = (*this).sfirst;
    while !f.is_null() {
        fprintf(
            fp,
            b"%4d   %p (%d) %4d      \0".as_ptr(),
            i,
            f as *mut c_void,
            (f as isize).wrapping_sub((*this).sfirst as isize) as i32,
            (*f).size,
        );
        fprintf(fp, b"\n\0".as_ptr());
        f = (*f).next;
        i += 1;
    }
    for i in 0..JM_SMALL_SIZE {
        let mut s = (*this).sblocks[i];
        while !s.is_null() {
            fprintf(fp, b"*** Small Block size = %d ***\n\0".as_ptr(), i as i32);
            let mut bit: u32 = 1;
            let mut addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize);
            for _j in 0..32 {
                fprintf(fp, b"%p   \0".as_ptr(), addr as *mut c_void);
                if (*s).alloc_list & bit != 0 {
                    fprintf(fp, b"allocated\n\0".as_ptr());
                } else {
                    fprintf(fp, b"FREE\n\0".as_ptr());
                }
                bit = bit.wrapping_shl(1);
                addr = addr.wrapping_add(((*s).size.wrapping_add(4)) as usize);
            }
            s = (*s).next;
        }
    }

    fprintf(fp, b"************** CACHE SPACE ******************\n\0".as_ptr());
    i = 0;
    f = (*this).cfirst;
    while !f.is_null() {
        fprintf(fp, b"%4d   %p %4d      \0".as_ptr(), i, f as *mut c_void, (*f).size);
        fprintf(fp, b"\n\0".as_ptr());
        f = (*f).next;
        i += 1;
    }
    for i in 0..JM_SMALL_SIZE {
        let mut s = (*this).cblocks[i];
        while !s.is_null() {
            fprintf(fp, b"*** Small Block size = %d ***\n\0".as_ptr(), i as i32);
            let mut bit: u32 = 1;
            let mut addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize);
            for _j in 0..32 {
                fprintf(fp, b"%p   \0".as_ptr(), addr as *mut c_void);
                if (*s).alloc_list & bit != 0 {
                    fprintf(fp, b"allocated\n\0".as_ptr());
                } else {
                    fprintf(fp, b"FREE\n\0".as_ptr());
                }
                bit = bit.wrapping_shl(1);
                addr = addr.wrapping_add(((*s).size.wrapping_add(4)) as usize);
            }
            s = (*s).next;
        }
    }
}

// jmalloc.c:275 block_manager::pointer_size
/// BUG (preserved): the word before a big block is its memory_node::next. If that is NULL (last node) the C++
/// dereferences NULL (`((small_block*)0)->size`) and crashes. If it is below the block (the cache list is not
/// address ordered, see cache_alloc) the size read is garbage, and jrealloc then copies that many bytes.
#[export_name = "_ZN13block_manager12pointer_sizeEPv"]
pub unsafe extern "C" fn bm_pointer_size(_this: *mut BlockManager, ptr: *mut c_void) -> i32 {
    let next = word_before(ptr);
    if next > ptr as usize {
        (*node_of(ptr)).size
    } else {
        (*(next as *mut SmallBlock)).size as i32
    }
}

// jmalloc.c:283 block_manager::available
#[export_name = "_ZN13block_manager9availableEv"]
pub unsafe extern "C" fn bm_available(this: *mut BlockManager) -> i32 {
    let mut size: i32 = 0;
    let mut f = (*this).sfirst;
    while !f.is_null() {
        if (*f).size < 0 {
            size = size.wrapping_sub((*f).size);
        }
        f = (*f).next;
    }
    f = (*this).cfirst;
    while !f.is_null() {
        if (*f).size < 0 {
            size = size.wrapping_sub((*f).size);
        }
        f = (*f).next;
    }
    size
}

// jmalloc.c:295 block_manager::allocated
#[export_name = "_ZN13block_manager9allocatedEv"]
pub unsafe extern "C" fn bm_allocated(this: *mut BlockManager) -> i32 {
    let mut size: i32 = 0;
    let mut f = (*this).sfirst;
    while !f.is_null() {
        if (*f).size > 0 {
            size = size.wrapping_add((*f).size);
        }
        f = (*f).next;
    }
    f = (*this).cfirst;
    while !f.is_null() {
        if (*f).size > 0 {
            size = size.wrapping_add((*f).size);
        }
        f = (*f).next;
    }
    size
}

// jmalloc.c:307 block_manager::init
#[export_name = "_ZN13block_manager4initEPvlh"]
pub unsafe extern "C" fn bm_init(this: *mut BlockManager, block: *mut c_void, block_size: i32, ty: u8) {
    (*this).block_size = block_size;
    (*this).addr = block;
    let first = (block as *mut u8).wrapping_add(JM_SMALL_SIZE) as *mut MemoryNode;
    (*this).slast = first;
    (*this).sfirst = first;
    (*first).size = block_size
        .wrapping_sub(SIZEOF_MEMORY_NODE as i32)
        .wrapping_sub(JM_SMALL_SIZE_I)
        .wrapping_neg();
    (*first).next = null_mut();
    (*this).cfirst = null_mut();
    memset(addr_of_mut!((*this).sblocks) as *mut c_void, 0, 4 * JM_SMALL_SIZE);
    memset(addr_of_mut!((*this).cblocks) as *mut c_void, 0, 4 * JM_SMALL_SIZE);
    (*this).block_type = ty;
}

// jmalloc.c:327 block_manager::static_alloc
#[export_name = "_ZN13block_manager12static_allocElPc"]
pub unsafe extern "C" fn bm_static_alloc(this: *mut BlockManager, size: i32, name: *const u8) -> *mut c_void {
    if size < JM_SMALL_SIZE_I {
        let slot = (*this).sblocks.as_mut_ptr().offset(size as isize);
        let mut s = *slot;
        while !s.is_null() && (*s).alloc_list == 0xffff_ffff {
            s = (*s).next;
        }
        if s.is_null() {
            let ns = bm_static_alloc(
                this,
                size.wrapping_add(4).wrapping_mul(32).wrapping_add(SIZEOF_SMALL_BLOCK as i32),
                b"small_block\0".as_ptr(),
            ) as *mut SmallBlock;
            if ns.is_null() {
                return null_mut(); // not enough room for another small block
            }
            s = ns;
            (*s).alloc_list = 1;
            (*s).next = *slot;
            *slot = s;
            (*s).size = size as u32;
            let addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize) as *mut usize;
            *addr = s as usize;
            return addr.add(1) as *mut c_void; // first block
        } else {
            let mut bit: u32 = 1;
            let mut addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize);
            loop {
                if (*s).alloc_list & bit == 0 {
                    (*s).alloc_list |= bit;
                    *(addr as *mut usize) = s as usize;
                    return addr.wrapping_add(4) as *mut c_void;
                }
                bit = bit.wrapping_shl(1);
                addr = addr.wrapping_add(size.wrapping_add(4) as usize);
            }
        }
    }

    let _ = name;
    let mut s = (*this).sfirst;
    while !s.is_null() && (*s).size.wrapping_neg() < size {
        s = (*s).next;
    }
    if s.is_null() {
        return null_mut();
    }
    (*s).size = (*s).size.wrapping_neg();

    if ((*s).size.wrapping_sub(size) as u32) > SIZEOF_MEMORY_NODE + 4 {
        let p = (s as *mut u8).wrapping_add(SIZEOF_MEMORY_NODE as usize).wrapping_add(size as usize) as *mut MemoryNode;
        if s == (*this).slast {
            (*this).slast = p;
        }
        (*p).size = (*s).size.wrapping_sub(size).wrapping_sub(SIZEOF_MEMORY_NODE as i32).wrapping_neg();
        (*p).next = (*s).next;
        (*s).next = p;
        (*s).size = size;
    }
    (s as *mut u8).wrapping_add(SIZEOF_MEMORY_NODE as usize) as *mut c_void
}

// jmalloc.c:407 block_manager::cache_alloc
#[export_name = "_ZN13block_manager11cache_allocElPc"]
pub unsafe extern "C" fn bm_cache_alloc(this: *mut BlockManager, size: i32, name: *const u8) -> *mut c_void {
    if size < JM_SMALL_SIZE_I {
        let slot = (*this).cblocks.as_mut_ptr().offset(size as isize);
        let mut s = *slot;
        while !s.is_null() && (*s).alloc_list == 0xffff_ffff {
            s = (*s).next;
        }
        if s.is_null() {
            let ns = bm_cache_alloc(
                this,
                size.wrapping_add(4).wrapping_mul(32).wrapping_add(SIZEOF_SMALL_BLOCK as i32),
                b"small_block\0".as_ptr(),
            ) as *mut SmallBlock;
            if ns.is_null() {
                return null_mut();
            }
            s = ns;
            (*s).alloc_list = 1;
            (*s).next = *slot;
            *slot = s;
            (*s).size = size as u32;
            let addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize) as *mut usize;
            *addr = s as usize;
            return addr.add(1) as *mut c_void;
        } else {
            let mut bit: u32 = 1;
            let mut addr = (s as *mut u8).wrapping_add(SIZEOF_SMALL_BLOCK as usize);
            loop {
                if (*s).alloc_list & bit == 0 {
                    (*s).alloc_list |= bit;
                    *(addr as *mut usize) = s as usize;
                    return addr.wrapping_add(4) as *mut c_void;
                }
                bit = bit.wrapping_shl(1);
                addr = addr.wrapping_add(size.wrapping_add(4) as usize);
            }
        }
    }

    let _ = name;
    let mut clast: *mut MemoryNode = null_mut();
    let mut s = (*this).cfirst;
    while !s.is_null() && (*s).size.wrapping_neg() < size {
        clast = s;
        s = (*s).next;
    }
    if s.is_null() {
        // no current cache space for object, see if we can enlarge the cache space
        let sl = (*this).slast;
        let size_avail = (*sl).size.wrapping_neg().wrapping_sub(SIZEOF_MEMORY_NODE as i32);
        if (*sl).size > 0 || size_avail < size {
            return null_mut(); // not enough space
        }
        (*sl).size = (*sl).size.wrapping_add(size).wrapping_add(SIZEOF_MEMORY_NODE as i32);
        let nc = (sl as *mut u8)
            .wrapping_add(((*sl).size.wrapping_neg().wrapping_add(SIZEOF_MEMORY_NODE as i32)) as usize)
            as *mut MemoryNode;
        (*nc).next = null_mut();
        (*nc).size = size;
        if clast.is_null() {
            (*this).cfirst = nc;
        } else {
            (*clast).next = nc;
        }
        return (nc as *mut u8).wrapping_add(SIZEOF_MEMORY_NODE as usize) as *mut c_void;
    }

    (*s).size = (*s).size.wrapping_neg();

    if ((*s).size.wrapping_sub(size) as u32) > SIZEOF_MEMORY_NODE + 4 {
        let p = s; // store this position
        let psize = (*s).size.wrapping_sub(size).wrapping_sub(SIZEOF_MEMORY_NODE as i32);
        s = (s as *mut u8).wrapping_add(psize.wrapping_add(SIZEOF_MEMORY_NODE as i32) as usize) as *mut MemoryNode;
        (*p).size = psize.wrapping_neg();
        (*s).next = p;
        (*s).size = size;
        if (*this).cfirst == p {
            (*this).cfirst = s;
        } else {
            (*clast).next = s;
        }
    }
    (s as *mut u8).wrapping_add(SIZEOF_MEMORY_NODE as usize) as *mut c_void
}

// jmalloc.c:513 block_manager::cache_free
#[export_name = "_ZN13block_manager10cache_freeEPv"]
pub unsafe extern "C" fn bm_cache_free(this: *mut BlockManager, ptr: *mut c_void) {
    // see if this was a small_block allocation
    let next = word_before(ptr);
    if next != 0 && (*(next as *mut SmallBlock)).size < JM_SMALL_SIZE as u32 {
        let s = next as *mut SmallBlock;
        if (*s).size == 0 {
            fprintf(stderr, b"jfree : bad pointer\n\0".as_ptr());
            return;
        }
        let field = small_field(ptr, s);
        (*s).alloc_list &= !shl(1, field);
        if (*s).alloc_list == 0 {
            let mut l: *mut SmallBlock = null_mut();
            let slot = (*this).cblocks.as_mut_ptr().offset((*s).size as isize);
            let mut n = *slot;
            while n != s {
                l = n;
                n = (*n).next;
            }
            if l.is_null() {
                *slot = (*s).next;
            } else {
                (*l).next = (*s).next;
            }
            bm_cache_free(this, s as *mut c_void);
        }
    } else {
        let o = node_of(ptr);
        let mut last: *mut MemoryNode = null_mut();
        let mut n = (*this).cfirst;
        while !n.is_null() && n != o {
            last = n;
            n = (*n).next;
        }

        if !last.is_null() && (*last).size < 0 {
            // can we add into last block
            let mut prev: *mut MemoryNode = null_mut();
            let mut n2 = (*this).cfirst;
            while !n2.is_null() && n2 != last {
                prev = n2;
                n2 = (*n2).next;
            }
            if !prev.is_null() {
                (*prev).next = o;
            } else {
                (*this).cfirst = o;
            }
            (*o).size = (*last).size.wrapping_sub((*o).size).wrapping_sub(SIZEOF_MEMORY_NODE as i32);
            last = prev;
        } else {
            (*o).size = (*o).size.wrapping_neg();
        }

        if (*o).next.is_null() {
            // if no next block, then we should add back into static memory
            if !last.is_null() {
                (*last).next = null_mut(); // unlink from cache chain
            } else {
                (*this).cfirst = null_mut();
            }
            let sl = (*this).slast;
            if (*sl).size > 0 {
                // if last static is allocated then create a new free static at end of list
                (*sl).next = o;
                (*this).slast = o;
            } else {
                // else just increase the size of last block
                (*sl).size = (*sl).size.wrapping_add((*o).size.wrapping_sub(SIZEOF_MEMORY_NODE as i32));
            }
        } else if (*(*o).next).size < 0 {
            // see if we can add into next block
            (*(*o).next).size = (*(*o).next).size.wrapping_add((*o).size.wrapping_sub(SIZEOF_MEMORY_NODE as i32));
            if !last.is_null() {
                (*last).next = (*o).next;
            } else {
                (*this).cfirst = (*o).next;
            }
        }
    }
}

// jmalloc.c:596 block_manager::static_free
#[export_name = "_ZN13block_manager11static_freeEPv"]
pub unsafe extern "C" fn bm_static_free(this: *mut BlockManager, ptr: *mut c_void) {
    // see if this was a small_block allocation
    let next = word_before(ptr);
    if next != 0 && next < ptr as usize {
        let s = next as *mut SmallBlock;
        if (*s).size == 0 {
            fprintf(stderr, b"jfree : bad pointer\n\0".as_ptr());
            return;
        }
        let field = small_field(ptr, s);
        (*s).alloc_list &= !shl(1, field);
        if (*s).alloc_list == 0 {
            let mut l: *mut SmallBlock = null_mut();
            let slot = (*this).sblocks.as_mut_ptr().offset((*s).size as isize);
            let mut n = *slot;
            while n != s {
                l = n;
                n = (*n).next;
            }
            if l.is_null() {
                *slot = (*s).next;
            } else {
                (*l).next = (*s).next;
            }
            bm_static_free(this, s as *mut c_void);
        }
    } else {
        let o = node_of(ptr);

        if !(*o).next.is_null() && (*(*o).next).size < 0 {
            // see if we can add into next block
            if (*o).next == (*this).slast {
                (*this).slast = o;
            }
            (*o).size = (*o).size.wrapping_add(
                (*(*o).next).size.wrapping_neg().wrapping_add(SIZEOF_MEMORY_NODE as i32),
            );
            (*o).next = (*(*o).next).next;
        }

        let mut last: *mut MemoryNode = null_mut();
        let mut n = (*this).sfirst;
        while !n.is_null() && n != o {
            last = n;
            n = (*n).next;
        }

        if !last.is_null() && (*last).size < 0 {
            if o == (*this).slast {
                (*this).slast = last;
            }
            (*last).next = (*o).next;
            (*last).size = (*last).size.wrapping_sub((*o).size.wrapping_add(SIZEOF_MEMORY_NODE as i32));
        } else {
            (*o).size = (*o).size.wrapping_neg();
        }
    }
}

// ---------------------------------------------------------------- module level

// jmalloc.c:664 jmalloc_uninit
#[export_name = "_Z14jmalloc_uninitv"]
pub unsafe extern "C" fn jmalloc_uninit() {
    for i in 0..bmanage_total {
        let bm = bm_at(i);
        match (*bm).block_type {
            HI_BLOCK => free((*bm).addr),
            _ => {} // LOW_BLOCK exists only in the Watcom build
        }
    }
    bmanage_total = 0;
}

// jmalloc.c:681 jmem_cleanup
#[export_name = "_Z12jmem_cleanupiPv"]
pub unsafe extern "C" fn jmem_cleanup(_ret: i32, _arg: *mut c_void) {
    jmalloc_uninit();
}

// jmalloc.c:697 jmalloc_init
#[export_name = "_Z12jmalloc_initl"]
pub unsafe extern "C" fn jmalloc_init(min_size: i32) {
    if bmanage_total != 0 {
        fprintf(stderr, b"warning : jmalloc_init called twice\n\0".as_ptr());
    } else {
        let mut size: i32 = jmalloc_max_size;
        let mut mem: *mut c_void = null_mut();
        while mem.is_null() && size > 0x4000 {
            mem = malloc(size as usize);
            if mem.is_null() {
                size = size.wrapping_sub(0x100);
            }
        }
        if !mem.is_null() {
            bm_init(bm_at(bmanage_total), mem, size, HI_BLOCK);
            bmanage_total += 1;
            fprintf(stderr, b"Added himem block (%d bytes)\n\0".as_ptr(), size);
        }

        fprintf(stderr, b"Memory available : %d\n\0".as_ptr(), j_available());
        if j_available() < min_size {
            fprintf(stderr, not_enough_total_memory_message);
            exit(0);
        }
    }
}

// jmalloc.c:770 j_available
#[export_name = "_Z11j_availablev"]
pub unsafe extern "C" fn j_available() -> i32 {
    let mut size: i32 = 0;
    for i in 0..bmanage_total {
        size = size.wrapping_add(bm_available(bm_at(i)));
    }
    size
}

// jmalloc.c:778 j_allocated
#[export_name = "_Z11j_allocatedv"]
pub unsafe extern "C" fn j_allocated() -> i32 {
    let mut size: i32 = 0;
    for i in 0..bmanage_total {
        size = size.wrapping_add(bm_allocated(bm_at(i)));
    }
    size
}

// jmalloc.c:787 jmalloc
#[export_name = "_Z7jmalloclPc"]
pub unsafe extern "C" fn jmalloc(size: i32, name: *const u8) -> *mut c_void {
    if bmanage_total == 0 {
        return malloc(size as usize);
    }
    let size = size.wrapping_add(3) & !3;
    loop {
        for i in 0..bmanage_total {
            let bm = bm_at(i);
            let a = if alloc_space == ALLOC_SPACE_STATIC {
                bm_static_alloc(bm, size, name)
            } else {
                bm_cache_alloc(bm, size, name)
            };
            if !a.is_null() {
                return a;
            }
        }
        free_up_memory();
    }
}

// jmalloc.c:808 jfree
#[export_name = "_Z5jfreePv"]
pub unsafe extern "C" fn jfree(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    if bmanage_total == 0 {
        free(ptr);
        return;
    }
    for i in 0..bmanage_total {
        let bm = bm_at(i);
        if ptr as usize >= (*bm).sfirst as usize {
            // is the pointer in this block?
            if ptr as usize <= (*bm).slast as usize {
                // is it in static space?
                bm_static_free(bm, ptr);
                return;
            } else if ptr as usize <= ((*bm).sfirst as usize).wrapping_add((*bm).block_size as usize) {
                // or cache space?
                bm_cache_free(bm, ptr);
                return;
            }
        }
    }
    free(ptr);
}

// jmalloc.c:836 jrealloc
#[export_name = "_Z8jreallocPvlPc"]
#[allow(unused_assignments)]
pub unsafe extern "C" fn jrealloc(ptr: *mut c_void, size: i32, name: *const u8) -> *mut c_void {
    if ptr.is_null() {
        return jmalloc(size, name);
    }
    if bmanage_total == 0 {
        return realloc(ptr, size as usize);
    }
    if size == 0 {
        jfree(ptr);
        return null_mut();
    }

    let mut old_size: i32 = 0;
    for i in 0..bmanage_total {
        let bm = bm_at(i);
        if ptr as usize >= (*bm).sfirst as usize
            && ptr as usize <= ((*bm).sfirst as usize).wrapping_add((*bm).block_size as usize)
        {
            old_size = bm_pointer_size(bm, ptr);
            if ptr as usize <= (*bm).slast as usize {
                let mut sp = alloc_space;
                sp = ALLOC_SPACE_STATIC;
                let nptr = jmalloc(size, name);
                if size > old_size {
                    memcpy(nptr, ptr, old_size as usize);
                } else {
                    memcpy(nptr, ptr, size as usize);
                }
                bm_static_free(bm, ptr);
                alloc_space = sp;
                return nptr;
            } else {
                // BUG (preserved): jmalloc() below still uses the current alloc_space; the
                // assignment at the end leaves alloc_space == CACHE for every later jmalloc.
                let mut sp = alloc_space;
                sp = ALLOC_SPACE_CACHE;
                let nptr = jmalloc(size, name);
                if size > old_size {
                    memcpy(nptr, ptr, old_size as usize);
                } else {
                    memcpy(nptr, ptr, size as usize);
                }
                bm_cache_free(bm, ptr);
                alloc_space = sp;
                return nptr;
            }
        }
    }
    fprintf(stderr, b"jrealloc : bad pointer\n\0".as_ptr());
    null_mut()
}

// jmalloc.c:875 dmem_report
#[export_name = "_Z11dmem_reportv"]
pub unsafe extern "C" fn dmem_report() {
    mem_report(b"debug.mem\0".as_ptr());
}

// jmalloc.c:881 mem_report
#[export_name = "_Z10mem_reportPc"]
pub unsafe extern "C" fn mem_report(filename: *const u8) {
    let fp = fopen(filename, b"wb\0".as_ptr());
    for i in 0..bmanage_total {
        bm_report(bm_at(i), fp);
    }
    fclose(fp);
}

// jmalloc.c:889 operator new
#[export_name = "_Znwj"]
pub unsafe extern "C" fn operator_new(size: u32) -> *mut c_void {
    jmalloc(size as i32, b"::new object\0".as_ptr())
}

// jmalloc.c:894 operator delete
#[export_name = "_ZdlPv"]
pub unsafe extern "C" fn operator_delete(ptr: *mut c_void) {
    jfree(ptr);
}

// jmalloc.c:900 small_ptr_size
#[export_name = "_Z14small_ptr_sizePv"]
pub unsafe extern "C" fn small_ptr_size(ptr: *mut c_void) -> i32 {
    (*(word_before(ptr) as *mut SmallBlock)).size as i32
}

// jmalloc.c:906 valid_ptr
#[export_name = "_Z9valid_ptrPv"]
pub unsafe extern "C" fn valid_ptr(ptr: *mut c_void) -> i32 {
    if bmanage_total == 0 {
        return 0;
    }
    for i in 0..bmanage_total {
        let bm = bm_at(i);
        if ptr as usize >= (*bm).sfirst as usize {
            // is the pointer in this block?
            if ptr as usize <= (*bm).slast as usize {
                // is it in static space?
                return bm_valid_static_ptr(bm, ptr);
            } else if ptr as usize <= ((*bm).sfirst as usize).wrapping_add((*bm).block_size as usize) {
                // or cache space?
                return bm_valid_cache_ptr(bm, ptr);
            }
        }
    }
    0
}

// jmalloc.c:130 small_static_allocation_summary
#[export_name = "_Z31small_static_allocation_summaryRiRPiS1_"]
pub unsafe extern "C" fn small_static_allocation_summary(
    total: *mut i32,
    static_list: *mut *mut i32,
    cache_list: *mut *mut i32,
) {
    let mut size: i32 = 1;
    *total = (JM_SMALL_SIZE / 4) as i32;
    *static_list = jmalloc(*total * 4, b"small static report\0".as_ptr()) as *mut i32;
    *cache_list = jmalloc(*total * 4, b"small cache report\0".as_ptr()) as *mut i32;

    while size < *total {
        let sl = *static_list;
        let cl = *cache_list;
        *sl.offset(size as isize) = 0;
        *cl.offset(size as isize) = 0;
        for i in 0..bmanage_total {
            let bm = bm_at(i);
            let mut s = (*bm).sblocks[size as usize];
            while !s.is_null() {
                for x in 0..32 {
                    if (*s).alloc_list & shl(1, x) != 0 {
                        *sl.offset(size as isize) += 1;
                    }
                }
                s = (*s).next;
            }

            s = (*bm).cblocks[size as usize];
            while !s.is_null() {
                for x in 0..32 {
                    if (*s).alloc_list & shl(1, x) != 0 {
                        *cl.offset(size as isize) += 1;
                    }
                }
                s = (*s).next;
            }
        }
        size += 1;
    }
}

// jmalloc.c:82 inspect_memory
#[export_name = "_Z14inspect_memoryv"]
pub unsafe extern "C" fn inspect_memory() {
    for i in 0..bmanage_total {
        bm_inspect(bm_at(i));
    }
}
