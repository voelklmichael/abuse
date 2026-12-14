// Layout tables for src/types/lisp_objects.rs and src/types/grow_stack.rs (lisp.hpp, stack.hpp).
#include <stddef.h>
#include "macs.hpp"
#include "lisp.hpp"
#include "stack.hpp"

extern "C" const unsigned abuse_layout_lisp_object_var[] = {
  sizeof(lisp_object_var), offsetof(lisp_object_var,type), offsetof(lisp_object_var,number)};
extern "C" const unsigned abuse_layout_lisp_number[] = {
  sizeof(lisp_number), offsetof(lisp_number,type), offsetof(lisp_number,num)};
extern "C" const unsigned abuse_layout_lisp_collected_object[] = {
  sizeof(lisp_collected_object), offsetof(lisp_collected_object,type), offsetof(lisp_collected_object,new_reference)};
extern "C" const unsigned abuse_layout_lisp_sys_function[] = {
  sizeof(lisp_sys_function), offsetof(lisp_sys_function,type), offsetof(lisp_sys_function,min_args),
  offsetof(lisp_sys_function,max_args), offsetof(lisp_sys_function,fun_number)};
extern "C" const unsigned abuse_layout_lisp_user_function[] = {
  sizeof(lisp_user_function), offsetof(lisp_user_function,type), offsetof(lisp_user_function,alist),
  offsetof(lisp_user_function,blist)};
extern "C" const unsigned abuse_layout_lisp_1d_array[] = {
  sizeof(lisp_1d_array), offsetof(lisp_1d_array,type), offsetof(lisp_1d_array,size)};
extern "C" const unsigned abuse_layout_lisp_string[] = {
  sizeof(lisp_string), offsetof(lisp_string,type)};
extern "C" const unsigned abuse_layout_lisp_character[] = {
  sizeof(lisp_character), offsetof(lisp_character,type), offsetof(lisp_character,pad), offsetof(lisp_character,ch)};
extern "C" const unsigned abuse_layout_lisp_pointer[] = {
  sizeof(lisp_pointer), offsetof(lisp_pointer,type), offsetof(lisp_pointer,addr)};
extern "C" const unsigned abuse_layout_lisp_fixed_point[] = {
  sizeof(lisp_fixed_point), offsetof(lisp_fixed_point,type), offsetof(lisp_fixed_point,x)};
extern "C" const unsigned abuse_layout_grow_stack[] = {
  sizeof(grow_stack<void>), offsetof(grow_stack<void>,sdata), offsetof(grow_stack<void>,son)};
