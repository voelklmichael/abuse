//! Compare two headless traces and report the first divergent record and field.
//!
//! usage: oracle-diff [-v] GOLDEN.trace ACTUAL.trace
//! exit status: 0 identical, 1 diverged, 2 usage/IO error.
//!
//! Trace lines (see original/imlib/port/headless/event.c, abuse/src/hl_trace.c):
//!   f=N t=US rand=R fb=H pal=H     one per drawn frame
//!   s tick=.. rand=.. sync=.. ..   one per game::step()
//!   snd KIND NAME a b c            sound call (indented)
//!   file NAME len=.. fnv=..        files written, at exit
use std::{env, fs, process};

fn fields(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

fn main() {
    let mut verbose = false;
    let mut paths = Vec::new();
    for a in env::args().skip(1) {
        if a == "-v" {
            verbose = true;
        } else {
            paths.push(a);
        }
    }
    if paths.len() != 2 {
        eprintln!("usage: oracle-diff [-v] GOLDEN.trace ACTUAL.trace");
        process::exit(2);
    }
    let read = |p: &str| {
        fs::read(p)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_else(|e| {
                eprintln!("oracle-diff: {p}: {e}");
                process::exit(2)
            })
    };
    let (ga, gb) = (read(&paths[0]), read(&paths[1]));
    let (la, lb): (Vec<&str>, Vec<&str>) = (ga.lines().collect(), gb.lines().collect());

    let n = la.len().max(lb.len());
    for i in 0..n {
        let (a, b) = (la.get(i), lb.get(i));
        if a == b {
            continue;
        }
        // Context: the last drawn-frame and game-step records before the divergence.
        let last = |kind: &dyn Fn(&str) -> bool| {
            la[..i.min(la.len())].iter().rev().find(|l| kind(l)).copied()
        };
        println!("DIVERGED at trace line {}", i + 1);
        if let Some(f) = last(&|l| l.starts_with("f=")) {
            println!("  last common frame record : {f}");
        }
        if let Some(s) = last(&|l| l.starts_with("s ")) {
            println!("  last common step record  : {s}");
        }
        match (a, b) {
            (Some(a), Some(b)) => {
                println!("  golden: {a}\n  actual: {b}");
                let (fa, fb) = (fields(a), fields(b));
                for k in 0..fa.len().max(fb.len()) {
                    let (x, y) = (fa.get(k), fb.get(k));
                    if x != y {
                        println!(
                            "  field {}: golden {} / actual {}",
                            k,
                            x.unwrap_or(&"<missing>"),
                            y.unwrap_or(&"<missing>")
                        );
                    }
                }
                if let Some(f) = last(&|l| l.starts_with("f=")) {
                    let frame = f.trim_start_matches("f=").split_whitespace().next().unwrap_or("?");
                    println!(
                        "  to look at it: ABUSE_DUMP_FRAMES={} ABUSE_DUMP_DIR=<dir> (frame numbers count drawn frames); ABUSE_HL_OBJDUMP=1 adds per-object lines",
                        frame.parse::<u64>().map(|v| v + 1).unwrap_or(0)
                    );
                }
            }
            (Some(a), None) => println!("  actual trace ended early; golden has: {a}"),
            (None, Some(b)) => println!("  golden trace ended; actual has extra: {b}"),
            (None, None) => unreachable!(),
        }
        if verbose {
            let lo = i.saturating_sub(3);
            println!("  --- context (golden) ---");
            for l in &la[lo..(i + 4).min(la.len())] {
                println!("  {l}");
            }
            println!("  --- context (actual) ---");
            for l in &lb[lo..(i + 4).min(lb.len())] {
                println!("  {l}");
            }
        }
        process::exit(1);
    }
    println!("identical ({} lines)", la.len());
}
