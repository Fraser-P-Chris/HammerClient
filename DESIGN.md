# DESIGN.md — how Chaos Gate works, in plain words

This file explains how the original game works and how the client
(this repo) will work. Keep it readable for a non-programmer.

Byte offsets and function addresses below describe the **original**
files and program; they are the evidence. The client never reads the
original files: it reads the converted files in `../data`, which keep
the same fields under readable names (`MAP_FORMAT.md`).

Each fact is tagged:
- **[confirmed]** — checked against the game's files, code or an in-game test,
  with the evidence noted.
- **[unverified]** — general knowledge or a guess, not yet checked against
  our copy.

---

## 1. The game at a glance

Full details and evidence: [FINDINGS.md](FINDINGS.md) (first survey, 2026-12-10).

- Warhammer 40,000: Chaos Gate (1998, Windows). Developer Random Games,
  publisher SSI. **[confirmed: manual]**
- Turn-based tactics: Ultramarines 2nd Company vs Chaos Lord Zymran over a
  15-mission campaign; also single, random and multiplayer (up to 4)
  scenarios. **[confirmed: manual, MissionBriefing.dat]**
- Marines carry over between missions, gain XP, ranks and honours.
  **[confirmed: Accounting.dat]**

## 2. Our copy of the game

- GOG version, installed at `C:\Program Files (x86)\GOG Galaxy\Games\WH40K Chaos Gate`.
  Patch notes for v1.1/v1.2 present (`Readme12.txt`). **[confirmed]**
- Main executable `WH40K.exe` (1.37 MB, 32-bit). `WH40K_TD.exe` is the
  Scenario Builder (map editor): its window title reads "War Hammer 40K --
  Scenario Builder". **[confirmed: string in WH40K_TD.exe]** It shares the
  game's engine code and writes the same map format (see 4.4).
- GOG adds a DirectDraw wrapper (`ddraw.dll` + `dxcfg.ini`) and store DLLs.

### 2.1 The manual (user's text copy, 2026-12-11)

The user split the manual's text into four files, kept privately
outside this repo. `GAME_MECHANICS.txt` sums them up by topic.

| File | Topic | How to use it |
|---|---|---|
| `Game-Elements.txt` | Units, weapons (with ranges), psychic powers, vehicles | Reference for stats; the data files win where they differ |
| `UI-Combat.txt` | Combat controls and actions: overwatch, shooting, hand-to-hand, AP costs | Reference for how actions work |
| `UI-Menus.txt` | The original game's screens and menus | **Context only.** The user's note in the file: it explains how the old game works, but is not a plan for the new UI, which the user intends to change |
| `Scenario-Builder.txt` | The original map editor | **Context only.** The user's note in the file: not every feature will be ported, and some will be changed |

The manual is evidence of what the game was meant to do. Where it and
the code or data disagree, the code and data are what the game does.

## 3. Engine and technology

- C++ program; source file names like `C:\wh40k\Src_Game\Scenario.cpp` are
  inside the exe. **[confirmed: strings in WH40K.exe]**
- Graphics: DirectDraw, 8-bit (256 colours) with palette cycling.
  **[confirmed: imports, Cycle.cyc]**
- Video: Smacker (`SMK\*.smk`). Sound: WAV + a packed bank `wh40k.ds`.
  Multiplayer: DirectPlay. **[confirmed: imports, file headers]**
- Compression: zlib 1.1.3 built in; maps and saves are gzip files.
  **[confirmed]**
- Copy protection / CD check: none seen yet **[unverified]**.

## 4. Data files and formats

How the original stores its data. Summary (see FINDINGS.md §2–4 for
the full table):
- Rules live in commented text files in `Data\` (`value # field`).
  **[confirmed]**
- Maps/saves: gzip → binary starting with `WHMAP`. Map layout decoded, see 4.1.
- Art (`.obj`, `.spr`, `.ani`): one shared sprite-container format; frame
  count in the first 4 bytes (checked on one file). **[partly confirmed]**
- Map building blocks: `.set` (tile sets), `.asn` (per-frame rules),
  `.smf` (random-map pieces), `Defs.dat` (tile properties).

### 4.1 Map files (`Maps\*.MAP`) — decoded 2026-12-10

A map file is gzip-compressed. Unpacked, it reads in this order
**[confirmed: loader FUN_0045be10 + FUN_0045c060 in WH40K.exe]**:

| Offset | Size | What |
|---|---|---|
| 0x000 | 52 | Header, see the field table below |
| 0x034 | 128 | Tile-set name, e.g. `map01` → `Sets\map01.set` |
| 0x0B4 | 80 | Editor cursor and redraw state (editor only, see below) |
| 0x104 | 15 | Editor view settings: 4+4+1+2+2+2 bytes (see below) |
| 0x113 | 1,456,000 | The cell grid: 7 levels × 100 rows × 130 columns × 16 bytes |
| after | 16 | The playable area again (same four numbers as header 0x04–0x13) |
| after | rest | Units, triggers and other mission objects — see 4.2 |

- **Grid order:** level, then row (y), then column (x); x changes fastest.
  So cell (x, y, z) is at `0x113 + 16 × ((z × 100 + y) × 130 + x)`.
  **[confirmed: clear-map routine FUN_00459860 loops x < 130, y < 100,
  z < 7 over the same memory]**
- **Every map uses the full 130 × 100 × 7 grid**; smaller maps leave the rest
  empty. **[confirmed: file sizes, routine above]**
- **A cell (16 bytes):**
  - Bytes 0–7 are four *art slots* of 2 bytes each: **floor, left wall,
    right wall, object**. In each slot the first byte is the entry number in
    the map's `.set` list, and the second byte is the frame number in its
    lower 7 bits, plus an **"in use" flag in the top bit** (erasing in
    the editor clears only this flag, FUN_0041d290). Only slots with
    the flag set are drawn; frame 0 is a real picture. Slots with a frame
    but no flag are leftover data (every slot pointing past the map's
    bank list has the flag clear, in all 15 maps) and must be kept
    unchanged when saving. **[corrected
    2026-12-10 from the editor's draw code FUN_004193f0 and a test drawing;
    see EDITOR_SPEC.md §1.3d.]** **[confirmed: map 1 uses set entries 0–7 for floors,
    11–19 left walls, 24–34 right walls, 39–87 objects, exactly inside the
    ranges `map01.set` declares (11, 13, 15, 51 entries)]**
  - On a new blank map, ground-level floors get a random frame 1–10
    (variety). **[confirmed: FUN_00459860]**
  - Byte 8 is the **building blackout** byte, one bit per number 0–7
    held in DAT_00784724 (which side or player that number is:
    **[unverified]**). A clear bit means the square is blacked out for
    that number; 0xFF means no blackout. **[from code, WH40K_TD.exe:
    FUN_0041b3c0 → FUN_0041b310 test the bit; the random-map piece
    writer FUN_004577a0 saves a blacked-out square as special object 10,
    `# BUILDING BLACKOUT`, with its x y z]** The clear-map routine sets
    it to 0xFF. **Checked (2026-12-11): 0xFF in every square of all 16
    files in `Maps\` (15 chapters + `temp.MAP`) and all 15 in
    `MultiMaps\`, so no mission map has a blackout.** Of the 420
    random-map pieces (`RandomMaps\**\*.smf`), only one has one:
    `Gen_Arc\Objective\SandD\27_19_4_S02_ARC_BW.smf`, one square. How
    the game itself draws a blackout is not read yet **[unverified]**.
  - Bytes 12–15 are a 4-byte flags number. Known so far **[from code,
    WH40K.exe; checked on all 15 maps where noted]**:
    - 0x1 = mission exit square **[from code, WH40K_TD.exe FUN_00422e70;
      the random-map piece writer saves it as special object 11,
      `# MISSION EXIT`]**. Set in no square of any mission map and in
      no random-map piece (checked 2026-12-11).
    - 0x4 = a character stands here. It always matches the squares
      listed in the character records (record +0x1DC, 27 entries, plus
      +0x1C8): all 1,954 flagged squares are listed **[checked]**. The
      game sets and clears it when a character moves (FUN_0045de20).
    - 0x8 = a vehicle stands here; matches the vehicle records'
      square lists (record +0x7C) **[checked, 270 squares]**.
    - Bits 11–13 = cut-away level: from which level higher floors
      cover this square on screen, 7 if never (byte 13 = 0x38 gives 7).
      Same rule in editor and game; rule in EDITOR_SPEC.md §2.2
      **[checked: 613,005 of 613,010 squares in the play areas of all
      15 campaign maps]**. Floors marked
      `TRANSPARENT` in `Defs.dat` do not cover; sloped floors keep
      their saved value.
    - Bit 15 (0x8000) = a wall or object with DEF 200–699 is here;
      rebuilt by the game at mission start, so the saved value is not
      used.
    - Other bits are mission markers. Bits seen in the 15 campaign
      maps: 0x40, 0x100, 0x400,
      0x10000, 0x100000, 0x200000, 0x400000. Checked against the
      records' `pos` squares on all 15 maps (2026-12-11)
      **[confirmed: data]**:
      - 0x40 = start point: 36 of 36 starts, and only those squares.
      - 0x100 = trigger: 690 of 692 triggers.
      - 0x400 = canister: all 135 flagged squares hold one.
      - 0x10000 = reactor: 980 of 980 reactors.
      - 0x100000 = objective: 21 of 25 objectives, and only those.
      - 0x400000 = map effect (`animations.txt`): all 193 squares.
      - 0x200000: 426 squares, 104 of them reactors; meaning
        **[unverified]**.
      The few records whose square lacks its bit (2 `character`
      triggers, 4 objectives, one at 0,0,0) look like leftovers. The
      game draws a `token.obj` frame for some of these bits (§4.5).
    See EDITOR_SPEC.md Part 2.
- **Header fields** (4-byte numbers unless noted) **[confirmed: editor save
  FUN_0041e490 in WH40K_TD.exe; values checked in all 15 campaign maps]**:

  | Offset | Field |
  |---|---|
  | 0x00 | Always 0 |
  | 0x04, 0x08 | Playable area: first column x, first row y |
  | 0x0C, 0x10 | Playable area: end column, end row (not included) |
  | 0x14 | Number of standard Ultramarine squads (squad types 1–4) |
  | 0x18 | Number of other Ultramarine squads (squad types 5–9) |
  | 0x1C | Number of Ultramarine vehicles (vehicle types 1–4) |
  | 0x20 | Always 0 |
  | 0x24 | Version, 2 bytes, must be 8 |
  | 0x26 | Signature `WHMAP` (a second accepted signature exists at 0x52b140 in WH40K.exe) |
  | 0x30 | Random number 0–32766, made fresh at every save (a save stamp; use unknown) |

  The three counts let a program learn how many squads and vehicles the
  player brings without reading the whole map, probably for the squad
  selection screen **[use unverified]**. In all 15 campaign maps they equal
  the counts in the squad and vehicle sections (e.g. map 1: 1, 0, 0;
  map 15: 3, 5, 0). **[confirmed]**
- **Playable area:** the editor will not move the view or the cursor
  outside it (FUN_0041d720 clamps to it). Map 1: x 26–103, y 20–79; map 15
  uses the full 130 × 100. Map 1 has scenery outside the area, probably
  border dressing the player never reaches. **[confirmed: editor code;
  in-game effect unverified]**
- **Editor-only data** (0x0B4–0x112): the Scenario Builder's cursor and
  view settings. Not used in play **[confirmed: FUN_0041d720,
  FUN_0041eee0, FUN_004597d0 resets the cursor after loading]** and not
  in the converted maps.

### 4.2 Map files — units, triggers and other objects (decoded 2026-12-10)

After the squares and the 16-byte bounds copy, the map holds 14 sections in
this fixed order **[confirmed: FUN_0046a630 in WH40K.exe; each section's
reader named below]**. Each section is a 4-byte count followed by that many
records, except mission data, which is one block with no count.

| # | Section | Record size (bytes) | Reader | Extra data after each record |
|---|---|---|---|---|
| 1 | Characters (units) | 1692 (0x69C) | FUN_0044aad0 | — |
| 2 | Vehicles | 1336 (0x538) | FUN_004acd30 | — |
| 3 | Spells (active powers) | 740 (0x2E4) | FUN_00497440 | command queue |
| 4 | Canisters | 68 (0x44) | FUN_0043da60 | — |
| 5 | Triggers | 196 (0xC4) | FUN_004a9880 | — |
| 6 | Reactors | 352 (0x160) | FUN_0048cf70 | — |
| 7 | Equipment (items lying on the map) | 32 (0x20) | FUN_00461860 | — |
| 8 | Squads | 8 | FUN_004a45b0 | — |
| 9 | Objectives | 608 (0x260) | FUN_0047bd40 | — |
| 10 | Animated objects | 232 (0xE8) | FUN_004377f0 | command queue |
| 11 | Mission data | one block of 2376 (0x948) | — | holds the mission briefing text |
| 12 | Weapon effects (in flight) | 308 (0x134) + 4-byte flag; if flag ≠ 0, 5 more bytes | FUN_004b5140 | command queue |
| 13 | Audio triggers | 392 (0x188) | FUN_0043ad60 | — |
| 14 | Multiplayer start points | 8 | FUN_00483040 | — |

- **Command queue** (FUN_00453170): 16-byte header with the item count at
  byte 8, then that many 40-byte items (FUN_004529b0). Probably queued
  actions for things in motion. **[confirmed: sizes; meaning unverified]**
- **Test:** the converter parses all 30 maps (15 campaign, 15
  multiplayer) and ends exactly at the last byte of every file.
  **[confirmed]**
- **Counts, examples:** map 1 has 58 characters, 3 canisters, 20 triggers,
  26 reactors, 507 equipment items, 16 squads, 1 objective, 19 animated
  objects, 10 audio triggers. Multiplayer maps have no characters or squads
  (players bring their own). Weapon effects are 0 in every map file
  (they only matter in saved games).
- **Texts:** the program reads `ChapterNN.TXT` after loading and gives the
  `~~REACTOR~~` lines to reactors of type 3 (message reactors) and the
  `~~OBJECTIVE~~` lines to objectives, in order; `~~MISSIONDATA~~` fills the
  mission-data block. **[confirmed: FUN_0046a630]**
- **Inside the records (early look):**
  - Characters contain a name (e.g. "Mania", "Dagon", "Nihasa", from
    `ChaNames.dat`). **[confirmed]**
  - Position is byte 0 = level, byte 1 = y, byte 2 = x (see 4.3).
  - Reactor records contain the text "NO FILE" (probably an empty sound or
    file name). **[confirmed: string present; meaning unverified]**
  - Unit records: see 4.3. Other record types: **not yet decoded**.

### 4.3 Unit (character) records — 1692 bytes each (decoded 2026-12-10)

Offsets are within the record as stored in the map file. (In memory the
program's object has 4 extra bytes in front, so memory offset = file offset
+ 4.)

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 0x000 | 1 | Level (0–6) | test A, B |
| 0x001 | 1 | y (0–99) | test A, B |
| 0x002 | 1 | x (0–129) | test A, B |
| 0x004 | 1 | Facing (0–7, the 8 directions) | test B; values 0–7 only |
| 0x008 | 4 | Unit number within the map (0, 1, 2 …) | data: counts up |
| 0x00C | 4 | Unknown (e.g. 26 or 13 on map 1) | — |
| 0x00E–0x015, 0x038–0x03B | | Change between turns; probably on-screen/animation state | test B |
| 0x0D4 | 2 | Selected weapon | code C |
| 0x0D6 | 1 | Character type (see list below) | code C |
| 0x0D7 | ~20 | Name, zero-terminated (from ChaNames/Ultnames.dat) | data |
| 0x127 | 1 | Weapon Skill | code C |
| 0x128 | 1 | Ballistic Skill | code C |
| 0x129 | 1 | Max Health | code C |
| 0x12A | 1 | Leadership | code C |
| 0x12B | 1 | Toughness | code C |
| 0x12C | 1 | Strength | code C |
| 0x12D | 1 | Max Action Points | code C |
| 0x12E | 1 | Level / rank (0–3) | code C |
| 0x19B | 1 | Place in squad | code C ("m_Position") |
| 0x19C | 1 | Initiative | code C |
| 0x19D | 1 | Hand-to-hand attacks | code C |
| 0x1A2 | 2 | Ranged weapon: item number in the map's equipment list (0xFFFF = none) | code C; data |
| 0x1A4 | 2 | Loaded clip: item number (usually ranged weapon + 1) | code C; data |
| 0x1A6 | 24 | Carried equipment list | code C (compared as one block) |
| 0x1CE | 2 | Melee weapon: item number (0xFFFF = none) | code C |
| 0x1D8 | 2 | Fear radius | code C |
| 0x1DA | 2 | Terror radius | code C |
| 0x320 | 1 | Squad number | code C ("m_InSquad") |
| 0x64A | 1 | Army colour translation (0 or 255) | code C |

**More fields (2026-12-11), from code D and code E below:**

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 0x005 | 1 | Object type: 0 = character (all 895 units) | code D |
| 0x008 | 4 | Animation ID. The game creates the unit's animations again when the map loads and overwrites this, so the saved value (0, 1, 2 …) does not matter | code D, code E (FUN_00448f60) |
| 0x00C | 2 | Animation group: one value per unit type (1 tactical, 13 Chaos marine, 26 cultist …) | code D; data |
| 0x00E | 8 | Animation state while playing; 0 in 816 of 895 units, leftovers in the rest **[meaning unverified]** | data |
| 0x148 | 1 | Armour type: 0 power, 1 Terminator, 2 Bloodthirster, 3 daemonic aura, 4 primitive, 5 horror | code D (armour dump at +0x148) |
| 0x18C | 2 | Armour rating (40 usual, 10 cultists, 110 Terminators) | code D |
| 0x1BE | 8 | Spells affecting the unit, 0xFF = none (set to none when a unit is created) | code D, code E (FUN_0043eb30) |
| 0x1D2 | 4 | Known spells (sorcerers, Lord of Change), 0xFF = empty | code D |
| 0x322–0x324 | 3 | Reinforcement level at low, medium, high difficulty | code D (reinforcement dump at +0x321) |
| 0x325–0x327 | 3 | Reinforcement availability (chance, %) at low, medium, high difficulty | code D |
| 0x328 | 800 | Table of 200 four-byte entries, emptied (-1) when a unit is created and filled by game functions during play; empty in every campaign map | code E (FUN_0043eb30; used by FUN_00440d00, FUN_00441650, FUN_00442330) |
| 0x68C | 4 | Set to -1 when a unit is created; -1 in every map **[meaning unverified]** | code E (FUN_0043eb30) |
| 0x690 | 4 | Second animation ID, -1 = none; made again at load, only for Ultramarine types (1–4) | code E (FUN_00448f60, FUN_0044fbe0) |

Still **unknown**: byte 0x150 (inside the armour part; 60 in all 36
Chaos Terminators, else 0), byte 0x19F (0–5, mostly Chaos marines),
byte 0x321 (first byte of the reinforcement part, 0/1/2/5/6/7; copied to
a new unit by FUN_00452050). Everything else not listed is the same in
all 895 units (padding).

- **Code D:** the Scenario Builder's unit dump FUN_0040e000 in
  WH40K_TD.exe and the dumps it calls: FUN_0042e2d0 (map object),
  FUN_0040b240 (armour, called on +0x14C in memory = file 0x148),
  FUN_00445f20 (reinforcement, called on +0x325 = file 0x321).
  **[confirmed: code]**
- **Code E:** WH40K.exe: FUN_0043eb30 (sets a new unit's defaults),
  FUN_00448f60 (makes a unit's animations when a map loads).
  **[confirmed: code]**

**Evidence:**
- **Code C:** `CCharacter::CompareVariableData` in WH40K.exe (code around
  0x43E100–0x43E7A0, not marked as a function by Ghidra). It compares two
  units field by field and prints each field's programmer name (e.g.
  "m_WeaponSkill"), which gives name → offset. **[confirmed]**
- **Test A:** all 895 units in the 15 campaign maps lie inside the map's
  bounds box and on a floor square (random squares: 695/895 on a floor;
  the other byte order: 171 off the map). **[confirmed]**
- **Test B:** the same 50 units compared between two saves of the same
  mission a turn apart; units that moved changed bytes 0–2 and 4.
  **[confirmed]**
- **Picture:** drawn from map 1, the 5 Ultramarines start together in
  one corner (the briefing says a sergeant and four Space Marines), the
  cultists are spread around and inside the temple. Not yet compared with
  an in-game screenshot.

**Character types** in map files (a different numbering from RandChar.dat).
**[confirmed: the Scenario Builder's unit dump, FUN_0040e000 in
WH40K_TD.exe, names each number; stats in the campaign maps fit]**

| Type | Unit | Type | Unit |
|---|---|---|---|
| 0 | Deleted (empty slot) | 12 | Chaos Chaplain |
| 1 | Tactical Marine | 13 | Chaos Sorcerer |
| 2 | Assault Marine | 14 | Chaos Terminator |
| 3 | Devastator Marine | 15 | Khorne Berzerker |
| 4 | Terminator | 16 | Bloodthirster |
| 5 | Apothecary | 17 | Bloodletter |
| 6 | Techmarine | 18 | Flesh Hound |
| 7 | Chaplain | 19 | Lord of Change |
| 8 | Librarian | 20 | Flamer of Tzeentch |
| 9 | Captain | 21 | Pink Horror |
| 10 | Chaos Space Marine | 22 | Blue Horror (not placed in any campaign map) |
| 11 | Chaos Lord | 23 | Chaos Cultist |
| | | 24 | "not initialised" |

Correction: our earlier stat-based guesses had 17 = Flamer and 21 =
Bloodletter. Wrong: 17 is Bloodletter, 20 is Flamer, 21 is Pink Horror.
The four strong matches (16, 18, 19, 23) were right. Type 0 records (22 in
the campaign maps) are deleted units the editor left in the file.

**More unit fields** from the same dump (file offsets; they agree with
every field in the table above, which was found in WH40K.exe):
Health 0x130 (2 bytes), Action Points 0x132 (2), Terminator Honours 0x134
(4), Experience 0x194 (4), Experience for killing this unit 0x198 (2),
spells affecting the unit 0x1BE (8 bytes), alternative start square 0x1C8
(4, packed x/y/z), character-trigger number 0x1CC, jump-pack fuel 0x1D0
(2), known spells 0x1D2 (4 bytes), squares the unit covers 0x1DC (27 × 4),
movement-blocking bits 0x248 (27 × 4), sight-blocking bits 0x2B4 (27 × 4).
**[confirmed: FUN_0040e000 in WH40K_TD.exe]**

**Note:** placed units don't always stay inside RandChar.dat ranges (map 1
cultists have Toughness 27–35; RandChar says 5–15). Map designers set stats
by hand. **[confirmed: data]**

**Note:** the squares' byte 8 is 0xFF even in saves, so the map grid does
not record which unit stands where. **[confirmed: 15 saves]**

**Note:** a few units name items past the end of the map's item list:
map 3 `u29` (items 488–498) and `u30` (485), with 480 items; map 12
`u55` (891–901) and `u57` (878–888), with 878 items. What the game does
with such a link is **unverified** (it may read past the list or ignore
it); the client should treat a missing item as "none". **[confirmed:
data, all 15 maps]**

### 4.4 The other map records, from the Scenario Builder (`WH40K_TD.exe`) (2026-12-10)

The editor saves maps with the same layout the game reads.
**[confirmed: save FUN_0041e490 → FUN_0041e890 → FUN_00427030; load
FUN_0041e5e0 → FUN_0041e970; same order and record sizes as 4.1–4.2]**

- **Header (52 bytes)** as the editor writes it: 0x00 = 0; 0x04, 0x08,
  0x0C, 0x10 = the four bounds numbers (the same four values are written
  again after the grid); 0x14, 0x18, 0x1C = three numbers from editor
  functions (unknown); 0x24 = version 8; 0x26 = `WHMAP`; 0x30 = a random
  number 0–32766 (probably a map id or save stamp **[unverified]**).
- **On saving**, the editor also writes `ChapterNN.TXT` beside the map:
  `~~REACTOR~~` lines for reactors of type 3, `~~OBJECTIVE~~` lines for
  each objective, then `~~MISSIONDATA~~`. This is the file the game reads
  back (4.2). **[confirmed: FUN_00427030]**
- Records are saved from the object's memory starting 4 bytes in, so
  **file offset = memory offset − 4** for every record type.

**Common 64-byte header** (from data, all 15 campaign maps, 2026-12-10).
Units, vehicles, canisters, triggers, reactors, objectives, animated
objects and sound triggers all start with the same 64 bytes:
- bytes 0–2 are the position (level, y, x), as for units;
- byte 5 is a different number for each kind: units 0, vehicles 1,
  canisters 3, reactors 4, triggers 5, objectives 7 (one deleted
  objective has 0), animated objects 9, sound triggers 13. Probably a
  class number;
- byte 0x34 is always 2 and byte 0x3C always 50.

**Header fields from code** (the editor's map-object save, WH40K_TD
FUN_0042e580, and dump FUN_0042e2d0): byte 4 = direction (0 N, 1 NE,
2 E, 3 SE, 4 S, 5 SW, 6 W, 7 NW); byte 5 = object type (0 character,
1 vehicle, 2 spell, 3 canister, 4 reactor, 5 trigger, 13 audio trigger;
7 and 9 are not named there but are objectives and animated objects in
the data); bytes 8–11 = animation ID; bytes 12–13 = animation group
(signed). **[from code]** Bytes 0x34 and 0x3C are still
**[unverified]**.

**Items (equipment), 32 bytes** (editor save FUN_004256c0, dump
FUN_00424e70) **[from code]**: 0 type (0 deleted, 1 weapon, 2 grenade,
3 medipack, 4 scanner, 5 gene-seed, 6 clip, 7–10 door keys); 2–3 index
of the holder; 4 holder kind (0 character, 1 vehicle, 2 canister);
5 item trigger; 8–11 "ultra equipment"; 12 delay; 13 gene-seed taken
from (character); 14–15 the weapon this clip is in; 16–17 shots left;
18 key trigger; 19 status; 20 weapon definition (WeapDef.dat entry);
22–23 current clip; 24–27 combi-weapon flag; 28–29 second clip; 30
second clip status. Bytes 1, 6–7, 21, 31 not named.

**Squads, 8 bytes** (editor save FUN_00452430) **[from code]**: 0 squad
type; 1–5 the five members' unit numbers (255 = empty slot); 6 reactor.
Checked on map 1: every unit listed in a squad has that squad's number
at unit offset 0x320. What "reactor" means here (a reactor number, or
something else) is **[unverified]**.

**Squads, checked in all 15 maps (2026-12-11)** **[confirmed: data]**:
- `reactor` is the number of a reactor of type `premade_reinforcement`
  whose `premade_squad` is this squad's number: all 269 squads, both
  ways. Those reactors hold `enabled = 1`, `direction = n`, no message,
  `premade_vehicle = 255`, squad type / level / AI 0 (268 of 269).
- Every squad holds one character type, and its `type` is a squad-type
  number: 1 terminator, 2 tactical, 3 assault, 4 devastator,
  5 librarian, 6 techmarine, 7 apothecary, 8 chaplain, 9 captain,
  10 Chaos marine, 11 Khorne Berzerker, 12 Chaos terminator, 13 Chaos
  lord, 14 Chaos chaplain, 15 sorcerer, 16 Bloodthirster, 17
  Bloodletter, 18 Flesh Hound, 19 Lord of Change, 20 Flamer, 21 Pink
  Horror, 22 cultist. (23, Blue Horror, by the same pattern, is
  **unverified**: no map has one.)

**A new character in the Scenario Builder** **[from code: WH40K_TD.exe]**.
Memory offsets are file offsets + 4. 23 small functions (0x410F60 …
0x4115C0), one per character type, set the type (memory 0xDA), the
squad number (memory 0x324), call FUN_0040CBA0(stats group, level) and
then the armour set-up FUN_0040B090(armour type):

| Type | Stats group (`random_characters.txt`) | Armour |
|---|---|---|
| 1 tactical, 2 assault, 3 devastator | marine | power |
| 4 terminator | marine | terminator, honours set |
| 5 apothecary, 6 techmarine, 7 chaplain, 8 librarian, 9 captain | apothecary, techmarine, marine_chaplain, librarian, marine_captain | power |
| 10–13 Chaos marine, lord, chaplain, sorcerer | chaos_marine, chaos_lord, chaos_chaplain, sorcerer | power |
| 14 Chaos terminator | chaos_terminator | terminator, honours set |
| 15 Khorne Berzerker | khorne_berzerker | power |
| 16 Bloodthirster | bloodthirster | bloodthirster |
| 17–20 Bloodletter, Flesh Hound, Lord of Change, Flamer | (same names) | daemonic aura |
| 21–22 Pink and Blue Horror | pink_horror, blue_horror | horror |
| 23 cultist | chaos_cultist | primitive |

FUN_0040CBA0 then:
- rolls weapon skill, ballistic skill, max health, leadership,
  toughness, strength, max action points and initiative, each a random
  whole number from the level's min to max; health = max health;
  kill experience, hand attacks, fear and terror radius and terminator
  honours from the level's record; rank = level;
- empties the weapons, clip and 12 equipment slots, spells affecting,
  known spells, alternative start, covers; character trigger 0xFFFF;
  extra animation −1; colour translation 255; squad place 0;
- byte 0x19F (file) = a random number 0–5 **[meaning unverified]**;
- picks a random name: from the Ultramarine names for types below 10,
  else from the Chaos names (FUN_004266F0 / FUN_00426740);
- reinforcement levels 0 and chances 100 (FUN_00445F00);
- assault marine: jump fuel 120 (0x4BDEF4); Flesh Hound: byte 0x321
  (file) = 7; header byte 0x3C (file) = 50 (0x4BDF04);
- psykers (FUN_0040CEF0): librarian and sorcerer learn level + 1
  different random powers; a roll r of 0–9 gives power r, except 2 → 3,
  4 → 5, 7/8/9 → 22/23/24 (so 0, 1, 3, 5, 6, 22, 23, 24); the Lord of
  Change learns 22, 23 and 24.
- Armour (FUN_0040B090) sets the rating: power 40, terminator 110,
  bloodthirster 110, daemonic aura 30, primitive 10, horror 0
  (0x4BDF20–0x4BDF30, 0x4F7810), and one or two protection values of
  60 (0x4BDF34; two for terminator and bloodthirster armour, the
  `0000003c0000003c` in `raw_0149`). All match the 895 placed units.

Not set by FUN_0040CBA0: the animation group. In the data it is fixed
per type (§4.5 list); the Blue Horror is in no map, but group 25
shows a blue horror (looked at the converted sheet) **[confirmed:
picture]**. The blocking bits are the same for all normal units
(`00402000 00002010`, 25 zero words) for 859 of 892 normal units, and
for the big daemons (3 × 3 × 3 squares) **[confirmed: data]**. 33 units
have `00400000 00402010` or `00402000 00000000` instead; not tied to
facing; what they mean (a crouching pose?) is **[unverified]**. New
characters get the common pattern. `covers` lists the unit's square and
the one above it; a big daemon covers x−1…x+1, y−1…y+1, z…z+2 in the
order seen in map 13 **[confirmed: data]**.

**Animated objects, 0xE8 bytes + command queue** (editor save
FUN_00409040) **[from code]**: the 64-byte header; 0x40 animated type;
0x44 eight animation IDs (4 bytes each); 0x64 eight squares covered;
0x84 eight sight-blocking words; 0xA4 eight move-blocking words; 0xC4
visibility; 0xC5 protection; 0xCC minimum delay (ms); 0xD0 delay range
(ms).

**Audio (sound) triggers, 0x188 bytes** (editor save FUN_0040a460)
**[from code]**: the 64-byte header; 0x40 trigger type; 0x44 needs line
of sight; 0x48 radius; 0x49 wave file name (text); 0x150 volume; 0x154
adjusted volume; 0x158 distance of nearest character; 0x15C sound ID;
0x160/0x162 minimum/maximum random interval; 0x164 next time to play;
0x168 audio trigger type; 0x16C constant-volume flag; 0x16E play
status; 0x170/0x172/0x174 x, y, z. The adjusted volume, distance, next
time and play status look like run-time state **[unverified]**.

**Multiplayer starts, 8 bytes** (editor save FUN_0043ec20): bytes 0–2
position; the rest not named.

**Mission data block, 0x948 bytes** (one per map) **[from code]**. The
editor keeps it at one fixed address (0x7b29b8) and saves it whole
(FUN_00427030). Here file offset = memory offset (no 4-byte skip). Two
editor dialogs fill it; the labels come from the dialog resources (212
"Mission Setup", 213 "Mission Ending"):
- 0x000, 255 bytes: mission title (empty in all 15 maps).
- 0x0FF, 2048 bytes: the editor's copy of the briefing. The game reads
  the briefing from `ChapterNN.TXT` (4.2), and in map 1 the two copies
  differ (the TXT has two more equipment lines), so this copy can be out
  of date.
- 0x908–0x934, 4 bytes each, 0/1: which forces the player may take.
  In order: Terminators, Tactical Squad, Devastator Squad, Assault
  Squad, Captain, Chaplain, Apothecary, Techmarine, Librarian, Vehicle
  1, Vehicle 2, Vehicle 3. The hero boxes are only enabled when the map
  has a unit of a matching type; the type numbers the editor checks
  (9, 8, 7, 6, 5 for Captain, Chaplain, Apothecary, Techmarine,
  Librarian) do not line up with our unit type list in 4.3 except for
  9 and 6. **[Confirmed in game, 2026-12-10]**: the flags follow the
  dialog labels. In mission select, mission 3 offers a Librarian,
  mission 8 adds a Techmarine and an Apothecary, mission 14 adds a
  Chaplain, and mission 15 adds the Captain, exactly as the flags say.
  The unit data settles which of the two it is: our type order in 4.3
  is right, so the editor's check (FUN_004288b0) does not take a unit
  type. **[confirmed from data + game, 2026-12-10]** In every map the
  hero types present (unit offset 0xD6) match the hero flags exactly,
  with our numbering: map 3 has one hero, type 8, and the game offers a
  Librarian there; map 8 adds types 5 and 6 (Apothecary, Techmarine);
  map 14 adds type 7 (Chaplain); map 15 adds type 9 (Captain). The
  Librarian is type 8 in all 13 maps that have one (maps 3–15). What the
  numbers 9, 8, 7, 6, 5 passed to FUN_004288b0 mean is still
  **[unverified]**.
- 0x938: 1 = "Ultramarine perspective", 0 = "Chaos perspective".
- 0x93C, 1 byte: turn limit (0 in all 15 maps).
- 0x940: "Secure Area"; 0x944: "Must Leave Map" (0/1).
- 0x904 is 1 in every map, and no editor code was found that uses it
  **[unverified]**. Other bytes are always 0.

Across the 15 campaign maps the flags grow as the campaign goes on (map
1 allows only the Tactical Squad; map 15 allows everything except
vehicles), which fits their meaning.

The briefing the game shows (`ChapterNN.TXT`, `line` keys) has at most
248 characters on a line in the 15 maps; what the game allows is
**[unverified]**. The client shows the `line` keys, not the editor's
own copy (`editor_briefing`).

All offsets below are file offsets. Source: the editor's "DUMP" debug
functions, which print each field with its name, and its edit dialogs.
Each type list was checked against the 15 campaign maps.

**Triggers (196 bytes)** — things that start events.
**[confirmed: FUN_004598f0 dump, FUN_00459d90 + dialog titles]**

| Offset | Field |
|---|---|
| 0x40 | Type: 0 deleted, 1 Proximity, 2 Turn, 3 Character, 4 Minimum enemies, 5 Key, 6 Button, 7 Destroy object |
| 0x41 | 50 bytes: reactors this trigger enables |
| 0x73 | 50 bytes: reactors this trigger activates |
| 0xA8 | Single use only (4 bytes, 0/1) |
| 0xAC | Line of sight needed (4 bytes, 0/1) |
| 0xB0 | Radius |
| 0xBC / 0xBD | Max count / current count (turn trigger counts down) |
| 0xBE | Character-trigger kind (dialog: proximity, death, first hit) **[order unverified]** |
| 0xBF / 0xC0 | Minimum / maximum number of enemies |
| 0xC1 | Key colour (red, green, blue) **[order unverified]** |

Types 6 and 7 are missing from the dump text but have their own dialogs
("Button Trigger", "Destroy Object Trigger"). Campaign maps use all 8
types; type 7 is the most common (410 of 698).

**Reactors (352 bytes)** — things that happen when triggered.
**[confirmed: FUN_004450b0 dump + dialog titles]**

| Offset | Field |
|---|---|
| 0x40 | Enabled (0/1) |
| 0x41 | Type: 0 deleted, 1 Door lock, 2 Trap, 3 Information (message), 4 Premade reinforcement, 5 Generic reinforcement |
| 0x42 | Trap weapon: item index (2 bytes) |
| 0x44 / 0x48 / 0x4C | Auto-targeting / one shot per turn / has shot this turn (4 bytes each) |
| 0x50 | Message text (256 bytes) |
| 0x150 | Sound file name (8 bytes; "NO FILE" when none) |
| 0x158 / 0x159 | Premade squad / premade vehicle number |
| 0x15A / 0x15B / 0x15C | Generic reinforcement: squad type / level / AI type |

Campaign maps also hold 8 reactors of **type 6**, which neither the dump
nor any dialog names. **[unknown]**

**Triggers and reactors in the 15 maps (2026-12-11)** **[confirmed:
data]**:
- A square holds at most one reactor (980 of 980); 15 squares hold two
  triggers; 445 squares hold a trigger and a reactor. A trigger lists at
  most 24 reactors.
- A trap's weapon (`trap_weapon`) is an item of its own: type weapon,
  `holder_kind` unit, `holder_index` 65535 (or 255 in older maps), held
  by no unit, `ultra_equipment` 0; no two traps share one (414 traps).
- A **character** trigger names its character in `min_enemies` (the
  unit number; 35 of 35 name a unit), and that unit's
  `character_trigger` usually names the trigger back (22 of 35).
  Which of the two the game reads is **[unverified]**.
- A **key** trigger's door key is an item whose `key_trigger` names the
  trigger (2 of 3).
- A message reactor's in-game text is its `message` lines (from
  `ChapterNN.TXT`, MAP_FORMAT); `record_message` is the text kept in
  the record. The longest `message` line is 169 characters. Each of the
  50 message reactors in the 15 maps has exactly one `message` line;
  2 of them (map 6 r16, map 11 r56) are empty.
- Usual values per type (most maps): proximity single use, line of
  sight, radius 1–4; button not single use; destroy object single use,
  bytes `raw_00c2` 03 00; generic reinforcement squad type 22, AI 5;
  trap facing 8 (fires at its own square, §5.8).

**Objectives (608 bytes)** **[confirmed: FUN_0043d0c0 dump]**

| Offset | Field |
|---|---|
| 0x40 | 0 deleted, 1 primary, 2 secondary |
| 0x41 | Kind: 0 reach a square, 1 a unit, 2 a map object, 3 an item |
| 0x48 | Which object in the square (1 left wall, 2 right wall, 3 centre), or the item number |
| 0x4C | Goal: 0 get to, 1 kill/destroy, 2 manipulate object, 3 pick up item |
| 0x4E | Action points needed (2 bytes) |
| 0x50 | Radius |
| 0x51 | Result: 0 instant victory, 1 instant defeat, 2 counts as one goal met |
| 0x52 | Who must do it: 0 anyone, 1 Techmarine, 2 Apothecary, 3 Chaplain |
| 0x54 | Experience reward (2 bytes) |
| 0x58 / 0x5C | Alternative "destroy" allowed (4 bytes) / its experience (2 bytes) |

**What an objective is about** **[confirmed: data, all 21 objectives in
use in the 15 maps; from no code yet]**:
- a character: its unit number is byte 0x5E (0xFF otherwise; 6 of 6),
  and `pos` is the character's square;
- an item: its item number is the 2 bytes at 0x4A (low byte first; 3 of
  3, e.g. map 1: 386 = door key i386), and `pos` is the square of the
  canister holding it;
- a map object: `which` 3 = the object in the middle, 2 = the right
  wall (1 = left wall, from the dump); every one has that on its square;
- a square: `pos` and `radius`.
- After 0x5E: byte 0x5F (always `0`, 0x30), then two 256-byte texts at
  0x60 and 0x160 (the editor's own copies; the game's text is the
  `message` from `ChapterNN.TXT`). `which` is 3 in 2 item objectives;
  it seems not to matter there **[unverified]**.
- Whether the game follows the unit number or `pos` when the character
  moves is **[unverified]**.

**Canisters (68 bytes)** — containers on the map. 0x40 = type (0 deleted,
1 single item, 2 dead body, 3 box, 4 pile); 0x41 = body type.
**[confirmed: FUN_0040acf0]**

**A canister's picture** (FUN_0040ABB0, called by FUN_0042A480 with the
number of items n and the picture of its first item) **[from code;
checked against all 135 canisters in use in the 15 maps, in the editor tests]**.
The picture is a frame of `can.obj`, saved as `animation_group`; d =
facing 0–7 (`direction`, 0 N … 7 NW):
- single item: n ≤ 1 → the item's picture; n ≥ 2 → it becomes a pile;
- pile: n = 1 → it becomes a single item again; n = 2 or 3 → frame
  147; n ≥ 4 → frame 148;
- dead body: 159 + 8 × body type + d for body types 0–2, else 157 + 8
  × body type + d;
- box: 149 + d.

**An item's picture** (FUN_00425460; memory = file + 4) **[from code]**:
weapon: weapon number + 55, or the weapon number itself when `ultra_equipment`
is not 0; grenade: a byte of its weapon's record + 109 (probably the
ammo type, which gives 133–142: **[unverified]**); medipack 143;
scanner 144; clip: ammo type + 109; door keys: type 7 a byte of its key
trigger's record + 175 **[unverified]**, type 8 → 180, 9 → 179, 10 →
178. Gene-seed has no picture (the function reports an error).

**In the data** **[confirmed: data, all 15 maps]**: a single item's
`body_type` is its item's `weapon_def` (5 of 5), or 64 for a door
key (2 of 2; why is **[unverified]**); boxes have
`body_type` 149; no map has a pile. Clips hold the clip size of the
first weapon using that ammo (4,908 clips, ammo 0–22), except missiles
(ammo 19–22, no weapon with a clip), which hold 5, like the missile
launcher's; 2 of 12 Reaper clips hold 300 instead of 600, and 5 of
147 MK1 plasma pistol clips 16 instead of 6. Items hold
`key_trigger` 255, `status` 0, `item_trigger` 255, `from_unit` 255;
`ultra_equipment` is 1 for most, 0 for 527 weapons and 65 clips (what it
means is **[unverified]**).

**Vehicles (1336 bytes)** **[confirmed: FUN_0045b2c0]**
- 0x40 type: 1 Ultramarine Rhino, 2 Ultramarine Predator, 3 Ultramarine
  Land Speeder, 4 Ultramarine Dreadnought, 5 Chaos Rhino, 6 Chaos Predator,
  7 Chaos Dreadnought (0 deleted).
- 0x41–0x46: BS, WS, S, T, Ld, max AP. 0x4A: AP (2). 0x4C: out of control.
  0x60: experience for destroying (2). 0x62: reinforcement reactor number.
  0x64: 4 weapons (2 bytes each); 0x6C: their ammo. 0x7A: height.
  0x7C / 0xE8 / 0x154: 27 covered squares / sight bits / movement bits.
  Armour, 4 sides each: hull 0x1C2, tracks 0x1C6, turret 0x1CA, legs
  0x1EC, body 0x1F0, right arm 0x1F4, left arm 0x1F8. Turret direction
  0x1CE. Passengers: 10 unit numbers at 0x1D8.

**The 10 vehicles in the maps** **[confirmed: data, 2026-12-11]**:
- **Squares:** every vehicle fills the 3 × 3 squares around its `pos`
  (its bottom middle square), 3 levels high, listed in the same order
  in all 10 (top level, then part of the middle, the bottom, the rest
  of the middle; the order its picture parts are drawn, §4.5).
- **Sight and movement bits** are equal, and the same in all 10,
  whatever the type or facing. Each square is split into 3 × 3 × 3 small
  cells, bit 9z + 3y + x; the vehicle fills the 7 × 7 × 7 small cells
  around the middle of the square above `pos` (small cells −2…4 in x
  and y, 1…7 in z, counted from the start of the `pos` square).
- **Weapons and ammo** (file 0x64 / 0x6C) are item numbers: a weapon
  item (holder 65535, `holder_kind` unit, its clip linked) and a clip
  item for each of the template's weapons and ammo types, weapons
  first. They match new items made as in B13 (shots = clip size).
- **Template:** stats, armour (hull 0x1C2, tracks 0x1C6, turret 0x1CA,
  Dreadnought limbs 0x1EC–0x1FB), turret group (0x1D4) and height come
  from `VehicDef.dat` (`rules/vehicles.txt`). The turret's animation id
  (0x1D0) is the vehicle's + 1 (6 of 6); the turret faces as the vehicle
  (5 of 5), and turret direction is 4 without a turret (5 of 5).
  Animation ids are unique in a map; whether the game makes them again
  at load, as for units, is **[unverified]**.
- **Room for passengers** (0x1E4) is 10 in 8 of 10, also where the
  template says 0; 0 in map 11's two Dreadnoughts.
- **Reinforcement:** each vehicle has a premade reinforcement reactor
  with `premade_vehicle` = its number and `premade_squad` 255, and the
  vehicle's 0x62 names that reactor, in maps 4, 11, 12 and 14 (6 of
  6); in map 10 the numbers do not line up. The reactor stands on the
  vehicle's square in 5 of 6.
- Unknown bytes, the same in most: 0x4C–0x5F (three 1.0 floats and
  "alive" 1; 10 of 10), 0x51E (1 for all Ultramarine vehicles, 5 for 3
  of 5 Chaos ones), 0x522–0x524 (100 three times, 8 of 10), 16 bytes
  0xFF at 0x525 (spells on it: none). **[unverified]** what 0x51E and
  0x522 mean.
- Rebuilding each of the 10 from its template this way gives every key
  and byte back except 8 bytes (map 10: 0x51E, 0x522–0x524; map 11:
  0x1E4) **[confirmed: test]**.

**Mistakes and leftovers in the maps (2026-12-11).** What we know,
from the program, the manual and the 15 maps (the client must cope
with these):
- The original Scenario Builder has no map check: `WH40K_TD.exe` holds
  no message about too many squads or vehicles, keys, objectives or
  limits (string search for squad, vehicle, key, objective, limit,
  maximum, "too many"; only file-load and save errors). **[from code]**
- "None" is written two ways: `character_trigger` is 255 in 650
  characters and 65535 in 213; an item's `holder_index` is 255 in 238
  items held by a "unit" and 65535 elsewhere. Both mean none.
  **[from the maps]**
- The manual's limit, "a total of nine squads and twelve vehicles …
  for both sides", cannot count Chaos squads: every campaign map has
  8–20 Chaos squads (by first member) besides 1–8 Ultramarine ones. It
  probably limits the player's squads. **[unverified]** Vehicles: at
  most 4 in a map.
- Characters stand in map objects whose type blocks movement in some
  small cells (up to 9 of 27, type 190), never in one that blocks all
  27. **[from the maps]**
- The original maps hold three leftovers the editor never cleaned up:
  map 5 character u26 names deleted trigger t62 (`character_trigger =
  62`), map 5 character trigger t54 watches deleted character u35, and
  map 10 Chaos Predator v3 stands at level 2 with the nearest floor at
  level 0 (nothing under it). What the game does with them is
  **[unverified]**.
- Maps 3 and 12 have no objective; both set `secure_area = yes`.

### 4.5 Asset files: sound, pictures, sprites (2026-12-11)

Converted into `../data` (§6.1). Everything here is from the files themselves (byte offsets),
not from the program code.

**Sound bank `Sounds\wh40k.ds`** (19 MB). Entries of 0xCC bytes, one
after another from offset 0, until a name that doesn't end in `.wav`:
997 entries, ending at 0x31A7C.

| Offset | Size | Meaning |
|---|---|---|
| 0x00 | 4 | data size in bytes; `FFFFFFFF` for a loose file |
| 0x04 | 4 | data offset in the bank |
| 0x08 | 128 | file name, zero-padded (e.g. `amb_01bird.wav`) |
| 0x88 | 4 | 1 = the sound is a loose file in `Wav\`, 0 = inside the bank |
| 0x8C | 4 | 0x42 / 0x43 for ADPCM, 0x48 for PCM; meaning **unverified** (not needed) |
| 0x90 | 8 | `ecf48900 00000000` in every entry; **unverified** (not needed) |
| 0x98 | 52 | the sound format, a standard Windows `WAVEFORMATEX` with its ADPCM extra bytes |

- 858 sounds are inside the bank, 139 are loose: the 139 loose entries
  are exactly the 139 files in `Wav\`, no more, no fewer.
- Bank data starts at 0x66008 and the sounds follow each other with no
  gaps; the last one ends at the end of the file. Eight bytes at
  0x66000 (`e5 03 00 00 58 02 …`; 0x3E5 = 997, the entry count) are
  **unverified** and not needed.
- Formats: 876 mono MS ADPCM (Microsoft's 4-bit compression, 22,050 Hz,
  512-byte blocks), 13 stereo MS ADPCM, 108 16-bit PCM. The loose WAVs
  use the same three.
- The client gets every sound as a 16-bit PCM WAV under its own name in
  `../data/sounds/`, plus `sounds.txt` (where it came from, its original
  format, channels, rate, length). Checked: our ADPCM decoder gives the
  same samples as Windows' own decoder (msacm32) for all 889 ADPCM
  sounds.

**Pictures `Pic\*.pcx`:** standard 8-bit PCX with a 256-colour palette
at the end; 640×480, 800×600 and 1024×768. Each becomes a 256-colour
PNG with its own palette, nothing see-through.

**Sprite banks.** The menu art (`Menu\*.obj`), fonts (`Fonts\*.spr`),
`Cursor\Cursors.cur` (not a Windows cursor despite its name: 38 frames)
and the unit animation (`Anim\WarHammer.ani`) all use the same sprite
container as the map art (EDITOR_SPEC §1.3a). All menu (5,493), font
(3,034) and cursor (38) frames decode with no error. Drawn with the
`wh40k.pcx` palette, the menu art shows the right colours (checked by
eye on `Main.obj`). Each bank becomes a PNG sheet plus a `.txt` frame
list (place on the sheet, drawing offset), like the tileset sheets. The
`.mnu`/`.mni` menu layouts and `.fnt` font descriptions are text and
are copied unchanged for now. `Cursor\*.ani` are standard Windows
animated cursors and are copied.

**Cutscenes `SMK\*.smk`** (13, 102 MB): Smacker video (`SMK2`),
640×480 (`LOGOS`) or 640×320 (the 12 movies), 22,050 Hz mono sound.
The frame rate is about 14 per second (50000/3571; `movie2` 1000/71,
`LOGOS` 50000/3333). Converted with ffmpeg to WebM (VP9 video, Opus
sound) in `../data/video/`, keeping every frame at its original time;
`video.txt` lists them.

**Unit animation `Anim\WarHammer.ani`** (417 MB): one sprite container
with 188,286 frames; its index and data sizes add up exactly to the
file size.

**Animation index `Idx\WarHammer.idx`** (1.8 MB) **[from code, checked
on the file]**. WH40K.exe loads it at start-up (FUN_00477440 →
FUN_004bc850 opens `WarHammer.idx`; FUN_004bcf40 opens the `.ani`).
The readers are FUN_004f2350 (ID entry), FUN_004f23b0 (sequence list
entry), FUN_004f2410 (find a sequence by its 4 keys) and FUN_004f24d0
(sequence header + steps); FUN_004bc610 ("SetupAnimInfo") and
FUN_004b7d20 ("AddIdxEntry") use them. All little-endian:

| Part | Where | Layout |
|---|---|---|
| ID table | offset 0, 512 entries × 12 bytes | list offset (u32), sequence count (u32), first `.ani` frame of this ID (u32) |
| Sequence list | at the list offset, count × 12 bytes | 4 key bytes, sequence offset (u32), step count (u32) |
| Sequence | at the sequence offset | 20-byte header: first frame (u16), last frame (u16), last again (u16), 1 (u16), 12 zero bytes; then one 6-byte step per frame: three signed 16-bit numbers |

- Frame numbers in a sequence count from the ID's first frame. A
  sequence is looked up by (animation ID, 4 keys); the game searches
  the list for an exact match of all 4 bytes (FUN_004f2410).
- Checked on the file: 504 of the 512 IDs are used, with 23,263
  sequences and 188,253 steps. Every sequence's last − first + 1 equals
  its step count, and the header's other fields are always as shown.
  The last sequence ends exactly at the end of the file. ID frame
  ranges follow each other without overlap; 188,222 of the 188,286
  frames are used by some sequence.
- **The animation ID is the "group ID"**, and **the 4 keys are A/W/D/M**:
  the game's own debug text says "GroupID %d A/W/D/M %d/%d/%d/%d"
  (0x531C20, 0x5300A4). **[from code]**
- **Group ID = `animation_group`** of the unit, vehicle, animated
  object or map effect (unit file offset 0x0C, in memory +0x10;
  FUN_0043f9f0 passes it). A canister's `animation_group` is not a
  group but a frame of `Obj\can.obj` (below). In the converted maps: groups 1–26
  are character types (1 tactical, 3 assault, 5 devastator, 6
  terminator, 8 apothecary, 9 techmarine, 10 chaplain, 11 librarian, 12
  captain, 13 Chaos marine, 14 Chaos lord, 15 Chaos chaplain, 16
  sorcerer, 17 Chaos terminator, 18 Khorne Berzerker, 20 Bloodletter, 21
  Flesh Hound, 23 Flamer, 24 Pink Horror, 26 cultist; Bloodthirster
  198, Lord of Change 217), vehicles 27 Rhino, 46 Predator, 84 Land
  Speeder, 103 Dreadnought, 141 Chaos Predator, 179 Chaos Dreadnought;
  149–156 boxes, 159–299 dead bodies, 234–250 animated objects, 422–503
  map effects. **[confirmed: data]** Groups 2, 4 and 7 are used by no
  map; probably the second animation of Ultramarine types 1–4 (unit
  0x690) **[unverified]**.
- **A = action**, numbered as the 36 columns of `HasAction.dat`
  (`rules/animations.txt`: 0 none, 1 anim, 2 walk, … 33 shoot, 34
  death, 35 fromwarp). FUN_0043f9f0 asks for A = 15 when a unit
  crouches; each group uses only actions that fit it (daemons
  `fromwarp`, psykers `cast`, techmarine `tech_work`). **[from code;
  confirmed: data]**
- **D = facing + 1** (FUN_0043f9f0): 1 = up the screen, then clockwise
  (3 right, 5 down, 7 left). The walk steps add up to straight up for
  1, right for 3 (113 px), down for 5, left for 7, and 2:1 isometric
  diagonals for 2, 4, 6, 8. **[from code; confirmed: data]**
- **W and M for character actions** (FUN_0044f1a0) **[from code]**: a
  character holds two items (unit +0x1A6 and +0x1D2 in memory); each
  item's first byte in the item table (0x8C45C8, 0x24 bytes each) is a
  weapon number as in `WeapDef.dat`. Master-crafted and named weapons
  count as their plain weapon (42→5 Bolter, 43→6 Flamer, 44→8 Plasma
  Gun, 45→0, 46→1, 47→2, 48→21, 49→24, 50/52→25, 51/53→26, 55→54).
  - W = first item's weapon + 1; 0 if that hand is empty, and always 0
    for type 20 (Flamer of Tzeentch). If the second item is weapon 23
    (Lightning Claws), 29 (Hell Blade) or 41 (Thunder Hammer and Storm
    Shield), W is that weapon + 1 instead.
  - M = second item's weapon + 13; 0 if either hand is empty, and
    always 0 for types 1, 3, 10 and 23 (tactical, devastator, Chaos
    marine, cultist: one weapon only).
  - Checked: the terminator group walks with W 17 / M 44 = Assault
    Cannon + Terminator Power Fist; techmarine `tech_work` only has M 52
    = Techmarine Power Axe; groups 1, 5, 13 and 26 only have M = 0.
    **[confirmed: data]**
  - All 878 characters in the 30 converted maps have a sequence for
    exactly their W, M and facing worked out this way (from their
    `ranged_weapon` = file 0x1A2 and `melee_weapon` = 0x1CE items'
    `weapon_def`), in `stand` or, for groups without `stand`
    (terminators, cultists, daemons), `walk`. **[confirmed: data, all
    30 maps]**
  - For other actions (vehicles `shoot`, `explosion`, `projectile`,
    `smoke`, `spellfx`) W and M mean something else, e.g. spell effects
    have W 89–114 and explosions M 126–129 **[unverified]**.
- **Where a frame is drawn**: a frame's offset is from the same square
  anchor as the map tiles. Unit `stand` frames are centred on x 273 (the
  floor diamond's middle: floor offset 209 + 64) with the feet at y 351
  to 374 (the diamond's centre is at 354). **[from data]** The square
  anchor (FUN_00455df0, used for vehicle parts): x = (x − y) · 64 − 64,
  y = (x + y) · 32 − 48 · level − 32, the same as the map tiles'.
  **[from code]**
- **Vehicles are drawn in parts** (FUN_004abe40, called for every
  vehicle from FUN_004a7e00) **[from code; confirmed: data]**:
  - The number of parts comes from the height byte (file 0x7A, memory
    +0x7E; FUN_004aa880): height 1 → 9 parts, 2 → 14, 3 → 19 (other
    values: error "Invalid Height in GetNumAnimated…").
  - Part k (from 0) is group `animation_group` + k, keys walk(2) / 0 /
    D / 0 with D = `direction` (file 4) + 1, drawn on the k-th square of
    `covers` (file 0x7C, one dword per square: x = byte 2, y = byte 1,
    level = byte 0) through the usual square anchor (FUN_00455df0). All
    parts make one link object (FUN_004b9ed0 / FUN_004bcb50), set to
    play once and stand on its first frame (FUN_004bae90,
    FUN_004bb0f0).
  - A destroyed vehicle (file 0x5C = 0) adds death(34) / 0 / D / 0
    instead (FUN_004ba030) and stands near its end: frame total − 2
    (FUN_004bce30 gives the frame count) **[which frame exactly:
    unverified]**.
  - A turret (group at file 0x1D4, memory +0x1D8, from `VehicDef.dat`
    via FUN_004ab050; 0 = none) is a second link object with the same
    number of parts on the same squares: group turret + k, keys anim(1)
    / 0 / turret direction (file 0x1CE) + 1 / 0.
  - So each vehicle type owns a run of 19 groups: 27–45 Rhino, 46–64
    Predator, 65–83 Predator turret, 84–102 Land Speeder, 103–121
    Dreadnought, 122–140 Chaos Rhino, 141–159 Chaos Predator, 160–178
    Chaos Predator turret, 179–197 Chaos Dreadnought. Most parts are
    1 x 1 placeholders for a given facing: in the 30 converted maps
    (10 vehicles, all height 3, none destroyed) every part's sequence
    exists, and 4 to 9 of the 19 hull parts and 3 or 4 turret parts
    hold a real picture. **[confirmed: data]**
  - A Dreadnought fielded as a unit is drawn by FUN_0044bd70 instead:
    19 parts, keys walk / W / D / M with the unit's weapons. Map
    vehicles always go through FUN_004abe40.
- **Map effects and animated objects** (`animations.txt`; FUN_00436890)
  **[from code; confirmed: data]**: one animation with group
  `animation_group`, keys anim(1) / 0 / 1 / 0, starting at frame 0
  (unless flag 0x20 at memory +0x38 keeps the saved frame, or the group
  is 418, which starts on a random frame). Item drops (FUN_00436d80)
  and boxes left by broken objects (FUN_00436fb0) are made the same
  way. All 34 effect groups used by the maps have a real first frame
  for these keys.
- **Canisters are not animations** (FUN_0043dab0) **[from code;
  confirmed: data]**: a canister (single item, dead body, box, pile) is
  drawn as one frame of the sprite bank `Obj\can.obj` (bank number in
  DAT_00873c92, loaded with `token.obj`, `Man_Shadow.obj` and
  `specials.obj` for every map by FUN_0045b210), frame =
  `animation_group` (file 0x0C), on its square (FUN_00455e60, the same
  anchor as tiles, plus the frame's offset; FUN_0045bb40). `can.obj`
  has 301 frames (0–300): boxes 149–156 (one per facing), dead bodies
  159–299, items below. Every canister in the 30 maps uses a real frame
  (0–299). A dying character leaves a body canister with frame 0x9F
  (159), type 2 (FUN_004439a0).
- **Mission-marker tokens** (`Obj\token.obj`, 7 frames: 0 dice, 1
  target, 2 light bulb, 3 traffic light, 4 switch box, 5 chequered
  flag, 6 green floor outline) **[from code; bits from data]**: the
  square drawing code FUN_00457360 draws a token frame on a square
  for each marker bit at cell +12, each behind its own view switch
  (word at 0x6B9172), in this order: 0x1 → frame 5 (switch 0x100),
  0x40 start → 3 (0x200), 0x20 → 2 (0x20), 0x100000 objective → 1
  (0x400), 0x10000 reactor → 2 (0x1000), 0x100 trigger → 4 (0x80).
  Then the square's canister (0x400) and characters. Bank number in
  DAT_00873c94 (= canister bank + 1, FUN_0045b210). Bits 0x1 and 0x20
  are in no map; what frames 0 and 6 are for is **unverified**. The
  game itself only shows these in the editor **[unverified]**.
- **Steps**: the first two numbers are the screen movement in pixels for
  that frame (they match the facing, above). The third is +4 or −4 in
  walks (first half +, second half −) and 0 in most others; meaning
  **unverified**.
- Converted to `../data/animation/`: per group one PNG sheet
  (`anim_NNN.png`) and a `.txt` with its sequences (the 4 keys; action,
  weapon and second weapon by name, facing, frames, steps) and frames
  (place on the sheet, drawing offset); `animations.txt` lists the
  groups with what uses them. The banks every map loads besides its
  own set (`Obj\can.obj`, `token.obj`, `Man_Shadow.obj`,
  `specials.obj`) go to `../data/shared/` as `.png` + `.txt` in the same
  frame format (no sequences).


## 5. Game rules

Numbers come from the data files; formulas still need the code or in-game
tests. See FINDINGS.md §5.

- Turn structure and action points — each unit has AP per turn; costs in
  `GenericData.dat` (walk 3, run 2, turn 1, fire = weapon's AP).
  **[confirmed: data]** Several manual values differ: medi-pack 20 (data
  10), scanner 30 (data 15), unjam 25 (data 15). **The game uses the
  data** **[from code: GenericData.dat is read at start-up, FUN_00471960,
  into the globals the rules use]**. Converted: `rules/game.txt`.
- Movement and terrain costs — per tile type in `Defs.dat`. **[confirmed: data]**
- Line of sight — tiles block sight per side and height (`Defs.dat`); the
  algorithm itself is not known. A stand-in: trace a straight line
  through each square's 27 small blocking cells, with floors blocking
  lines that pass between levels **[our own, unverified]**. The eye
  height, which grid row is north, how floors and slopes count and
  whether units block all still need the game's code (the fire action
  FUN_00444ea0 → hit chance FUN_00446fc0 asks for line of sight, a
  place to start). The visibility check of §5.1 and the bullet tracer of
  §5.6 are decoded and are the best lead.
- Slopes — a floor's `GRADIENT` (tileset `slope`) says which corners of
  its square are one level (48 px) higher, as seen on screen: `N` the
  bottom (front) corner, `E` the left, `S` the top (back), `W` the
  right; `NE`/`SE`/`SW`/`NW` the two corners on either side (`NE` = left
  and bottom). `INVERTED` lifts every corner except the one the opposite
  direction lifts (inverted `N` = all but the top). **[from the
  pictures: the left, top and right corners match on 861 of 884 sloped
  floor pictures in the 15 tilesets; the front corner could only be
  measured on hills, not on built ramps and stairs. 10 pictures in
  map 15 (`h_starz`/`h_bridg` 025–029) match a different slope than
  their type: unexplained. How the game uses slopes for movement or
  sight is not read yet.]**
- Hit chance — decoded, see 5.1. Damage — characters 5.2, vehicles 5.3, walls 5.4.
- Morale — decoded, see 5.10. It matches the manual's "highest
  Leadership within 5 cells".
- Psychic powers — powers in `SpellDef.dat`, with a success table in
  the manual.
- Enemy AI — roles (`Random_AI.dat`), action weights (`PWeight.dat`), target
  priorities (`GenericData.dat`). **[confirmed: data]**
- Campaign flow and experience — XP and ranks in `Accounting.dat` (ranks at
  0/500/1800/3500; manual says 0/1000/2300/3600). **[confirmed: data]**

### 5.1 Ranged hit chance (decoded 2026-12-10)

**[confirmed: WH40K.exe — fire action FUN_00444ea0, hit roll FUN_00444db0,
hit chance FUN_00446fc0, BS FUN_0043ecd0, range bonus FUN_004b3490]**

1. **Distance** = the largest of |dx|, |dy|, |dz| in squares (a diagonal
   step counts as 1).
2. **Out of range → 0 %.** Guns: beyond the weapon's maximum range.
   Thrown items (grenades): beyond Strength ÷ 4 squares.
3. **Start value:**
   - Guns: shooter's BS + the to-hit bonus of the carried ranged and melee
     weapons + the weapon's range bonus (its short-range bonus if the
     distance is within short range, otherwise its long-range bonus).
   - Thrown items: BS + weapon bonuses, no range bonus.
4. **Point blank:** within 5 squares, **+50**. Chaos units (types 10–23)
   only get this when an extra check passes (FUN_0048f090, unknown).
5. **Target:**
   - A unit: line of sight needed, else 0 %. If the target has a certain
     flag set, **−10** (probably crouching **[unverified]**).
   - A vehicle or an empty square: line of sight or a clear path needed,
     else 0 %.
6. **Ran this turn: −30.** The shooter's byte at file offset 0x1A0.
   **[confirmed in game 2026-12-10: 81→51 aimed and 71→41 unaimed after
   running, same spot]**
7. **Aimed shot: +10**, and the shot costs double AP (unless the weapon is
   exempt, FUN_004b3e10). **[confirmed in game: 71→81, Bolter AP
   10→20]**

8. **Limit** to 0–100. **Roll** a number 0–99; the shot hits if the roll
   is below the chance.

**In-game check, 2026-12-10** (user screenshots; one marine with a
Bolter: short range 12, max 24, short bonus +10, long 0). The aiming
label shows three lines: hit chance, AP cost, distance in squares.
Every result below fits **BS 61** with the formula above:

| Situation | Distance | Shown | Formula |
|---|---|---|---|
| not moved | 11 | 71 | 61 + 10 |
| not moved, aimed (AP 20) | 11 | 81 | 61 + 10 + 10 |
| ran, aimed | 11 | 51 | 61 + 10 + 10 − 30 |
| ran | 11 | 41 | 61 + 10 − 30 |
| ran | 5 | 91 | 61 + 10 + 50 − 30 (point blank) |
| ran | 6 | 41 | 61 + 10 − 30 (no point blank) |
| ran | 13 | 31 | 61 + 0 − 30 (long range) |
| **not moved, first position** | 16 | **41** | expected 61; **20 lower** |

Confirmed in game: point blank is distance ≤ 5 (+50); the short/long
step is between 12 and 13 (+10); running −30; aimed +10 and double AP.

**The aiming label and cover** **[confirmed: label code FUN_00447250,
drawn by FUN_00456020; visibility FUN_004476b0; constants 0.0, 1.0,
0.01 at 0x51c284 and 100.0 at 0x51b530]**

The label has up to four lines: `chance/wound`, AP cost, distance.
When the target is a unit:
- **Visibility:** the game traces 4 lines of fire from the shooter to
  the target, aimed at 4 heights (feet to head), and counts how many
  reach it. Visibility = count × 0.25. A crouching target (state byte
  0x19F = 1) gets only the lower 2 lines, at 0.5 each.
- **Shown chance** = hit chance (steps 1–8) × visibility, rounded down.
  If nothing can be seen, 0.
- **Shown wound value** = 100 × (1 − armour points × 0.01) ×
  (1 − (T − S + 30) × 0.01). It is not limited to 100, which is why
  "/101" can appear (an unarmoured target with T 31 below the weapon's
  S). This is only an estimate: the real Toughness roll is out of 60,
  not 100 (5.2).

**In game 2026-12-10:** the same cultist at 15 squares, shooter BS 67
(long range, +0): 67/101 with a clear view, 50/101 with plants in the
way (67 × 0.75 = 50.25 → 50) ✓. The earlier 41 % at 16 squares was
the same situation: a plant in the line of fire, which that shot then
destroyed.

**The real shot ignores visibility** **[confirmed: the hit roll
FUN_00444db0 → FUN_00446fc0 has no visibility term; FUN_004476b0 is
called by the label and by AI code (0x42bb94, 0x44ea29 …), not by the
fire action]**. Cover works physically instead: the shot flies along
its path and can hit what is in the way, as the user saw when a plant
was destroyed. So the label's "× visibility" is the game's estimate of
that risk. **[path collision details unverified]**

**On a miss** the shot lands near the target, not on it: the aim point
moves by a random amount. Positions are counted in thirds of a square:
the new point is target × 3 + a random −3 … +5 (so up to about one square
off), or + 0 … 2 within 5 squares (stays in the target's square). It is
kept inside the playable area and levels 0–6.
**[confirmed: FUN_00444ea0]**

**Jamming:** a weapon that can jam jams when a roll of 0–9999 is above
the threshold at 0x52830c, and the shot is lost and the weapon must be
cleared **[confirmed: FUN_00444ea0]**. The program has 9975 built in, but
GenericData.dat sets it to **9950** at start-up, so about **1 shot in 200**
jams **[from code: FUN_00471960 writes 0x52830c]**.

**Constants** at 0x528300–0x528338: all are **replaced from
GenericData.dat at start-up** **[from code: FUN_00471960]**. Point-blank
range 5 (0x52831C) and bonus 50 (0x528318) have the same values in the
file. The other values there are named in `rules/game.txt`: 12 / 18 =
AP lost when on fire / broken, 35 = minimum overwatch chance, 40 / 110 /
110 = armour rating of power armour / Terminator / Bloodthirster.

### 5.2 Taking a hit (decoded 2026-12-10, characters only)

Two versions of the same routine: **FUN_00443d90** (hit by something in
flight: a shot, missile, grenade blast) and **FUN_004440d0** (hit straight
by weapon number N, e.g. a blow). Steps marked **[confirmed]** are read
from the code; none is tested in game yet.

**Dice lists** **[confirmed: loader FUN_004d8ca0, roll FUN_004d8c50]**
WeapDef.dat and SpellDef.dat give three number lists per weapon/power:
*Armor Dammage*, *Character Dammage*, *Armor Penetration*. Each list is
read as **a flat bonus, then up to 11 dice**. The game rolls each die
(1…size), adds them up and adds the bonus. A die of size 0 ends the list.
Examples:

| Weapon | Armour damage | Character damage | Penetration |
|---|---|---|---|
| Bolter / Bolt Pistol | 1d10 | 6d10 (6–60) | 4+1d6 |
| Heavy Bolter | 4d10 | 2d20+5d12 | 5+1d4+1d6 |
| Lascannon | 6d20 | 3d40+5d10 | 9+3d6 |
| Thunder Hammer | 3d20 | 2d30+5d10 | 61+1d1 = always 62 |
| Predator Heavy Autocannon | 5+1d20 | 1d30+5d10 | 10+2d8 |

**[In-game check 2026-12-10]** The armoury's weapon cards show Strength,
maximum range and the **highest possible** character damage (bonus +
every die at its top): Bolter 40 / 24 / 60 and Flamer 50 / 8 / 60, both
6d10. Matches the format above.

In memory the weapon table (stride 0x15C) holds the three lists at
+0x30, +0x70, +0xB0 (64 bytes each: 15 dice slots, bonus at +0x3C);
read by FUN_004b34c0 / FUN_004b34d0 / FUN_004b34f0. A shot in flight
copies them (FUN_004a3da0 / FUN_004a3db0 roll its armour / character
list). Weapon numbers follow the file order, 0 = Bolt Pistol; this was
checked against the death-animation code below (7 Melta Gun, 8/9/44/54
plasma weapons, 12 Lascannon, 13 Multimelta all get special deaths).

**Steps of a hit**
1. Dead already (Health ≤ 0) → nothing. **[confirmed]**
2. Some states stop the hit: state 0x10 (in-flight hits only) and state
   0x0B / 0x09 / 0x0A — probably shields or powers **[unverified]**.
3. **Strength S** **[confirmed]**: the weapon's *Weapon Strength*
   (in-flight: copied into the shot). For a shot with no weapon source,
   S = (a byte of the attacker + 4) × 10 **[which stat: unverified]**.
4. **Toughness test** **[confirmed]**: roll 0–59; if below
   `T − S + 30` the hit does no harm. T = Toughness + modifiers
   (FUN_0043ef70). Equal T and S → 50 % harm. For in-flight hits, state
   0x12 cancels this save.
5. **Storm shield** **[confirmed]**: if the unit's melee slot holds
   weapon 41 (*Thunder Hammer and Storm Shield*), 50 % of hits skip
   step 6 (see the table in step 7).
6. **Armour roll** **[confirmed code, meaning unverified]**: the target
   has its own armour block (character +0x14C; armour points at +0x190).
   The game rolls that block's dice; "armour holds" if the roll is below
   the current armour points. So worn armour holds less often.
   Unless the storm shield triggered (or the target is a daemon type
   17–20, direct hits only), the weapon's **armour damage** roll is taken
   off the armour points (FUN_0043dbf0); any excess past 0 is the
   *overflow*.
7. **Damage to Health** **[confirmed]**:

   | Armour holds? | Storm shield? | Health loses |
   |---|---|---|
   | No | No | full **character damage** roll |
   | Yes | — | only the overflow from step 6 (often 0) |
   | No | Yes | nothing |

   State 0x11 (in-flight) / no such state check (direct): with state 0x11
   set, an armour-holds or shield hit takes the full character damage
   roll instead.
8. Health ≤ 0 → dies: death cue, squad update, weapon-specific death
   animation. **[confirmed]**

**Not yet decoded:** where the target's armour dice and armour points
come from (unit record, armour files?); hand-to-hand attack count;
fire, traps and psychic-power damage paths (powers use the same three
lists, SpellDef.dat).

Who uses which list **[confirmed: callers of each roll]**: *Armor
Dammage* and *Character Dammage* are only rolled in the two character
routines. *Armor Penetration* is used against vehicles (5.3) and walls
(5.4), never against characters.

### 5.3 Hitting a vehicle (decoded 2026-12-10)

**[confirmed: WH40K.exe — hit FUN_004b01e0, armour lookup FUN_004aed70,
damage chart FUN_004af080; armour values from VehicDef.dat]** Not tested
in game.

Vehicles have no Health. A hit either fails to get through, or it gets
through and rolls on a damage chart, much like the tabletop game.

1. **Side hit:** the shot's direction is compared with the vehicle's
   facing in 8 compass steps. A diagonal is randomly rounded to one of
   its neighbours (50/50). Side = step ÷ 2, giving 4 sides, the same 4
   "Side 0–3" values as VehicDef.dat. Side 0 is probably the front
   (it is the odd one out in every vehicle) **[unverified]**.
2. **Location:** roll 1–6. Which part is hit depends on the type:

   | Type (VehicDef) | 1 | 2 | 3 | 4 | 5 | 6 |
   |---|---|---|---|---|---|---|
   | 1, 5 Rhino | tracks | hull | hull | hull | hull | turret |
   | 2, 6 Predator | tracks | hull | hull | turret | turret | turret |
   | 3 Land Speeder | turret* | turret* | hull | hull | hull | hull |
   | 4, 7 Dreadnought | legs | left arm | right arm | body | body | body |

   \*The Land Speeder's "turret" armour is 0 in VehicDef.dat, so a third
   of hits on it always get through. That is what the code and data
   say; whether it is intended is unknown.
   Dreadnought part offsets (vehicle +0x1F0 legs, +0x1F4 body,
   +0x1F8 right arm, +0x1FC left arm) follow the file order
   **[order unverified]**. Hull/tracks/turret are at +0x1C6/+0x1CA/+0x1CE,
   4 bytes each, one per side **[confirmed: save code at 0x4aae58]**.
3. **Penetration:** roll the weapon's *Armor Penetration* dice. It gets
   through only if the roll is **greater than** that part's armour on
   that side. Example: a Bolter (4+1d6 = 5–10) can never hurt a Rhino
   (tracks 15, hull 18–20); a Lascannon (9+3d6 = 12–27) usually can.
4. **Damage chart:** roll 1–6 again (only if the vehicle is still
   active, +0x60 ≠ 0). Results by part:

   - **Rhino** — tracks: 1–2 slowed, 3–6 immobilised. Hull: 1
     immobilised; 2–4 half chance immobilised, plus an effect on the
     crew/passengers (FUN_004aef30, **[unknown]**); 5–6 crew effect,
     then destroyed. Turret: 1–2 gun damaged; 3–5 gun destroyed;
     6 gun destroyed and roll again on the hull chart.
   - **Predator** — tracks: as Rhino. Hull: 1–3 half chance gun
     destroyed, then half chance immobilised; 4–6 destroyed. Turret:
     1–2 gun damaged; 3 gun destroyed; 4–6 destroyed.
   - **Land Speeder** — "turret" slot: 1–3 destroyed, 4–6 gun
     destroyed. Hull: 1 first gun destroyed; 2 second gun destroyed;
     3 slowed; 4–6 destroyed.
   - **Dreadnought** — legs: 1–2 slowed a little, 3–4 slowed more,
     5–6 destroyed. Each arm: 1 arm slowed; 2 weapon damaged; 3–5
     weapon destroyed; 6 weapon destroyed and roll on the body chart.
     Body: 1 legs and arms slowed; 2 six of its stats halved (+0x45 to
     +0x4A, likely BS/WS/S/T/Ld/AP **[unverified]**); 3–4 immobilised and
     arms slowed; 5–6 destroyed.

   "Slowed" = a speed factor (floats at +0x54 legs/tracks, +0x58 and
   +0x5C arms) set to 1.5 or 2.0, probably a cost multiplier
   **[unverified]**; "immobilised" = factor −1. Gun state bytes +0x78 /
   +0x79: 1 damaged, 2 destroyed. A damaged gun hit again is destroyed.
   Each result shows a message (text ids 0xD307–0xD32C, 0xD77C).
5. **Destroyed:** the routine returns 2 and the wreck is handled like a
   killed unit.

Shots in flight call the same check through a sibling routine
(penetration roll FUN_004a3dc0 at 0x4b01a2) **[not read yet]**.

### 5.4 Breaking walls and objects (decoded 2026-12-10)

**[confirmed: FUN_0045f1a0, called from blast code FUN_00498b70]**
A blast rolls penetration once and applies it to all 4 sides of each
cell it reaches. Each wall/object tile has a strength 0–63 (bits 4–9 of
its tile-definition word). Penetration **greater** than the strength
destroys it (it is swapped for its "destroyed" tile, which can chain to
neighbours). Penetration **lower** turns it into its "damaged" tile, if
it has one. Equal does nothing. Thunder Hammer and Haywire Grenade
(always 62) break almost anything. Shots in flight also use penetration
when working out their path (FUN_00499a40 → FUN_0047c020); see 5.6.

### 5.5 Other rules found on the way (2026-12-10)

- **Rally test:** now decoded, see 5.10.
- **Random recruits** **[confirmed: FUN_004486b0]**: each stat is rolled
  evenly between a minimum and maximum from a table (likely
  RandChar.dat **[unverified]**); Health starts equal to max Health.
- **Armory stock** **[confirmed: FUN_00492580]**: GenArm.dat (random
  campaign) or SpArm/VetArm/HeroArm/MHeroArm.dat (by difficulty 0–3)
  give 88 + 34 + 6 dice lists; each is rolled once (same dice format as
  weapons) for how many of each item the armory holds.
- **Hand-to-hand:** the strike roll is now decoded, see 5.7.
- **Hand-to-hand combat group** **[partly read: FUN_00468030,
  FUN_00468240, FUN_00467e40]**:
  - One defender, up to 32 attackers. Too many gives the error "Too many
    attackers on one defender".
  - Attackers without enough AP are dropped. The value compared is 15
    (0x5282E0); probably the AP cost of a melee attack **[unverified]**.
  - The fight is then run through event messages, so the hit and damage
    rolls sit in a message handler not yet located.
  - Nearby constants, meaning unknown: 2, 10, 10, 20, 40, 120, 24
    (0x5282E4–0x5282FC).
- **Roll against daemons** **[confirmed: FUN_004a0640; which power or
  weapon uses it is unverified, maybe a banishing power]**:
  - Only works on daemon types 16–22.
  - Attacker rolls 2d60 + 10 × (stat at char +0x132, plus 1).
  - Daemon rolls d60 + a bonus:

    | Daemon | Bonus |
    |---|---|
    | Bloodthirster | 100 |
    | Lord of Change | 70 |
    | Flesh Hound, Flamer | 20 |
    | Bloodletter, Pink Horror, Blue Horror | 10 |

  - Attacker roll ≥ daemon roll: the daemon dies.
  - Daemon roll more than twice the attacker's: 1–3 backlash hits
    (FUN_00443d90).

### 5.6 Bullet paths and cover (decoded 2026-12-10)

**[confirmed by code, not yet tested in game]**. The functions: firing
FUN_00444ea0, hit roll FUN_00444db0, launch FUN_00499a40 (state 0),
path tracer FUN_0047c020, per-cell cost FUN_0047c3a0.

**Fine grid.** For paths, each map square is split into 3 × 3 × 3 small
cells (27 per square, each with its own bit). Objects, characters and
vehicles each have a mask of which small cells they fill.

**1. Roll to hit, then choose an aim point.**
- Hit (rand(100) < hit chance, 5.1): the aim point is a small cell on
  the target's body (FUN_00445600; aimed shots may pick a body part via
  FUN_00445690 **[unverified]**).
- Miss: the aim point is scattered at random around the target. Up to
  5 squares away (0x52831C = 5, the same point-blank limit as 5.1) the scatter stays inside the target's
  own square (±1 small cell). Further away it is ±4 small cells, about a
  3 × 3 square area. The height is clamped to 0–20.
- Also here: a jam check for weapons that can jam, rand(10000) > the
  value at 0x52830C (9950 from GenericData.dat), about 1 shot in 200
  ("WeaponJammed").

**2. Trace the line.** The shot flies from the shooter through the aim
point and keeps going, up to a maximum length for that projectile type
(table at 0x873D58). It stops at the map edge or above height 20.

**3. Stopping power.** At launch the game rolls the weapon's **Armour
Penetration** dice (5.2). That roll is the bullet's "budget". Every
small cell the line passes through adds the cost of what is in it, and
each thing touched is put on a list:

| Thing in the cell | Cost |
|---|---|
| Wall or object (4 layers per square) | its strength, 0–63 (the same strength as in 5.4) |
| Some objects on layers 1–2 (flag bit, cell outside their "solid" mask) | 1 |
| Strength 0 | nothing, not even listed: the bullet passes straight through |
| A character | 30 |
| A vehicle | 100 |
| Another kind of map item (table 0x8F4379) | its own value |
| Certain small-cell positions (mask 0x7FE0100) | 10 **[meaning unknown]** |

As soon as the total reaches the budget, the bullet stops.

**4. Who gets hit.** The flight animation heads for the first character
or vehicle on the list. At impact, FUN_00462950 goes through the
**whole list** and applies damage to every entry
**[confirmed: FUN_00462950, the only shot-side caller of FUN_0045f1a0
(0x462dd1)]**:
- each character on the list: FUN_004b6190 (then 5.2) **[sub-call not
  read]**; dead characters are skipped
- each vehicle: FUN_004b6190 with the hit point (then 5.3)
- each other map item: FUN_00437910 **[not read]**
- each wall or object: the wall-breaking rule of 5.4, using **the same
  penetration roll** (the list keeps it at +0x10, set by FUN_00493ca0).
  Not done when the weapon's type byte is 0x40, 0x45 or 0x46 **[which
  weapons these are: not looked up]**.

So, with a plant of strength 10 in the way:

| Penetration roll | Path | Plant |
|---|---|---|
| 8 | stopped at the plant | damaged (8 < 10) |
| 10 | stopped (cost reaches budget) | nothing (equal) |
| 20 | passes through | destroyed (20 > 10) |

A bullet that gets through is always strong enough to break, or at
least damage, what it passed. That is what happened in the user's first
game: the shot went through the plant and destroyed it.

Because every character on the list is damaged, a strong shot that
passes through one character (cost 30) can damage a second one behind
**[follows from the code; not seen in game]**.

**What this means in play:**
- A strong weapon can punch through a plant or thin wall and still hit
  the target. A weak one can be stopped by it.
- A miss is not wasted: the line still flies on and can hit someone
  else, or the target if the scattered line crosses its body.
- A character in front costs only 30, so a strong shot can pass
  through them. But the first character on the list is still the one
  hit, so a friend in the way takes the bullet.

**Why cover and the label don't always agree.** The visibility check
(5.1) uses the same tracer, but with a budget of 1 and only 4 fixed
lines to the target's centre column. The real shot follows one line to
a random small cell on the body, or to a scattered point on a miss. An
object can sit on the real line without being on any of the 4 check
lines. Then the label shows no cover, but the plant still takes the
bullet. That fits what the user remembers. Objects with strength 0
neither block the view nor stop bullets.

### 5.7 Hand-to-hand combat (decoded 2026-12-10)

**[hit roll confirmed by code and in game 2026-12-10; the rest from
code]** The strike is a step of the attack action FUN_00446540
(state 2). It feeds the same firing routine as ranged attacks
(FUN_00444ea0), with "hit" already decided.

**Stats.** Each stat getter adds the modifiers of both carried weapons
(ranged slot +0x1A6, melee slot +0x1D2) to a base byte on the character:

| Getter | Base byte | Weapon-table modifier | Stat no. | Meaning |
|---|---|---|---|---|
| FUN_0043ebf0 | char +0x12B | 0x87E972 | 0 | **Weapon Skill** **[confirmed in game]** |
| FUN_0043ecd0 | char +0x12C | 0x87E973 | 5 | Ballistic Skill (ranged, 5.1) |
| FUN_0043f2f0 | char +0x1A1 | 0x87E97A | 8 | **Attacks**: strikes per round **[fits the user's in-game report; name unverified]** |

**To hit.** rand(100) ≤ WS → hit. That is (WS + 1) out of 100 (the
ranged roll is rand(100) < chance). Unlike ranged fire, there is no
range, running, aiming or visibility term, and the defender cannot
lower it. When the cursor is in melee mode (cursor mode 0x22), the
aiming label (FUN_00447250) shows plain WS as the chance.

**In game 2026-12-10 (user):**
- The melee label equals the attacker's Weapon Skill exactly.
- Nothing the defender does lowers it.
- Some weapons raise it: the weapon-table modifier above.

**Animation.** One of two strike animations (0x19 or 0x1A) is picked
50/50 (0x1A only if the unit has it). The Bloodthirster picks by which
weapon it holds.

**After the roll** (FUN_00444ea0, attack type 6):
- Miss: the melee weapon's miss sound plays and nothing else happens.
- Hit: the strike goes through the same hit path as a shot, from the
  attacker's square to the defender (FUN_00462180 → 5.6). Damage then
  follows 5.2 with the melee weapon's dice (Strength vs Toughness,
  armour, storm shield 50 %). **[that the hit path is that short is
  inferred, not traced]**

**The combat group** (CHHCombatGroup, FUN_00467e40 / FUN_00468240):
- One defender. Up to 32 units take part.
- **Order:** each unit makes all its strikes, then the next one goes.
  The scheduler gives the current unit a countdown equal to its stat 8
  (Attacks); one strike per count.
- **Confirmed in game:** an attacker with 3 attacks strikes 3 times
  before the defender answers.
- **The defender always strikes back, even with 0 AP left** **[confirmed
  in game]**.
- The AP check and charge (0x5282E0, FUN_0043f7e0(…,1)) apply only to
  the units that FUN_00483980 selects, not to the defender's reply. The
  value is **AP_HAND_TO_HAND_ROUND**: 15 is built into the exe, but the
  shipped GenericData.dat sets it to **10**. That the file value replaces
  the built-in one is inferred: 0x5282E4–0x528300 hold the next file
  entries in the same order (switch 2, key 10, board 10, sounds 20 and
  40, jump fuel 120, jump distance 24, fly frames 5). The loader itself
  was not read. Probably these are the attacking side's units:
  extra attackers joining the fight need 15 AP and pay it. **[which units
  FUN_00483980 selects: unverified]**

### 5.8 Traps (decoded 2026-12-10)

**[confirmed by code, not yet tested in game]** A trap is a map reactor
of type 2 (4.4). Activation is FUN_0048c820, which runs the type's
handler only if the reactor is enabled. The trap handler is
FUN_0048d210. In memory the reactor fields sit 4 bytes later than in
the file (type at +0x45, enabled at +0x44).

1. **Once per turn:** if "one shot per turn" is set and it has already
   fired this turn, nothing happens. Otherwise it marks "has shot".
2. **Range:** the trap weapon's maximum range from the weapon table.
   Weapons 62–71 always use 8 **[probably the grenades and other
   thrown items; names not looked up]**.
3. **Aim:**
   - Auto-targeting on (and facing ≠ 8): it picks a target
     (FUN_0046ff00). If the target is beyond range, it doesn't fire.
   - Facing 8: it fires at its own square, like a mine.
   - Otherwise it fires straight in its facing direction (direction
     table 0x52D3C4) for the full range, clamped to the map.
4. **Fire:** it shoots from its own square, with its own tile layers
   briefly removed so it doesn't hit itself.
   - Weapons 62–71: the thrown/blast launcher FUN_00461c60.
   - All others: the normal shot FUN_00462180.

   From there the shot follows 5.6 (path, cover, penetration) and
   5.2–5.4 (damage).
5. **No to-hit roll:** the aim point is the target square itself.
   FUN_00444db0 is not called. **[inferred from the code path]**

Land mines appear only as Scenario Builder menu text ("Place Land
Mines"). How they work in the game is not traced yet.

### 5.9 Fire: setting characters alight (decoded 2026-12-10)

**[confirmed by code, not yet tested in game; d60 = FUN_004d8c80(60),
taken to be 1–60]** FUN_0046e900 runs when a character is touched by
flame (a flame projectile in state 2 or 3). The burning state is char
+0x148 = 3 (2 = broken, see 5.10).

**Caught by the flame** (first contact **[which call is which:
inferred]**):

| Roll | Chance | Effect |
|---|---|---|
| d60 ≤ 30 | 50 % | Takes a normal hit from the flame weapon (5.2) |
| separate d60 ≤ 30 | 50 % | **Catches fire**, unless it is a Flamer daemon or already burning |

Catching fire means:
- burning state set (+0x148 = 3)
- loses AP_WHEN_ON_FIRE (12) at once (FUN_0043f800)
- a fire effect is attached to the character
- sound 0x39F plays

**While burning** (the other call):
- d60 ≤ 40 (2 in 3): takes another fire hit.
- Otherwise the fire can go out (state back to 0).

**A burning character can't be controlled.** It is skipped like a
broken one (5.10) until the fire goes out.

**Every turn start** (FUN_0044c2e0, case 3):
- AP is reset to the maximum.
- Then burning characters lose 12 AP (0x528310) and broken ones lose
  18 AP (0x528314). Both values match GenericData.dat.

### 5.10 Morale: break tests and rallying (decoded 2026-12-10)

**[confirmed by code, not tested in game; dice: 2d60 =
FUN_004d8b50(0,60,60) + FUN_004d8c50, each die 1–60, total 2–120]**

**Morale state** (char +0x148):

| Value | Meaning |
|---|---|
| 0 | Steady |
| 1 | Shaken: failed one test **[name is ours]** |
| 2 | Broken |
| 3 | Burning (5.9) |

**The test** (FUN_0044dde0):
1. **Who never tests:**
   - the daemons: character types 0x10–0x16 (char +0xDA; names below)
   - characters already broken
   - characters for which virtual function +0x7C is true **[meaning
     unknown]**
2. **Target number:** the higher of:
   - the character's own **Leadership** (stat 4: char +0x12E plus both
     weapons' modifiers at 0x87E975, FUN_0043ee90)
   - the squad's best Leadership nearby (FUN_004a4260):
     - For each squad member, take the best Leadership of any living
       character on the map within **5 squares** of it. Distance is the
       largest of the x, y and height differences (FUN_0044dc00 < 6).
     - Squad members within 5 squares of each other then share the
       best value.
     - Whether enemies count is **[unverified]**: FUN_00483920 = 0 is
       probably "same side".
3. **Roll 2d60.** A roll **above** the target fails:
   - Steady → shaken. Cultists (type 0x17) go straight to broken.
   - Shaken → broken. The unit at once loses AP_WHEN_BROKEN (18 AP)
     and its queued orders are cleared (FUN_00453040). The broken
     effect is attached (FUN_004933f0/FUN_004797b0).
4. **Any failure** (shaken or broken) also sets +0x4D = 1 and clears
   +0x19E. +0x19E seems to gate reacting to enemies that come into
   view (FUN_0044c2e0 case 8 → FUN_0044e7e0), so a shaken unit
   probably loses its reaction fire **[inferred]**.
5. Units selected by FUN_00483980 say the "FailedBreakTest" line.

**What causes a test** (each at most once per turn per cause; flags at
char +0x64F[other unit], partly cleared at turn start):

| Cause | Code | Who tests |
|---|---|---|
| A **squad member dies** | death FUN_00444590 → FUN_00446b20 → FUN_004a4d00 | every remaining squad member |
| Being **attacked in hand-to-hand** | melee action FUN_00446540 → FUN_0044e0c0 | the unit attacked, once per attacker per turn |
| Seeing a **terrifying enemy** | visibility update FUN_004857d0 → FUN_0044dfd0 | each enemy unit within the terror range that can see it (line-of-sight check FUN_004484a0) |

Terror range: char +0x1DE plus both weapons' modifiers at 0x87E97D
(FUN_0043f460). Only units with a range above 0 cause tests. Which
units have one is not looked up yet **[probably daemons and some Chaos
units]**.

**Rallying** (FUN_0044dca0, run at the start of the unit's own turn
from FUN_0044c2e0 case 3, after AP are refilled):
- Shaken and broken units roll 2d60 against the same target number.
- A roll **below** the target rallies them: state back to steady, the
  "Rally" line plays, and the per-turn melee and terror flags are
  updated.
- Otherwise "FailedBreakTest" plays and the state stays.
- A unit still broken then loses 18 AP for the turn (5.9). A unit
  still shaken has no AP penalty.

**Edge cases:**
- A roll exactly equal to the target neither fails a test nor rallies.
- Morale is also reset to steady at mission start / deployment
  (FUN_004842c0 message 5 → FUN_0044c2e0 case 5) and by message 6.
  Units arriving by reactor type 5 are reset the same way
  (FUN_0048dc80).

**Character types** (char +0xDA), named from the move voice lines in
FUN_00442E70:

| Type | Unit |
|---|---|
| 0x0F | Khorne Berzerker |
| 0x10 | Bloodthirster |
| 0x11 | Bloodletter |
| 0x12 | Flesh Hound |
| 0x13 | Lord of Change |
| 0x14 | Flamer |
| 0x15 | Pink Horror |
| 0x16 | Blue Horror |
| 0x17 | Cultist |

So the daemons (0x10–0x16) never take morale tests, and Cultists break
at the first failure. Type 0x14 is also the one that can't catch fire
(5.9).

**While broken (or burning)** (traced 2026-12-10). Every check below
treats morale state 2 (broken) and 3 (burning) the same way:

- **The player can't select the unit.** FUN_004837b0 ("can the player
  pick this unit") needs:
  - the unit's side to be player-controlled (FUN_00483980)
  - no action in progress
  - FUN_00483770 to be false, and that is true for states 2–3

  This also settles what FUN_00483980 is: it means "controlled by the
  local player" **[inferred from this use]**.
- **Next/previous unit** (FUN_00483e10 / FUN_00483fe0) skips units in
  state 2 or more.
- **Clicking its portrait** (FUN_00419110) selects the next usable unit
  instead.
- **An action in progress stops.** An order object checks the unit
  every step and ends itself when the state is 2 or more
  (FUN_0042f0c0). On top of that, breaking clears the unit's queued
  orders (FUN_00453040).
- **No move or charge voice line** (FUN_00442e70 returns early for
  states above 1).
- The unit's map icon changes to a special marker (FUN_00493680
  returns icon 0x1F for states 2–3).
- **No flee or cower routine was found.** No strings like "flee",
  "panic" or "retreat" exist, and none of the 20+ places that read the
  state moves the unit. So a broken unit simply stands where it is
  until it rallies **[inferred: no move code found]**.
  - It can still be shot and attacked.
  - Whether it strikes back in hand-to-hand, or uses reaction fire, is
    not checked.
  - Whether the computer player moves its own broken units is
    **[unverified]**, because the AI was not read.
- The "Broken Character Selected" debug check (0x529F18, used at
  0x44FD1C) agrees: selecting a broken unit is treated as a bug.
- **Why the 18 AP loss matters**, if the unit can't act anyway: it
  probably limits reaction fire or the AP a unit has left on the turn
  it rallies **[guess]**.

### 5.11 Open questions about the rules

Things the code didn't settle. Check them in the game, or in more code,
when convenient.

**Broken units (5.10)**, saved 2026-12-10:
- **Q1.** Do broken units really just stand still? The code has no
  flee routine. Ask the user whether this matches their memory.
- **Q2.** Does the computer player still move its own broken units?
  (Needs the enemy AI.)
- **Q3.** Do broken units strike back in hand-to-hand, or use
  reaction fire?
- **Q4.** Why does a broken unit lose 18 AP if it can't act anyway?

### 5.12 Weapon stats: manual against WeapDef.dat (2026-12-11)

The user copied the manual's weapon, psychic power and vehicle tables
into a private file, `Game-Elements.txt` (§2.1). The manual's
four weapon numbers are these WeapDef.dat fields **[confirmed: data, 157
of 185 values agree]**:

| Manual | WeapDef.dat |
|---|---|
| Max. Range | `Maximum Range` |
| Armor Penetration | `Weapon Strength` |
| Max. Character Damage | the `Character Dammage` list added up |
| Max. Vehicle Armor Pen. | the `Armor Penetration` list added up (e.g. 4 6 → 10) |
| Blast Radius | `Blast Radius` + 1 for most grenades and flamers (255 = none); equal for melta missile and bomb **[unclear]** |

Where they differ, **the data is what the game uses**; the manual was
probably written before final balancing **[unverified]**. Differences
(manual / data):

| Weapon | Differences |
|---|---|
| Hand Flamer, Flamer | strength 40 / 50 |
| Heavy Flamer | strength 50 / 60 |
| Plasma Gun | strength 60 / 70 |
| Melta Gun | vehicle pen. 24 / 20 |
| Krak Missile | vehicle pen. 26 / 24 |
| Lascannon | vehicle pen. 26 / 27 |
| Multi-Melta | character damage 190 / 290 |
| Thunder Hammer and Storm Shield | vehicle pen. 100 / 62 |
| Crozius Arcanium | strength 50 / 70; vehicle pen. 17 / 19 |
| Force Axe | vehicle pen. 17 / 36 |
| Serpents Breath Flamer | range 16 / 8; strength 40 / 60; character damage 60 / 70 |
| Purifier Hand Flamer | range 8 / 6; strength 40 / 60; character damage 60 / 70 |
| Nova Storm Plasma Pistol | range 21 / 18 |
| Reaper Power Axe | strength 50 / 60 |
| Liberator Power Axe | vehicle pen. 27 / 19 |
| Righteous Fury Power Sword | strength 70 / 50 |
| Rad Grenade | strength 70 / 55 |

30 WeapDef entries are not in the manual (Terminator and daemon close
combat weapons, vehicle weapons, MK1 plasma weapons, single grenades
and missiles listed under other names). The psychic powers (range, force
points, level) and vehicle armour in the same file are still to be
compared with SpellDef.dat and VehicDef.dat.

### 5.13 How the rule files are read (2026-12-11)

**[from code]** All rule files in `Data\` go through one line reader
(WH40K.exe FUN_004f2590, 50 callers). It drops comments (from `#` or
`;`) and extra blanks and skips empty lines. Each file's loader then
reads a fixed sequence of lines. The field names in the comments are
only for people. The converted files in `../data/rules/` give every
value a named key; each file's first comment names its source.

- WeapDef.dat: loader FUN_004b3500, called 88 times by FUN_00468dc0
  (table at 0x87E860, 0x15C bytes per weapon). The file holds 90
  records, so the last two are never read. Records 78–89 are "Open
  Slot" placeholders; some have `X` for numbers, which the `%d` reader
  skips (field stays 0). Converted: `rules/weapons.txt`.
- SpellDef.dat: FUN_004a3dd0 × 25 (FUN_00468ed0). The name in the file
  is a placeholder; the shown name is interface text 0xD75E + power
  number.
- VehicDef.dat: FUN_00468ff0 reads 7 vehicle templates through the map
  object reader (FUN_004ab050). Two lines are read and dropped (the
  "VEHICLE" flag and "Player Control"). A loader slip: "Move Bits" are
  read into the same place as "Visual Bits", so the visual bits are
  lost; all are 0 in the file, so it has no effect.
- StdWeap.dat: FUN_004690a0, three tables of 24 squad types × 10 weapons
  (standard, special, melee).
- GenericData.dat: FUN_00471960, 244 values into globals, read first at
  start-up (FUN_00477440). Its comments are sometimes stale; the values
  win.
- Armoury files (GenArm, SpArm, VetArm, HeroArm, MHeroArm): FUN_00492580
  reads one of them, GenArm in a random campaign, otherwise by
  difficulty 0–3. 128 dice lists (88 weapons, 34 clips and grenades, 6
  armour suits), each rolled once to fill the armoury.
- RandChar.dat: FUN_004862e0, 84 records (21 character types × 4
  levels) of min/max stat ranges, kill experience, hand attacks,
  fear/terror radius and whether the type has terminator honours (only
  the two terminator types). Ends at a line `END OF FILE`.
- Accounting.dat: FUN_00434f50, `NAME= value` lines found by name:
  experience per action, per kill and per rank, and honour thresholds
  (terminator honours need rank veteran and 5 kills in one mission;
  marksman 10 targets; imperial laurel 1 mission; purity seal 5 missions
  without breaking or failing).
- Random_AI.dat: FUN_0048c0d0, percent of each AI type per chaos squad
  type, primary and secondary quadrant of a random map.
- PWeight.dat: FUN_0042a910, 30 unit types × 18 actions; each unit's
  values are 1–18 once each, a ranking of actions **[unverified how the
  AI uses it]**.
- The shared reader has two quirks: it reads a
  line in pieces of the caller's buffer size and always drops the last
  character of a piece. So a last line without a newline loses a letter:
  the game's last unit names are `Volcanu` and `Xizi`, not `Volcanus` and
  `Xizil` as in Ultnames.dat / ChaNames.dat.
- The other data files (2026-12-11):
  Sounds.dat (voices, footsteps, interface sounds, music per mission),
  Coordinates.dat (where weapons are drawn on each unit frame),
  GDestroy.dat (which weapons break plants, trees, metal and stone, and
  the frames shown), HasAction.dat (23 character types × 36 animations),
  AniObDef.dat (animated map objects; the game reads 86 of the 87),
  Cycle.cyc (10 palette colour cycles), Minimap.dat (7 colours per
  terrain type), the name lists, USEng.dta (interface text by number),
  MissionBriefing.dat, Encyclopedia.dta, Credits.dat (44 groups under
  headings 59000+), Defs.dat (tile types, §4) and Misc\occlusio.lis (62
  square offsets redrawn over a unit).
- USEng.dta has 83 numbers twice, 35 with different text; which one
  wins is **[unverified]**. A backslash before an unknown letter in
  USEng.dta gives a backslash and drops the letter.
- Defs.dat splits words at spaces only; a tab between a keyword and its
  value makes the game ignore the line. The map converter's reader
  splits at tabs too, but gives the same values for all 756 types, so
  no line in the shipped file depends on this (`tiles/tile_types.txt`).
- keymap.dta: one 218-byte block, written by the game; meaning
  **[unverified]**. Ignored (user, 2026-12-11): the user will give the
  key bindings for the client, so this file won't be decoded (it is
  copied as raw bytes to `settings/keymap.txt`).
- **Manual vs data (`UI-Combat.txt`, §2.1):** the
  manual's AP costs agree with GenericData.dat for walk 3, run 2,
  crouch/stand 2, turn 1, open door 2, switch 2, pick up / drop 4, throw
  10, grenade 15, jump 10, board/disembark 10, hand-to-hand 10, power
  20, key 10. They differ for medi-pack (20 / 10), scanner (30 / 15) and
  unjam (25 / 15); the game uses the data. Melta-bomb (20) has no entry
  in GenericData.dat **[unverified where it comes from]**. The manual's
  psyker success table (level 1: 80/60/40 % for level 1/2/3 powers up to
  level 4: 100/100/90) is not yet found in the code **[unverified]**.

## 6. The client

### 6.1 Decisions about data (user, 2026-12-10 and 2026-12-11)

- **Own file formats.** The client uses file formats we designed
  ourselves (`MAP_FORMAT.md`). It does not read or write the original
  files.
- **Readable text wherever possible.** Where data is a grid, it is laid
  out as a grid of characters in the text file.
- **Converted data only.** A converter (not part of this repo) has
  already turned the original files into the new formats. Its output is
  in `../data` (`C:\Users\Chris Fraser\Documents\projects\data`). The
  client reads only that folder, never the original install.
- **All assets are converted:** map art, unit animation, menu art,
  fonts, title pictures, palette, cursors, sound bank, music and speech
  (16-bit WAV), cutscenes (WebM). Colour filters, random-map pieces and
  the random-planet tables are not converted yet (`FEATURES.txt` X).
- **Not every byte matters.** Fields we could not decode stay in the
  data as `raw_XXXX` keys. Decode one only when a feature needs it.
- **Video and sound only need to be close** to the original, not
  identical: same frames, same length, sound plays.
- **Own save format.** The client won't load the original game's saves.
- **Map 1 first.** The format fits all 15 campaign maps, but the first
  working result is campaign map 1.
- **The data is private.** `../data` comes from the user's own copy of
  the game. It stays outside this repo and is never committed or
  published.

### 6.2 Multiplayer is postponed (user, 2026-12-11)

No multiplayer features for now. Work on a multiplayer part only where
a single-player feature depends on it, and say so. The data keeps what
multiplayer needs (start points in `starts.txt`, the 15 maps in
`../data/multimaps/`, `multiplayer_max_*` in `rules/game.txt`, the
`MULTIPLAYER` music section); the client ignores it for now.

### 6.3 Engine, language and repo (user, 2026-12-12)

- **Rust and Bevy 0.20** (`RESEARCH.md`).
- **Everything in this repo.** All client code lives in HammerClient,
  including map loading, drawing and rules. No shared library in
  another repo (user, 2026-12-12: "programming forward only now").
- **Our own interface only.** No operating-system windows: no native
  file pickers, message boxes or question dialogs. Everything is drawn
  in our own UI, so scripted tests can reach and check it (user,
  2026-12-12).
- **The old UI is reference only.** The manual's screens and the old
  Scenario Builder explain how the original worked; the new UI may
  differ (user's notes in the manual files).
- Builds on Windows. The feature specs (§6.4) also mention macOS
  builds **[unverified; ask the user]**.

### 6.4 Suggested client architecture (not approved)

Source: the feature specifications in `../clientfeaturespecs`
(2026-12-12, one file per feature in `FEATURES.txt`). They are
**suggestions the user has not approved yet**. The parts that shape
the whole program are summed up here; per-feature details are in
`FEATURES.txt`.

**Game state, commands and events** (spec A4):
- One plain-data model holds everything that changes in a mission:
  sides, squads, units, vehicles, items, canisters, triggers, reactors,
  objectives, lasting effects, map cells, turn, mission status, and the
  random-number state. No Bevy types inside it, so every rule can be
  tested without a window.
- **Commands** are the only way to change it during play: Move, Turn,
  Crouch/Stand, Fire, Throw, Melee, Reload, Unjam, PickUp/Drop,
  OpenDoor, Overwatch, UseItem, CastPower, Nullify, Board/Leave, Jump,
  Heal, Manipulate, EndTurn. The player's UI, the enemy AI and test
  scripts all send the same commands, so the AI plays by the same rules.
- A command is checked first (enough AP, legal target). An invalid
  command changes nothing and returns a reason (shown as a greyed
  button or invalid cursor).
- Every command returns a list of **events** (UnitMoved, ShotFired,
  DamageDealt, UnitDied, WeaponJammed, ObjectDestroyed, DoorOpened,
  TriggerFired, ObjectiveDone, MoraleBroken, TurnStarted …). Drawing,
  sound, messages and the camera react to events. The state is the
  truth; events are never needed to rebuild it.
- Deterministic: same state, same random seed and same commands give
  the same result on every machine. Integers in rules, as the original
  uses (rand(100), thirds of a square); stable ids, never list
  positions; one distance helper, max(|dx|, |dy|, |dz|).
- Campaign state (roster, armoury, honours, progress) is separate. It
  makes a mission state and takes the results back after the debrief.
- Values that can be worked out (who stands where, cut-away levels,
  door states, fine 3 × 3 × 3 masks) are worked out at load, never
  stored in files (`MAP_FORMAT.md` goal 3).

**Random numbers** (spec A5):
- One seeded generator with a fixed, published algorithm (PCG32 or
  xoshiro256**), in our own code so upgrades never change results.
- Helpers that read like the decoded rules: `below(n)` = rand(n),
  `range(lo, hi)`, `die(n)` = 1…n, `dice(count, sides)`,
  `chance_percent(p)`, `pick(list)`.
- Separate streams: gameplay (in the mission state), campaign, and a
  cosmetic one for animation and sound variety, so switching
  animations off never changes a result.
- The seed is always logged and can be forced (`--seed N`); saves store
  the full generator state. Copying the original's exact roll sequence
  is not a goal; the distributions must match.

**Screens as states** (spec A6): Boot, ErrorScreen (our own, replaces
message boxes), Cutscene, MainMenu, NewGame, Bridge (campaign hub),
MissionLoad, Combat (PlayerTurn, EnemyTurn, Resolving, Paused,
Collecting), Debrief, GameOver, Credits. The first playable slice
needs only Boot, ErrorScreen, MainMenu, MissionLoad, Combat and a
minimal Debrief. Rules run only on commands, never every frame;
animation uses a fixed tick so tests can step frames exactly.

**Turn order** (spec A6, from §5.9 and §5.10): at the start of a
side's turn refill AP to the maximum, then burning units lose
`when_on_fire` AP and broken units `when_broken` AP, then rally tests,
lasting effects, turn triggers, autosave on the player's turn.
Victory and defeat are checked after every action and at turn end.

**Tests at two levels** (spec A7):
- Level 1, headless: build a state from a map or a tiny map made in
  code, apply commands, check events and state. Rolls can be forced.
  Tests that need the private `../data` skip with a message when it is
  missing.
- Level 2, scripted window: `hammer_client --script <file> [--seed N]
  [--data <dir>]` plays a script in the real window (clicks by button
  label or map square, key presses, `expect` checks on state, UI text,
  sounds and events). Every button registers a stable label, which is
  why OS dialogs are not allowed. Scripts work on temporary copies of
  saves and settings, never the user's own. Sound plays are logged so
  tests can check them without a sound card.

**Settings and keys** (specs A8, A9): one settings file (options,
volumes, window size, key bindings). The user will give the key list;
the original's `keymap.dta` is not used.

### 6.5 Still open

- **What to build first.** `FEATURES.txt` marks the first playable
  slice as [P1]: campaign map 1, one fight, start to victory or
  defeat. Suggested order: load rules, map and tileset; draw the map
  with scrolling, zoom and cut levels; draw units; select and move a
  unit; shoot with the decoded hit chance; end turn; a basic enemy;
  win or lose.
- Whether to adopt the architecture in §6.4.
- Decisions the specs ask of the user: the key binding list; whether
  shots resolve at once (events drive the animation) or step over
  frames; hover path or click-twice to move; whether settings live
  next to `../data` or in the user's settings folder; whether replays
  (seed + command log) become a feature.
- Rule questions the code did not settle: §5.11 and `FEATURES.txt` Y.
