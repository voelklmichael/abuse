// Layout tables for src/types/particle.rs (particle.hpp: part, part_frame, part_sequence, part_animation).
#include <stddef.h>
#include "macs.hpp"
#include "particle.hpp"

extern "C" const unsigned abuse_layout_part[] = {
  sizeof(part), offsetof(part,x), offsetof(part,y), offsetof(part,color)};
extern "C" const unsigned abuse_layout_part_frame[] = {
  sizeof(part_frame), offsetof(part_frame,t), offsetof(part_frame,x1), offsetof(part_frame,y1),
  offsetof(part_frame,x2), offsetof(part_frame,y2), offsetof(part_frame,data)};
extern "C" const unsigned abuse_layout_part_sequence[] = {
  sizeof(part_sequence), offsetof(part_sequence,tframes), offsetof(part_sequence,frames)};
extern "C" const unsigned abuse_layout_part_animation[] = {
  sizeof(part_animation), offsetof(part_animation,next), offsetof(part_animation,seq), offsetof(part_animation,frame),
  offsetof(part_animation,dir), offsetof(part_animation,x), offsetof(part_animation,y)};
