// Generates the module list so that porting a file never edits a shared Rust
// file: ABUSE_PORTS="jrand crc" (set by build/Makefile) selects src/ports/<p>.rs;
// every src/types/*.rs (shared #[repr(C)] mirrors of C++ classes) is always built.
use std::{env, fs, path::Path};

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rerun-if-env-changed=ABUSE_PORTS");
    println!("cargo:rerun-if-changed=src/types");
    println!("cargo:rerun-if-changed=src/ports");
    let mut out = String::new();
    let mut types: Vec<String> = fs::read_dir(Path::new(&root).join("src/types"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".rs").map(String::from)))
        .collect();
    types.sort();
    out += "pub mod types {\n";
    for t in types {
        out += &format!("#[path = \"{root}/src/types/{t}.rs\"] pub mod {t};\n");
    }
    out += "}\npub mod ports {\n";
    let ports = env::var("ABUSE_PORTS").unwrap_or_default();
    for p in ports.split_whitespace() {
        assert!(Path::new(&root).join(format!("src/ports/{p}.rs")).exists(), "no src/ports/{p}.rs");
        out += &format!("#[path = \"{root}/src/ports/{p}.rs\"] pub mod {p};\n");
    }
    out += "}\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("gen.rs"), out).unwrap();
}
