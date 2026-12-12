# FINDINGS.md — first survey of the game files and manual

Date: 2026-12-10. Sources: the GOG install at
`C:\Program Files (x86)\GOG Galaxy\Games\WH40K Chaos Gate` (read only, nothing
changed) and its `Manual.pdf` (40 pages).

> **Private.** This file quotes numbers and names from the user's own copy of
> the game. Don't publish it.
>
> **Background only.** This is the first survey, kept as evidence. Where it
> differs from `DESIGN.md`, `DESIGN.md` is newer and wins.

Tags: **[confirmed]** = read directly from a named file. **[unverified]** = a
guess or not yet tested in game. "Manual" = the PDF; "data" = the game's files.

---

## 1. Big picture

- The game is **data-driven**. Almost every rule number is in readable text
  files in `Data\` with comments, e.g. AP costs, weapon stats, character stat
  ranges, XP. **[confirmed]**
- The program (`WH40K.exe`) holds the logic: how those numbers are combined
  (hit chance, damage, line of sight, AI). That part is not in the data files.
- Maps, saves and two interface files are **gzip-compressed** (standard
  zlib 1.1.3, which is built into the .exe). **[confirmed]**: they start with
  bytes `1F 8B` and unpack with plain `gzip -d`.
- The program was written in C++ (class names like `CScenario`,
  `CCampaignGame`, `CSound`; source paths `C:\wh40k\Src_Game\*.cpp` in the
  .exe). **[confirmed]**, from text inside `WH40K.exe`.

## 2. The install folder (706 MB, 2,343 files)

| Item | What it is | Format |
|---|---|---|
| `WH40K.exe` (1.37 MB) | The game | 32-bit Windows program. Uses DirectDraw (8-bit, 256 colours), DirectPlay (multiplayer), WinMM/ACM (sound), Smacker (video), WinSock **[confirmed: import table]** |
| `WH40K_TD.exe` (930 KB) | The Scenario Builder (map editor) | Same engine code; writes the same map format **[confirmed 2026-12-10: window title string, map save code; see DESIGN §4.4]** |
| `ddraw.dll`, `dxcfg.ini` | GOG's DirectDraw compatibility wrapper (windowed, scaling) | Not part of the original game |
| `SMACKW32.DLL`, `wing32.dll` | Video player and old Windows graphics library | Third-party |
| `Galaxy.dll`, `steam_api.dll`, ipxwrapper | Store / multiplayer shims | Not original |
| `Readme12.txt` | Patch notes v1.1 and v1.2 | Text |
| `EquipmentMenuData`, `MainInterfaceData` | Saved state of two menus (gzip). Contain menu names, squad names, "Armor", "Action Points" labels | gzip → binary |
| `Data\` | **All the rules** | Text `.dat`/`.dta` (2 binary) |
| `Maps\` | 15 campaign maps `Chapter01–15.MAP` + `.TXT` (mission text) | gzip → binary, starts with `WHMAP` |
| `MultiMaps\` | 15 multiplayer maps (2/3/4 players) | same |
| `RandomMaps\` | 420 `.smf` "SuperMacro" map pieces for the random map generator, sorted by terrain (Arctic, Forest, Industrial, Jungle, Lava, …) and mission type | Text |
| `Sets\` | 23 tile sets: which tile/object art a map uses (`map01.set` = "Jungles and Temple") | Text |
| `Obj\` | 734 `.obj` art banks (tiles, walls, objects) + `.rec` | Binary sprite container (see 4.3) |
| `Assign\` | 693 `.asn`: rules for each art bank, e.g. "frames 0–10 use tile definition 689", "frame 0 when damaged becomes frame 11" | Text |
| `Anim\WarHammer.ani` (417 MB) | All unit animation | Same sprite container as `.obj` |
| `Idx\WarHammer.idx` (1.8 MB) | Index into the animation file | Binary table **[unverified]** |
| `Menu\` | 41 `.mnu` menu layouts (text) + `.obj` menu art | Text + sprite container |
| `Fonts\` | 23 fonts: `.spr` art + `.fnt` description (character range) | Sprite container + text |
| `Cursor\` | Mouse cursors | Standard Windows `.ani` |
| `Pic\` | 5 pictures | Standard PCX (640×480, 256 colours) |
| `SMK\` | 13 cutscenes | Smacker video (`SMK2`) |
| `Sounds\wh40k.ds` (19 MB) | Sound bank: named `.wav` entries packed together | Binary: list of names + data |
| `Wav\` | 139 loose `.wav` (music, speech) | Standard WAV |
| `Filters\wh40k.flt` | Colour filters (named "MyFilter" …), likely palette tables for lighting/tint **[unverified]** | Binary |
| `Misc\occlusio.lis` | 62 neighbour offsets that decide which tiles are redrawn on top of a unit (to hide it behind walls) | Text |
| `Save_G\` | Saved games (`.sav` gzip + `.txt` summary). The user has 3 saves | gzip → binary |

## 3. Data files (`Data\`) — what each holds

| File | Holds |
|---|---|
| `GenericData.dat` | Core rules: AP cost of every action, armour values, jam chance, point-blank bonus, overwatch minimum, multiplayer limits, AI target priorities, campaign map list |
| `WeapDef.dat` | 78 weapons (+12 empty slots): damage, penetration, strength, AP, ranges, clip, reload, blast, sustained fire, stat bonuses, art and sounds |
| `StdWeap.dat` | Default weapons per squad type |
| `GenArm/VetArm/HeroArm/MHeroArm/SpArm.dat` | Campaign armoury stock per difficulty (17 numbers per item) |
| `SpellDef.dat` | Psychic powers: cost, radius, strength, duration, range, damage |
| `VehicDef.dat` | Vehicles (Rhino, Predator, Dreadnought …) |
| `RandChar.dat` | Stat ranges for all 21 character types × 4 levels (see 5.2) |
| `Accounting.dat` | Experience points, kill rewards, rank thresholds, honours |
| `PWeight.dat` | AI personality: how much each unit type likes each action |
| `Random_AI.dat` | AI roles (sniper, guard, patrol, scout, assault …) per Chaos squad |
| `Defs.dat` | ~7,500 lines: every tile/object type — move cost, slope, protection (cover), blocks sight/movement per side |
| `GDestroy.dat` | Which weapons destroy which objects |
| `HasAction.dat` | Which animations exist for each unit type |
| `Coordinates.dat` | Gun-muzzle positions per pose and direction |
| `AniObDef.dat` | Animated map objects |
| `Cycle.cyc` | Palette colour-cycling ranges (glowing lava, lights) |
| `Minimap.dat` | Mini-map colours per terrain |
| `Sounds.dat` | Sound effect table (voice prefixes, counts) |
| `MissionBriefing.dat` | Campaign briefing text, 15 missions |
| `PlanetDesc.dat` | Random-mission generator settings per planet (terrain, size, hills, object density) |
| `RandomPlanets.dat`, `RandSMFtext.dat`, `BugHunt.dat` | Random-campaign planet text and objectives |
| `ChaNames.dat`, `Ultnames.dat` | Name lists for Chaos and Ultramarines |
| `Encyclopedia.dta` | In-game encyclopedia text |
| `USEng.dta` | All interface text (~2,400 strings, `ID "text"`) |
| `keymap.dta` | Keyboard layout (binary, 218 bytes) |
| `Data.chk` | List of data files with checksums: the game probably refuses edited data in multiplayer **[unverified]** |

## 4. File formats found so far

### 4.1 Text data files [confirmed]
Lines are `value  # field name`; `#` or `//` starts a comment. Records are a
fixed list of fields in order. `255` usually means "none". Easy to read in the
rebuild.

### 4.2 Maps (`.MAP`) and saves (`.sav`) [confirmed: header only]
- gzip-compressed. `Chapter01.MAP` unpacks from 66 KB to 1.6 MB.
- Unpacked map starts with a small header, then the text `WHMAP`, then the set
  name (`map01`), then repeating cell records (8-byte pattern visible).
- A save unpacks to ~2.5 MB and contains the map plus the army (e.g. squad
  name "Newbie").
- Full layout: **decoded 2026-12-10**, see DESIGN.md §4.1. Manual: maps are up to 130×100 cells,
  7 levels high.

### 4.3 Sprite container (`.obj`, `.spr`, `.ani`, menu `.obj`) [confirmed: same header]
All start the same way: a count, the value `0x20` (header size?), then two
offsets. (Now decoded from code: see EDITOR_SPEC.md §1.3a. `0x20` is
the offset of the frame index.) E.g. `15_rocks.obj` count 22, which matches the 22 frames (0–21)
in `15_rocks.asn`. **[confirmed for this one file]**. Pixels are 8-bit
palette indexes **[unverified]**.

### 4.4 Other
- `.smf` random-map pieces: list of tile sets, then `Begin_Macro`, then lines
  of 5 numbers (probably x, y, level, set, tile) **[unverified meaning]**.
- `.set`: map title, then groups of tile/art bank names (floors, left walls,
  right walls …).
- `.mnu`: menu layout text (fonts, colours, buttons with IDs).

## 5. Game rules (from data + manual)

### 5.1 Action points (AP) [confirmed: GenericData.dat]
| Action | AP (data) | AP (manual) |
|---|---|---|
| Walk 1 cell | 3 | 3 |
| Run 1 cell | 2 | 2 |
| Turn (per facing) | 1 | 1 |
| Crouch / stand | 2 / 2 | 2 |
| Open door | 2 | — |
| Drop / pick up | 4 / 4 | 4 |
| Throw item | 10 | 10 |
| Throw grenade | 15 | 15 |
| Medi-pack | **10** | **20** |
| Scanner | **15** | **30** |
| Clear jam | **15** | **25** |
| Melta bomb | 15 (as grenade) | **20** |
| Jump | 10 (+fuel 1/cell, fuel 120, max 24 cells) | 10 |
| Cast power | 20 | 20 |
| Hand-to-hand round | 10 | — |
| Board / leave vehicle | 10 | — |
| Key | 10 | 10 |
| Lost when on fire / broken | 12 / 18 | — |

Firing costs the weapon's own AP (e.g. Bolter 10, Lascannon 30). Bold rows
differ: the data is what the program loads, so it's probably right (patches
changed values), but **not tested in game**.

### 5.2 Characters [confirmed: RandChar.dat]
Stats: Weapon Skill, Ballistic Skill, Health, Leadership, Toughness, Strength,
AP, Initiative, Attacks, Fear/Terror radius. Each of 21 types has a min–max
range per level 1–4; a new unit rolls inside the range. Examples:

| Unit | WS | BS | Health | AP | XP for kill |
|---|---|---|---|---|---|
| Space Marine L1 | 54–70 | 54–70 | 50–60 | 34–45 | — |
| Space Marine L4 | 99–124 | 99–124 | 81–90 | 51–60 | — |
| Captain L1 | 115–124 | 115–124 | 100–120 | 55–60 | — |
| Chaos Marine L1 | 54–70 | 54–70 | 50–60 | 34–45 | 75 |
| Chaos Cultist L1 | 22–42 | 22–42 | 25–40 | 32–40 | 12 |
| Bloodthirster | 150–170 | 150–170 | 140–180 | 50–75 | 900 |
| Flesh Hound | 70–100 | 1 (no guns) | 60–100 | 90–110 | 342 |

Chaos Marines use the same numbers as Space Marines. Daemons cause fear
(radius 1) and the two Greater Daemons cause terror (radius 8).

### 5.3 Weapons [confirmed: WeapDef.dat]
Each weapon has a "character damage" list (e.g. `0 10 10 10 10 10 10`), an
"armour penetration" list (e.g. `4 6`), a strength, AP, short/max range and
to-hit bonuses. Examples:

| Weapon | AP | Range short/max | Strength | Clip | Notes |
|---|---|---|---|---|---|
| Bolt Pistol | 10 | 8/16 | 40 | 16 | +20 to hit at short range |
| Bolter | 10 | 12/24 | 40 | 16 | |
| Plasma Gun | 15 | 6/24 | 70 | 8 | sustained fire |
| Heavy Bolter | 20 | 20/40 | 50 | 20 | sustained fire |
| Lascannon | 30 | 20/60 | 90 | 16 | |
| Missile Launcher | 28 | 20/72 | — | 5 | damage comes from missile type |
| Assault Cannon | 15 | 12/32 | 80 | 2000 | 20 shots per fire |
| Thunder Hammer | 10 | melee | 150 | — | |

- Melee weapons have range 0/1 (whip 0/3).
- 12 "master-crafted" relic weapons exist (Serpent's Breath Flamer, Star
  Thrower Plasma Gun …).
- Weapon jam: `WEAPON_JAM_PERCENT 9950` reads as a 99.5% chance of no jam
  **[unverified meaning]**.
- Point-blank: +50 BS within 5 cells **[confirmed: data]**.
- **Open question:** how the damage list, penetration list, strength,
  toughness and armour (Power Armour 40, Terminator 110, `ARMOR_DICE 60`)
  combine. The damage lists add up to the manual's damage numbers (e.g.
  Lascannon 170), so they look like dice or damage steps. Needs the program
  code or in-game tests.

### 5.4 Experience [confirmed: Accounting.dat]
- XP per ranged hit 10, melee hit 15, psychic power 30, apothecary/techmarine
  action 30, mission 25, combat 125, plus a kill reward (Cultist 12 …
  Bloodthirster 900).
- Ranks at **0 / 500 / 1800 / 3500** XP (Marine → Veteran → Hero → Mighty
  Hero). The manual says **0 / 1000 / 2300 / 3600**. Data is probably right
  **[unverified]**.
- Honours: Crux Terminatus (Veteran + 5 kills in one mission), Marksman (10
  targets), Imperial Laurel (1 mission), Purity Seal (5 missions without
  failing a break test).

### 5.5 Map and movement [confirmed: Defs.dat; manual]
- 3D grid of cells, up to 130×100, 7 levels high. 8 directions.
- Each tile type has a move cost, slope, cover value (0–63, compared to
  armour penetration), and blocks sight/movement separately on each of its
  sides at bottom, middle and top height.
- Destructible objects switch to "damaged" frames (`.asn`, `GDestroy.dat`).

### 5.6 Psychic powers [confirmed: SpellDef.dat; manual]
Cost in force points, radius, strength, duration (instant / until cancelled /
one turn / until psyker dies), range, line-of-sight rule. Success chance by
psyker level vs power level (manual): 80/60/40 at L1 up to 100/100/90 at L4.

### 5.7 Enemy AI [confirmed: PWeight.dat, Random_AI.dat, GenericData.dat]
- Each Chaos unit gets a role: sniper, standing or patrolling guard, spotter,
  scout, assault, reserve, flesh hound.
- Each unit type weights its options (shoot, melee, grenade, aimed shot, seek
  cover, overwatch, cast, jump …).
- Target priority: special character 12, vehicle 12, terminator 8, heavy
  weapon 8, marine 4, cultist 1.

### 5.8 Campaign and missions [confirmed: MissionBriefing.dat, Maps\*.TXT; manual]
- 15 missions across worlds Kimmerra III/IV, Barrien, Kreinaath and Daizann
  against Chaos Lord Zymran.
- Each `ChapterNN.TXT` holds the mission's in-game messages, marked
  `~~REACTOR~~` (shown when a trigger fires), `~~OBJECTIVE~~` and
  `~~MISSIONDATA~~` (objective and recommended equipment).
- Missions are scripted with triggers (button, proximity, turn, character,
  enemy count, key) and reactors (doors, reinforcements, messages, traps).
- Win: all objectives done. Lose: all units dead.
- Also: single scenario, random scenario (generator builds maps from `.smf`
  pieces) and multiplayer for up to 4.

## 6. Questions for the user

1. ~~Licence~~ **Answered 2026-12-10:** the user owns a DRM-free GOG copy and
   holds that the purchase covers reverse engineering; the manual's 1995
   licence names The Learning Company, which no longer exists. Code reading
   is allowed; decompiled code stays private.
2. ~~Manual vs data differ~~ **Settled from code:** the game loads the data
   files at start-up, so the data values are used (DESIGN §5, §5.13). Melta
   bomb AP is still open.
3. ~~Manual page 14~~ The user's text copy of the manual covers it (DESIGN
   §2.1).
4. ~~Does `WH40K_TD.exe` start the Scenario Builder?~~ Answered from the code: yes (DESIGN §4.4).
5. Is your game patched to v1.2? (Readme12.txt suggests yes.) Still open.

## 7. What happened next

All three suggested steps are done: the map format and sprite container
are decoded and every map is converted and drawn (DESIGN §4,
MAP_FORMAT.md), and the combat formulas were read from the code
(DESIGN §5).
