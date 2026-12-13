// nfclient.c: class nfs_file stays in C++ (vtable, C1/C2 ctor, D0/D1/D2 dtors are emitted here); every method
// forwards to src/ports/nfclient.rs. The class declaration is copied from nfclient.c; no logic here.
#include "specs.hpp"

class nfs_file : public bFILE
{
  jFILE *local;
  int nfs_fd;
  int offset;
  public :
  nfs_file(char *filename, char *mode);
  virtual int open_failure();
  virtual int unbuffered_read(void *buf, size_t count);
  virtual int unbuffered_write(void *buf, size_t count);
  virtual int unbuffered_seek(long offset, int whence);
  virtual int unbuffered_tell();
  virtual int file_size();
  virtual ~nfs_file();
} ;

extern "C" {
void abuse_nfs_ctor(nfs_file *f, char *filename, char *mode);
void abuse_nfs_dtor(nfs_file *f);
int abuse_nfs_open_failure(nfs_file *f);
int abuse_nfs_unbuffered_read(nfs_file *f, void *buf, size_t count);
int abuse_nfs_unbuffered_write(nfs_file *f, void *buf, size_t count);
int abuse_nfs_unbuffered_seek(nfs_file *f, long off, int whence);
int abuse_nfs_unbuffered_tell(nfs_file *f);
int abuse_nfs_file_size(nfs_file *f);
bFILE *abuse_nfs_new(char *filename, char *mode) { return new nfs_file(filename, mode); }
}

nfs_file::nfs_file(char *filename, char *mode) { abuse_nfs_ctor(this, filename, mode); }
int nfs_file::open_failure() { return abuse_nfs_open_failure(this); }
int nfs_file::unbuffered_read(void *buf, size_t count) { return abuse_nfs_unbuffered_read(this, buf, count); }
int nfs_file::unbuffered_write(void *buf, size_t count) { return abuse_nfs_unbuffered_write(this, buf, count); }
int nfs_file::unbuffered_seek(long off, int whence) { return abuse_nfs_unbuffered_seek(this, off, whence); }
int nfs_file::unbuffered_tell() { return abuse_nfs_unbuffered_tell(this); }
int nfs_file::file_size() { return abuse_nfs_file_size(this); }
nfs_file::~nfs_file() { abuse_nfs_dtor(this); }
