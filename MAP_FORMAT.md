# MAP_FORMAT.md — the data the client reads (format 1)

The client reads only the converted data in `../data`
(`C:\Users\Chris Fraser\Documents\projects\data`). This file
describes that folder: maps, tilesets and art in detail, the other
folders in §3.

Status: all 15 campaign maps (and the 15 multiplayer maps) are
converted and checked (§10). Decided by the user: readability and ease
of use come before performance; terrain in one file, one full-size
grid per level, nothing left out (§5). Decisions it follows:
DESIGN.md §6.1. What the fields mean in the original: DESIGN.md §4.

## 1. Goals

1. **Readable text** that a person can open, read and compare (diff).
2. **Grids where data is a grid.** A map level is a 2-D grid; it is
   written as rows of short codes, so the layout can be seen in the file.
3. **Store only what a designer decides.** Anything the game can work
   out (cut-away levels, "character here" flags, counts) is calculated
   when the map is loaded, not stored.
4. **Names and IDs, not positions in lists.** A trigger says which
   reactor it fires by the reactor's ID, not "record 17".
5. **Versioned.** Every file starts with a format version.
6. **Easy to read in any language.** No library needed beyond splitting
   lines. The client reads it with its own small reader (RESEARCH.md §3).

## 2. What the 15 campaign maps tell us

| Fact | Consequence for the format |
|---|---|
| Every map has its own art set (`map01` … `map15`), used by no other map | One tileset per map at first; shared tiles can be merged later |
| Different pictures per map: floors 67–247, objects 104–551, walls 12–335 per side | 2-character tile codes are enough per layer (62 × 62 = 3,844) |
| All 7 levels (0–6) are used in 14 of 15 maps; level 0 has a floor on every one of the 13,000 squares | Keep 7 levels; level 0 floor grid is full, upper levels are sparse |
| Play areas are 78 × 60, 104 × 80 or 130 × 100; art also lies outside them (border scenery) | Keep the full 130 × 100 grid; store the play area as its own field |
| Walls and objects fill only a few % of squares | Walls as grids (buildings show their shape); objects as a list |
| 15,152 slots are parts of multi-square objects (`MACROLNK`) | Store a big object **once** (type + position); its parts come from the tileset |
| Grid marker bits seem to mirror records (reactors, canisters, start points) **[unverified]** | Do not store markers in the grid; derive them from the records |
| Record counts per map: ~41–64 units, 11–114 triggers, 26–124 reactors, 480–928 items | Lists of named blocks, one block per record |

## 3. Folder layout of `../data`

```
data/
  maps/chapter01/ … chapter15/
    map.txt              name, size, play area, tileset, version
    terrain.txt          7 full-size grids, one per level (floor + walls)
    objects.txt          placed scenery objects
    units.txt  squads.txt  vehicles.txt  spells.txt
    triggers.txt  reactors.txt  objectives.txt
    canisters.txt  items.txt  animations.txt  effects.txt
    sounds.txt  starts.txt
    mission.txt          briefing text + mission settings
  multimaps/             the 15 multiplayer maps, same layout (not used yet)
  tilesets/map01/ … map15/
    tileset.txt          tile types: picture, properties, damage, parts
    images/<bank>.png    one sheet image per art bank
  tiles/
    tile_types.txt       all tile and object types (from Defs.dat)
    occlusion.txt        squares redrawn over a unit (from occlusio.lis)
  shared/                art every map uses: can, man_shadow, specials,
                         token (.png sheet + .txt frame list)
  animation/             unit, vehicle and effect animation:
                         anim_NNN.png + anim_NNN.txt per group,
                         animations.txt (DESIGN §4.5)
  rules/                 the game's rule files with named keys:
                         game.txt, weapons.txt, powers.txt, vehicles.txt,
                         squad_weapons.txt, armoury.txt,
                         random_characters.txt, experience.txt,
                         ai_weights.txt, random_ai.txt, names.txt,
                         sounds.txt, animations.txt,
                         animated_objects.txt, weapon_positions.txt,
                         destroy.txt, colour_cycles.txt,
                         minimap_colours.txt
  text/                  interface.txt (text by number), briefings.txt,
                         encyclopedia.txt, credits.txt
  sounds/                every sound as 16-bit WAV + sounds.txt
  video/                 cutscenes as WebM + video.txt
  menus/                 menu art (.png + .txt) and the old .mnu layouts
  fonts/                 font art (.png + .txt) and the old .fnt files
  cursors/               cursor art and the original .ani cursors
  pictures/              title pictures (PNG)
  settings/keymap.txt    the original key block, raw (not used)
  logs/                  the converter's logs and map fingerprints
```

Each converted file starts with comments that name its source file and
explain its keys. Everything in `../data` comes from the user's own
copy and stays private (DESIGN §6.1).

## 4. One text syntax for all files

**Decided (user, 2026-12-10):** our own two-block style, not TOML or
YAML. Two kinds of block, nothing else:

**Record blocks** (like INI files):

```
# comment
format = 1

[unit sgt_1]
name = Example
side = player
squad = squad_1
pos = 41 33 0
```

- `[kind id]` starts a block; `key = value` lines follow.
- Lists are space-separated: `pos = 41 33 0`.
- The value is everything after `= `, exactly, including spaces at the
  end; `key =` alone is an empty value.
- A key may repeat; each line is one more value. Texts with several
  lines use this, one line per key: `message = …`, `line = …`.

**Grid blocks:**

```
[grid level 0]
aa.... aaTq.. ab..b3 ab.... ......
aa.... ac.... ac.... ab.... ......
```

- One line per row (y), one cell per square (x), separated by single
  spaces.
- **Grids are never cropped or left out** (user decision 2026-12-10):
  every grid has the full size and every cell the same width, so all
  maps and all levels have the same shape and can be compared by eye.
- Codes are defined in the tileset (`code = aa`).

## 5. Terrain: `terrain.txt`

One file, **one grid per level, all 7 levels always present**
(`[grid level 0]` … `[grid level 6]`), each 130 columns × 100 rows.
Empty levels are written in full as empty cells.

Each cell is 6 characters, three 2-character codes in fixed positions:

| Characters | Layer |
|---|---|
| 1–2 | floor |
| 3–4 | left wall |
| 5–6 | right wall |

`..` in a position = nothing on that layer; `......` = empty square.
Because the position says the layer, the same code may be used in
different layers.

Size: a row is 130 × 7 − 1 = 909 characters; the file is about 640 KB.
Readable with line wrap off.

Not stored, because the client works them out: cut-away level
(EDITOR_SPEC §2.2), "wall/object here" bit 15, character/vehicle flags,
marker bits. Leftover erased slots and the old byte 8 were dropped.

## 6. Scenery objects: `objects.txt`

**Decided for now (user, 2026-12-10):** objects stay in their own list
file, not in the terrain grid.

```
[object o1]
tile = big_tree
pos = 40 22 0
```

A multi-square object is one block; the tileset lists its parts and
where they go. A damaged object is simply stored with its damaged
picture's tile.

**How it is stored:**
- The anchor is the part with the lowest frame number in the ring.
- To place the other parts, start at the anchor and follow each
  tile's `next_part` (tile and dx dy dz) until it returns to the
  anchor.
- If a ring is broken in the original data (such as the `stree_b`
  frame 31 mistake, EDITOR_SPEC §1.3b), each part is stored as its
  own object with `expand = no`, meaning "this square only".
- Map 1 has 3,871 objects: 3,578 single squares and 293
  multi-square objects covering 2,862 squares. None are broken. Map 12
  has 105 objects stored alone (`expand = no`); no other map has any.

## 7. Tileset: `tileset.txt`

One block per picture (old bank + frame), merging what is now spread
over `.set`, `.asn`, `Defs.dat` and `.obj`:

As built (format 1). File keys: `format`, `title`, `transparent_index`.
Then terrain types, then tiles (example values made up):

```
[type 7]
flags = none
move_cost = 2
protection = 30
visibility = 15
slope = flat

[grid blocks_move 7]
XXX ... ...
X.. X.. ...
X.. ... ...

[grid blocks_sight 7]
XXX ... ...
... ... ...
... ... ...

[tile mytree_002]
layer = object
image = images/mytree.png
rect = 260 0 120 180
offset = -40 -150
type = 7
kind = 42
damaged = mytree_014
destroy = 13
next_part = mytree_003 1 0 0
```

- **`[type N]`**: a terrain type from `Defs.dat`; N is the old entry
  number. `flags` can contain `transparent`, `notenterable`, `icon`,
  `inverted` and `window`. Only types the tileset uses are written.
- **Blocking grids:** the 27 small cells. There are three rows (north:
  NW N NE; middle: W M E; south: SW S SE), and each row has three
  groups of 3 characters (bottom, middle and top height). `X` means
  blocked.
- **`[tile NAME]`**: one picture. The name is the old bank name plus a
  3-digit frame number. If a bank name appears twice in the set, the
  bank's position is added to the name. The keys are:
  - `layer`: from the `.set` group
  - `code`: floor and wall layers only
  - `image`: the bank's sheet, or `none` if the frame has no pixels
  - `rect`: where the picture sits on the sheet (x y width height)
  - `offset`: from the square's anchor to the picture's top-left corner
  - `type`
  - `kind`: the `.asn` TYPE, meaning unverified
  - `damaged`: the DMG1LNK tile. If the rule names a frame the bank does
    not have, it is written `damaged = frame N` (402 tiles in maps 1,
    7, 8, 9, 10 and 12; N = 254 in 399 of them). Readers keep the number
    and treat it as "no damaged picture" **[meaning of 254 unverified]**
  - `destroy`: the raw DESTROY number, meaning unverified
  - `next_part`
- A frame with no `DEF` rule gets type 0 **[unverified default, see
  EDITOR_SPEC §1.3]**.

Map 1's tileset: 2,808 tiles, 143 types, about 390 KB.

## 8. Mission records

One file per old section, **always written, even when empty**. Each
record is one block, and its ID is a prefix plus the record's position
in the old list. The positions are kept, so links read straight across:

| File | Block | ID | Old section |
|---|---|---|---|
| units.txt | `[unit u0]` | u | characters |
| vehicles.txt | `[vehicle v0]` | v | vehicles |
| spells.txt | `[spell sp0]` | sp | spells (active powers) |
| canisters.txt | `[canister c0]` | c | canisters |
| triggers.txt | `[trigger t0]` | t | triggers |
| reactors.txt | `[reactor r0]` | r | reactors |
| items.txt | `[item i0]` | i | equipment |
| squads.txt | `[squad s0]` | s | squads |
| objectives.txt | `[objective ob0]` | ob | objectives |
| animations.txt | `[animation a0]` | a | animated objects |
| effects.txt | `[effect fx0]` | fx | weapon effects |
| sounds.txt | `[sound snd0]` | snd | audio triggers |
| starts.txt | `[start st0]` | st | multiplayer start points |
| mission.txt | `[briefing main]`, `[mission_data m0]` | — | mission data + TXT |

**Keys** (format 1, 2026-12-10):
- **Decoded fields** get named keys, taken from DESIGN §4.2–4.4:
  - `pos = x y z` for every record that has a position
  - unit stats, `type`, `name`, `squad`, `facing`
  - trigger `type`, `enables`, `activates`, radius, counts
  - reactor `type`, `sound`, trap and reinforcement fields
  - objective `importance`, `kind`, `goal`, `result`, `who`,
    `experience`
  - canister `type`
  - the vehicle basics
- Numbered types are written as words (for example `type =
  chaos_cultist`, `type = button`); unknown numbers stay numbers.
- **Links are IDs:**
  - a trigger's `enables = r2 r5` names reactors
  - a unit's `ranged_weapon`, `clip`, `equipment` and `melee_weapon`
    name items (`i5`), with `none` for an empty slot
  - a reactor's `trap_weapon` names an item
- **Squares:**
  - `covers` (the 27 squares a unit or vehicle fills) and `alt_start`
    are written as `x,y,z` tokens, `-` = empty
  - the blocking bits are written as 8-digit hex numbers
  - these can probably be worked out by the game, and should be
    dropped once that is confirmed
- **Not decoded yet:** `raw_XXXX = <hex>` holds the bytes from record
  offset XXXX (hex) up to the next named key. Runs of 8 or more equal
  bytes are written `00*60`.
  - Items, squads, animated objects and sound triggers now have named
    fields from the editor's own save code (DESIGN §4.4). Small gaps
    between fields stay raw.
  - The mission block (`mission.txt`, `[mission_data m0]`) is decoded:
    `title`, `editor_briefing` lines (the editor's own, possibly stale
    copy of the briefing), `allow_*` yes/no flags for each squad, hero
    and vehicle, `ultramarine_perspective`, `turn_limit`,
    `secure_area`, `must_leave_map`. If the briefing copy cannot be
    written back exactly as lines (map 15), it is kept as
    `editor_briefing_hex`.
  - Multiplayer start records (`starts.txt`): 5 bytes after `pos`
    stay raw; across all 46 of them only 4 bytes are not 0 or 0xFF.
  - `queue` (animations, spells, effects) and `extra` (effects) hold
    the old command-queue bytes.
- A field whose value could not be written back exactly would be
  `<key>_hex`. None occur in the 15 campaign maps.
- `raw_XXXX`, `_hex` and `_leftover` keys keep the original bytes. The
  client may ignore them unless a feature needs one decoded.
- **Leftover bytes in texts:** the old editor sometimes left old text in
  a buffer after the end mark (e.g. a name buffer holding `Amon`, the end
  mark, then the tail of an older longer name). The game ignores these
  bytes. The text is written normally and the leftover goes in
  `<key>_leftover = <hex>` (bytes after the end mark). Found in all 15 maps: 365 unit names, 50 reactor
  messages, 32 reactor sounds, 1 editor briefing (map 15). A rebuilt
  client can ignore `_leftover` keys.
- **Texts** from `ChapterNN.TXT`:
  - each message reactor gets its `message` line(s), in order
  - each objective gets its `message`
  - the briefing goes in `mission.txt` as `line =` keys
- **Common header:** every map-object record (units, vehicles,
  canisters, triggers, reactors, objectives, animated objects, sound
  triggers) starts with the same 64 bytes. Named keys: `pos`,
  `direction` (n … nw), `class`, `animation_id`, `animation_group`
  (units keep their older name `facing` for byte 4; since 2026-12-11
  their byte 8 is `animation_id`, as in the other records). Bytes
  0x34 = 2 and 0x3C = 50 in every record are still raw
  **[meaning unverified]**.
- **Units, more named keys (2026-12-11):** `class`, `animation_group`,
  `animation_state`, `armour_type` (power, terminator, bloodthirster,
  daemonic_aura, primitive, horror), `armour_rating`,
  `spells_affecting`, `known_spells` (spell numbers, `-` = empty),
  `reinforce_level_low/medium/high`, `reinforce_chance_low/medium/high`
  and `extra_animation_id` (-1 = none). See DESIGN §4.3. Still raw in
  units:
  - `raw_0328 = ff*800 0000`: a table of 200 entries the game empties
    when it creates a unit and fills during play; empty in every map
  - three bytes whose meaning is unknown (0x150, 0x19F, 0x321)
  - padding that is the same in every unit
- **Squad `units`** is five slots in order, `-` = empty slot, e.g.
  `units = - - u13 - -`.

Dropped from the old header (the game can work them out): squad and
vehicle counts, the save stamp at 0x30, the editor cursor and view
block.

Record counts, map 1: 58 units, 3 canisters, 20 triggers, 26
reactors, 507 items, 16 squads, 1 objective, 19 animations, 10 sounds,
4 starts.

## 9. Art

**Decided (user, 2026-12-10):** 256-colour (indexed) PNGs, **grouped
into one sheet image per art bank** (changed the same day from one file
per frame: too many files). Each tile names its sheet (`image`), where
it sits on the sheet (`rect = x y width height`) and its draw offset
(`offset`). The palette is stored in each PNG; the transparent
colour is marked in the PNG as well.

The palette is `Pic\wh40k.pcx`. For transparency the
converter picked a palette index that no picture in the tileset uses
(map 1: 219 indexes used, so 255 is free), writes it into each PNG's
`tRNS` chunk, and records it as `transparent_index` in `tileset.txt`.
Path: `tilesets/<set>/images/<bank>.png`.

**Sheet layout:** frames are placed in frame order, left to right, with a
1-pixel transparent gap, starting a new row when the next frame would go
past 1,024 pixels (a sheet is wider only if one frame is wider). Rows are
as tall as their tallest frame. Map 1: 90 sheets, 3.6 MB, largest
1,024 × 1,679.

Transparent colour index is 255 in every tileset except maps 6 and 7,
whose art uses 255, so 0 is used there.

**Zoom (open):** the original seems to have one picture per frame and
shrink it when zoomed out (the manual's 100/50/25% views; the editor
divides positions by the zoom level). No smaller copies of the art were
found. How the pixels are shrunk has not been read from the code
**[unverified]**.

## 10. How the data was made and checked

The data was made by a converter (Python, kept outside this repo) from
the user's install, 2026-12-10 and 2026-12-11. What was checked:

- **Art slots:** every square's four slots, rebuilt from `terrain.txt`
  plus expanded objects, match the original's in-use slots: 364,000 of
  364,000 on every map.
- **Records:** every map's records rebuild to the original bytes
  (114,488 to 222,300 bytes per map), and every `ChapterNN.TXT` too.
- **Drawing:** each map was drawn from the original and from the new
  files; the two pictures were byte-identical on all 15 maps. Later a
  fingerprint replaced the picture: the list of every picture drawn, in
  drawing order, with its position and a SHA-256 of its pixels. Original
  and new match on all 15 maps (18,489 to 31,082 pictures). The values
  are in `../data/logs/chapterNN.fingerprint.txt`; the client's own
  drawing list can be checked against them.
- **Derived values:** the cut-away rule recalculated from the new files
  matches the saved values (613,005 of 613,010 squares).
- Sizes: 15 tilesets of 1,664 to 2,965 tiles and 81 to 187 types
  (59 MB); maps 19 MB.
