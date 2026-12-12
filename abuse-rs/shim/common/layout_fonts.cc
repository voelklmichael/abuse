#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "fonts.hpp"

extern "C" const unsigned abuse_layout_texture_font[] = {
  sizeof(texture_font), offsetof(texture_font,tl), offsetof(texture_font,th), offsetof(texture_font,let), offsetof(texture_font,fntpat)};
extern "C" const unsigned abuse_layout_JCFont[] = {
  sizeof(JCFont), offsetof(JCFont,tl), offsetof(JCFont,th), offsetof(JCFont,let)};
