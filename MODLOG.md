# MODLOG.md — what changed, and how it was tested

Newest entry first. One entry per change: date, what changed, how it
was tested (or "not tested" and why).

---

## 2026-12-12 — Game state loaded

**What changed.** First part of FEATURES A4. The user chose: game state
first, walking later.
- `src/state.rs` (new): `GameState` with the action point costs
  (`rules/game.txt`), units, squads, items, vehicles, canisters, turn
  number and whose turn it is. No Bevy types.
- `src/units.rs`: units now also carry fighting values, health, action
  points, experience, rank, armour rating and their items; items are
  read by `state.rs`.
- A unit's side is its squad's (squad types 1–9 player, 10 up enemy).
- Every unit and vehicle starts with full action points (the map files
  hold 0). The player going first is **unverified** (D1).
- `src/main.rs`: draws from the game state; the debug panel also shows
  the turn and the unit on the square under the mouse.
- **Not loaded yet:** triggers, reactors, objectives, mission text,
  vehicle weapons and armour, lasting effects. Map cells stay in `Map`.
  All units are present at once: reinforcements and per-difficulty
  chance to appear are not applied.

**How it was tested.**
- `cargo test`: 32 pass, 1 ignored. New: all 15 campaign maps load,
  each unit is in exactly one squad with health and full action points;
  map 1's costs and first unit.
- Screenshot with `--level 1 --cursor 37 56 1`: the panel shows turn 1
  and unit `u0` with its side, AP 33/33 and health 26/26 (looked at by
  eye).
- **Not tested:** hovering units by hand (no mouse driving).

## 2026-12-12 — Characters drawn standing

**What changed.** CLIENT §5 step 4 (standing pictures; animation
playback comes with movement).
- `src/anim.rs` (new): reads an animation group (`[sequence A W D M]`
  with `frames`, `[frame N]` with `rect`/`offset`, `transparent_index`).
- `src/units.rs` (new): reads `units.txt` (deleted units left out) and
  the `weapon_def` of each unit's ranged and melee items; the W and M
  keys and the standing sequence: `stand`, or `walk` for groups without
  it, first frame (DATA §6).
- `src/atlas.rs` (new): copies the frames needed out of a sheet into a
  small RGBA picture. Needed because the character sheets are up to
  1,024 × 79,851 pixels; the first try loaded them whole and the GPU
  refused them ("Dimension Y value 67490 exceeds the limit of 16384").
- `src/fingerprint.rs`: the PNG reader also returns the palette.
- `src/draw.rs`: `order_key`: a character comes right after its
  square's object on its level (CLIENT §4.3 step 2.4).
- `src/main.rs`: map pictures and characters sorted into one drawing
  order; characters above the viewed level are hidden.
- DATA.md: §7.2 type names as the data writes them (`tactical_marine`,
  `chaos_space_marine`, `chaos_sorcerer`, `flamer_of_tzeentch`, …);
  §7.3 `squad_place` (not `squad_position`), `facing` is 0–7.

**How it was tested.**
- `cargo test`: 29 pass. New: W/M keys for one-weapon types, lightning
  claws, master-crafted weapons, the Flamer; all 873 characters of the
  15 campaign maps (895 − 22 deleted) find their stand or walk
  sequence; map 1 has 58 units; the cultist group has no `stand`;
  characters sort after their square's object and before the next
  square; atlas colours, transparency and row wrapping.
- Screenshots: at level 1 cultists and a Chaos Marine stand in the
  underground rooms; at level 4 with `--cursor 63 50 4` the cultist
  `u57` stands inside the cursor box, others in the rooms around it;
  at level 7 they are under roofs (looked at by eye).
- **Not done / not tested:** step 2.2 (redraw over nearer floors);
  frames chosen for `walk` groups are **unverified** against the game.

The user confirmed the standing characters. B2 stays open (redraw
step, vehicles, items, effects).

## 2026-12-12 — Level keys instead of buttons; rule: no UI of our own

**What changed.** The user doesn't want UI added on our own: game logic
first, reached through keys; a discreet text panel for debugging is
fine. New AGENTS rule 11.
- `src/main.rs`: the Level down / up buttons and their colours, the
  `Activate` observer and the "mouse over panel" check are removed.
  The panel is now text only: "Level n / 7, square x y, level l".
- New keys (user's list): Page Up = level up, Page Down = level down,
  0–6 = level 1–7 (`level_keys`; `view::level_step` keeps it in 0–6).
- AGENTS rule 11; CLIENT §3 (keys given so far) and §4.4; FEATURES A9
  (level keys given), B5.

**How it was tested.**
- `cargo test`: 22 pass (new: `level_step` stays within 0–6).
- Screenshot with `--level 2 --cursor 66 50 2`: no buttons, the text
  panel reads "Level 2 / 7, square 66 50, level 2", cursor on its
  square (looked at by eye).
- **Not tested:** pressing the keys by hand (no keyboard driving).

The user confirmed the viewed level, level keys, cut-away and 3D
cursor. B5 stays open until auto-cut to the selected unit (needs units).

## 2026-12-12 — 3D cursor from `shared/specials`

**What changed.** The user asked for the cursor to use the sprites of
`specials.png` (they named the copy on G:; it is byte-identical to
`../data/shared/specials.png`, which the client reads, AGENTS rule 3).
- `src/bank.rs` (new): reads a sprite bank's frame list (`image`,
  `[frame N]` with `rect` and `offset`).
- `src/main.rs`: the yellow gizmo outline is replaced by frame 0 of
  `specials` (the green 3D cursor), placed at the hovered square's
  anchor plus the frame's offset, above all map pictures. A missing
  frame is a load error on our error screen.
- `src/view.rs`: the unused `diamond` helper removed.
- New option `--cursor <x> <y> <level 1-7>`: pins the cursor to a
  square for screenshot tests.
- DATA.md §5: what the `specials` frames look like (by eye).

**How it was tested.**
- `cargo test`: 21 pass (new: the specials bank loads, 52 frames, and
  frame 0's box ends on the floor diamond's bottom edge; the
  `--cursor` option).
- `cargo run -- --cursor 66 50 1 --frames 240 --screenshot …`: the
  green 3D cursor shows on that square, sitting on its floor, and the
  status line reads "square 66 50, level 1" (looked at by eye).
- **Not tested:** following the real mouse by hand.

## 2026-12-12 — Decision: sloped floors use the same cut-away rule

**What changed.** The user chose to apply the flat-floor cut-away rule
to sloped floors too. Recorded in CLIENT §1 and §4.5; the open question
removed from FEATURES; comment in `src/view.rs` updated. No code
behaviour changed (the client already did this).

**How it was tested.** Not needed: comments and documents only.

## 2026-12-12 — Viewed level, cut-away floors, square under the mouse

**What changed.** CLIENT.md §5 step 3.
- `src/view.rs` (new): floor diamond origin (209, 322) from the data;
  square centre and its reverse (screen point → square on a level);
  cut-away values for every square (CLIENT §4.5); which pictures are
  shown at a viewed level; the front shown floor under the mouse.
  Sloped floors get the same cut-away rule for now (**unverified**,
  open question kept).
- `src/main.rs`: a small panel of our own, top left, with "Level down"
  and "Level up" buttons (Bevy 0.20 `ui_widgets::Button`, `Activate`
  observer) and a status line "Level n / 7, square x y, level l".
  Changing level hides pictures above it and floors cut away at it.
  The floor under the mouse gets a yellow diamond outline. The map
  ignores the mouse while it is over the panel. No keys (FEATURES A9).
- New option `--level <1-7>` (start level), mainly for screenshot tests.
- CLIENT §4.2 corrected: the floor diamond's top-left is anchor +
  (209, 322), not the anchor itself.

**How it was tested.**
- `cargo test`: 20 pass. New: every square centre maps back to its
  square on all levels; points 2 px inside the corners stay inside;
  a tiny 6 × 6 map in code checks that a solid level-1 floor cuts away
  the floor below (value 1), a transparent one doesn't (7), and that
  the mouse finds the front floor; map 1 has some but under half of its
  level-0 floors cut away, and none outside the play area.
- Screenshots with `--level 7`, `2` and `1`: at 7 the map looks as
  before with the panel on top; at 1 the temple's upper floors are
  gone and the underground rooms show (looked at by eye).
- **Not tested:** the buttons and the hover outline were not clicked
  or hovered by hand (no mouse driving). The cut-away values can't be
  compared with the original's saved ones (not in the data).

## 2026-12-12 — Smooth zoom

**What changed.** The user tried scrolling (works) and asked for smooth
zoom instead of the original's three steps. `src/main.rs`: the wheel
now changes the camera scale by 15 % per notch (touchpad pixels count
as 1/100 notch), between 200 % and 25 %, still keeping the point under
the mouse in place. Decision recorded in CLIENT §1 and §4.8, FEATURES
B4; the open question on how the original shrinks pixels is dropped
(no longer needed).

**How it was tested.** `cargo build` clean, `cargo test` 15 pass,
`cargo run -- --frames 120` opens and quits normally. The zoom itself
was not tried by hand.

The user confirmed drawing, scrolling and zoom: B1 and B4 ticked; B3
stays open until keyboard scrolling (waits for the key list, A9).

## 2026-12-12 — Map 1 drawn: map loading, drawing list, scrolling, zoom

**What changed.** CLIENT.md §5 step 2.
- `src/text.rs`: our own reader for the two-block text syntax
  (DATA.md §2), with file and line in every error.
- `src/tileset.rs`: reads `tileset.txt` (tiles: layer, code, sheet,
  rect, offset, type, next part; types: flags, slope). Other keys are
  left for the features that need them.
- `src/map.rs`: reads `map.txt`, `terrain.txt` and `objects.txt` into
  the four art slots of every square; multi-square objects follow
  `next_part` from square to square (as the converter's check does).
- `src/draw.rs`: anchor formula and the drawing list (CLIENT.md §4.2,
  §4.3 steps 1, 2.1, 2.3; no units yet, so no redraw step 2.2).
- `src/fingerprint.rs`: the converter's drawing fingerprint in Rust
  (palette PNG read as indexes, our own SHA-256), so the drawing is
  checked against the original without a window.
- `src/main.rs`: draws the map as one sprite per picture (24,124 for
  map 1), camera starts on the play area's centre and stays inside it.
  Scrolling: drag with right or middle button, or mouse at the window
  edge. Zoom: mouse wheel through 100 / 50 / 25 %, keeping the point
  under the mouse. **No keys**: the key binding list is still open
  (FEATURES A9). Load errors show on our own screen.
- New options `--map <name>` and `--screenshot <file.png>`.
- `Cargo.toml`: `png = "=0.18.1"` (already in Cargo.lock through Bevy,
  nothing downloaded).
- **Data facts corrected in DATA.md:** tile layers are written
  `wall_left` / `wall_right` (not `left_wall`); `play_to` is the last
  column/row of the play area, included (`129 99` on a 130 × 100 map).

**How it was tested.**
- `cargo test`: 15 pass. Map 1's tileset has 2,808 tiles; map 1 has a
  floor on every level-0 square and 6,440 object slots (3,871 objects,
  293 of them multi-square covering 2,862 squares: matches DATA.md §3).
- **Fingerprint:** map 1's drawing list gives 24,124 pictures and the
  same SHA-256 as `logs/chapter01.fingerprint.txt`, so it paints the
  same pictures, places and order as the original.
  `cargo test -- --ignored` checks all 15 campaign maps: all match.
- `cargo run -- --frames 300 --screenshot …`: window opens, logs
  "Chapter01: 24124 pictures from 90 sheets", the screenshot shows the
  temple area drawn correctly (looked at by eye), exit code 0.
- **Not tested:** drag, edge scrolling and wheel zoom were not tried by
  hand (no mouse driving without the user's OK). Frame rate not
  measured again (CLIENT §4.1 measured 175–185 fps for the same
  sprites).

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
