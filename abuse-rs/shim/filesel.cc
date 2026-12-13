// filesel.c: the class file_picker stays in C++ (ctor, vtable, the virtuals note_selection and draw_item, and the
// inline members). The logic is in ports/filesel.rs: the ctor body, free_up, note_selection, draw_item and
// file_dialog. The class is restated from filesel.c (keep it in sync); `#define class struct` only makes the members
// public for the layout table at the end. The functions below are one-line forwards or helpers for `new` and for
// inline window_manager / JCFont accessors.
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
  file_picker(int X, int Y, int ID, int Rows, ifield *Next);
  virtual int total() { return tf+td; }
  virtual int item_width(window_manager *wm) { return wm->font()->width()*wid; }
  virtual int item_height(window_manager *wm) { return wm->font()->height()+1; }
  virtual void draw_item(window_manager *wm, image *screen, int x, int y, int num, int active);
  virtual void note_selection(window_manager *wm, image *screen, input_manager *inm, int x);
  void free_up();
  ~file_picker() { free_up(); }
} ;

extern "C" void abuse_filesel_ctor(file_picker *p, int id);
extern "C" void abuse_filesel_note_selection(file_picker *p, window_manager *wm, image *screen, input_manager *inm, int x);
extern "C" void abuse_filesel_draw_item(file_picker *p, window_manager *wm, image *screen, int x, int y, int num, int active);

file_picker::file_picker(int X, int Y, int ID, int Rows, ifield *Next)
  : spicker(X,Y,0,Rows,1,1,0,Next)
{ abuse_filesel_ctor(this, ID); }

void file_picker::draw_item(window_manager *wm, image *screen, int x, int y, int num, int active)
{ abuse_filesel_draw_item(this, wm, screen, x, y, num, active); }

void file_picker::note_selection(window_manager *wm, image *screen, input_manager *inm, int x)
{ abuse_filesel_note_selection(this, wm, screen, inm, x); }

// `new` expressions for file_dialog (the Rust side calls them in g++'s argument order)
extern "C" ifield *abuse_filesel_new_picker(int X, int Y, int ID, int Rows, ifield *Next) { return new file_picker(X,Y,ID,Rows,Next); }
extern "C" ifield *abuse_filesel_new_button(int X, int Y, int ID, char *Text, ifield *Next) { return new button(X,Y,ID,Text,Next); }
extern "C" ifield *abuse_filesel_new_text(int X, int Y, int ID, char *Prompt, char *Format, char *Data, ifield *Next)
{ return new text_field(X,Y,ID,Prompt,Format,Data,Next); }
extern "C" ifield *abuse_filesel_new_info(int X, int Y, int ID, char *Info, ifield *Next) { return new info_field(X,Y,ID,Info,Next); }

extern "C" JCFont *abuse_filesel_wm_font(window_manager *wm) { return wm->font(); }
extern "C" int abuse_filesel_wm_black(window_manager *wm) { return wm->black(); }
extern "C" int abuse_filesel_wm_bright(window_manager *wm) { return wm->bright_color(); }
extern "C" int abuse_filesel_wm_medium(window_manager *wm) { return wm->medium_color(); }
extern "C" int abuse_filesel_font_height(window_manager *wm) { return wm->font()->height(); }

// layout of file_picker (checked by ports/filesel.rs); the vptr is not named
extern "C" const unsigned abuse_layout_file_picker[] = {
  sizeof(file_picker), offsetof(file_picker,x), offsetof(file_picker,y), offsetof(file_picker,id), offsetof(file_picker,next),
  offsetof(file_picker,l), offsetof(file_picker,h), offsetof(file_picker,drag), offsetof(file_picker,vert),
  offsetof(file_picker,last_click), offsetof(file_picker,t), offsetof(file_picker,sx),
  offsetof(file_picker,r), offsetof(file_picker,c), offsetof(file_picker,m), offsetof(file_picker,last_sel),
  offsetof(file_picker,cur_sel), offsetof(file_picker,select),
  offsetof(file_picker,f), offsetof(file_picker,d), offsetof(file_picker,tf), offsetof(file_picker,td),
  offsetof(file_picker,wid), offsetof(file_picker,sid), offsetof(file_picker,cd)};
