# MODLOG.md — what changed, and how it was tested

Newest entry first. One entry per change: date, what changed, how it
was tested (or "not tested" and why).

---

## 2026-12-12 — New Bevy project: an empty client window

**What changed.** Started the client as a Rust program (RESEARCH.md §6,
step 1), set up like the map editor in `refcode/main.rs`:
- `Cargo.toml`: package `hammer_client`, edition 2024, `bevy = "0.20.1"`
  (same as the editor), dependencies fully optimised and our own code at
  `opt-level = 1`. `.gitignore`: `/target`.
- `src/lib.rs` + `src/options.rs`: the part that needs no window. Reads
  the options `--data <dir>` (default `../data`) and `--frames <n>`
  (quit after n frames, for automatic tests), and checks that the data
  folder exists and holds `maps`, `rules` and `tilesets`.
- `src/main.rs`: a 1280 × 800 window titled "HammerClient", black
  background, pixel-art (nearest) image sampling, a 2D camera and a line
  of text showing the data folder, or the problem in red if it is
  missing (our own screen, no message box: DESIGN §6.3).
- No `bevy_egui` yet; it is added when the first menu needs it.
- `refcode/` (the editor's code, reference only) is left as it was.

**How it was tested.**
- `cargo build`: builds (first build ~5 min).
- `cargo test`: 5 tests pass, including one that checks the real
  `../data` folder (skips when it is missing).
- `cargo run -- --frames 120`: window opens on the RX 6900 XT (Vulkan),
  logs `data folder: ..\data`, quits by itself, exit code 0.
- `--data nowhere`: logs "data folder not found: nowhere" and shows it
  on screen. `--bogus`: prints usage, exit code 1.
- Harmless: Vulkan logs an error about `ReShade64.dll` failing to load;
  it comes from ReShade installed on this PC, not from the client.
- Not checked by eye: the screen text was not screenshotted.
