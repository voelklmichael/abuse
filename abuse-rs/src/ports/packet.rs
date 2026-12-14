//! imlib/packet.c -- literal port (ctor/dtor forwarders live in shim/packet.cc).
use crate::types::packet::packet;
use core::ffi::c_void;

extern "C" {
    #[link_name = "_Z7jmalloclPc"]
    fn jmalloc(size: i32, what_for: *const u8) -> *mut c_void;
    #[link_name = "_Z5jfreePv"]
    fn jfree(p: *mut c_void);
    #[link_name = "_Z8jreallocPvlPc"]
    fn jrealloc(p: *mut c_void, size: i32, what_for: *const u8) -> *mut c_void;
    fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void;
}

// packet.c:7
#[export_name = "_ZN6packet7advanceEl"]
pub unsafe extern "C" fn packet_advance(this: *mut packet, offset: i32) -> i32 {
    (*this).ro = (*this).ro.wrapping_add(offset);
    ((*this).ro <= (*this).rend) as i32
}

// packet.c:13  (lltl is identity on little endian)
#[export_name = "_ZN6packet10write_longEm"]
pub unsafe extern "C" fn packet_write_long(this: *mut packet, x: u32) {
    let mut x = x;
    packet_write(this, &mut x as *mut u32 as *mut u8, 4);
}

// packet.c:19
#[export_name = "_ZN6packet11write_shortEt"]
pub unsafe extern "C" fn packet_write_short(this: *mut packet, x: u16) {
    let mut x = x;
    packet_write(this, &mut x as *mut u16 as *mut u8, 2);
}

// packet.c:25
#[export_name = "_ZN6packet10write_byteEh"]
pub unsafe extern "C" fn packet_write_byte(this: *mut packet, x: u8) {
    let mut x = x;
    packet_write(this, &mut x as *mut u8, 1);
}

// packet.c:30 dtor
#[export_name = "_ZN6packetD2Ev"]
pub unsafe extern "C" fn abuse_packet_dtor(this: *mut packet) {
    jfree((*this).buf as *mut c_void);
}

// packet.c:33 ctor
#[export_name = "_ZN6packetC2Ei"]
pub unsafe extern "C" fn abuse_packet_ctor(this: *mut packet, prefix_size: i32) {
    (*this).pre_size = prefix_size;
    (*this).buf_size = 1000;
    (*this).buf = jmalloc((*this).buf_size, b"packet buffer\0".as_ptr()) as *mut u8;
    packet_reset(this);
}

// packet.c:49
#[export_name = "_ZN6packet10get_stringEPci"]
pub unsafe extern "C" fn packet_get_string(this: *mut packet, st: *mut i8, len: i32) {
    let mut st = st;
    let mut len = len;
    let mut b = ((*this).buf as *mut i8).offset((*this).ro as isize);
    while len > 1 && !((*this).ro >= (*this).rend) && *b != 0 {
        *st = *b;
        st = st.add(1);
        (*this).ro = (*this).ro.wrapping_add(1);
        b = b.add(1);
        len -= 1;
    }
    if *b == 0 {
        (*this).ro = (*this).ro.wrapping_add(1);
    }
    *st = 0;
}

// packet.c:64
#[export_name = "_ZN6packet5resetEv"]
pub unsafe extern "C" fn packet_reset(this: *mut packet) {
    let p = (*this).pre_size;
    (*this).wo = p;
    (*this).rend = p;
    (*this).ro = p;
}

// packet.c:67
#[export_name = "_ZN6packet11make_biggerEi"]
pub unsafe extern "C" fn packet_make_bigger(this: *mut packet, max: i32) {
    if (*this).buf_size < max {
        (*this).buf_size = max;
        (*this).buf = jrealloc((*this).buf as *mut c_void, max, b"packet buffer\0".as_ptr()) as *mut u8;
    }
}

// packet.c:76
#[export_name = "_ZN6packet4readEPhi"]
pub unsafe extern "C" fn packet_read(this: *mut packet, buffer: *mut u8, size: i32) -> i32 {
    let mut size = size;
    if size > (*this).rend.wrapping_sub((*this).ro) {
        size = (*this).rend.wrapping_sub((*this).ro);
    }
    if size > 0 {
        memcpy(buffer as *mut c_void, (*this).buf.offset((*this).ro as isize) as *const c_void, size as usize);
        (*this).ro = (*this).ro.wrapping_add(size);
        size
    } else {
        0
    }
}

// packet.c:90
#[export_name = "_ZN6packet5writeEPhi"]
pub unsafe extern "C" fn packet_write(this: *mut packet, buffer: *mut u8, size: i32) -> i32 {
    if size > (*this).buf_size.wrapping_sub((*this).wo) {
        packet_make_bigger(this, (*this).wo.wrapping_add(size));
    }
    if size > 0 {
        memcpy((*this).buf.offset((*this).wo as isize) as *mut c_void, buffer as *const c_void, size as usize);
        (*this).wo = (*this).wo.wrapping_add(size);
        (*this).rend = (*this).wo;
        return size;
    }
    0
}

// packet.c:105
#[export_name = "_ZN6packet11insert_intoERS_"]
pub unsafe extern "C" fn packet_insert_into(this: *mut packet, pk: *mut packet) {
    packet_write(
        pk,
        (*this).buf.offset((*this).pre_size as isize),
        (*this).rend.wrapping_sub((*this).pre_size),
    );
}

#[export_name = "_ZN6packetC1Ei"]
pub unsafe extern "C" fn packet_ctor_c1(this: *mut packet, prefix_size: i32) {
    abuse_packet_ctor(this, prefix_size)
}

#[export_name = "_ZN6packetD1Ev"]
pub unsafe extern "C" fn packet_dtor_d1(this: *mut packet) {
    abuse_packet_dtor(this)
}
