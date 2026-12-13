//! abuse/src/hl_trace.c -- literal port (headless oracle trace: one record per game::step(), see PLAN.md 2.1).
//! Only reached from the headless build. `h32` is the FNV-1a style hash of the C code; `long` is 32 bit.
//! `ABUSE_HL_OBJDUMP` (read once, on the first call, as the C function-local static does) adds the
//! per-object dump lines. The live status line goes to hl_live_sync when -live is active.
#![allow(non_snake_case, non_upper_case_globals, dead_code, unused_unsafe, static_mut_refs)]
#![allow(clippy::all)]
use crate::ports::event::{hl_live_active, hl_live_sync, hl_trace_line};
use crate::ports::objects::hurtable;
use crate::ports::view::{make_sync, view_xoff, view_yoff};
use crate::types::character_type::character_type;
use crate::types::game::game;
use crate::types::level::level;
use crate::types::simple_object::game_object;
use crate::types::view::view;
use core::ffi::{c_char, c_int};

extern "C" {
    static mut current_level: *mut level;
    static mut the_game: *mut game;
    static mut player_list: *mut view;
    static mut figures: *mut *mut character_type;
    static mut object_names: *mut *mut c_char;
    static mut rand_on: u16;
    fn getenv(name: *const c_char) -> *mut c_char;
    fn sprintf(buf: *mut c_char, fmt: *const c_char, ...) -> c_int;
    fn snprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
}

/// hl_trace.c:9 static unsigned h32(unsigned h, unsigned long v)
unsafe fn h32(mut h: u32, v: u32) -> u32 {
    for i in 0..4 {
        h ^= (v >> (i * 8)) & 0xff;
        h = h.wrapping_mul(16777619u32);
    }
    h
}

/// hl_trace.c:15-19: the first call reads the environment (function-local static, initialised once).
static mut DUMP_INIT: bool = false;
static mut DUMP: bool = false;
static mut ST: [u8; 16384] = [0; 16384];

/// `void hl_trace_step()` (hl_trace.c:21)
#[export_name = "_Z13hl_trace_stepv"]
pub unsafe extern "C" fn hl_trace_step() {
    if !DUMP_INIT {
        DUMP_INIT = true;
        DUMP = !getenv(b"ABUSE_HL_OBJDUMP\0".as_ptr() as *const c_char).is_null();
    }
    let dump = DUMP;
    let mut buf = [0u8; 600];
    let bp = buf.as_mut_ptr() as *mut c_char;
    let mut oh: u32 = 2166136261u32;
    let mut n: i32 = 0;
    let mut tick: i32 = -1;
    let mut lname: *const c_char = b"-\0".as_ptr() as *const c_char;
    let cl = current_level;
    if !cl.is_null() {
        tick = (*cl).ctick as i32;
        lname = (*cl).Name as *const c_char;
        let mut o: *mut game_object = (*cl).first as *mut game_object;
        while !o.is_null() {
            n += 1;
            let ob = &(*o).base;
            let tv = (**figures.add(ob.otype as usize)).tv as i32;
            if dump {
                snprintf(bp, buf.len(), b"  o%d type=%d x=%ld y=%ld st=%d fr=%d dir=%d act=%d hp=%u mp=%u fmp=%u v=%ld,%ld a=%ld,%ld f=%u,%u fv=%u,%u fa=%u,%u ai=%u,%u,%u fl=%u g=%u t=%u fd=%d,%u,%u frd=%d tv=%d\0".as_ptr() as *const c_char,
                    n, ob.otype as i32, ob.x, ob.y, ob.state, ob.current_frame as i32, ob.direction as i32, ob.active as i32,
                    ob.Hp as u32, ob.Mp as u32, ob.Fmp as u32, ob.Xvel, ob.Yvel, ob.Xacel, ob.Yacel,
                    ob.Fx as u32, ob.Fy as u32, ob.Fxvel as u32, ob.Fyvel as u32, ob.Fxacel as u32, ob.Fyacel as u32,
                    ob.Aitype as u32, ob.Aistate as u32, ob.Aistate_time as u32,
                    ob.Flags as u32, ob.grav_on as u32, ob.targetable_on as u32,
                    ob.Fade_dir as i32, ob.Fade_count as u32, ob.Fade_max as u32, ob.Frame_dir as i32, tv);
                hl_trace_line(bp);
                for i in 0..tv {
                    snprintf(bp, buf.len(), b"    lv%d=%ld\0".as_ptr() as *const c_char, i, *(*o).lvars.add(i as usize));
                    hl_trace_line(bp);
                }
            }
            oh = h32(oh, ob.otype as u32);   oh = h32(oh, ob.x as u32);        oh = h32(oh, ob.y as u32);
            oh = h32(oh, ob.state as u32);   oh = h32(oh, ob.current_frame as u32);
            oh = h32(oh, ob.direction as u32); oh = h32(oh, ob.active as u32);
            oh = h32(oh, ob.Hp as u32);      oh = h32(oh, ob.Mp as u32);       oh = h32(oh, ob.Fmp as u32);
            oh = h32(oh, ob.Xvel as u32);    oh = h32(oh, ob.Yvel as u32);
            oh = h32(oh, ob.Xacel as u32);   oh = h32(oh, ob.Yacel as u32);
            oh = h32(oh, ob.Fx as u32);      oh = h32(oh, ob.Fy as u32);
            oh = h32(oh, ob.Fxvel as u32);   oh = h32(oh, ob.Fyvel as u32);
            oh = h32(oh, ob.Fxacel as u32);  oh = h32(oh, ob.Fyacel as u32);
            oh = h32(oh, ob.Aitype as u32);  oh = h32(oh, ob.Aistate as u32);  oh = h32(oh, ob.Aistate_time as u32);
            oh = h32(oh, ob.Flags as u32);   oh = h32(oh, ob.grav_on as u32);  oh = h32(oh, ob.targetable_on as u32);
            oh = h32(oh, ob.Fade_dir as u32); oh = h32(oh, ob.Fade_count as u32); oh = h32(oh, ob.Fade_max as u32);
            oh = h32(oh, ob.Frame_dir as u32);
            for i in 0..tv {
                oh = h32(oh, *(*o).lvars.add(i as usize) as u32);
            }
            o = (*o).next;
        }
    }
    sprintf(bp, b"s tick=%ld rand=%u sync=%u state=%d lvl=%s objs=%d oh=%08x\0".as_ptr() as *const c_char,
        tick, rand_on as u32, make_sync() as u32, (*the_game).state, lname, n, oh);
    hl_trace_line(bp);

    if hl_live_active() != 0 {
        // status for a closed-loop driver: player, view offset, nearby objects
        let st = core::ptr::addr_of_mut!(ST) as *mut c_char;
        let mut len = sprintf(st, b"S tick=%ld state=%d lvl=%s\0".as_ptr() as *const c_char,
            tick, (*the_game).state, lname);
        let pl = player_list;
        if !cl.is_null() && !pl.is_null() && !(*pl).focus.is_null() {
            let p: *mut game_object = (*pl).focus as *mut game_object;
            let vx = view_xoff(pl);
            let vy = view_yoff(pl);
            len += sprintf(st.add(len as usize), b" px=%ld py=%ld hp=%d dir=%d vx=%ld vy=%ld\0".as_ptr() as *const c_char,
                (*p).base.x, (*p).base.y, (*p).base.Hp as i32, (*p).base.direction as i32, vx, vy);
            // level exits, wherever they are: the driver's goal
            let mut o: *mut game_object = (*cl).first as *mut game_object;
            while !o.is_null() && len < 15000 {
                if strncmp(*object_names.add((*o).base.otype as usize), b"NEXT_LEVEL\0".as_ptr() as *const c_char, 10) == 0 {
                    len += sprintf(st.add(len as usize), b" !%s,%ld,%ld\0".as_ptr() as *const c_char,
                        *object_names.add((*o).base.otype as usize), (*o).base.x, (*o).base.y);
                }
                o = (*o).next;
            }
            let mut shown = 0;
            o = (*cl).first as *mut game_object;
            while !o.is_null() && shown < 60 && len < 15000 {
                if o == p {
                    o = (*o).next;
                    continue;
                }
                let ob = &(*o).base;
                if ob.x < (*p).base.x - 260 || ob.x > (*p).base.x + 260 || ob.y < (*p).base.y - 160 || ob.y > (*p).base.y + 160 {
                    o = (*o).next;
                    continue;
                }
                len += sprintf(st.add(len as usize), b" |%s,%ld,%ld,%d,%d\0".as_ptr() as *const c_char,
                    *object_names.add(ob.otype as usize), ob.x, ob.y, hp_of(o) as i32, hurtable(o));
                shown += 1;
                o = (*o).next;
            }
        }
        hl_live_sync(st);
    }
}

/// game_object::hp() (extend.hpp:85): Hp
unsafe fn hp_of(o: *mut game_object) -> u16 {
    (*o).base.Hp
}
