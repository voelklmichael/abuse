// fonts.c: ctors/dtor stay in C++ (C1/C2, D1/D2 variants); logic is in ports/fonts.rs.
#include "fonts.hpp"

extern "C" void abuse_texture_font_ctor(texture_font *t, image *letters, image *font_pattern);
extern "C" void abuse_JCFont_ctor(JCFont *t, image *letters);
extern "C" void abuse_JCFont_dtor(JCFont *t);

texture_font::texture_font(image *letters, image *font_pattern) { abuse_texture_font_ctor(this, letters, font_pattern); }
JCFont::JCFont(image *letters) { abuse_JCFont_ctor(this, letters); }
JCFont::~JCFont() { abuse_JCFont_dtor(this); }
