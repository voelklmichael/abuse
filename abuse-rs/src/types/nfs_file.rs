//! abuse/src/nfclient.c: class nfs_file : public bFILE (i386 layout: bFILE is 32 bytes, so the
//! subclass fields start at 32). Only the shim (shim/nfclient.cc) instantiates it.
use crate::types::bfile::bFILE;

#[repr(C)]
pub struct nfs_file {
    pub base: bFILE,
    pub local: *mut bFILE,
    pub nfs_fd: i32,
    pub offset: i32,
}
layout_check!(abuse_layout_nfs_file, nfs_file, [base, local, nfs_fd, offset]);
