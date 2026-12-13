#ifdef HEADLESS
// joystick (headless backend): no device, every status is zero
#include <stdio.h>
#include "hl_selftest.hpp"
#include "joy.hpp"

ST_TEST(joystick)
{
  for (int round=0;round<2000;round++)
  {
    int argc=st_range(5);
    char *argv[4]={(char *)"abuse",(char *)"-joy",(char *)"x",NULL};
    st_out("init",joy_init(argc,argv));
    int b1=st_rand(),b2=st_rand(),b3=st_rand(),xv=st_rand(),yv=st_rand();
    if (round%3==0) joy_calibrate();
    joy_status(b1,b2,b3,xv,yv);
    st_out("b1",b1); st_out("b2",b2); st_out("b3",b3); st_out("xv",xv); st_out("yv",yv);
  }
  // fixed inputs, including NULL argv
  st_out("init_null",joy_init(0,NULL));
  joy_calibrate();
  int a=-1,b=-1,c=-1,d=-1,e=-1;
  joy_status(a,b,c,d,e);
  st_out("fixed",(unsigned long)a+b+c+d+e);
}
#endif
