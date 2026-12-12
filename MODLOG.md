# MODLOG.md — what changed, and how it was tested

Newest entry first. One entry per change: date, what changed, how it
was tested (or "not tested" and why).

---

## 2026-12-12 — Project documents merged into a smaller set

**What changed.** Following the approved proposal (`DOCS_PROPOSAL.md`,
commit on `claude/happy-clarke-hvzpr6`), the 9 project files (264 KB)
became 7 (about 155 KB). One fact now lives in one place.
- **New** `CLIENT.md`: decisions (old DESIGN §6.1–6.3 and the
  MAP_FORMAT/FEATURES decision notes), tools and versions (old
  RESEARCH), suggested architecture (old DESIGN §6.4), drawing the map
  (old EDITOR_SPEC §1.3c, §1.3d, §2.1, §2.2 and RESEARCH §3), next steps.
- **New** `DATA.md`: old MAP_FORMAT.md plus the meaning of every record
  field (old DESIGN §4.2–4.5) and one character-type table replacing
  five lists.
- **New** `ORIGINAL.md`: old FINDINGS §1–4, EDITOR_SPEC Part 1 and the
  byte layouts of DESIGN §2–4, §5.13; old-editor details in Appendix A.
- **New** `RULES.md`: old GAME_MECHANICS.txt, DESIGN §5 and FINDINGS §5
  merged per topic. The walkthrough's weapon table was cut to the
  numbers not in the data; manual-vs-data differences kept.
- `FEATURES.txt` → `FEATURES.md`: tick boxes; all open questions in one
  list (old DESIGN §5.11, §6.5, FEATURES X/Y, GAME_MECHANICS §22,
  EDITOR_SPEC §1.5, FINDINGS §6).
- `AGENTS.md`: new file table, read list, and rules for writing in the
  files. References in `src/` and `Cargo.toml` point to the new files.
- Deleted: DESIGN.md, RESEARCH.md, EDITOR_SPEC.md, MAP_FORMAT.md,
  FINDINGS.md, GAME_MECHANICS.txt, FEATURES.txt, DOCS_PROPOSAL.md (all
  in git history).
- The user did not answer the proposal's five questions; defaults used:
  new names, old-editor details kept as an appendix, weapon table cut
  down, `FEATURES.md` with tick boxes.

**Fixed while moving** (stale or conflicting text): hand-to-hand AP
(10, not "probably 15"); the bank-group order and marker bits are
confirmed, not unverified; stale "now decoded, see …" pointers removed;
a broken link to a SpellDef list in MODLOG removed; both editor window
titles recorded. **Not settled, put on the open list:** what
`occlusio.lis` is for; which byte is the crouch state (file 0x19F or
0x19B); the "9 squads" limit. The morale state is mem +0x148 = file
0x144 (ORIGINAL §4.4).

**Needs checking:** `DATA.md` §7.3–7.12 names some keys that were not
recorded before; `../data` was not available in this session to check
them (on the open list).

**How it was tested.** Not built or run (no code logic changed, only
comments). Checked by search: every old section has a place (mapping in
the proposal), all 171 features are in `FEATURES.md`, and no file
still names the deleted files except this log.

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
