//! abuse/src/intsect.c -- literal port.

/// `void pushback(long,long,long&,long&,long,long,long,long,int,int,int)` -- empty body in C++.
// intsect.c:4
#[export_name = "_Z8pushbackllRlS_lllliii"]
pub unsafe extern "C" fn pushback(
    _x1: i32, _y1: i32, _x2: *mut i32, _y2: *mut i32,
    _xp1: i32, _yp1: i32, _xp2: i32, _yp2: i32,
    _xdir: i32, _ydir: i32, _inside: i32,
) {
}

/// `int setback_intersect(long x1,long y1,long &x2,long &y2,long xp1,long yp1,long xp2,long yp2,long inside)`
// intsect.c:~133
#[export_name = "_Z17setback_intersectllRlS_lllll"]
pub unsafe extern "C" fn setback_intersect(
    x1: i32, y1: i32, x2p: *mut i32, y2p: *mut i32,
    mut xp1: i32, mut yp1: i32, mut xp2: i32, mut yp2: i32,
    inside: i32,
) -> i32 {
    let mut x2 = *x2p;
    let mut y2 = *y2p;

    let a1 = y2.wrapping_sub(y1);
    let b1 = x1.wrapping_sub(x2);
    let c1 = x1.wrapping_neg().wrapping_mul(y2).wrapping_add(x2.wrapping_mul(y1));

    if yp1 < yp2 || (yp1 == yp2 && xp1 > xp2) {
        let r1 = yp1; yp1 = yp2; yp2 = r1;
        let r1 = xp1; xp1 = xp2; xp2 = r1;
    }

    let mut r1 = xp1.wrapping_mul(a1).wrapping_add(yp1.wrapping_mul(b1)).wrapping_add(c1);
    let mut r2 = xp2.wrapping_mul(a1).wrapping_add(yp2.wrapping_mul(b1)).wrapping_add(c1);

    if (r1 ^ r2) <= 0 || r1 == 0 || r2 == 0 {
        let a2 = yp2.wrapping_sub(yp1);
        let b2 = xp1.wrapping_sub(xp2);
        let c2 = xp1.wrapping_neg().wrapping_mul(yp2).wrapping_add(xp2.wrapping_mul(yp1));
        r1 = x1.wrapping_mul(a2).wrapping_add(y1.wrapping_mul(b2)).wrapping_add(c2);
        r2 = x2.wrapping_mul(a2).wrapping_add(y2.wrapping_mul(b2)).wrapping_add(c2);

        if (r1 ^ r2) <= 0 || r1 == 0 || r2 == 0 {
            if (xp1 < xp2 && (r2 ^ inside) > 0)
                || (xp1 >= xp2 && (r2 ^ inside) < 0)
                || inside == 0
                || r2 == 0
            {
                let ae = a1.wrapping_mul(b2);
                let bd = b1.wrapping_mul(a2);
                if ae != bd {
                    x2 = (b1.wrapping_mul(c2).wrapping_sub(b2.wrapping_mul(c1)))
                        .wrapping_div(ae.wrapping_sub(bd));
                    *x2p = x2;
                    y2 = (a1.wrapping_mul(c2).wrapping_sub(a2.wrapping_mul(c1)))
                        .wrapping_div(bd.wrapping_sub(ae));
                    *y2p = y2;
                    // xdiff/ydiff are computed but unused (abs has no side effects)
                    if y2 != y1 {
                        if y2 > y1 { y2 = y2.wrapping_sub(1) } else { y2 = y2.wrapping_add(1) }
                    }
                    if x2 != x1 {
                        if x2 > x1 { x2 = x2.wrapping_sub(1) } else { x2 = x2.wrapping_add(1) }
                    }
                    *x2p = x2;
                    *y2p = y2;

                    if inside != 0 {
                        r1 = x1.wrapping_mul(a2).wrapping_add(y1.wrapping_mul(b2)).wrapping_add(c2);
                        r2 = x2.wrapping_mul(a2).wrapping_add(y2.wrapping_mul(b2)).wrapping_add(c2);
                        if r2 != 0 && (r1 ^ r2) < 0 {
                            x2 = x1;
                            y2 = y1;
                            *x2p = x2;
                            *y2p = y2;
                        }
                    }
                    return 1;
                }
            }
        }
    }
    0
}
