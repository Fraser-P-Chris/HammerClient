# RESEARCH.md — building the client in Rust + Bevy

Research for the game client: one desktop program, written in Rust with
the Bevy game engine, that reads the converted data in `../data`
(`MAP_FORMAT.md`) and draws and plays the game. First done 2026-12-10
for the map editor; the findings on drawing apply to the client too.

## 1. What this machine has

| Item | State | Notes |
|---|---|---|
| Rust (`rustup`, `cargo`, `rustc`) | **installed 2026-12-10**: stable 1.100.1, host `x86_64-pc-windows-msvc` | In `%USERPROFILE%\.cargo` and `.rustup`; `.cargo\bin` is on the user PATH. `cargo --version` gives 1.100.1 (checked 2026-12-12) |
| MSVC C++ build tools | present | Visual Studio 2022 Community, MSVC 14.29 and 14.44. Rust on Windows links with these |
| Windows SDK | not checked | `rustup-init` reports it if missing |

## 2. Versions (checked on crates.io, 2026-12-10)

Bevy changes its interface with every minor release (about every three
months), so every add-on must match the same Bevy version. The pairs
below were read from each crate's own dependency list on crates.io.

| Crate | Latest | Needs Bevy | Use |
|---|---|---|---|
| `bevy` | 0.20.1 (2026-10-28) | — | The engine |
| `bevy_egui` | 0.43.1 | 0.20 | Panels and menus (egui 0.36), if we use egui for the UI |
| `bevy_pancam` | 0.22.0 | 0.20 | Drag to pan, wheel to zoom a 2D camera; has a `bevy_egui` option so it ignores the mouse over panels |
| `bevy_ecs_tilemap` | 0.20.0 | 0.20 | Tile maps, incl. isometric. **Probably not needed**, see §3 |
| `rfd` | 0.18.0 | none | Native Windows open/save dialogs. **Not used**: the client has no operating-system dialogs (DESIGN §6.3) |
| `bevy_map_editor` | 0.5.0 | **0.18** | Someone else's Bevy tile editor (MIT/Apache). Reference only |
| `extol_sprite_layer` | 0.6.0 (2024) | old | Y-sorting add-on. Not maintained; we don't need it (§3) |

**Recommendation:** Bevy 0.20.1, plus `bevy_egui` 0.43 and
`bevy_pancam` 0.22 if needed. Pin the exact versions in `Cargo.toml`
and don't upgrade Bevy in the middle of a milestone.

## 3. How our map fits Bevy

**Drawing.** Our tiles are not one fixed size: every frame has its own
`rect` on its bank's sheet and its own `offset` from the square's
anchor (MAP_FORMAT §7). Each square can hold a floor, two walls and an
object on each of 7 levels. A tile-map crate assumes one tile size per
layer, so it fits badly. Plain Bevy sprites fit directly:

- one sprite per drawn slot, using the bank's sheet as its image and
  the tile's `rect` as the part of the image to show
- its position from the square's screen position plus `offset`
  (the formula in EDITOR_SPEC §1.3c)
- its depth (z) from the confirmed draw order (EDITOR_SPEC §1.3d):
  squares further back first (smaller x + y), then level, then floor →
  left wall → right wall → object

Each sheet is loaded once; every sprite only holds a reference
(`Handle<Image>`) to it plus its `rect`, so picture memory does not grow
with the number of placements. What does grow is the per-frame work for
10,169–26,402 sprites per map: sorting by depth and batching. Bevy draws
sprites that share an image in one batch. **Measured 2026-12-10:** all
of map 1 in view (24,124 sprites) draws at 175–185 frames per second on
this PC, so one sprite per placement is fine.

**Units in the draw order.** The original redraws a character standing
in the square behind-left or behind-right after the next floor covers
it (EDITOR_SPEC §1.3d, step 2; `tiles/occlusion.txt` lists the squares
redrawn over a unit). Plain depth sorting has the same problem, so the
client must handle it when it draws units.

**Art files.** Our sheets are 256-colour PNGs with the transparent
colour marked in a `tRNS` chunk. Bevy loads PNGs through the `image`
crate, which turns them into full colour with transparency. **Checked
2026-12-10:** the sheets load as they are (Rgba8UnormSrgb, transparent
index → alpha 0), and a screenshot matches the drawing check exactly.
Palette tricks (colour cycling, filters) need a custom shader or
keeping the palette indexes; not needed for the first slice.

**Choosing a square with the mouse.** Bevy has sprite picking built in,
but in an isometric map many pictures overlap and tall objects cover
squares behind them. It is simpler and exact to work it out ourselves:
turn the mouse position back into grid x, y for the viewed level (the
reverse of the placement formula). Bevy's picking can be added later
for "click on this unit".

**Levels.** The original shows levels 0 up to the viewed level, and
hides floors by their cut-away value (EDITOR_SPEC §2.2). Do the same:
hide sprites above the viewed level (Bevy's `Visibility`).

**Reading the text files.** Our format is simple (blocks in
`[kind name]` headers, `key = value` lines, grids of characters). A
hand-written reader is short and gives clear error messages with line
numbers. No parser crate needed.

**Checking the drawing.** `../data/logs/chapterNN.fingerprint.txt`
holds a fingerprint of each map's correct drawing (MAP_FORMAT §10).
The client can build the same list from its own sprites and compare.

## 4. Build speed

Bevy is large; the first build takes several minutes. Bevy's own setup
guide recommends, for development builds:
- optimising dependencies (`[profile.dev.package."*"] opt-level = 3`)
  while keeping our own code fast to compile (`[profile.dev]
  opt-level = 1`)
- the `dynamic_linking` feature during development, for faster rebuilds

A suggested starting `Cargo.toml` (from the feature specs, DESIGN §6.4):
package `hammer_client`, edition 2024, `bevy = "0.20.1"`, and the two
profile settings above. `.gitignore`: `target/`.

## 5. Places to learn from

- Bevy quick start and setup: <https://bevy.org/learn/quick-start/>
- Bevy examples, especially `2d/sprite_sheet`, `2d/sprite_slice`,
  `picking/sprite_picking`, `camera/2d_*`:
  <https://github.com/bevyengine/bevy/tree/latest/examples>
- Bevy 0.20 release notes: <https://bevy.org/news/>
- `bevy_egui` README and examples: <https://github.com/mvlabat/bevy_egui>
- egui widget demo: <https://www.egui.rs/>
- `bevy_ecs_tilemap` isometric example (`3d_iso`), for ideas on
  isometric sorting:
  <https://docs.rs/crate/bevy_ecs_tilemap/latest/source/examples/3d_iso.rs>

## 6. Suggested first steps

1. An empty Bevy 0.20 window (proves the toolchain).
2. Load map 1's `tileset.txt` and `terrain.txt` and `objects.txt` from
   `../data`; draw all slots as sprites with scrolling and zoom. Check
   against the map's fingerprint.
3. Mouse → square, viewed level up/down, cut-away.
4. Load units and draw them with their animation (DESIGN §4.5).

Then the rules, following `FEATURES.txt` [P1].

## Sources

- [Bevy News](https://bevy.org/news/), [Bevy 0.19](https://bevy.org/news/bevy-0-19/)
- [Bevy on Wikipedia](https://en.wikipedia.org/wiki/Bevy_(game_engine))
- [bevy_ecs_tilemap (GitHub)](https://github.com/StarArawn/bevy_ecs_tilemap)
- [bevy_egui README 0.40](https://docs.rs/crate/bevy_egui/0.40.0/source/README.md)
- [bevy_pancam README](https://docs.rs/crate/bevy_pancam/latest/source/README.md)
- [rfd](https://docs.rs/crate/rfd/latest)
- [extol_sprite_layer](https://docs.rs/crate/extol_sprite_layer/latest/source/src/lib.rs)
- crates.io API (`/api/v1/crates/<name>` and `/<version>/dependencies`)
  for every version number in §2
