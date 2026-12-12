// seq.c: ctor/dtor stay in C++; logic is in ports/seq.rs.
#include "seq.hpp"

extern "C" void abuse_sequence_ctor(sequence *s, char *filename, void *pict_list, void *advance_list);
extern "C" void abuse_sequence_dtor(sequence *s);

sequence::sequence(char *filename, void *pict_list, void *advance_list)
{ abuse_sequence_ctor(this, filename, pict_list, advance_list); }
sequence::~sequence() { abuse_sequence_dtor(this); }
