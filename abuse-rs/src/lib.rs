//! Abuse, ported file by file (PLAN.md step 3).  Each module mirrors one C++
//! source file and exports exactly the symbols that file's object defined.
#![allow(non_upper_case_globals, non_snake_case, clippy::missing_safety_doc)]

#[cfg(feature = "port_jrand")]
mod jrand;

#[cfg(feature = "port_crc")]
mod crc;
