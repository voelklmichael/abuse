//! The playable binary (PLAN.md step 4.3, 4.7). `#![no_main]`: the process entry point is `main` in the
//! library (src/ports/game.rs), the same one the C-linked headless build uses. The game is `abuse_game_main`
//! in the library. Command-line arguments are passed through unchanged by the C runtime.
//! The C/C++ objects that the game still links against are given by build.rs (ABUSE_LINK_OBJS).
#![no_main]

// Link the library so that its `main` (src/ports/game.rs) is on the link line.
extern crate abuse_rs;
