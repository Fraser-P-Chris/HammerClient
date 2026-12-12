# DATA.md — the converted data the client reads (format 1)

The client reads only `../data`
(`C:\Users\Chris Fraser\Documents\projects\data`). This file says what
is in it and what every key means. How the original stores the same
values, byte by byte: `ORIGINAL.md`. Why the format looks like this:
`CLIENT.md` §1.

Everything in `../data` comes from the user's own copy and stays
private. Each converted file starts with comments naming its source and
explaining its keys.

Status: all 15 campaign maps and 15 multiplayer maps are converted and
checked (§9).

---

## 1. Goals of the format

1. **Readable text** that a person can open, read and compare (diff).
2. **Grids where data is a grid**, written as rows of short codes.
3. **Store only what a designer decides.** Anything the game can work
   out is calculated at load (`CLIENT.md` §4.6).
4. **Names and IDs, not positions in lists.** A trigger names the
   reactor it fires by ID.
5. **Versioned.** Every file starts with `format = 1`.
6. **Easy to read in any language.** No library beyond splitting lines;
   the client has its own small reader with line-numbered errors.

## 2. Folder layout and text syntax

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
  multimaps/             15 multiplayer maps, same layout (not used yet)
  tilesets/map01/ … map15/
    tileset.txt          tile types: picture, properties, damage, parts
    images/<bank>.png    one sheet per art bank
  tiles/
    tile_types.txt       all tile and object types (from Defs.dat)
    occlusion.txt        62 square offsets (from occlusio.lis; use unverified)
  shared/                art every map uses: can, man_shadow, specials,
                         token (.png sheet + .txt frame list)
  animation/             anim_NNN.png + anim_NNN.txt per group,
                         animations.txt (§6)
  rules/                 game.txt, weapons.txt, powers.txt, vehicles.txt,
                         squad_weapons.txt, armoury.txt,
                         random_characters.txt, experience.txt,
                         ai_weights.txt, random_ai.txt, names.txt,
                         sounds.txt, animations.txt,
                         animated_objects.txt, weapon_positions.txt,
                         destroy.txt, colour_cycles.txt,
                         minimap_colours.txt
  text/                  interface.txt, briefings.txt, encyclopedia.txt,
                         credits.txt
  sounds/                every sound as 16-bit PCM WAV + sounds.txt
  video/                 cutscenes as WebM + video.txt
  menus/                 menu art (.png + .txt) and the old .mnu layouts
  fonts/                 font art (.png + .txt) and the old .fnt files
  cursors/               cursor art and the original .ani cursors
  pictures/              title pictures (PNG)
  settings/keymap.txt    the original key block, raw (not used)
  logs/                  converter logs and map fingerprints
```

**Text syntax** (user, 2026-12-10). Two kinds of block, nothing else.

Record blocks:

```
# comment
format = 1

[unit sgt_1]
name = Example
pos = 41 33 0
```

- `[kind id]` starts a block; `key = value` lines follow.
- Lists are space-separated.
- The value is everything after `= `, exactly, including trailing
  spaces; `key =` alone is an empty value.
- A key may repeat; each line is one more value. Multi-line texts use
  this (`message = …`, `line = …`).

Grid blocks:

```
[grid level 0]
aa.... aaTq.. ab..b3 ab.... ......
```

- One line per row (y), one cell per square (x), single spaces between.
- Grids are never cropped: full size, every cell the same width.

## 3. Map, terrain and objects

**`map.txt`:** name, size, play area, tileset name, version.

**Play area.** Maps are 130 × 100 squares × 7 levels (0–6); smaller
maps leave the rest empty. The play area (`play_from` = first
column/row, `play_to` = last column/row, both included **[data:
`play_to = 129 99` on the 130 × 100 map]**) is where the view and
cursor may go. Areas in
the 15 maps: 78 × 60, 104 × 80 or 130 × 100. Art also lies outside it
(border scenery the player never reaches; in-game effect
**unverified**). Level 0 has a floor on every square.

**`terrain.txt`:** `[grid level 0]` … `[grid level 6]`, always all 7,
each 130 × 100. Each cell is 6 characters: floor (1–2), left wall
(3–4), right wall (5–6). `..` = nothing on that layer; `......` = empty
square. The same code may mean different tiles in different layers.
A row is 909 characters; the file about 640 KB.

**`objects.txt`:**

```
[object o1]
tile = big_tree
pos = 40 22 0
```

- A multi-square object is one block: its anchor part (the lowest
  frame number in the ring). Place the others by following each tile's
  `next_part` (tile, dx dy dz) until it returns to the anchor.
- `expand = no`: "this square only". Used where a ring is broken in
  the original (map 12: 105 objects; no other map).
- A damaged object is stored with its damaged picture's tile.
- Map 1: 3,871 objects; 293 multi-square objects cover 2,862 squares.

**Slopes.** A floor's `slope` says which corners of its square are one
level (48 px) higher, as seen on screen: `n` the bottom (front) corner,
`e` the left, `s` the top (back), `w` the right; `ne`/`se`/`sw`/`nw` the
two corners on either side (`ne` = left and bottom). `inverted` lifts
every corner except the one the opposite direction lifts (inverted `n`
= all but the top) **[data: matches 861 of 884 sloped pictures; the
front corner only measurable on hills]**. 10 pictures in map 15
(`h_starz`/`h_bridg` 025–029) match a different slope: unexplained. How
the game uses slopes for movement or sight is **unverified**.

## 4. Tilesets and tile types

**`tileset.txt`.** File keys `format`, `title`, `transparent_index`.
Then terrain types, then tiles:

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

**`[type N]`** (N = the old `Defs.dat` entry; only types the tileset
uses are written; `tiles/tile_types.txt` has all 756):
- `flags`: any of `transparent` (does not cover lower floors,
  `CLIENT.md` §4.5), `notenterable`, `icon`, `inverted` (slope), `window`.
- `move_cost` (0–15): how it combines with walk/run AP is **unverified**.
- `protection` (0–63): the strength of a wall or object, used against
  penetration rolls (`RULES.md` §5.3, §8.3).
- `visibility` (0–15; 15 by default).
- `slope` (§3).
- Types 200–699 on a wall or object set an old flag the game rebuilds
  at mission start; meaning **unverified**.

**Blocking grids** (`blocks_move`, `blocks_sight`): the 27 small cells
of a square. Three rows (north: NW N NE; middle: W M E; south: SW S
SE); each row has three groups of 3 characters (bottom, middle, top
height). `X` = blocked.

**`[tile NAME]`** = one picture. Name = old bank name + 3-digit frame
number (bank position added if a bank name appears twice in the set).
- `layer`: floor, wall_left, wall_right or object
- `code`: floor and wall layers only (used in `terrain.txt`)
- `image`: the bank's sheet, or `none` if the frame has no pixels
- `rect`: x y width height on the sheet
- `offset`: from the square's anchor to the picture's top-left
  (`CLIENT.md` §4.2)
- `type`: a `[type N]`. A frame with no rule gets type 0
  (**unverified** default)
- `kind`: the old `.asn` TYPE number, meaning **unverified**
- `damaged`: the tile shown when damaged. `damaged = frame N` when the
  rule names a frame the bank lacks (402 tiles in maps 1, 7, 8, 9, 10,
  12; N = 254 in 399): treat as "no damaged picture" (meaning of 254
  **unverified**)
- `destroy`: the raw DESTROY number, meaning **unverified**
- `next_part`: next part of a multi-square object (tile dx dy dz)

Map 1's tileset: 2,808 tiles, 143 types, about 390 KB.

## 5. Art, palette, transparency

- 256-colour PNG sheets, one per art bank: frames in frame order, left
  to right, 1-pixel transparent gap, a new row past 1,024 pixels (wider
  only if one frame is wider). Rows as tall as their tallest frame.
- The palette is the original's `Pic\wh40k.pcx` (its last 768 bytes);
  every map picture uses it and each PNG holds it.
- **Transparent colour:** an index no picture in the tileset uses,
  written in the PNG's `tRNS` chunk and as `transparent_index`: 255
  everywhere except maps 6 and 7 (0).
- `shared/`: `can` (canisters, 301 frames), `token` (mission markers,
  7 frames), `man_shadow`, `specials` (editor markers), each `.png` +
  `.txt` frame list (place on the sheet, drawing offset). `specials`
  frames by look **[data]**: 0 green 3D cursor (box over a square,
  offset like a floor's: its bottom is the floor diamond's), 1 a box
  outline, 2–17 floor outlines (flat and sloped), 18–19 more outlines,
  20–34 and 48–51 coloured cursors with icons (probably the action
  cursors, **unverified**), 35–47 small red shapes. Which frame the
  original shows when is **unverified**.
- `menus/`, `fonts/`, `cursors/`: same sheet + frame list format. The
  `.mnu`/`.mni` menu layouts and `.fnt` font descriptions are copied
  unchanged for now. `Cursors.cur` is a sprite bank (38 frames), not a
  Windows cursor; `cursors/*.ani` are standard Windows animated cursors.
- `pictures/`: the PCX title pictures as PNGs (640×480, 800×600,
  1024×768), nothing see-through.
- Colour cycles (`rules/colour_cycles.txt`): up to 10 palette ranges
  (start colour, end colour, active, timer, timer step) rotated over
  time for water, lava and lights.

## 6. Animation

`animation/anim_NNN.png` + `anim_NNN.txt` per **group**, and
`animations.txt` listing the groups and what uses them. Each `.txt`
lists sequences (the 4 keys, action/weapon/second weapon by name,
facing, frames, steps) and frames (place on the sheet, drawing offset).
188,286 frames, 23,263 sequences in all.

**Looking up a sequence:** by (group, A, W, D, M), exact match on all
four keys **[code FUN_004f2410]**.
- **Group** = the record's `animation_group`.
- **A = action**, numbered as the 36 columns of
  `rules/animations.txt` (0 none, 1 anim, 2 walk, … 15 crouch … 33
  shoot, 34 death, 35 fromwarp). Each group has only the actions that
  fit it.
- **D = facing + 1**: 1 = up the screen, then clockwise (3 right, 5
  down, 7 left; 2, 4, 6, 8 the 2:1 diagonals).
- **W and M for characters** **[code FUN_0044f1a0; data: all 878
  characters in the 30 maps have their sequence]**. Take the
  `weapon_def` of the unit's `ranged_weapon` and `melee_weapon` items;
  master-crafted and named weapons count as their plain weapon (42→5,
  43→6, 44→8, 45→0, 46→1, 47→2, 48→21, 49→24, 50/52→25, 51/53→26,
  55→54).
  - W = ranged weapon + 1; 0 if empty; always 0 for the Flamer of
    Tzeentch. If the melee weapon is 23 (Lightning Claws), 29 (Hell
    Blade) or 41 (Thunder Hammer and Storm Shield), W = that + 1.
  - M = melee weapon + 13; 0 if either hand is empty; always 0 for
    tactical, devastator, Chaos marine and cultist.
  - Stand still with `stand`, or `walk` for groups without it
    (terminators, cultists, daemons).
- For other actions (vehicle shots, explosions, projectiles, smoke,
  spell effects) W and M mean something else **unverified**.
- **Steps:** per frame, the first two numbers are the screen movement
  in pixels; the third is +4/−4 in walks, meaning **unverified**.

**Groups** **[data]**: 1 tactical, 3 assault, 5 devastator, 6
terminator, 8 apothecary, 9 techmarine, 10 chaplain, 11 librarian, 12
captain, 13 Chaos marine, 14 Chaos lord, 15 Chaos chaplain, 16
sorcerer, 17 Chaos terminator, 18 Khorne Berzerker, 20 Bloodletter, 21
Flesh Hound, 23 Flamer, 24 Pink Horror, 25 Blue Horror, 26 cultist, 198
Bloodthirster, 217 Lord of Change; vehicles (below) 27–197; 234–250
animated objects; 422–503 map effects. Groups 2, 4, 7 are in no map
(probably the second animation of tactical/assault/devastator/terminator,
`extra_animation_id`, **unverified**).

**Vehicles are drawn in parts** **[code FUN_004abe40; data]**:
- Parts: height 1 → 9, 2 → 14, 3 → 19.
- Part k is group `animation_group` + k, keys walk / 0 / D / 0, drawn
  on the k-th square of `covers`.
- A turret (`turret_group`, 0 = none) is a second set of parts on the
  same squares: group turret + k, keys anim / 0 / turret direction + 1
  / 0.
- Destroyed: action death instead, standing near its end (frame total
  − 2, **unverified**).
- Group runs of 19: 27 Rhino, 46 Predator, 65 Predator turret, 84 Land
  Speeder, 103 Dreadnought, 122 Chaos Rhino, 141 Chaos Predator, 160
  Chaos Predator turret, 179 Chaos Dreadnought. Many parts are 1 × 1
  placeholders.
- A Dreadnought fielded as a unit uses 19 parts with keys walk / W / D
  / M.

**Map effects and animated objects:** group `animation_group`, keys
anim / 0 / 1 / 0, from frame 0 (group 418 starts on a random frame).
Item drops and boxes from broken objects are made the same way.

**Canisters are not animations:** one frame of `shared/can`, frame =
`animation_group`, on the canister's square (§7 canisters).

**Mission-marker tokens** (`shared/token`: 0 dice, 1 target, 2 light
bulb, 3 traffic light, 4 switch box, 5 chequered flag, 6 green floor
outline): exit → 5, start → 3, reactor → 2, objective → 1, trigger → 4.
The game probably shows them only in the editor **unverified**.

## 7. Mission records

One file per kind, **always written, even when empty**. Each record is
one block; its ID is a prefix plus its position in the old list, so
links read straight across.

| File | Block | ID |
|---|---|---|
| units.txt | `[unit u0]` | u |
| vehicles.txt | `[vehicle v0]` | v |
| spells.txt | `[spell sp0]` | sp (active powers; none in map files) |
| canisters.txt | `[canister c0]` | c |
| triggers.txt | `[trigger t0]` | t |
| reactors.txt | `[reactor r0]` | r |
| items.txt | `[item i0]` | i |
| squads.txt | `[squad s0]` | s |
| objectives.txt | `[objective ob0]` | ob |
| animations.txt | `[animation a0]` | a (animated objects and map effects) |
| effects.txt | `[effect fx0]` | fx (weapons in flight; 0 in every map) |
| sounds.txt | `[sound snd0]` | snd (ambient sound markers) |
| starts.txt | `[start st0]` | st (multiplayer) |
| mission.txt | `[briefing main]`, `[mission_data m0]` | — |

**Key names.** These key names were recorded from the converter's
output before (2026-12-10/11): `pos`, `direction`, `facing`, `class`,
`animation_id`, `animation_group`, `animation_state`, `type`, `name`,
`squad`, `enables`, `activates`, `radius`, `ranged_weapon`, `clip`,
`equipment`, `melee_weapon`, `trap_weapon`, `covers`, `alt_start`,
`armour_type`, `armour_rating`, `spells_affecting`, `known_spells`,
`reinforce_level_*`, `reinforce_chance_*`, `extra_animation_id`,
`character_trigger`, `min_enemies`, `units`, `reactor`, `enabled`,
`message`, `record_message`, `sound`, `premade_squad`,
`premade_vehicle`, `holder_index`, `holder_kind`, `weapon_def`,
`key_trigger`, `item_trigger`, `status`, `from_unit`,
`ultra_equipment`, `body_type`, `which`, `importance`, `kind`, `goal`,
`result`, `who`, `experience`, `line`, `title`, `editor_briefing`,
`allow_*`, `ultramarine_perspective`, `turn_limit`, `secure_area`,
`must_leave_map`, `queue`, `extra`. **The other key names in §7.3–7.12
were written from the field descriptions while `../data` was not at
hand (2026-12-12): check them against the files and correct them here**
(`FEATURES.md` open list).

Map 1: 58 units, 3 canisters, 20 triggers, 26 reactors, 507 items, 16
squads, 1 objective, 19 animations, 10 sounds, 4 starts. Ranges over
the 15 maps: 41–64 units, 11–114 triggers, 26–124 reactors, 480–928
items. Multiplayer maps have no units or squads.

### 7.1 Keys common to all files

- Numbered types are written as words (`type = chaos_cultist`); unknown
  numbers stay numbers.
- Links are IDs (`enables = r2 r5`, `ranged_weapon = i5`); `none` =
  empty.
- **"None" in old numbers:** 255 and 65535 both mean none
  (`character_trigger`, an item's `holder_index`).
- Records that have a place share: `pos = x y z`, `direction` (n, ne,
  e, se, s, sw, w, nw; units call it `facing`), `class` (0 unit, 1
  vehicle, 3 canister, 4 reactor, 5 trigger, 7 objective, 9 animated
  object, 13 sound), `animation_id`, `animation_group`.
- `covers` (the squares a unit or vehicle fills) and `alt_start`:
  `x,y,z` tokens, `-` = empty. Blocking bits: 8-digit hex. These can
  probably be worked out, and should be dropped once confirmed.
- `raw_XXXX = <hex>`: undecoded bytes from record offset XXXX up to the
  next named key (layouts in `ORIGINAL.md`). Runs of 8+ equal bytes are
  written `00*60`. `<key>_hex`: a value that couldn't be written back
  exactly (none in the campaign maps). `<key>_leftover`: old text left
  after a text's end mark (365 unit names, 50 reactor messages, 32
  reactor sounds, 1 briefing); the game ignores it. The client may
  ignore all of these.
- `queue` (animations, spells, effects) and `extra` (effects): old
  command-queue bytes for things in motion.

### 7.2 Character types

One table for every numbering of the same unit **[code WH40K_TD
FUN_0040e000 and the 23 new-character functions; data]**.

| Unit `type` (no.) | Squad type | `random_characters.txt` group | Armour | Anim group |
|---|---|---|---|---|
| 0 deleted (22 in the maps) | — | — | — | — |
| 1 tactical_marine | 2 | marine | power | 1 |
| 2 assault_marine | 3 | marine | power | 3 |
| 3 devastator_marine | 4 | marine | power | 5 |
| 4 terminator | 1 | marine | terminator | 6 |
| 5 apothecary | 7 | apothecary | power | 8 |
| 6 techmarine | 6 | techmarine | power | 9 |
| 7 chaplain | 8 | marine_chaplain | power | 10 |
| 8 librarian | 5 | librarian | power | 11 |
| 9 captain | 9 | marine_captain | power | 12 |
| 10 chaos_space_marine | 10 | chaos_marine | power | 13 |
| 11 chaos_lord | 13 | chaos_lord | power | 14 |
| 12 chaos_chaplain | 14 | chaos_chaplain | power | 15 |
| 13 chaos_sorcerer | 15 | sorcerer | power | 16 |
| 14 chaos_terminator | 12 | chaos_terminator | terminator | 17 |
| 15 khorne_berzerker | 11 | khorne_berzerker | power | 18 |
| 16 bloodthirster | 16 | bloodthirster | bloodthirster | 198 |
| 17 bloodletter | 17 | bloodletter | daemonic_aura | 20 |
| 18 flesh_hound | 18 | flesh_hound | daemonic_aura | 21 |
| 19 lord_of_change | 19 | lord_of_change | daemonic_aura | 217 |
| 20 flamer_of_tzeentch | 20 | flamer | daemonic_aura | 23 |
| 21 pink_horror | 21 | pink_horror | horror | 24 |
| 22 blue_horror (in no map; name **unverified**) | 23 (**unverified**) | blue_horror | horror | 25 |
| 23 chaos_cultist | 22 | chaos_cultist | primitive | 26 |

The first column is the `type` word in `units.txt` **[data: checked
against all 15 campaign maps]**. Types 1–9 are Ultramarines (names from `rules/names.txt` Ultramarine
list), 10–23 Chaos. Daemons are 16–22.

**Armour rating** by armour type: power 40, terminator 110,
bloodthirster 110, daemonic aura 30, primitive 10, horror 0. Terminator
and bloodthirster armour have two protection values of 60, the others
one **[code WH40K_TD FUN_0040B090; all 895 units match]**.

### 7.3 `units.txt`

- `type` (§7.2), `name`, `squad`, `facing`, `pos`.
- Stats: `weapon_skill`, `ballistic_skill`, `max_health`, `health`,
  `leadership`, `toughness`, `strength`, `max_action_points`,
  `action_points`, `initiative`, `attacks`, `rank` (0–3), `experience`,
  `kill_experience`, `terminator_honours`, `fear_radius`,
  `terror_radius`, `jump_fuel`.
- Equipment: `ranged_weapon`, `clip`, `melee_weapon` and 12
  `equipment` slots (item IDs, `none`). A few units name items past the
  end of the list (map 3 `u29`, `u30`; map 12 `u55`, `u57`): treat as
  none.
- `armour_type`, `armour_rating`.
- `spells_affecting`, `known_spells` (power numbers, `-` = empty).
- `squad_place` (place in the squad), `character_trigger` (trigger ID).
- `facing` is a number, 0–7 (0 = up the screen, clockwise) **[data]**.
- `reinforce_level_low/medium/high`, `reinforce_chance_low/medium/high`
  (%): per-difficulty level and chance to appear.
- `alt_start`: an alternative start square.
- `covers`: the unit's square and the one above it; a big daemon covers
  x−1…x+1, y−1…y+1, z…z+2. Blocking bits: `00402000 00002010` for 859
  of 892 units; 33 have other values, meaning **unverified**.
- `animation_group` (fixed per type, §7.2), `animation_state` (0 in 816
  of 895), `animation_id` and `extra_animation_id` (made again at load;
  saved values don't matter).
- `colour_translation` (0 or 255).
- Still raw: `raw_0328` (a 200-entry table the game fills in play; empty
  in every map), three unknown bytes (0x150: 60 in all 36 Chaos
  Terminators; 0x19F: 0–5; 0x321: 0/1/2/5/6/7), padding.
- Placed units don't always stay inside `random_characters.txt` ranges
  (map 1 cultists have Toughness 27–35; the table says 5–15). Map
  designers set stats by hand.
- Units stand in squares whose objects block up to 9 of 27 small cells,
  never all 27.

### 7.4 `squads.txt`

- `type`: squad type (§7.2). Every squad holds one character type.
- `units`: five slots, `-` = empty (`units = - - u13 - -`). Every
  listed unit has this squad as its `squad`.
- `reactor`: the premade-reinforcement reactor whose `premade_squad` is
  this squad (all 269 squads, both ways).
- Every campaign map has 8–20 Chaos squads besides 1–8 Ultramarine ones.

### 7.5 `vehicles.txt`

- `type`: 1 Ultramarine Rhino, 2 Predator, 3 Land Speeder, 4
  Dreadnought, 5 Chaos Rhino, 6 Chaos Predator, 7 Chaos Dreadnought.
- Stats (BS, WS, S, T, Ld, max AP, AP), `out_of_control`,
  `kill_experience`, `reinforcement` (reactor ID).
- 4 weapons and their ammo: item IDs (weapon items held by no one,
  clip linked).
- `height` (parts to draw, §6), armour per side for hull, tracks,
  turret and Dreadnought legs, body, right arm, left arm; `turret_group`,
  `turret_direction` (4 without a turret), passengers (10 unit slots),
  `passenger_room` (10 in 8 of 10; 0 in map 11's Dreadnoughts).
- Template values (stats, armour, turret group, height) come from
  `rules/vehicles.txt`. Rebuilding each of the 10 vehicles from its
  template gives every byte back except 8.
- `covers`: the 3 × 3 squares around `pos` (bottom middle), 3 levels
  high. Sight and move bits are the same in all 10: the 7 × 7 × 7 small
  cells around the middle of the square above `pos`.
- At most 4 vehicles in a map. Map 10's Chaos Predator `v3` stands at
  level 2 with nothing under it; what the game does is **unverified**.

### 7.6 `items.txt`

- `type`: deleted, weapon, grenade, medipack, scanner, gene_seed, clip,
  key_7 … key_10.
- `holder_index` + `holder_kind` (unit, vehicle, canister).
- `weapon_def`: the `rules/weapons.txt` entry.
- `shots_left`, `clip_weapon` (the weapon this clip is in),
  `current_clip`, `second_clip`, `combi_weapon`.
- `item_trigger`, `key_trigger`, `status`, `delay`, `from_unit`
  (gene-seed), `ultra_equipment` (1 for most, 0 for 527 weapons and 65
  clips; meaning **unverified**).
- Clips hold the clip size of the first weapon using that ammo;
  missiles hold 5.
- **Item picture** (frame of `shared/can`) **[code FUN_00425460]**:
  weapon → weapon + 55 (or the weapon number when `ultra_equipment` ≠
  0); grenade and clip → ammo type + 109 (**unverified**); medipack 143;
  scanner 144; keys 7 → **unverified**, 8 → 180, 9 → 179, 10 → 178.
  Gene-seed has none.

### 7.7 `canisters.txt`

- `type`: single item, dead body, box, pile. `body_type`.
- **Picture** = frame `animation_group` of `shared/can`; d = facing
  **[code FUN_0040ABB0; all 135 canisters]**:
  - single item: the item's picture; with 2+ items it becomes a pile;
  - pile: 1 item → single item again; 2–3 → frame 147; 4+ → 148;
  - dead body: 159 + 8 × body type + d for body types 0–2, else 157 +
    8 × body type + d;
  - box: 149 + d.
- A dying character leaves a dead-body canister, frame 159.
- In the data: a single item's `body_type` is its `weapon_def` (or 64
  for a key); boxes 149; no map has a pile.

### 7.8 `triggers.txt`

- `type`: proximity, turn, character, min_enemies, key, button,
  destroy_object (410 of 698 are destroy_object).
- `enables`, `activates`: reactor IDs (at most 24).
- `single_use`, `line_of_sight`, `radius`, `max_count` /
  `current_count` (turn triggers count down), `character_kind`
  (proximity, death, first hit; order **unverified**), `min_enemies` /
  `max_enemies`, `key_colour` (red, green, blue; order **unverified**).
- A **character** trigger names its unit's number in `min_enemies` (35
  of 35); the unit's `character_trigger` usually names the trigger back
  (22 of 35). Which one the game reads is **unverified**.
- A **key** trigger's key is an item whose `key_trigger` names it.
- Usual values: proximity single use, line of sight, radius 1–4; button
  not single use; destroy_object single use.
- Leftovers in map 5: unit `u26` names deleted trigger `t62`; trigger
  `t54` watches deleted unit `u35`.

### 7.9 `reactors.txt`

- `enabled`, `type`: door_lock, trap, information,
  premade_reinforcement, generic_reinforcement; 8 reactors of type 6
  are unnamed **unknown**.
- Trap: `trap_weapon` (an item of its own, held by no one; no two traps
  share one), `auto_target`, `one_shot_per_turn`, `has_shot`, facing (8
  = fires at its own square).
- `message` lines: the in-game text (from `ChapterNN.TXT`; at most 169
  characters; 2 are empty). `record_message`: the copy kept in the
  record. `sound` (`NO FILE` = none).
- `premade_squad`, `premade_vehicle`; generic reinforcement
  `squad_type`, `level`, `ai_type` (usually squad type 22, AI 5).
- A square holds at most one reactor.

### 7.10 `objectives.txt`

- `importance`: primary, secondary. `kind`: square, unit, map object,
  item. `goal`: get to, kill/destroy, manipulate, pick up.
  `result`: instant victory, instant defeat, one goal met. `who`:
  anyone, techmarine, apothecary, chaplain.
- `which` (1 left wall, 2 right wall, 3 centre object), `ap_needed`,
  `radius`, `experience`, `alt_destroy` + its experience.
- What it is about: a unit → its number (byte 0x5E) and `pos` = its
  square; an item → item number and `pos` = its canister's square; a
  map object → `which` on `pos`; a square → `pos` and `radius`. Whether
  the game follows the unit or `pos` when it moves is **unverified**.
- `message`: in-game text from `ChapterNN.TXT`; two 256-byte texts in
  the record are the editor's copies.
- Maps 3 and 12 have no objective; both set `secure_area = yes`.

### 7.11 `mission.txt`

- `[briefing main]`: `line =` keys, the briefing the game shows (at most
  248 characters a line).
- `[mission_data m0]`: `title` (empty in all 15), `editor_briefing`
  (the editor's own, possibly stale copy; don't show it),
  `allow_*` flags for Terminators, Tactical, Devastator, Assault,
  Captain, Chaplain, Apothecary, Techmarine, Librarian and 3 vehicles,
  `ultramarine_perspective`, `turn_limit` (0 in all 15),
  `secure_area`, `must_leave_map`.
- The `allow_*` hero flags match the heroes in the map exactly and what
  mission select offers **[game 2026-12-10]**: mission 3 Librarian, 8
  adds Techmarine and Apothecary, 14 Chaplain, 15 Captain. Map 1 allows
  only the Tactical Squad; map 15 everything except vehicles.

### 7.12 `animations.txt`, `sounds.txt`, `starts.txt`

- Animations: `animated_type`, 8 animation IDs, 8 covered squares, 8
  sight and move words, `visibility`, `protection`, `min_delay` and
  `delay_range` (ms).
- Sounds (ambient markers): `trigger_type`, `line_of_sight`, `radius`,
  `wave` (file name), `volume`, `sound_id`, `min_interval` /
  `max_interval`, `audio_type`, `constant_volume`, `x y z`. Some values
  look like run-time state **unverified**.
- Starts: `pos`; 5 bytes stay raw.

## 8. Rules, text, sounds, video

- `rules/*.txt`: the game's rule files with a named key for every
  value; each file's first comment names its source. Where the original
  file's comments and its values disagree, the values are what the game
  loaded. Notes on reading them: `ORIGINAL.md` §5.
- `text/interface.txt`: interface text by number. 83 numbers appear
  twice in the original, 35 with different text; which wins is
  **unverified**. The last names in the name lists are `Volcanu` and
  `Xizi` in the game (a reader quirk), not `Volcanus` and `Xizil`.
- `sounds/`: 997 sounds as 16-bit PCM WAV under their own names, plus
  `sounds.txt` (origin, original format, channels, rate, length). Our
  ADPCM decoding matches Windows' own decoder for all 889 ADPCM sounds.
- `video/`: 13 cutscenes as WebM (VP9 + Opus), every frame at its
  original time (about 14 frames per second), 640×480 (`LOGOS`) or
  640×320; `video.txt` lists them.
- `settings/keymap.txt`: raw bytes, not used.

## 9. How the data was made and checked

The converter (Python, outside this repo) ran on 2026-12-10 and
2026-12-11.

- **Art slots:** every square's four slots, rebuilt from `terrain.txt`
  plus expanded objects, match the original's in-use slots (364,000 of
  364,000 per map).
- **Records:** every map's records rebuild to the original bytes, and
  every `ChapterNN.TXT` too.
- **Drawing:** original and converted maps draw byte-identical
  pictures. A fingerprint now replaces the picture: every picture
  drawn, in order, with position and SHA-256 of its pixels (18,489 to
  31,082 pictures per map), in `logs/chapterNN.fingerprint.txt`.
- **Derived values:** the cut-away rule recalculated from the new files
  matches 613,005 of 613,010 saved values.
- Sizes: 15 tilesets of 1,664 to 2,965 tiles and 81 to 187 types
  (59 MB); maps 19 MB.
