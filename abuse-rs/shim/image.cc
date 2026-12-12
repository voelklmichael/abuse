// image.c: ctors/dtors (and thereby vtables) and the global image_list stay in C++; logic is in ports/image.rs.
#include "image.hpp"

extern "C" void abuse_image_descriptor_ctor(image_descriptor *d, short length, short height, int keep_dirties, int static_memory);
extern "C" void abuse_image_ctor_wh(image *t, short width, short height, unsigned char *page_buffer, short create_descriptor);
extern "C" void abuse_image_ctor_spec(image *t, spec_entry *e, bFILE *fp);
extern "C" void abuse_image_ctor_fp(image *t, bFILE *fp);
extern "C" void abuse_image_dtor(image *t);

linked_list image_list;

image_descriptor::image_descriptor(short length, short height, int keep_dirties, int static_memory)
{ abuse_image_descriptor_ctor(this, length, height, keep_dirties, static_memory); }
image::image(short width, short height, unsigned char *page_buffer, short create_descriptor)
{ abuse_image_ctor_wh(this, width, height, page_buffer, create_descriptor); }
image::image(spec_entry *e, bFILE *fp) { abuse_image_ctor_spec(this, e, fp); }
image::image(bFILE *fp) { abuse_image_ctor_fp(this, fp); }
image::~image() { abuse_image_dtor(this); }
