//! 4.8 oracle as a Rust test: runs the cargo-built binary (CARGO_BIN_EXE_abuse) on every oracle/cases/*.script and
//! compares the trace byte for byte with oracle/golden/<case>.trace.gz. The goldens come from the C++ baseline
//! (build/out.headless-O2) and are never regenerated here. The same checks as oracle/run.sh, without the diff tool:
//! on a mismatch the first differing line is reported.
//!
//! Run through the build (the bin needs the C objects and the Rust staticlib at link time, see build/Makefile
//! target `oracle-test`):
//!     ABUSE_PORTS=... ABUSE_LINK_OBJS=... ABUSE_LINK_LIBS=... \
//!       cargo test --release --target i686-unknown-linux-gnu --test oracle
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SKIP_FROM_DATA: &[&str] = &["fastload.dat", "out_of_mem", "sd_cache.tmp"];

fn header(script: &str, key: &str) -> Option<String> {
    let prefix = format!("# {key}:");
    script
        .lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .map(|v| v.trim().to_string())
}

/// Prepare a private working directory with symlinks to the data files, as run.sh does.
fn prepare_cwd(root: &Path, data: &str, dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for e in fs::read_dir(root.join("data").join(data))? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        if SKIP_FROM_DATA.contains(&name.as_str()) {
            continue;
        }
        let link = dir.join(&name);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(e.path(), &link)?;
    }
    let sd = root.join("data").join(data).join("sd_cache.tmp");
    if sd.exists() {
        fs::copy(&sd, dir.join("sd_cache.tmp"))?;
    }
    Ok(())
}

/// Run one case; Ok(()) when the trace matches the golden, Err(message) otherwise. Missing data is a skip (Ok).
fn run_case(root: &Path, tmp: &Path, case: &str) -> Result<(), String> {
    let script_path = root.join("oracle/cases").join(format!("{case}.script"));
    let script = fs::read_to_string(&script_path).map_err(|e| format!("{case}: {e}"))?;
    let args = header(&script, "args").unwrap_or_default();
    let units = header(&script, "units").unwrap_or_else(|| "800".to_string());
    let data = header(&script, "data").unwrap_or_else(|| "abuse".to_string());
    if !root.join("data").join(&data).is_dir() {
        eprintln!("SKIP  {case} (no data/{data})");
        return Ok(());
    }
    let case_dir = tmp.join(case);
    let (cwd, save, tmpd) = (case_dir.join("cwd"), case_dir.join("save"), case_dir.join("tmp"));
    for d in [&save, &tmpd] {
        fs::create_dir_all(d).map_err(|e| format!("{case}: {e}"))?;
    }
    prepare_cwd(root, &data, &cwd).map_err(|e| format!("{case}: {e}"))?;
    let trace = case_dir.join("trace");
    let _ = fs::remove_file(&trace);

    let out = Command::new(env!("CARGO_BIN_EXE_abuse"))
        .arg("-script")
        .arg(&script_path)
        .arg("-trace")
        .arg(&trace)
        .arg("-frames")
        .arg(&units)
        .args(args.split_whitespace())
        .current_dir(&cwd)
        .env("ABUSE_SAVE_PATH", format!("{}/", save.display()))
        .env("ABUSE_TMP_PATH", format!("{}/", tmpd.display()))
        .output()
        .map_err(|e| format!("{case}: cannot start the binary: {e}"))?;
    let got = fs::read(&trace).unwrap_or_default();
    if !out.status.success() || got.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = err.lines().rev().take(3).collect();
        return Err(format!(
            "{case}: exit {:?} (signal {:?}), no trace; stderr tail: {:?}",
            out.status.code(),
            std::os::unix::process::ExitStatusExt::signal(&out.status),
            tail
        ));
    }

    let golden_path = root.join("oracle/golden").join(format!("{case}.trace.gz"));
    if !golden_path.exists() {
        return Err(format!("{case}: no golden {}", golden_path.display()));
    }
    let golden = Command::new("gzip")
        .arg("-dc")
        .arg(&golden_path)
        .output()
        .map_err(|e| format!("{case}: gzip: {e}"))?;
    if !golden.status.success() {
        return Err(format!("{case}: gzip -dc failed"));
    }
    if golden.stdout == got {
        return Ok(());
    }
    let g = String::from_utf8_lossy(&golden.stdout);
    let r = String::from_utf8_lossy(&got);
    let first = g
        .lines()
        .zip(r.lines())
        .position(|(a, b)| a != b)
        .map(|i| i + 1)
        .unwrap_or_else(|| g.lines().count().min(r.lines().count()) + 1);
    Err(format!(
        "{case}: trace differs at line {first} (golden {} lines, got {} lines)",
        g.lines().count(),
        r.lines().count()
    ))
}

#[test]
fn oracle() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let root = root.canonicalize().expect("repository root");
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("oracle");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let mut cases: Vec<String> = fs::read_dir(root.join("oracle/cases"))
        .expect("oracle/cases")
        .filter_map(|e| {
            let n = e.ok()?.file_name().to_string_lossy().into_owned();
            n.strip_suffix(".script").map(str::to_string)
        })
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "no oracle cases found");

    let mut failures = Vec::new();
    let mut ok = 0;
    for c in &cases {
        match run_case(&root, &tmp, c) {
            Ok(()) => {
                ok += 1;
                eprintln!("ok    {c}");
            }
            Err(e) => {
                eprintln!("FAIL  {e}");
                failures.push(e);
            }
        }
    }
    eprintln!("oracle: {ok}/{} ok", cases.len());
    assert!(failures.is_empty(), "{} case(s) differ:\n{}", failures.len(), failures.join("\n"));
}
