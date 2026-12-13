// layout of file_manager and its nested nfs_client and remote_file (fileman.hpp) for ports/fileman.rs.
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include "sock.hpp"
#include "netface.hpp"
// class members default to private: make the class keyword a struct for this header only
#define class struct
#define private public
#define protected public
#include "fileman.hpp"
#undef class
#undef private
#undef protected

extern "C" const unsigned abuse_layout_file_manager[] = {
  sizeof(file_manager), offsetof(file_manager,default_fs), offsetof(file_manager,no_security),
  offsetof(file_manager,nfs_list), offsetof(file_manager,remote_list), offsetof(file_manager,proto)};
extern "C" const unsigned abuse_layout_file_manager_nfs_client[] = {
  sizeof(file_manager::nfs_client), offsetof(file_manager::nfs_client,sock), offsetof(file_manager::nfs_client,file_fd),
  offsetof(file_manager::nfs_client,size_to_read), offsetof(file_manager::nfs_client,size), offsetof(file_manager::nfs_client,next)};
extern "C" const unsigned abuse_layout_file_manager_remote_file[] = {
  sizeof(file_manager::remote_file), offsetof(file_manager::remote_file,sock), offsetof(file_manager::remote_file,size),
  offsetof(file_manager::remote_file,open_local), offsetof(file_manager::remote_file,next)};
