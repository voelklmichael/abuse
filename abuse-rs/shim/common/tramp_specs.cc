// Trampolines for virtual calls / object creation Rust needs to make for specs.c.
#define private public
#define protected public
#include <new>
#include "specs.hpp"

extern "C" int abuse_bfile_unbuffered_read(bFILE *f, void *buf, size_t count) { return f->unbuffered_read(buf,count); }
extern "C" int abuse_bfile_unbuffered_write(bFILE *f, void *buf, size_t count) { return f->unbuffered_write(buf,count); }
extern "C" int abuse_bfile_unbuffered_tell(bFILE *f) { return f->unbuffered_tell(); }
extern "C" int abuse_bfile_unbuffered_seek(bFILE *f, long offset, int whence) { return f->unbuffered_seek(offset,whence); }
extern "C" int abuse_bfile_allow_read_buffering(bFILE *f) { return f->allow_read_buffering(); }
extern "C" int abuse_bfile_allow_write_buffering(bFILE *f) { return f->allow_write_buffering(); }
extern "C" int abuse_bfile_open_failure(bFILE *f) { return f->open_failure(); }
extern "C" void abuse_bfile_delete(bFILE *f) { delete f; }
extern "C" jFILE *abuse_jfile_new(char *filename, char *mode) { return new jFILE(filename,mode); }
extern "C" void abuse_jfile_ctor_inplace(void *mem, FILE *fp) { new(mem) jFILE(fp); }
extern "C" void abuse_jfile_dtor_inplace(void *mem) { ((jFILE *)mem)->~jFILE(); }
