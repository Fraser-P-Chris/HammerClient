# ORIGINAL.md — the original game's files (evidence only)

The client never reads these files (`CLIENT.md` §1). This file keeps
what we learned about them as **evidence** for the claims in
`RULES.md`, `DATA.md` and `CLIENT.md`. Open it only to check or extend a
claim.

> **Private.** It quotes numbers and names from the user's own copy of
> the game. Don't publish it.

**Offsets.** All record offsets are **file offsets** (position in the
unpacked file record). In the programs' memory a map object sits 4
bytes later (memory = file + 4); where the code is quoted, the memory
offset is given as "mem +0x…". Function names are Ghidra's
(`FUN_<address>`) in WH40K.exe unless `TD` (WH40K_TD.exe, the Scenario
Builder) is written. Decompiled code itself stays private.

---

## 1. Our copy of the game

- GOG version at `C:\Program Files (x86)\GOG Galaxy\Games\WH40K Chaos
  Gate`, 706 MB, 2,343 files, never changed. Patch notes v1.1/v1.2
  (`Readme12.txt`); whether v1.2 is installed is still open.
- Warhammer 40,000: Chaos Gate (1998, Windows), developer Random Games,
  publisher SSI **[manual]**.
- `WH40K.exe` (1.37 MB, 32-bit): the game. C++ (class names like
  `CScenario`, `CCampaignGame`; source paths `C:\wh40k\Src_Game\*.cpp`
  in the exe). DirectDraw 8-bit with palette cycling, DirectPlay,
  WinMM/ACM sound, Smacker video, WinSock; zlib 1.1.3 built in. No copy
  protection seen **unverified**.
- `WH40K_TD.exe` (930 KB): the Scenario Builder. Same engine code,
  writes the same map format. Its strings give both "War Hammer 40K --
  Scenario Builder" and "WarHammer 40,000 Mission Builder" (UTF-16
  resource at 0x8F8A62); same program.
- GOG adds `ddraw.dll` + `dxcfg.ini` (DirectDraw wrapper), `Galaxy.dll`,
  `steam_api.dll`, ipxwrapper. `SMACKW32.DLL`, `wing32.dll` are
  third-party.
- **Licence** (user, 2026-12-10): the user owns a DRM-free copy and
  holds that the purchase covers reverse engineering; the manual's 1995
  licence names The Learning Company, which no longer exists.

## 2. Other sources

Kept privately outside this repo. Where they and the code or data
disagree, the code and data are what the game does.

| Source | Files | Use |
|---|---|---|
| Manual (user's text copy, 2026-12-11) | `Game-Elements.txt` (units, weapons, powers, vehicles) | Stats reference; the data wins |
| | `UI-Combat.txt` (controls, overwatch, shooting, melee, AP) | How actions work |
| | `UI-Menus.txt` | **Context only** (user's note: the new UI will change) |
| | `Scenario-Builder.txt` | **Context only** (user's note: not every feature will be ported) |
| Fan walkthrough (GameFAQs) | `combat.txt`, `The Space Marines.txt`, `weapons.txt`, `psyker powers.txt`, `enemies.txt`, `vehicles.txt`, `missions.txt` | What a player saw in the shipped game, often with encyclopedia numbers |
| `Manual.pdf` in the install | 40 pages | The original of the text copy |

## 3. File inventory

| Item | What it is | Format | Converted to |
|---|---|---|---|
| `Data\*.dat`, `*.dta` | Rule files (§5) | Text, `value  # field` | `rules/`, `text/` |
| `Data\keymap.dta` | Key block, 218 bytes, written by the game | Binary | `settings/keymap.txt` (raw) |
| `Data\Data.chk` | Data files with checksums (probably for multiplayer) | Text | — |
| `Maps\ChapterNN.MAP` + `.TXT` | 15 campaign maps + mission texts | gzip → binary (§4.1) / text | `maps/` |
| `Maps\temp.MAP` | Editor autosave | same | — |
| `MultiMaps\` | 15 multiplayer maps | same | `multimaps/` |
| `RandomMaps\**\*.smf` | 420 random-map pieces by terrain and mission type; `RandomList.dat`, `RndCharLev.dat`, `RndCharStats.dat` | Text: tile sets, `Begin_Macro`, lines of 5 numbers (meaning **unverified**) | not yet |
| `Sets\*.set` | 23 tile sets (§4.6) | Text | `tilesets/` |
| `Obj\*.obj` | 734 sprite banks (§4.7); `.rec` companions (no reader found) | Binary | `tilesets/`, `shared/` |
| `Assign\*.asn` | 693 frame-rule files (§4.8) | Text | `tilesets/` |
| `Anim\WarHammer.ani` | 417 MB, all unit animation, 188,286 frames | Sprite container | `animation/` |
| `Idx\WarHammer.idx` | 1.8 MB animation index (§4.10) | Binary | `animation/` |
| `Menu\*.mnu`, `*.mni`, `*.obj` | 41 menu layouts + menu art (5,493 frames) | Text + sprite container | `menus/` |
| `Fonts\*.spr`, `*.fnt` | 23 fonts (3,034 frames) | Sprite container + text | `fonts/` |
| `Cursor\Cursors.cur`, `*.ani` | Cursor bank (38 frames, sprite container) + Windows cursors | | `cursors/` |
| `Pic\*.pcx` | 5 pictures; `WH40K.PCX` holds the palette (last 768 bytes) | PCX 8-bit | `pictures/` |
| `SMK\*.smk` | 13 cutscenes, 102 MB | Smacker `SMK2` | `video/` (ffmpeg) |
| `Sounds\wh40k.ds` | 19 MB sound bank (§4.11) | Binary | `sounds/` |
| `Wav\` | 139 loose WAVs (music, speech) | WAV | `sounds/` |
| `Filters\wh40k.flt` | Colour filters ("MyFilter" …): header, count, named filters | Binary, not decoded | not yet |
| `Misc\occlusio.lis` | Count, then 62 lines `x y z` | Text | `tiles/occlusion.txt` |
| `Save_G\` | Saves (`.sav` gzip + `.txt`); the user has 3 | gzip → binary | — (own format) |
| `EquipmentMenuData`, `MainInterfaceData` | Saved menu state | gzip → binary | — |
| `WH40K.PAL` | 1-byte marker that locates the install (Appendix A) | | — |

## 4. Byte layouts

### 4.1 Map file

gzip-compressed; unpacked, in order **[code FUN_0045be10, FUN_0045c060;
TD save FUN_0041e490, load FUN_0041e5e0]**:

| Offset | Size | What |
|---|---|---|
| 0x000 | 52 | Header (below) |
| 0x034 | 128 | Tile-set name, e.g. `map01` |
| 0x0B4 | 80 | Editor cursor state (not used in play) |
| 0x104 | 15 | Editor view: scroll x, y (4+4), overlay (1), viewed level (2), view switches (2), unknown (2) |
| 0x113 | 1,456,000 | Grid: 7 levels × 100 rows × 130 columns × 16 bytes |
| after | 16 | End column, end row, first column, first row (the play area again) |
| after | rest | 14 record sections (§4.3) |

Square (x, y, z) is at `0x113 + 16 × ((z × 100 + y) × 130 + x)`
**[code FUN_00459860 loops the same memory]**. Every map uses the full
grid.

**Header:** 0x00 = 0; 0x04, 0x08 first column x, first row y; 0x0C,
0x10 end column, end row (not included); 0x14 standard Ultramarine
squads (types 1–4); 0x18 other Ultramarine squads (5–9); 0x1C
Ultramarine vehicles; 0x20 = 0; 0x24 version (2 bytes) = 8; 0x26
`WHMAP` (a second accepted signature at 0x52b140); 0x30 random number
0–32766 made at every save. The three counts equal the record counts in
all 15 maps.

### 4.2 Square (16 bytes)

- **Bytes 0–7: four art slots**, 2 bytes each: floor, left wall, right
  wall, object. As a 16-bit number: bits 0–7 bank (position in the
  `.set` list), bits 8–14 frame, **bit 15 = in use**. Only in-use slots
  are drawn; frame 0 is a real picture. Slots without the bit are
  leftovers (9,772 on map 1; every slot pointing past the bank list has
  the bit clear, 17,166 slots in all) — erasing clears only the bit
  **[code TD FUN_0041d290, FUN_004193f0]**. No in-use slot points
  outside the map's own set.
- New blank maps give ground floors a random frame 1–10
  **[code FUN_00459860]**.
- **Byte 8: building blackout**, one bit per number 0–7 (which side or
  player: **unverified**); a clear bit = blacked out; 0xFF = none
  **[code TD FUN_0041b3c0 → FUN_0041b310]**. 0xFF in every square of
  all 31 map files, also in saves; one random-map piece has one
  (`Gen_Arc\Objective\SandD\27_19_4_S02_ARC_BW.smf`). How the game draws
  it: **unverified**.
- **Bytes 12–15: flags** **[code; data on all 15 maps]**:

  | Bit | Meaning |
  |---|---|
  | 0x1 | Mission exit (random-map piece writer saves it as special object 11) — in no map |
  | 0x4 | A character stands here; matches the units' `covers` (1,954 squares) **[code FUN_0045de20]** |
  | 0x8 | A vehicle stands here; matches vehicles' `covers` (270) |
  | 0x40 | Start point (36 of 36) |
  | 0x100 | Trigger (690 of 692) |
  | 0x400 | Canister (135) |
  | 11–13 | Cut-away level (`CLIENT.md` §4.5); 0x38 in byte 13 = 7 |
  | 0x8000 | Wall/object with DEF 200–699; rebuilt at mission start **[code FUN_0045e570]** |
  | 0x10000 | Reactor (980 of 980) |
  | 0x100000 | Objective (21 of 25) |
  | 0x200000 | 426 squares, 104 with reactors; **unverified** |
  | 0x400000 | Map effect (193) |

  The few records without their bit look like leftovers. The game's
  flag get/set pairs are at 0x45DDE0–0x45E520 (bits 0x2, 0x4, 0x8,
  0x10, 0x80, 0x100, 0x200, 0x400, 0x4000, 0x8000, 0x10000, 0x100000,
  0x200000, 0x400000, 0x800000).

### 4.3 Record sections

14 sections in fixed order, each a 4-byte count then the records,
except mission data (one block) **[code FUN_0046a630]**. The converter
parses all 30 maps and ends exactly at the last byte.

| # | Section | Record size | Reader | Extra after each |
|---|---|---|---|---|
| 1 | Characters | 1692 (0x69C) | FUN_0044aad0 | — |
| 2 | Vehicles | 1336 (0x538) | FUN_004acd30 | — |
| 3 | Spells (active) | 740 (0x2E4) | FUN_00497440 | command queue |
| 4 | Canisters | 68 (0x44) | FUN_0043da60 | — |
| 5 | Triggers | 196 (0xC4) | FUN_004a9880 | — |
| 6 | Reactors | 352 (0x160) | FUN_0048cf70 | — |
| 7 | Items | 32 (0x20) | FUN_00461860 | — |
| 8 | Squads | 8 | FUN_004a45b0 | — |
| 9 | Objectives | 608 (0x260) | FUN_0047bd40 | — |
| 10 | Animated objects | 232 (0xE8) | FUN_004377f0 | command queue |
| 11 | Mission data | one block, 2376 (0x948) | — | — |
| 12 | Weapon effects | 308 (0x134) + 4-byte flag (+5 bytes if ≠ 0) | FUN_004b5140 | command queue |
| 13 | Audio triggers | 392 (0x188) | FUN_0043ad60 | — |
| 14 | Multiplayer starts | 8 | FUN_00483040 | — |

**Command queue** (FUN_00453170): 16-byte header, item count at byte
8, then 40-byte items (FUN_004529b0). Meaning **unverified**.

**Texts:** after loading, the game reads `ChapterNN.TXT` and gives
`~~REACTOR~~` lines to message reactors (type 3) and `~~OBJECTIVE~~`
lines to objectives, in order; `~~MISSIONDATA~~` is the briefing
**[code FUN_0046a630]**. The editor writes this file on save
**[code TD FUN_00427030]**.

**Common 64-byte header** of every map object: 0–2 position (level, y,
x); 4 direction (0 N … 7 NW); 5 class (0 character, 1 vehicle, 2
spell, 3 canister, 4 reactor, 5 trigger, 7 objective, 9 animated
object, 13 audio trigger); 8–11 animation ID; 12–13 animation group;
0x34 always 2, 0x3C always 50 (**unverified**) **[code TD FUN_0042e580,
FUN_0042e2d0]**.

### 4.4 Character record (1692 bytes)

Evidence: **C** = `CCharacter::CompareVariableData` (code around
0x43E100–0x43E7A0), which prints each field's programmer name
(`m_WeaponSkill` …); **D** = the editor's unit dump TD FUN_0040e000
with FUN_0042e2d0, FUN_0040b240 (armour), FUN_00445f20
(reinforcement); **E** = FUN_0043eb30 (new unit defaults),
FUN_00448f60 (animations made at load); **A/B** = tests: all 895 units
lie on a floor inside the play area; units that moved between two saves
changed bytes 0–2 and 4.

| Offset | Size | Field | Ev. |
|---|---|---|---|
| 0x000–0x002 | 3 | Level, y, x | A, B |
| 0x004 | 1 | Facing 0–7 | B |
| 0x005 | 1 | Class = 0 | D |
| 0x008 | 4 | Animation ID (remade at load) | D, E |
| 0x00C | 2 | Animation group | D |
| 0x00E | 8 | Animation state (0 in 816 of 895) | data |
| 0x0D4 | 2 | Selected weapon | C |
| 0x0D6 | 1 | Character type | C, D |
| 0x0D7 | ~20 | Name, zero-terminated | data |
| 0x127–0x12E | 1 each | WS, BS, max health, Ld, T, S, max AP, rank 0–3 | C |
| 0x130 / 0x132 | 2 / 2 | Health / AP | D |
| 0x134 | 4 | Terminator honours | D |
| 0x148 | 1 | Armour type (0 power, 1 terminator, 2 bloodthirster, 3 daemonic aura, 4 primitive, 5 horror); armour block from here (mem +0x14C) | D |
| 0x150 | 1 | 60 in all 36 Chaos Terminators, else 0 — **unknown** | data |
| 0x18C | 2 | Armour rating (armour points, mem +0x190) | D |
| 0x194 / 0x198 | 4 / 2 | Experience / experience for killing this unit | D |
| 0x19B | 1 | Place in squad (`m_Position`) | C |
| 0x19C / 0x19D | 1 / 1 | Initiative / attacks | C |
| 0x19F | 1 | Random 0–5 when the editor makes a unit; mostly Chaos marines — see the note below | D |
| 0x1A0 | 1 | Ran this turn (−30 to hit) | code FUN_00446fc0 |
| 0x1A2 / 0x1A4 | 2 / 2 | Ranged weapon / loaded clip: item numbers (0xFFFF none) | C |
| 0x1A6 | 24 | 12 equipment slots | C |
| 0x1BE | 8 | Spells affecting (0xFF none) | D, E |
| 0x1C8 | 4 | Alternative start (packed x/y/z) | D |
| 0x1CC | 2 | Character-trigger number | D |
| 0x1CE | 2 | Melee weapon item | C |
| 0x1D0 | 2 | Jump-pack fuel | D |
| 0x1D2 | 4 | Known spells (0xFF empty) | D |
| 0x1D8 / 0x1DA | 2 / 2 | Fear / terror radius | C |
| 0x1DC | 108 | 27 covered squares (x bits 16–23, y 8–15, level 0–7; empty 0xFFFFFFFF) | D |
| 0x248 / 0x2B4 | 108 / 108 | 27 movement / sight blocking words | D |
| 0x320 | 1 | Squad number (`m_InSquad`) | C |
| 0x321 | 1 | 0/1/2/5/6/7 (Flesh Hound 7), copied to new units by FUN_00452050 — **unknown** | D |
| 0x322–0x324 | 3 | Reinforcement level low/medium/high | D |
| 0x325–0x327 | 3 | Reinforcement chance % low/medium/high | D |
| 0x328 | 800 | 200-entry table, −1 when created, filled in play (FUN_00440d00, FUN_00441650, FUN_00442330) | E |
| 0x64A | 1 | Army colour translation (0 / 255) | C |
| 0x68C | 4 | −1 when created; **unverified** | E |
| 0x690 | 4 | Second animation ID (Ultramarine types 1–4), remade at load | E |

Everything else is the same in all 895 units (padding).

**The rules code uses memory offsets** (−4 gives this table). Pairs
that line up: WS mem +0x12B = file 0x127, BS +0x12C = 0x128, Ld +0x12E
= 0x12A, attacks +0x1A1 = 0x19D, terror +0x1DE = 0x1DA, type +0xDA =
0xD6, armour block +0x14C = 0x148, armour points +0x190 = 0x18C. So:
- **Morale state** (mem +0x148: 0 steady, 1 shaken, 2 broken, 3
  burning) is **file 0x144**, a byte that is 0 in every map unit.
- **Crouch state**: the visibility code tests "byte 0x19F = 1". If that
  is a memory offset it is file 0x19B (place in squad), which can't be
  right; if it is a file offset it is the byte the editor sets to a
  random 0–5. **Open** (`FEATURES.md`).
- "Ran this turn" was given as file 0x1A0.

**New character in the editor** **[code TD 0x410F60–0x4115C0, one
function per type; FUN_0040CBA0; FUN_0040B090; FUN_0040CEF0]**: sets
type and squad, rolls stats from `RandChar.dat` (group per type:
`DATA.md` §7.2), sets armour (rating and protection 60, one or two),
empties weapons and slots, picks a random name (Ultramarine list for
types below 10), reinforcement levels 0 and chances 100, byte 0x19F =
random 0–5, assault marine fuel 120, Flesh Hound byte 0x321 = 7. Psyker
powers: `RULES.md` §11.

### 4.5 Other records

**Vehicles (1336)** **[code FUN_0045b2c0]**: 0x40 type; 0x41–0x46 BS,
WS, S, T, Ld, max AP; 0x4A AP (2); 0x4C out of control; 0x4C–0x5F three
1.0 floats and "alive" 1; 0x54/0x58/0x5C speed factors (legs or tracks,
arms; mem); 0x5C = 0 destroyed; 0x60 kill experience (2); 0x62
reinforcement reactor; 0x64 4 weapon items (2 each); 0x6C their ammo;
0x78/0x79 gun state (mem); 0x7A height; 0x7C / 0xE8 / 0x154 27 squares
/ sight / movement words; armour 4 sides each: hull 0x1C2, tracks
0x1C6, turret 0x1CA, legs 0x1EC, body 0x1F0, right arm 0x1F4, left arm
0x1F8 (Dreadnought order **unverified**); 0x1CE turret direction; 0x1D0
turret animation id (= vehicle's + 1); 0x1D4 turret group; 0x1D8 10
passengers; 0x1E4 passenger room; 0x51E (1 Ultramarine, 5 for 3 of 5
Chaos), 0x522–0x524 (100 × 3), 0x525 16 × 0xFF (spells): **unverified**.

**Items (32)** **[code TD FUN_004256c0, FUN_00424e70]**: 0 type; 2–3
holder index; 4 holder kind; 5 item trigger; 8–11 ultra equipment; 12
delay; 13 gene-seed from; 14–15 weapon this clip is in; 16–17 shots
left; 18 key trigger; 19 status; 20 weapon def; 22–23 current clip;
24–27 combi flag; 28–29 second clip; 30 second clip status.

**Squads (8)** **[code TD FUN_00452430]**: 0 type; 1–5 members (255
empty); 6 reactor.

**Triggers (196)** **[code TD FUN_004598f0, FUN_00459d90, dialogs]**:
0x40 type (0 deleted, 1 proximity, 2 turn, 3 character, 4 min enemies,
5 key, 6 button, 7 destroy object); 0x41 50 reactors enabled; 0x73 50
reactors activated; 0xA8 single use; 0xAC line of sight; 0xB0 radius;
0xBC/0xBD max/current count; 0xBE character kind; 0xBF/0xC0 min/max
enemies; 0xC1 key colour; 0xC2 `03 00` in destroy triggers.

**Reactors (352)** **[code TD FUN_004450b0, dialogs]**: 0x40 enabled;
0x41 type (1 door lock, 2 trap, 3 information, 4 premade
reinforcement, 5 generic reinforcement; 6 unnamed); 0x42 trap weapon
item (2); 0x44/0x48/0x4C auto-target / one shot per turn / has shot;
0x50 message (256); 0x150 sound file (8); 0x158/0x159 premade squad /
vehicle; 0x15A–0x15C generic squad type / level / AI.

**Objectives (608)** **[code TD FUN_0043d0c0]**: 0x40 importance; 0x41
kind; 0x48 which / item; 0x4A item number (2; data); 0x4C goal; 0x4E AP
needed (2); 0x50 radius; 0x51 result; 0x52 who; 0x54 experience (2);
0x58 alt destroy (4) / 0x5C its experience (2); 0x5E unit number
(data); 0x5F always `0`; 0x60 and 0x160 two 256-byte texts.

**Canisters (68)** **[code TD FUN_0040acf0]**: 0x40 type; 0x41 body type.

**Animated objects (0xE8)** **[code TD FUN_00409040]**: 0x40 type;
0x44 8 animation IDs; 0x64 8 squares; 0x84 8 sight words; 0xA4 8 move
words; 0xC4 visibility; 0xC5 protection; 0xCC min delay; 0xD0 delay
range (ms).

**Audio triggers (0x188)** **[code TD FUN_0040a460]**: 0x40 trigger
type; 0x44 needs line of sight; 0x48 radius; 0x49 wave file name;
0x150 volume; 0x154 adjusted volume; 0x158 nearest character distance;
0x15C sound ID; 0x160/0x162 min/max interval; 0x164 next time; 0x168
audio type; 0x16C constant volume; 0x16E play status; 0x170–0x174 x,
y, z.

**Multiplayer starts (8)** **[code TD FUN_0043ec20]**: 0–2 position.

**Mission data (0x948)**, no 4-byte skip, editor dialogs 212 "Mission
Setup" and 213 "Mission Ending" **[code TD FUN_00427030]**: 0x000
title (255); 0x0FF editor briefing (2048); 0x904 always 1
(**unverified**); 0x908–0x934 twelve allow flags (Terminators,
Tactical, Devastator, Assault, Captain, Chaplain, Apothecary,
Techmarine, Librarian, vehicles 1–3); 0x938 Ultramarine perspective;
0x93C turn limit (1 byte); 0x940 secure area; 0x944 must leave map. The
editor enables hero boxes with FUN_004288b0, passing 9, 8, 7, 6, 5 — not
unit types; what they are is **unverified**.

**Editor map checks:** WH40K_TD.exe has no message about too many
squads, vehicles, keys or objectives (string search) **[code TD]**.

### 4.6 `.set` tile sets

**[code TD FUN_0041d890 "ReadInMissionFlcs"]** Line 1 title; line 2
tile-definition file (`Defs` → `Data\Defs.dat`); line 3 four counts
(floors, left walls, right walls, objects; map 1 `11 13 15 51`,
confirmed by the slots each group's banks fill); then one bank name per
line (max 8 characters), loading `Obj\N.obj` and `Assign\N.asn`. Bank
number = position. Unused slots up to 400 get a default. Then `can`
(bank = total) and `token` (total + 1); `specials` and `Man_Shadow`
load first. Then every object file in `GDestroy.dat`.

### 4.7 Sprite container (`.obj`, `.spr`, `.ani`, `.cur`)

**[code FUN_0046d3d0 (max 400 banks), FUN_0046d590 (misc, max 110),
FUN_004714a0/FUN_00471680/FUN_004718a0; all 19,033 frames of 734 banks
decode]** Little-endian.

Header (32 bytes): 0x00 frame count n; 0x04 index offset (0x20); 0x08
index size (n × 8); 0x0C data start; 0x10 data size; 0x14 12 zero bytes.
Index: n × (offset from data start, size). Frame: 0x00/0x02 x/y offset
from the square's anchor (signed); 0x04/0x06 width/height (floor 128 ×
63); 0x08 zero; 0x0C pixel data size (frame size − 24); 0x10 8 bytes
filled in memory; 0x18 pixels.

Pixels **[code FUN_00472120]**: rows top to bottom, each ending with
`0x00`; `0x80 n` skip n (transparent); `0x01–0x7F` = n then one colour
(run); `0x81–0xFF` = n − 0x80 literal colours. A row may end early.

### 4.8 `.asn` frame rules

**[code TD FUN_00424730 "ReadInDefAssignments"; all 693 files]** Lines
`first[-last]:KEYWORD value;`, `#` comments, `END_OF_FILE`. 12 bytes
per frame, 128 frames per bank (mem 0x532640 + bank × 0x600).

| Keyword | Stored | Meaning |
|---|---|---|
| `DEF n` | +4 | `Defs.dat` entry |
| `TYPE n` | +8 | **unverified** |
| `DMG1LNK n` | +10 | Damaged frame |
| `DESTROY n` | +11 | **unverified** |
| `MACROLNK n dx dy dz` | +6 = n, +0 = packed offset | Next part of a multi-square object |

Packing **[code FUN_00418140]**: `|dx| + (|dy| + (signs × 7 + |dz|) ×
100) × 130`, signs bit 4 dx<0, 2 dy<0, 1 dz<0; −1 if too big. Of
15,159 `MACROLNK` slots in the 15 maps, 15,152 have their next part in
place; the 7 others are `stree_b` frame 31 ("next is 1", the maps have
17): an error in `stree_b.asn`. Use counts: DEF 6,760, DMG1LNK 5,914,
DESTROY 4,626, MACROLNK 3,701, TYPE 1,894. `DESTROY13` and `DEF185`
have no space.

**Quirk:** `chs_hblk.asn` and `cs_hblk2.asn` say `80-159:TYPE 42;` for
112-frame banks; the reader doesn't check, so frames 128–159 set TYPE
42 on the next bank's frames 0–31 (banks in `GEN_ARC`, `GEN_WAS`,
`GEN_SWA`, `map04`, `map11`, `map13`, `map14`). Effect in game not seen.

### 4.9 `Defs.dat` tile types

**[code TD FUN_004239b0 "ReadInMasterDefs", FUN_00423df0]** 12 bytes
per entry. Keywords (upper-cased; first word not a keyword = skipped;
`END` stops; lines up to 80 characters): `EDIT n` selects entry n and
sets visibility 15; `ICON`, `TRANSPARENT` (3 entries), `NOTENTERABLE`,
`INVERTED`, `WINDOW`; `GRADIENT` (FLAT 0, N 1, NE 2, E 3, SE 4, S 5, SW
6, W 7, NW 8); `MOVECOST n` (bits 0–3), `PROTECTION n` (bits 4–9),
`VISIBILITY n` (bits 10–13) of the word at +2; `STOPMOVE`/`STOPSIGHT`
words. 756 entries.

Cell words: `B_`/`M_`/`T_` (bottom, middle, top) + N, NE, E, NW, M, SE,
W, SW, S; bit = position index (0–8 in that order) + 9 × height.

The game splits words at spaces only (a tab makes it ignore the line);
the converter splits at tabs too, with the same values for all 756.

Slope value **[code TD FUN_0041b780]**: −1 no floor; `INVERTED` → 9 +
bits 5–7 of the first word; else the GRADIENT value.

### 4.10 Animation index `WarHammer.idx`

**[code FUN_00477440 → FUN_004bc850, FUN_004bcf40; readers
FUN_004f2350, FUN_004f23b0, FUN_004f2410, FUN_004f24d0;
FUN_004bc610 "SetupAnimInfo"]** ID table at 0: 512 × (list offset,
sequence count, first `.ani` frame). Sequence list: count × (4 key
bytes A/W/D/M, sequence offset, step count). Sequence: 20-byte header
(first frame, last frame, last again, 1, 12 zeros), then 6 bytes per
step (three signed 16-bit numbers). Frame numbers count from the ID's
first frame. Debug text: "GroupID %d A/W/D/M %d/%d/%d/%d" (0x531C20,
0x5300A4). 504 IDs used, 23,263 sequences, 188,253 steps; the file ends
exactly after the last.

Who asks for which keys: FUN_0043f9f0 (units: group from mem +0x10,
crouch A = 15, D = facing + 1), FUN_0044f1a0 (W/M), FUN_004abe40
(vehicle parts, height FUN_004aa880: "Invalid Height in
GetNumAnimated…"), FUN_0044bd70 (Dreadnought as a unit), FUN_00436890
(effects; flag 0x20 at mem +0x38 keeps the saved frame), FUN_00436d80
/ FUN_00436fb0 (item drops, boxes), FUN_0043dab0 + FUN_0045bb40
(canisters as `can.obj` frames; bank numbers DAT_00873c92 / c94, loaded
by FUN_0045b210), FUN_00457360 (token frames, view switches at
0x6B9172).

### 4.11 Sound bank `wh40k.ds`

997 entries of 0xCC bytes from offset 0, until a name not ending
`.wav` (ends at 0x31A7C): 0x00 data size (`FFFFFFFF` loose); 0x04 data
offset; 0x08 name (128); 0x88 1 = loose file in `Wav\`; 0x8C
0x42/0x43 ADPCM, 0x48 PCM; 0x90 constant; 0x98 52-byte `WAVEFORMATEX`.
858 inside, 139 loose (exactly the `Wav\` files). Data from 0x66008 with
no gaps; 8 bytes at 0x66000 start with 0x3E5 = 997. Formats: 876 mono
MS ADPCM (22,050 Hz, 512-byte blocks), 13 stereo ADPCM, 108 16-bit PCM.

### 4.12 Saves

gzip, ~2.5 MB unpacked: the map plus the army. Square byte 8 is 0xFF in
saves too (15 checked). Not converted.

## 5. The rule files and how they are read

**[code]** All go through one line reader (FUN_004f2590, 50 callers):
drops comments (`#` or `;`) and extra blanks, skips empty lines. Each
loader reads a fixed sequence; the comments' field names are only for
people. **Quirk:** it reads in pieces of the caller's buffer and drops
the last character of a piece, so a last line without a newline loses a
letter (`Volcanu`, `Xizi`).

| File | Loader | Notes | Converted |
|---|---|---|---|
| `GenericData.dat` | FUN_00471960, first at start-up (FUN_00477440) | 244 values into globals (0x528300–0x528338 and on), replacing the built-in ones; comments sometimes stale | `rules/game.txt` |
| `WeapDef.dat` | FUN_004b3500 × 88 (FUN_00468dc0); table 0x87E860, 0x15C per weapon, dice lists at +0x30/+0x70/+0xB0 | 90 records, last two never read; 78–89 "Open Slot"; `X` numbers read as 0 | `weapons.txt` |
| `SpellDef.dat` | FUN_004a3dd0 × 25 (FUN_00468ed0) | Shown name = interface text 0xD75E + number | `powers.txt` |
| `VehicDef.dat` | FUN_00468ff0 → FUN_004ab050 | 7 templates; two lines dropped; "Move Bits" read over "Visual Bits" (all 0, no effect) | `vehicles.txt` |
| `StdWeap.dat` | FUN_004690a0 | 3 tables of 24 squad types × 10 weapons | `squad_weapons.txt` |
| `GenArm`, `SpArm`, `VetArm`, `HeroArm`, `MHeroArm.dat` | FUN_00492580 | GenArm in a random campaign, else by difficulty 0–3; 128 dice lists | `armoury.txt` |
| `RandChar.dat` | FUN_004862e0 | 84 records (21 types × 4 levels), ends `END OF FILE` | `random_characters.txt` |
| `Accounting.dat` | FUN_00434f50 | `NAME= value`, found by name | `experience.txt` |
| `Random_AI.dat` | FUN_0048c0d0 | AI type % per Chaos squad type, quadrants | `random_ai.txt` |
| `PWeight.dat` | FUN_0042a910 | 30 unit types × 18 actions, each 1–18 once | `ai_weights.txt` |
| `Sounds.dat`, `Coordinates.dat`, `GDestroy.dat`, `HasAction.dat` (23 × 36), `AniObDef.dat` (86 of 87 read), `Cycle.cyc` (FUN_004682e0, 10 cycles; FUN_00468010 rotates), `Minimap.dat` | | | `sounds.txt`, `weapon_positions.txt`, `destroy.txt`, `animations.txt`, `animated_objects.txt`, `colour_cycles.txt`, `minimap_colours.txt` |
| `ChaNames.dat`, `Ultnames.dat` | | | `names.txt` |
| `USEng.dta`, `MissionBriefing.dat`, `Encyclopedia.dta`, `Credits.dat` (44 groups, headings 59000+) | | USEng: a backslash before an unknown letter gives a backslash and drops the letter | `text/` |
| `PlanetDesc`, `RandomPlanets`, `RandSMFtext`, `BugHunt.dat` | | Random-campaign settings and text | not yet |

## Appendix A. Old editor details

Kept in case a map editor is built again; the client doesn't need them.

- **Install folder** (TD FUN_004673f0): registry `PALFILE` under
  `HKLM\Software\RandomGames\WH40K_TD\1.0` holds the path of
  `WH40K.PAL`; its folder is the install folder. If missing, the editor
  searches for it (FUN_0046a100) and writes it back.
- **Paths** (TD FUN_0046a880): `<install>\<folder>\<file>` by folder
  number: 1 Obj, 3 Data, 4 Spr, 5 Buttons, 6 Anim, 7 Pic, 8 Maps, 9 Wav,
  0x0A Menu, 0x0B Cursor, 0x0C Assign, 0x0D Sets, 0x0E Misc, 0x0F
  Msn_G, 0x10 Custom_G, 0x11 Save_G, 0x12 Fonts, 0x13 Sounds, 0x14/0x17
  Flic, 0x15 Idx, 0x16 Midi, 0x18 Vals, 0x19 Filters, 0x1A Smk, 0x1B
  install folder, 0x1C Single_G. Spr, Buttons, Flic, Midi, Vals, Msn_G,
  Custom_G, Single_G don't exist in the GOG install.
- **Autosave** (TD FUN_00458a10): every 5 minutes to `Maps\temp.map`.
- **View switches** (word at 0x5C9C72): 1 floors, 2 walls and objects,
  4 characters, 8 vehicles, others markers. Display only.
- The editor's cursor and view block is reset after loading
  (FUN_004597d0) and clamped to the play area (FUN_0041d720).
- `Ambush.pal`, `hill.obj`, `grass.obj`, `cursors.spr`,
  `ScreenShot%d.PCX` appear as strings; no use traced.
- Placing or erasing all parts of a `MACROLNK` object together: not
  read from the code.
