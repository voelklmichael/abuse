// specs.c: ctors/dtors/virtuals (and thereby vtables) and the static objects stay in C++;
// the logic is in ports/specs.rs.
#include "specs.hpp"

extern "C" {
void abuse_bfile_ctor(bFILE *t);
void abuse_bfile_dtor(bFILE *t);
int abuse_bfile_allow_read_buffering_impl(bFILE *t);
int abuse_bfile_allow_write_buffering_impl(bFILE *t);
void abuse_jfile_ctor_file(jFILE *t, FILE *fp);
void abuse_jfile_ctor(jFILE *t, char *filename, char *access_string);
void abuse_jfile_dtor(jFILE *t);
int abuse_jfile_unbuffered_read(jFILE *t, void *buf, size_t count);
int abuse_jfile_unbuffered_write(jFILE *t, void *buf, size_t count);
int abuse_jfile_unbuffered_seek(jFILE *t, long offset, int whence);
int abuse_jfile_unbuffered_tell(jFILE *t);
void abuse_spec_directory_ctor_bfile(spec_directory *t, bFILE *fp);
void abuse_spec_directory_ctor_file(spec_directory *t, FILE *fp);
void abuse_spec_directory_ctor(spec_directory *t);
void abuse_spec_directory_dtor(spec_directory *t);
}

bFILE::bFILE() { abuse_bfile_ctor(this); }
bFILE::~bFILE() { abuse_bfile_dtor(this); }
int bFILE::allow_read_buffering() { return abuse_bfile_allow_read_buffering_impl(this); }
int bFILE::allow_write_buffering() { return abuse_bfile_allow_write_buffering_impl(this); }

jFILE::jFILE(FILE *file_pointer) { abuse_jfile_ctor_file(this, file_pointer); }
jFILE::jFILE(char *filename, char *access_string) { abuse_jfile_ctor(this, filename, access_string); }
jFILE::~jFILE() { abuse_jfile_dtor(this); }
int jFILE::unbuffered_read(void *buf, size_t count) { return abuse_jfile_unbuffered_read(this, buf, count); }
int jFILE::unbuffered_write(void *buf, size_t count) { return abuse_jfile_unbuffered_write(this, buf, count); }
int jFILE::unbuffered_seek(long offset, int whence) { return abuse_jfile_unbuffered_seek(this, offset, whence); }
int jFILE::unbuffered_tell() { return abuse_jfile_unbuffered_tell(this); }

spec_directory::spec_directory(bFILE *fp) { abuse_spec_directory_ctor_bfile(this, fp); }
spec_directory::spec_directory(FILE *fp) { abuse_spec_directory_ctor_file(this, fp); }
spec_directory::spec_directory() { abuse_spec_directory_ctor(this); }
spec_directory::~spec_directory() { abuse_spec_directory_dtor(this); }

class null_file : public bFILE     // this file type will use virtual opens inside of a spe
{
  public :
  virtual int open_failure() { return 1; }
  virtual int unbuffered_read(void *buf, size_t count)   { return 0; }
  virtual int unbuffered_write(void *buf, size_t count)  { return 0; }
  virtual int unbuffered_seek(long offset, int whence)   { return 0; }
  virtual int unbuffered_tell() { return 0; }
  virtual int file_size() { return 0; }
  virtual ~null_file() { ; }
};

extern "C" bFILE *abuse_null_file_new() { return new null_file; }

static jFILE spec_main_jfile((FILE*)0);
static spec_directory spec_main_sd;
extern "C" jFILE *abuse_spec_main_jfile() { return &spec_main_jfile; }
extern "C" spec_directory *abuse_spec_main_sd() { return &spec_main_sd; }
