#ifdef HEADLESS
// input (imlib/input.c): button, button_box, text_field and info_field through their public API. The virtual
// methods are also called through an ifield pointer, as the game does. Random and edge inputs: texts (with
// spaces, newlines and trailing blanks), key codes (cursor keys, backspace, printable, others), mouse events
// inside and outside the boxes, cursor positions, empty lists, maxdown 0..3, ctors with text, image and
// double values. Fixtures as in hl_selftest_scroller.c: a calloc'd window_manager with a JCFont built from a
// bitmap, a calloc'd event_handler (pushed events are counted, identified and emptied), real image screens and
// visuals, a real filter. Observed: returned values, the state fields, the strings, the pushed events (which
// object they carry), the visual pixels and an FNV hash of the screen after each drawing call.
// Not driven: text_field::change_data with new text longer than the format (C++ reallocs to strlen(new_data)
// without room for the NUL, so the strcpy writes one byte past the block). Every text stays within its format.
// Not driven: button::area with neither text nor visual (C++ dereferences NULL); button::draw_first of a
// text-less button without a visual (C++ dereferences NULL).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "hl_selftest.hpp"
#define class struct     // button, button_box, text_field, info_field: private members before `public:`
#define private public
#define protected public
#include "input.hpp"
#include "fonts.hpp"
#include "event.hpp"
#include "keys.hpp"
#include "filter.hpp"
#include "jwindow.hpp"

#define IN_SW 320
#define IN_SH 240

// the text of a random printable string of length 0..max-1, optionally with spaces at the end and newlines
static void in_text(char *buf, int max, int newlines)
{
  int n=st_range(max);
  for (int i=0;i<n;i++)
  {
    if (newlines && st_range(7)==0) buf[i]='\n';
    else buf[i]=(char)(32+st_range(95));
  }
  buf[n]=0;
}

static window_manager *in_wm(JCFont *f)
{
  window_manager *wm=(window_manager *)calloc(1,sizeof(window_manager));
  wm->fnt=f; wm->wframe_fnt=f;
  wm->hi=1+st_range(255); wm->med=1+st_range(255); wm->low=1+st_range(255); wm->bk=st_range(256);
  wm->eh=(event_handler *)calloc(1,sizeof(event_handler));
  return wm;
}

static void in_hash(const char *n, image *s)
{
  st_bytes(n,s->scan_line(0),IN_SW*IN_SH);
}

static void in_clear(image *s)
{
  s->set_clip(0,0,IN_SW-1,IN_SH-1);
  s->clear(st_range(256));
}

// index of p in the button list starting at first (-1 if absent, -2 for NULL)
static int in_index(button *first, void *p)
{
  if (!p) return -2;
  int k=0;
  for (button *b=first;b;b=(button *)b->next, k++)
    if ((void *)b==p) return k;
  return -1;
}

// pushed events: their number, then for each: the id and what the data pointer refers to
// (0 NULL, 1 the expected object, 2+k the k-th button of the list, -1 anything else)
static void in_pushes(const char *n, window_manager *wm, void *expect, button *list)
{
  int nn=wm->eh->events.nn;
  st_out(n,nn);
  linked_node *node=wm->eh->events.fn;   // the list is circular: walk exactly nn nodes
  for (int k=0;k<nn && node;k++)
  {
    event *e=(event *)node;
    st_out("in.push.id",(unsigned long)(unsigned)e->message.id);
    if (!e->message.data) st_out("in.push.data",0);
    else if ((void *)e->message.data==expect) st_out("in.push.data",1);
    else
    {
      int k=in_index(list,e->message.data);
      st_out("in.push.data",(unsigned long)(unsigned)(k==-1 ? -1 : 2+k));
    }
    node=node->next();
  }
  if (nn>0) memset(&wm->eh->events,0,sizeof(linked_list));
}

static void in_key(event &ev, int k)
{
  ev.type=EV_KEY; ev.key=k; ev.mouse_move.x=0; ev.mouse_move.y=0; ev.mouse_button=0;
}

static void in_mouse(event &ev, int x, int y, int b)
{
  ev.type=EV_MOUSE_BUTTON; ev.mouse_move.x=x; ev.mouse_move.y=y; ev.mouse_button=b; ev.key=0;
}

static void in_area(const char *n, ifield *f, window_manager *wm)
{
  int x1=-7,y1=-7,x2=-7,y2=-7;
  f->area(x1,y1,x2,y2,wm);
  st_out(n,(unsigned long)(unsigned)x1); st_out(n,(unsigned long)(unsigned)y1);
  st_out(n,(unsigned long)(unsigned)x2); st_out(n,(unsigned long)(unsigned)y2);
}

static void in_button_state(const char *n, button *b)
{
  st_out(n,(unsigned long)(unsigned)b->up);
  st_out(n,(unsigned long)(unsigned)b->act);
  st_out(n,(unsigned long)(unsigned)b->act_id);
  st_out(n,(unsigned long)(unsigned)b->x);
  st_out(n,(unsigned long)(unsigned)b->y);
}

static void in_visual(const char *n, image *v)
{
  if (!v) { st_out(n,0); return; }
  st_out(n,(unsigned long)(unsigned)v->width());
  st_out(n,(unsigned long)(unsigned)v->height());
  st_bytes(n,v->scan_line(0),v->width()*v->height());
}

static image *in_image(int maxw, int maxh)
{
  image *im=new image((short)(1+st_range(maxw)),(short)(1+st_range(maxh)));
  im->clear(st_range(256));
  return im;
}

// one random event for a button box: a key, a random point, or a point inside a random button of the list
static void in_box_event(event &ev, button_box *bx, window_manager *wm)
{
  int n=0;
  for (button *b=bx->buttons;b;b=(button *)b->next) n++;
  switch (st_range(8))
  {
    case 0: in_key(ev,13); break;
    case 1: in_key(ev,32+(int)st_range(95)); break;
    case 2: in_mouse(ev,(int)st_range(IN_SW),(int)st_range(IN_SH),(int)st_range(2)); break;
    default:
    {
      if (n==0) { in_mouse(ev,bx->x,bx->y,(int)st_range(2)); break; }
      int k=(int)st_range(n);
      button *b=bx->buttons;
      while (k-- > 0) b=(button *)b->next;
      int x1,y1,x2,y2;
      b->area(x1,y1,x2,y2,wm);
      int w=x2-x1+1, h=y2-y1+1;
      if (w<1) w=1;
      if (h<1) h=1;
      in_mouse(ev,x1+(int)st_range(w),y1+(int)st_range(h),(int)st_range(2));
      break;
    }
  }
}

// The data buffer is strlen(max(format,data))+1 bytes: zero the tail after the text so that the insert/shift
// paths (which copy bytes up to the format length) read defined bytes only.
static void in_zero_tail(text_field *tf, int fl)
{
  int n=(int)strlen(tf->data);
  for (int i=n+1;i<=fl;i++) tf->data[i]=0;
}

ST_TEST(input)
{
  image *screen=new image((short)IN_SW,(short)IN_SH);
  image *lt=new image(8*32-1,13*8-1);
  for (int y=0;y<lt->height();y++)
    for (int x=0;x<lt->width();x++)
      lt->putpixel(x,y,st_range(3)==0 ? 0 : 1+st_range(255));
  JCFont *font=new JCFont(lt);
  delete lt;

  for (int it=0; it<60; it++)
  {
    window_manager *wm=in_wm(font);
    char text[64], text2[64];
    image *pool[3];
    for (int i=0;i<3;i++) pool[i]=in_image(24,16);
    filter *flt=new filter(256);
    for (int i=0;i<40;i++) flt->set(st_range(256),(char)st_range(256));
    int x1,y1,x2,y2;

    // ---- button with text ----
    for (int k=0;k<3;k++)
    {
      in_text(text,14,0);
      int bx=st_range(IN_SW/2), by=st_range(IN_SH/2), bid=(int)st_range(20)-2;
      button *b=new button(bx,by,bid,text,NULL);
      b->set_act_id(st_range(3)==0 ? -1 : (int)st_range(10));
      in_button_state("btn.new",b);
      in_area("btn.area",b,wm);
      for (int op=0; op<10; op++)
      {
        switch (st_range(9))
        {
          case 0:
            in_area("btn.area",b,wm);
            break;
          case 1:
            in_clear(screen); b->draw_first(screen,wm); in_hash("btn.draw_first",screen);
            break;
          case 2:
          {
            int active=(int)st_range(3);
            in_clear(screen); b->draw(active,screen,wm); in_hash("btn.draw",screen);
            in_pushes("btn.draw.pushes",wm,b,NULL);
            in_button_state("btn.draw.state",b);
            break;
          }
          case 3:
          {
            event ev; ev.type=EV_SPURIOUS;
            if (st_range(2)) in_key(ev,st_range(2) ? 13 : (int)st_range(300));
            else in_mouse(ev,(int)st_range(IN_SW/2)+bx-8,(int)st_range(IN_SH/2)+by-8,(int)st_range(3));
            in_clear(screen);
            b->handle_event(ev,screen,wm,NULL);
            in_hash("btn.handle_event",screen);
            in_pushes("btn.handle_event.pushes",wm,b,NULL);
            in_button_state("btn.handle_event.state",b);
            break;
          }
          case 4:
            b->remap(flt);
            in_visual("btn.remap",b->visual);
            break;
          case 5:
            b->change_visual(pool[st_range(3)]);
            in_visual("btn.change_visual",b->visual);
            break;
          case 6:
            b->push();
            in_button_state("btn.push",b);
            break;
          case 7:
            st_out("btn.read",(unsigned long)(unsigned)*((int *)b->read()));
            break;
          default:
          {
            ifield *f=b;   // the same operations through the base pointer
            in_area("btn.area.v",f,wm);
            in_clear(screen); f->draw_first(screen,wm); in_hash("btn.draw_first.v",screen);
            break;
          }
        }
      }
      delete b;
    }

    // ---- button with an image, and a pressed/depressed pair ----
    for (int k=0;k<2;k++)
    {
      int bx=st_range(IN_SW/2), by=st_range(IN_SH/2);
      button *b;
      if (k==0) b=new button(bx,by,(int)st_range(9),pool[0],NULL);
      else b=new button(bx,by,(int)st_range(9),pool[1],pool[2],pool[0],NULL);
      b->set_act_id(st_range(2) ? (int)st_range(10) : -1);
      in_button_state("img.new",b);
      for (int op=0; op<8; op++)
      {
        switch (st_range(7))
        {
          case 0: in_area("img.area",b,wm); break;
          case 1: in_clear(screen); b->draw_first(screen,wm); in_hash("img.draw_first",screen); break;
          case 2:
            in_clear(screen); b->draw((int)st_range(3),screen,wm); in_hash("img.draw",screen);
            in_pushes("img.draw.pushes",wm,b,NULL);
            in_button_state("img.draw.state",b);
            break;
          case 3:
          {
            event ev; ev.type=EV_SPURIOUS;
            if (st_range(2)) in_key(ev,13); else in_mouse(ev,bx,by,(int)st_range(2));
            in_clear(screen);
            b->handle_event(ev,screen,wm,NULL);
            in_hash("img.handle_event",screen);
            in_pushes("img.handle_event.pushes",wm,b,NULL);
            in_button_state("img.handle_event.state",b);
            break;
          }
          case 4: b->remap(flt); in_visual("img.remap",b->visual); break;
          case 5: b->change_visual(pool[st_range(3)]); in_visual("img.change_visual",b->visual); break;
          default: b->push(); in_button_state("img.push",b); break;
        }
      }
      delete b;
    }

    // ---- button_box: a chain of text buttons ----
    for (int k=0;k<2;k++)
    {
      int nb=1+(int)st_range(4);
      button *head=NULL;
      for (int i=0;i<nb;i++)
      {
        in_text(text,12,0);
        head=new button((int)st_range(60),(int)st_range(60),(int)st_range(12),text,head);
        head->set_act_id(-1);
      }
      int maxdown=(int)st_range(4);
      button_box *box=new button_box(st_range(IN_SW/2),st_range(IN_SH/2),(int)st_range(30)-3,maxdown,head,NULL);
      in_area("box.area0",box,wm);
      for (int op=0; op<12; op++)
      {
        switch (st_range(12))
        {
          case 0:
            in_area("box.area",box,wm);
            break;
          case 1:
            in_clear(screen); box->draw_first(screen,wm); in_hash("box.draw_first",screen);
            break;
          case 2:
          {
            in_clear(screen); box->draw((int)st_range(2),screen,wm); in_hash("box.draw",screen);
            break;
          }
          case 3:
          {
            event ev; ev.type=EV_SPURIOUS;
            in_box_event(ev,box,wm);
            in_clear(screen);
            box->handle_event(ev,screen,wm,NULL);
            in_hash("box.handle_event",screen);
            in_pushes("box.handle_event.pushes",wm,NULL,box->buttons);
            for (button *b=box->buttons;b;b=(button *)b->next)
              st_out("box.up",(unsigned long)(unsigned)b->up);
            break;
          }
          case 4:
          {
            int h=box->read() ? in_index(box->buttons,box->read()) : -3;
            st_out("box.read",(unsigned long)(unsigned)h);
            break;
          }
          case 5:
          {
            int id=(int)st_range(14)-2;
            ifield *r=box->find(id);
            int code=!r ? -1 : (r==(ifield *)box ? -2 : in_index(box->buttons,r));
            st_out("box.find",(unsigned long)(unsigned)code);
            break;
          }
          case 6:
            box->remap(flt);
            break;
          case 7:
            box->arrange_left_right(wm);
            for (button *b=box->buttons;b;b=(button *)b->next)
            { st_out("box.arr.x",(unsigned long)(unsigned)b->x); st_out("box.arr.y",(unsigned long)(unsigned)b->y); }
            break;
          case 8:
            box->arrange_up_down(wm);
            for (button *b=box->buttons;b;b=(button *)b->next)
            { st_out("box.arr.x",(unsigned long)(unsigned)b->x); st_out("box.arr.y",(unsigned long)(unsigned)b->y); }
            break;
          case 9:
          {
            in_text(text,10,0);
            button *nb2=new button((int)st_range(60),(int)st_range(60),(int)st_range(12),text,NULL);
            box->add_button(nb2);
            st_out("box.add",(unsigned long)(unsigned)in_index(box->buttons,nb2));
            break;
          }
          case 10:
            box->press_button((int)st_range(12));
            break;
          default:
          {
            ifield *f=box;   // through the base pointer
            in_area("box.area.v",f,wm);
            in_clear(screen); f->draw_first(screen,wm); in_hash("box.draw_first.v",screen);
            break;
          }
        }
      }
      delete box;      // deletes every button of the list
    }

    // ---- text_field with a char* value ----
    for (int k=0;k<3;k++)
    {
      in_text(text,8,0);
      int fl=1+(int)st_range(24);
      char format[64], data[64];
      for (int i=0;i<fl;i++) format[i]=(char)(32+st_range(95));
      format[fl]=0;
      {  // half of the data fills the format but its last character (the JK_END cursor case)
        int dn=st_range(2) ? fl-1 : (int)st_range(fl+1);
        if (dn<0) dn=0;
        for (int i=0;i<dn;i++) data[i]=st_range(6)==0 ? ' ' : (char)(33+st_range(94));
        data[dn]=0;
      }
      if (st_range(4)==0)
      {  // trailing blanks, as the game stores them
        int dl=(int)strlen(data);
        for (int i=0;i<3 && dl+i<fl;i++) data[dl+i]=' ';
        data[dl+3<fl ? dl+3 : dl]=0;
      }
      text_field *tf=new text_field((int)st_range(60),(int)st_range(IN_SH-40),(int)st_range(20),text,format,data,NULL);
      in_zero_tail(tf,fl);
      st_out("tf.new.cur",(unsigned long)(unsigned)tf->cur);
      for (int op=0; op<14; op++)
      {
        switch (st_range(10))
        {
          case 0: in_area("tf.area",tf,wm); break;
          case 1: in_clear(screen); tf->draw_first(screen,wm); in_hash("tf.draw_first",screen); break;
          case 2: in_clear(screen); tf->draw((int)st_range(2),screen,wm); in_hash("tf.draw",screen); break;
          case 3:
            in_clear(screen);
            tf->draw_cur((int)st_range(256),screen,wm);
            in_hash("tf.draw_cur",screen);
            break;
          case 4:
          case 5:
          {
            event ev; ev.type=EV_KEY;
            switch (st_range(8))
            {
              case 0: in_key(ev,JK_LEFT); break;
              case 1: in_key(ev,JK_RIGHT); break;
              case 2: in_key(ev,JK_END); break;
              case 3: in_key(ev,JK_HOME); break;
              case 4: in_key(ev,JK_BACKSPACE); break;
              case 5: in_key(ev,(int)st_range(300)); break;
              default: in_key(ev,32+(int)st_range(95)); break;
            }
            if (st_range(10)==0) ev.type=EV_MOUSE_BUTTON;
            in_clear(screen);
            tf->handle_event(ev,screen,wm,NULL);
            in_hash("tf.handle_event",screen);
            in_pushes("tf.handle_event.pushes",wm,tf,NULL);
            st_out("tf.cur",(unsigned long)(unsigned)tf->cur);
            st_bytes("tf.data",tf->data,(unsigned)strlen(tf->data)+1);
            break;
          }
          case 6:
          {
            char *r=tf->read();
            st_out("tf.read.len",(unsigned long)strlen(r));
            st_bytes("tf.read",r,(unsigned)strlen(r)+1);
            break;
          }
          case 7:
          {
            in_text(text2,fl+1,0);
            int nl=(int)strlen(text2);
            if (nl>fl) text2[fl]=0;   // never longer than the format (see the header)
            int ncur=st_range(2) ? -1 : (int)st_range(fl+1);
            in_clear(screen);
            tf->change_data(text2,ncur,(int)st_range(2),screen,wm);
            in_hash("tf.change_data",screen);
            st_out("tf.change_data.cur",(unsigned long)(unsigned)tf->cur);
            st_bytes("tf.change_data.data",tf->data,(unsigned)strlen(tf->data)+1);
            break;
          }
          case 8:
          {
            ifield *f=tf;   // through the base pointer
            in_area("tf.area.v",f,wm);
            in_clear(screen); f->draw(1,screen,wm); in_hash("tf.draw.v",screen);
            break;
          }
          default:
            st_out("tf.cur",(unsigned long)(unsigned)tf->cur);
            break;
        }
      }
      delete tf;
    }

    // ---- text_field with a double value (sprintf %lg) ----
    for (int k=0;k<3;k++)
    {
      double v;
      switch (st_range(4))
      {
        case 0: v=(double)(int)st_rand(); break;
        case 1: v=(double)(int)st_rand()/(double)(1+st_range(100000)); break;
        case 2: v=(double)st_range(1000)/(double)(1+st_range(8)); break;
        default: v=(double)(int)st_range(2000)-1000.0; break;
      }
      int fl=1+(int)st_range(20);
      char format[64];
      for (int i=0;i<fl;i++) format[i]=(char)(32+st_range(95));
      format[fl]=0;
      text_field *tf=new text_field((int)st_range(60),(int)st_range(IN_SH-40),(int)st_range(20),text,format,v,NULL);
      in_zero_tail(tf,fl);
      st_out("tfd.new.cur",(unsigned long)(unsigned)tf->cur);
      st_bytes("tfd.new.data",tf->data,(unsigned)strlen(tf->data)+1);
      for (int op=0; op<6; op++)
      {
        switch (st_range(5))
        {
          case 0: in_area("tfd.area",tf,wm); break;
          case 1: in_clear(screen); tf->draw_first(screen,wm); in_hash("tfd.draw_first",screen); break;
          case 2:
          {
            event ev; ev.type=EV_KEY;
            if (st_range(2)) in_key(ev,(int)st_range(2) ? JK_BACKSPACE : JK_END);
            else in_key(ev,32+(int)st_range(95));
            in_clear(screen);
            tf->handle_event(ev,screen,wm,NULL);
            in_hash("tfd.handle_event",screen);
            in_pushes("tfd.handle_event.pushes",wm,tf,NULL);
            st_out("tfd.cur",(unsigned long)(unsigned)tf->cur);
            st_bytes("tfd.data",tf->data,(unsigned)strlen(tf->data)+1);
            break;
          }
          case 3:
          {
            char *r=tf->read();
            st_bytes("tfd.read",r,(unsigned)strlen(r)+1);
            break;
          }
          default:
            in_clear(screen); tf->draw(0,screen,wm); in_hash("tfd.draw",screen);
            break;
        }
      }
      delete tf;
    }

    // ---- info_field: the text with newlines, its area, its drawing and put_para ----
    for (int k=0;k<3;k++)
    {
      in_text(text,30,1);
      info_field *inf=new info_field((int)st_range(100),(int)st_range(100),(int)st_range(9),text,NULL);
      in_area("inf.area",inf,wm);
      in_area("inf.area.cached",inf,wm);
      in_clear(screen); inf->draw_first(screen,wm); in_hash("inf.draw_first",screen);
      ifield *f=inf;
      in_area("inf.area.v",f,wm);
      st_out("inf.selectable",(unsigned long)(unsigned)f->selectable());
      st_out("inf.read.len",(unsigned long)strlen((char *)f->read()));
      delete inf;
    }
    for (int k=0;k<2;k++)
    {
      in_text(text,20,1);
      info_field *inf=new info_field(0,0,0,text,NULL);
      in_clear(screen);
      inf->put_para(screen,text,(int)st_range(100),(int)st_range(60),(int)st_range(9),(int)st_range(7),font,(int)st_range(256));
      in_hash("inf.put_para",screen);
      delete inf;
    }

    for (int i=0;i<3;i++) delete pool[i];
    delete flt;
    free(wm->eh);
    free(wm);
  }
  delete font;
  delete screen;
}
#endif
