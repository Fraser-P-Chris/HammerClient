# CLIENT.md — decisions, and how the client is built

Read this with `AGENTS.md` before any task. It holds the user's
decisions, the tools and versions, the suggested architecture and how
the map is drawn. Other files:
- `FEATURES.md`: what to build, and every open question
- `RULES.md`: how the game plays
- `DATA.md`: the converted data in `../data` the client reads
- `ORIGINAL.md`: the original game's files (evidence only)

Evidence tags: `[code FUN_xxxxxxxx]` (read from WH40K.exe unless
`WH40K_TD.exe` is named), `[data]` (checked on the converted or original
files), `[game]` (in-game test), **unverified** (a guess).

---

## 1. Decisions (user)

**Data** (2026-12-10 and 2026-12-11)
- **Own file formats.** The client reads the formats in `DATA.md`. It
  never reads or writes the original files.
- **Readable text wherever possible.** Grid-shaped data is written as a
  grid of characters. Our own two-block text syntax, not TOML or YAML
  (`DATA.md` §2).
- **Converted data only.** A converter outside this repo has turned the
  original files into the new formats, in `../data`
  (`C:\Users\Chris Fraser\Documents\projects\data`). Treat it as
  read-only input.
- **All assets are converted:** map art, unit animation, menu art,
  fonts, title pictures, palette, cursors, sound bank, music and speech
  (16-bit WAV), cutscenes (WebM). Not converted yet: colour filters,
  random-map pieces, random-planet tables (`FEATURES.md` open list).
- **Not every byte matters.** Undecoded fields stay in the data as
  `raw_XXXX` keys. Decode one only when a feature needs it.
- **Grids are never cropped.** Every grid has the full size (2026-12-10).
- **Objects in their own list**, not in the terrain grid (2026-12-10).
- **Art as 256-colour PNG sheets**, one per art bank (2026-12-10).
- **Video and sound only need to be close** to the original: same
  frames, same length, sound plays.
- **Own save format.** The original saves won't load.
- **Map 1 first.** The first working result is campaign map 1.
- **The data is private.** `../data` comes from the user's own copy and
  is never committed or published.
- **Key bindings** come from the user's own list; the original
  `keymap.dta` is not used (2026-12-11).

**Scope** (2026-12-11)
- **Multiplayer is postponed.** Build a multiplayer part only where a
  single-player feature needs it, and say so. The data keeps what it
  needs (`starts.txt`, `../data/multimaps/`, `multiplayer_max_*` in
  `rules/game.txt`, the `MULTIPLAYER` music section); the client
  ignores it for now.

**Engine, language and repo** (2026-12-12)
- **Rust and Bevy 0.20** (§2).
- **Everything in this repo.** Map loading, drawing and rules all live
  in HammerClient; no shared library in another repo ("programming
  forward only now").
- **Our own interface only.** No operating-system windows: no file
  pickers, message boxes or question dialogs. Everything is drawn in
  our UI so scripted tests can reach and check it. Errors go to our own
  error screen.
- **The old UI is reference only.** The manual's screens and the old
  Scenario Builder explain the original; the new UI may differ (user's
  notes in the manual files).
- **Smooth zoom** (2026-12-12): the mouse wheel zooms smoothly (the
  camera moves nearer or further), not in the original's 100 / 50 / 25 %
  steps. Range 200 % to 25 %.
- **Cut-away for sloped floors** (2026-12-12): same rule as for flat
  floors (§4.5); the original's saved values are not used.
- Builds on Windows. The feature specs also mention macOS builds
  **unverified; ask the user**.

## 2. Tools and versions

**On this PC** (checked 2026-12-12): Rust stable 1.100.1, host
`x86_64-pc-windows-msvc`, in `%USERPROFILE%\.cargo`; Visual Studio 2022
Community (MSVC 14.29, 14.44) for linking. GPU: RX 6900 XT (Vulkan).
ReShade on this PC makes Vulkan log a harmless `ReShade64.dll` error.

**Crates** (versions read from crates.io, 2026-12-10). Bevy changes its
interface with every minor release, so every add-on must match it.

| Crate | Version | Needs Bevy | Use |
|---|---|---|---|
| `bevy` | 0.20.1 | — | The engine (in use) |
| `bevy_egui` | 0.43.1 | 0.20 | Panels and menus (egui 0.36). Add when the first menu needs it |
| `bevy_pancam` | 0.22.0 | 0.20 | Drag to pan, wheel to zoom; has a `bevy_egui` option |

Not used: `bevy_ecs_tilemap` (one tile size per layer fits our art
badly, §4), `rfd` (no OS dialogs), `extol_sprite_layer` (old),
`bevy_map_editor` (Bevy 0.18; reference only).

Pin exact versions in `Cargo.toml`; don't upgrade Bevy in the middle of
a milestone.

**Build settings** (in `Cargo.toml`): package `hammer_client`, edition
2024; dependencies at `opt-level = 3`, our own code at `opt-level = 1`.
The `dynamic_linking` feature can speed up rebuilds during development.
First build takes about 5 minutes.

**Options** (`src/options.rs`): `--data <dir>` (default `../data`),
`--map <name>` (folder under `maps/`, default `chapter01`),
`--level <1-7>` (viewed level at the start, default 7),
`--cursor <x> <y> <level 1-7>` (pin the 3D cursor to a square, ignore
the mouse; for screenshot tests),
`--frames <n>` (quit after n frames, for automatic tests),
`--screenshot <file.png>` (save the window 30 frames before `--frames`
quits).

**Code layout** (`src/`): `text.rs` reads our text syntax (DATA.md §2);
`tileset.rs`, `map.rs` load a tileset and a map's art slots;
`bank.rs` reads sprite banks (sheet + frame list, DATA.md §5);
`anim.rs` animation groups, `units.rs` characters and their standing
frame, `atlas.rs` copies frames out of a sheet;
`draw.rs` makes the drawing list (§4.2, §4.3); `view.rs` the viewed
level, cut-away and the square under the mouse (§4.4, §4.5);
`fingerprint.rs` checks
it against `logs/*.fingerprint.txt` (§4.7); `main.rs` is the Bevy
window. Only `png` is added beside Bevy (same version Bevy uses).

## 3. Suggested architecture (not approved)

From the feature specifications in `../clientfeaturespecs` (2026-12-12,
one per feature). **Suggestions the user has not approved yet.**

**Game state, commands and events** (spec A4)
- One plain-data model holds everything that changes in a mission:
  sides, squads, units, vehicles, items, canisters, triggers, reactors,
  objectives, lasting effects, map cells, turn, mission status and the
  random-number state. No Bevy types inside it, so every rule can be
  tested without a window.
- **Commands** are the only way to change it: Move, Turn, Crouch/Stand,
  Fire, Throw, Melee, Reload, Unjam, PickUp/Drop, OpenDoor, Overwatch,
  UseItem, CastPower, Nullify, Board/Leave, Jump, Heal, Manipulate,
  EndTurn. The player's UI, the enemy AI and test scripts all send the
  same commands, so the AI plays by the same rules.
- A command is checked first (enough AP, legal target). An invalid
  command changes nothing and returns a reason (greyed button, invalid
  cursor).
- Every command returns **events** (UnitMoved, ShotFired, DamageDealt,
  UnitDied, WeaponJammed, ObjectDestroyed, DoorOpened, TriggerFired,
  ObjectiveDone, MoraleBroken, TurnStarted …). Drawing, sound, messages
  and the camera react to events. The state is the truth; events are
  never needed to rebuild it.
- Deterministic: same state, seed and commands give the same result.
  Integers in rules, as the original uses (rand(100), thirds of a
  square); stable ids, never list positions; one distance helper,
  max(|dx|, |dy|, |dz|).
- Campaign state (roster, armoury, honours, progress) is separate: it
  makes a mission state and takes the results back after the debrief.
- Values that can be worked out (who stands where, cut-away levels,
  door states, fine 3 × 3 × 3 masks) are worked out at load, never
  stored (§4.6).

**Random numbers** (spec A5)
- One seeded generator with a fixed, published algorithm (PCG32 or
  xoshiro256**), in our own code so upgrades never change results.
- Helpers that read like the rules: `below(n)` = rand(n), `range(lo,
  hi)`, `die(n)` = 1…n, `dice(count, sides)`, `chance_percent(p)`,
  `pick(list)`.
- Separate streams: gameplay, campaign, and cosmetic (animation and
  sound variety), so switching animations off never changes a result.
- The seed is always logged and can be forced (`--seed N`); saves store
  the full generator state. Copying the original's roll sequence is not
  a goal; the distributions must match.

**Screens as states** (spec A6): Boot, ErrorScreen, Cutscene, MainMenu,
NewGame, Bridge (campaign hub), MissionLoad, Combat (PlayerTurn,
EnemyTurn, Resolving, Paused, Collecting), Debrief, GameOver, Credits.
The first slice needs Boot, ErrorScreen, MainMenu, MissionLoad, Combat
and a minimal Debrief. Rules run only on commands, never every frame;
animation uses a fixed tick so tests can step frames exactly.

**Turn order** (spec A6; rules in `RULES.md` §3): at the start of a
side's turn refill AP, then burning units lose `when_on_fire` AP and
broken units `when_broken` AP, then rally tests, lasting effects, turn
triggers, autosave on the player's turn. Victory and defeat are checked
after every action and at turn end.

**Tests at two levels** (spec A7)
- Level 1, headless: build a state from a map or a tiny map made in
  code, apply commands, check events and state. Rolls can be forced.
  Tests that need the private `../data` skip with a message when it is
  missing.
- Level 2, scripted window: `hammer_client --script <file> [--seed N]
  [--data <dir>]` plays a script in the real window (clicks by button
  label or map square, key presses, `expect` checks on state, UI text,
  sounds and events). Every button registers a stable label. Scripts
  work on temporary copies of saves and settings. Sound plays are
  logged so tests can check them without a sound card.

**Keys given so far** (user, 2026-12-12): Page Up / Page Down = viewed
level up / down; 0–6 = viewed level 1–7. Mouse: right or middle drag
and window edges scroll, wheel zooms.

**Settings and keys** (specs A8, A9): one settings file (options,
volumes, window size, key bindings).

## 4. Drawing the map

### 4.1 Sprites, not a tile-map crate

Every picture has its own `rect` on its bank's sheet and its own
`offset` from the square's anchor (`DATA.md` §4), and a square can hold
a floor, two walls and an object on each of 7 levels. So: one plain
Bevy sprite per drawn slot, using the sheet as its image and `rect` as
the part shown. Each sheet is loaded once; sprites hold a
`Handle<Image>` plus a rect, so picture memory doesn't grow with the
number of placements. Sprites sharing an image draw in one batch.
**Measured 2026-12-10:** all of map 1 in view (24,124 sprites) draws at
175–185 frames per second on this PC.

**Character sheets are too tall for the GPU** (up to 1,024 × 79,851;
the limit here is 16,384, and one sheet as colours is about 300 MB).
The client copies only the frames it needs into a small atlas per
group (`src/atlas.rs`), colouring them from the sheet's palette with
the group's `transparent_index` (253, 254 or 255) see-through.

**Art files:** 256-colour PNGs with the transparent colour in a `tRNS`
chunk. Bevy's `image` loader turns them into Rgba8UnormSrgb with the
transparent index at alpha 0 (checked 2026-12-10; a screenshot matched
the drawing check exactly). Palette tricks (colour cycling, filters)
need a custom shader or keeping palette indexes; not needed for the
first slice. Use nearest (pixel-art) sampling.

### 4.2 Where a picture goes

For square (x, y, level) **[code FUN_00418310, FUN_00455df0; checked by
drawing all 15 maps]**:

    anchor_x = (x − y) × 64 − 64
    anchor_y = (x + y) × 32 − level × 48 − 32
    picture top-left = anchor + offset        (offset from DATA.md)
    screen = anchor / zoom − scroll

A square's 128 × 64 floor diamond has its top-left at anchor + (209,
322) **[data: the offset of 3,278 floor pictures in the 15 tilesets,
the flat ones]**; one level is 48 pixels higher. x is the column (0–129), y the row (0–99). Units,
vehicle parts, canisters and map effects use the same anchor plus their
frame's offset. (Screen y grows downwards here; flip it for Bevy.)

Unit `stand` frames are centred on x 273 (the floor diamond's middle)
with the feet at y 351–374 (diamond centre 354) **[data]**.

### 4.3 Drawing order

**[code WH40K_TD FUN_00418d30, FUN_004193f0; checked by drawing and by
the fingerprints]**

1. Squares further back first: smaller x + y first.
2. Inside a square, levels from 0 up to the viewed level. On each level:
   1. the floor, if its cut-away value (§4.5) is above the viewed level;
   2. if the floor was drawn: redraw any character or vehicle on the
      same level in the square **behind-left** (x − 1) and
      **behind-right** (y − 1), clipped to this square's outline. The
      floor just painted over the part of them that sticks out;
   3. left wall, right wall, object;
   4. the square's own character, then vehicle.

Plain depth sorting has the same problem as step 2.2, so the client
must handle units hidden by nearer floors. `tiles/occlusion.txt` (62
square offsets) is described as the list of squares redrawn over a
unit, but one reading of the editor code ties it to the random map
generator; its exact use is **unverified** (`FEATURES.md` open list).

Squares outside the play area get bank 0 frame 0 as filler in the
editor; the client may leave them empty.

### 4.4 Levels and the mouse

- Show levels 0 up to the viewed level; hide sprites above it (Bevy
  `Visibility`), and floors whose cut-away value (§4.5) is not above it.
  The player counts levels 1–7; the code 0–6. The view starts at 7.
- **Choosing a square:** turn the mouse position back into grid x, y
  for each level 0 to the viewed one (the reverse of §4.2), and take
  the shown floor in the play area that is drawn last (x + y, then x,
  then level). Simpler and exact, because tall pictures overlap squares
  behind them. Bevy picking can be added later for "click on this unit".
- **Changing level:** keys (user, 2026-12-12): Page Up one level up,
  Page Down one level down, 0–6 jump to level 1–7. A small text panel
  top left shows the level and the square under the mouse (debug only,
  AGENTS rule 11). Code: `src/view.rs`.
- **3D cursor** on the square under the mouse: frame 0 of
  `shared/specials` (user, 2026-12-12), placed like a map picture
  (anchor + frame offset) and drawn above the map.

### 4.5 Cut-away levels

From which viewed level a square's floor is hidden, because higher
floors would cover it on screen. Same rule in editor and game
**[code WH40K_TD FUN_0041fd50, FUN_0045c610; matches 613,005 of
613,010 saved values on the 15 maps]**. For square (x, y, z):

1. Only for squares inside the play area whose floor is empty or flat.
   Sloped floors kept the value the original saved (13,070 squares).
   The converted data stores no cut-away values; the client applies
   the same rule to sloped floors (user, 2026-12-12). Squares outside
   the play area get 7.
2. Take four points just inside the square's diamond: top (centre x,
   top + 2), bottom (centre x, bottom − 2), right (right − 2, centre y),
   left (left + 2, centre y).
3. Go up from level z + 1 to 6. A point is covered once the square
   under it at that level is inside the play area and has a floor that
   is not `transparent`. It stays covered.
4. The cut-away value is the first level at which all four points are
   covered; 7 if never.

The 5 squares that don't match are one row in chapter 5 (x 42–46,
y 48, level 0), probably left over from an edit **unverified**. In
play the game works the value out again for a square when the map
changes.

### 4.6 Worked out at load, not stored

| Value | How |
|---|---|
| Cut-away level per square | §4.5 |
| "A character / vehicle stands here" | from units' and vehicles' `covers` lists |
| "A wall or object with type 200–699 is here" (old flag bit 15) | the game rebuilds it at mission start **[code FUN_0045e570]**; meaning unverified |
| Mission marker per square (start, trigger, reactor, objective, canister, map effect) | from the records' `pos` |
| Squad and vehicle counts | from the records |
| Fine 3 × 3 × 3 blocking masks | from tile types and units |

### 4.7 Checking the drawing

`../data/logs/chapterNN.fingerprint.txt` lists every picture the
original draws for a map, in drawing order, with its position and a
SHA-256 of its pixels (`DATA.md` §9). The client can build the same
list from its own sprites and compare.

### 4.8 Zoom

The client zooms smoothly by changing the camera's scale (§1); the art
itself is always drawn at scale 1 with nearest sampling. The original
had 100 / 50 / 25 % views only (manual).

## 5. Next steps

1. ~~An empty Bevy 0.20 window~~ (done 2026-12-12, MODLOG).
2. ~~Load map 1's `tileset.txt`, `terrain.txt` and `objects.txt`; draw
   all slots as sprites with scrolling and zoom; check against the
   fingerprint~~ (done 2026-12-12, MODLOG; awaiting the user's check).
3. ~~Mouse → square, viewed level up/down, cut-away~~ (done
   2026-12-12, MODLOG; awaiting the user's check).
4. ~~Load units and draw them standing~~ (done 2026-12-12, MODLOG;
   awaiting the user's check). Playing animations comes with movement.
   Step 2.2 of §4.3 (redrawing a character over nearer floors) is not
   done yet.

Then the rules, following `FEATURES.md` [P1]. The game state is loaded
(`src/state.rs`, MODLOG). Selecting units and turns come next; walking
is left for later (user, 2026-12-12).

## 6. Places to learn from

- Bevy quick start: <https://bevy.org/learn/quick-start/>
- Bevy examples, especially `2d/sprite_sheet`, `2d/sprite_slice`,
  `picking/sprite_picking`, `camera/2d_*`:
  <https://github.com/bevyengine/bevy/tree/latest/examples>
- Release notes: <https://bevy.org/news/>
- `bevy_egui`: <https://github.com/mvlabat/bevy_egui>; egui demo:
  <https://www.egui.rs/>
- `bevy_ecs_tilemap` isometric example `3d_iso` (ideas for sorting)
- Version numbers came from the crates.io API
  (`/api/v1/crates/<name>` and `/<version>/dependencies`).
