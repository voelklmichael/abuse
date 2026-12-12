#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "image.hpp"
#include "palette.hpp"

extern "C" const unsigned abuse_layout_palette[] = {
  sizeof(palette), offsetof(palette,pal), offsetof(palette,usd), offsetof(palette,ncolors), offsetof(palette,bg)};
extern "C" const unsigned abuse_layout_dirty_rect[] = {
  sizeof(dirty_rect), offsetof(dirty_rect,dx1), offsetof(dirty_rect,dy1), offsetof(dirty_rect,dx2), offsetof(dirty_rect,dy2)};
extern "C" const unsigned abuse_layout_image_descriptor[] = {
  sizeof(image_descriptor), offsetof(image_descriptor,l), offsetof(image_descriptor,h), offsetof(image_descriptor,clipx1),
  offsetof(image_descriptor,clipy1), offsetof(image_descriptor,clipx2), offsetof(image_descriptor,clipy2),
  offsetof(image_descriptor,keep_dirt), offsetof(image_descriptor,static_mem), offsetof(image_descriptor,dirties),
  offsetof(image_descriptor,extended_descriptor)};
extern "C" const unsigned abuse_layout_image[] = {
  sizeof(image), offsetof(image,data), offsetof(image,w), offsetof(image,h), offsetof(image,special)};
