// filesel.c: layout of file_picker for ports/filesel.rs (the class is restated from filesel.c; keep it in sync).
// The class's methods are in ports/filesel.rs, so only the layout table is kept here.
#define private public
#define protected public
#include <stddef.h>
#include <stdio.h>
#define class struct
#include "scroller.hpp"
#include "input.hpp"
#include "jwindow.hpp"
#include "fonts.hpp"

class file_picker : public spicker
{
  public:
  char **f,**d;
  int tf,td,wid,sid;
  char cd[300];
  virtual int total() { return tf+td; }
  virtual int item_width(window_manager *wm) { return wm->font()->width()*wid; }
  virtual int item_height(window_manager *wm) { return wm->font()->height()+1; }
} ;

// layout of file_picker (checked by ports/filesel.rs); the vptr is not named
extern "C" const unsigned abuse_layout_file_picker[] = {
  sizeof(file_picker), offsetof(file_picker,x), offsetof(file_picker,y), offsetof(file_picker,id), offsetof(file_picker,next),
  offsetof(file_picker,l), offsetof(file_picker,h), offsetof(file_picker,drag), offsetof(file_picker,vert),
  offsetof(file_picker,last_click), offsetof(file_picker,t), offsetof(file_picker,sx),
  offsetof(file_picker,r), offsetof(file_picker,c), offsetof(file_picker,m), offsetof(file_picker,last_sel),
  offsetof(file_picker,cur_sel), offsetof(file_picker,select),
  offsetof(file_picker,f), offsetof(file_picker,d), offsetof(file_picker,tf), offsetof(file_picker,td),
  offsetof(file_picker,wid), offsetof(file_picker,sid), offsetof(file_picker,cd)};
