//! HammerClient: the game client of the Chaos Gate rebuild.
//!
//! The library holds everything that does not need a window (data
//! loading, rules), so it can be tested headless (CLIENT.md §3).
//! `main.rs` is the Bevy program on top of it.

pub mod anim;
pub mod atlas;
pub mod bank;
pub mod draw;
pub mod fingerprint;
pub mod map;
pub mod options;
pub mod state;
pub mod text;
pub mod tileset;
pub mod units;
pub mod view;
