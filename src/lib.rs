//! HammerClient: the game client of the Chaos Gate rebuild.
//!
//! The library holds everything that does not need a window (data
//! loading, rules), so it can be tested headless (DESIGN.md §6.4).
//! `main.rs` is the Bevy program on top of it.

pub mod options;
